//! What AI agents can do with bexio, through the application's MCP server.

use mcp::Tool;
use serde_json::{Value, json};

use crate::api::{OPERATIONS, Operation};

/// How many results a list is cut to when the agent names no limit, so one question doesn't
/// fill the agent's memory with a whole ledger.
const DEFAULT_LIMIT: &str = "50";

pub(crate) fn register() {
    mcp::register(
        Tool::new(
            "bexio_operations",
            "Finds operations of the bexio API (contacts, invoices, quotes, orders, accounting, banking, \
             projects, timesheets, payroll, files). Use it first, to learn the path to pass to bexio_get, \
             bexio_search, or bexio_write.",
        )
        .optional_text("search", "Words to look for in the operation's name, path, and description, such as `invoice payment`.")
        .requires("bexio.read")
        .handle(|arguments| async move { Ok(operations(arguments["search"].as_str().unwrap_or_default())) }),
    );

    mcp::register(
        Tool::new(
            "bexio_get",
            "Reads from bexio: sends a GET request to one of its API's paths, such as `/2.0/contact` or \
             `/2.0/kb_invoice/12`. Lists are cut to 50 results unless `limit` is in the query; page with `offset`.",
        )
        .text("path", "The path, with its IDs filled in, such as `/2.0/kb_invoice/12`.")
        .argument(
            "query",
            json!({ "type": "object", "description": "Query parameters, such as `{\"limit\": 100, \"order_by\": \"id_desc\"}`." }),
            false,
        )
        .requires("bexio.read")
        .handle(|arguments| async move {
            let path = arguments["path"].as_str().unwrap_or_default();
            known("GET", path)?;
            let mut query = pairs(&arguments["query"]);
            if !query.iter().any(|(name, _)| name == "limit") {
                query.push(("limit".to_owned(), DEFAULT_LIMIT.to_owned()));
            }

            let bexio = crate::client().await.map_err(|error| error.to_string())?;
            bexio.get::<Value>(path, &query).await.map(wrapped).map_err(|error| error.to_string())
        }),
    );

    mcp::register(
        Tool::new(
            "bexio_search",
            "Searches bexio: sends criteria to one of the API's search paths, such as `/2.0/contact/search`. \
             A result matches all criteria.",
        )
        .text("path", "The search path, such as `/2.0/contact/search` or `/2.0/kb_invoice/search`.")
        .argument(
            "criteria",
            json!({
                "type": "array",
                "description": "The conditions.",
                "items": {
                    "type": "object",
                    "properties": {
                        "field": { "type": "string", "description": "The field, such as `name_1`." },
                        "value": { "description": "The value to compare with." },
                        "criteria": {
                            "type": "string",
                            "description": "How to compare. `like` when left out.",
                            "enum": ["=", "!=", ">", "<", ">=", "<=", "like", "not_like", "is_null", "not_null", "in", "not_in"],
                        },
                    },
                    "required": ["field", "value"],
                },
            }),
            true,
        )
        .optional_number("limit", "How many results at most. 50 when left out.")
        .requires("bexio.read")
        .handle(|arguments| async move {
            let path = arguments["path"].as_str().unwrap_or_default();
            // The tool is offered to agents that may only read, and a search is a POST. So the
            // operation itself has to be a search, not only a path that ends like one.
            if !known("POST", path)?.path.ends_with("/search") {
                return Err("The path of a search ends with `/search`. bexio_operations lists them.".to_owned());
            }
            if !arguments["criteria"].is_array() {
                return Err("`criteria` is a list of conditions.".to_owned());
            }
            let limit = arguments["limit"].as_u64().map_or(DEFAULT_LIMIT.to_owned(), |limit| limit.to_string());

            let bexio = crate::client().await.map_err(|error| error.to_string())?;
            bexio
                .send_json::<Value>("POST", &format!("{path}?limit={limit}"), &arguments["criteria"])
                .await
                .map(wrapped)
                .map_err(|error| error.to_string())
        }),
    );

    mcp::register(
        Tool::new(
            "bexio_write",
            "Changes something in bexio: creates, updates, or deletes with a POST, PUT, PATCH, or DELETE \
             request. Deleting can't be undone. Read what you are about to change first, and tell the \
             person what you will do.",
        )
        .argument(
            "method",
            json!({ "type": "string", "enum": ["POST", "PUT", "PATCH", "DELETE"], "description": "The HTTP method." }),
            true,
        )
        .text("path", "The path, with its IDs filled in, such as `/2.0/contact/12`.")
        .argument("body", json!({ "description": "The JSON body, for everything but DELETE." }), false)
        .writes()
        .requires("bexio.write")
        .handle(|arguments| async move {
            let method = arguments["method"].as_str().unwrap_or_default();
            let path = arguments["path"].as_str().unwrap_or_default();
            if !matches!(method, "POST" | "PUT" | "PATCH" | "DELETE") {
                return Err("The method is POST, PUT, PATCH, or DELETE.".to_owned());
            }
            known(method, path)?;

            let bexio = crate::client().await.map_err(|error| error.to_string())?;
            bexio.send_json::<Value>(method, path, &arguments["body"]).await.map(wrapped).map_err(|error| error.to_string())
        }),
    );
}

/// The operations whose name, path, or description hold every word that was searched for.
fn operations(search: &str) -> Value {
    let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
    let found: Vec<&Operation> = OPERATIONS
        .iter()
        .filter(|operation| {
            let text = format!(
                "{} {} {} {}",
                operation.id, operation.path, operation.summary, operation.call
            )
            .to_lowercase();
            words.iter().all(|word| text.contains(word.as_str()))
        })
        .collect();

    json!({
        "found": found.len(),
        "operations": found
            .iter()
            .take(60)
            .map(|operation| json!({ "method": operation.method, "path": operation.path, "does": operation.summary }))
            .collect::<Vec<_>>(),
        "note": if found.len() > 60 { "Only the first 60 are listed. Search with more words." } else { "" },
    })
}

/// The documented operation a method and a path are. Only what bexio documents is sent, so an
/// agent can't be talked into asking for anything else: the path is taken as it is, without a
/// query, and each ID must be one plain segment.
fn known(method: &str, path: &str) -> Result<&'static Operation, String> {
    let plain = |segment: &str| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    };
    let fits = |operation: &&Operation| {
        let (template, asked): (Vec<&str>, Vec<&str>) = (
            operation.path.split('/').collect(),
            path.split('/').collect(),
        );

        operation.method == method
            && template.len() == asked.len()
            && template.iter().zip(&asked).all(|(expected, given)| {
                match expected.starts_with('{') {
                    true => plain(given),
                    false => expected == given,
                }
            })
    };

    OPERATIONS.iter().find(fits).ok_or_else(|| {
        format!(
            "bexio has no operation `{method} {path}`. bexio_operations lists what there is; fill in the IDs in the \
             path, and pass query parameters separately."
        )
    })
}

fn pairs(query: &Value) -> Vec<(String, String)> {
    query
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, value)| match value {
            Value::String(text) => (name.clone(), text.clone()),
            other => (name.clone(), other.to_string()),
        })
        .collect()
}

/// A list on its own isn't an object, which is what a tool's structured answer has to be.
fn wrapped(answer: Value) -> Value {
    match answer {
        Value::Array(results) => json!({ "count": results.len(), "results": results }),
        Value::Object(_) => answer,
        other => json!({ "result": other }),
    }
}

#[cfg(test)]
mod tests {
    use super::{known, operations};

    #[test]
    fn only_documented_operations_are_known() {
        assert!(known("GET", "/2.0/contact").is_ok());
        assert!(
            known("GET", "/2.0/contact/12?show_archived=true").is_err(),
            "a query is passed separately"
        );
        assert!(known("POST", "/2.0/contact?x=/search").is_err());
        assert!(known("POST", "/2.0/contact#/search").is_err());
        assert!(known("GET", "/2.0/contact/../kb_invoice").is_err());
        assert!(known("GET", "/2.0/contact/12%2F..").is_err());
        assert!(
            known("POST", "/2.0/contact/search")
                .is_ok_and(|operation| operation.path.ends_with("/search"))
        );
        assert!(known("DELETE", "/2.0/contact/12").is_ok());
        assert!(
            known("GET", "/2.0/contact/{contact_id}").is_err(),
            "IDs have to be filled in"
        );
        assert!(known("GET", "/2.0/nothing").is_err());
        assert!(known("DELETE", "/2.0/contact").is_err());
    }

    #[test]
    fn operations_are_found_by_words() {
        let found = operations("invoice pdf");

        assert_eq!(
            found["operations"][0]["path"],
            "/2.0/kb_invoice/{invoice_id}/pdf"
        );
        assert_eq!(operations("")["found"], 310);
    }
}
