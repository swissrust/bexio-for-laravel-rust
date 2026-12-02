use bexio::{Bexio, BexioServiceProvider, Search, Upload, oauth};
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

fn configured(envs: &[(&'static str, &'static str)]) -> Application {
    let mut all = vec![(
        "APP_KEY",
        "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    )];
    all.extend_from_slice(envs);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(all)
        .with_providers(|providers| {
            providers.add(BexioServiceProvider);
        })
        .create()
}

fn create() -> Application {
    configured(&[
        ("BEXIO_TOKEN", "secret"),
        ("BEXIO_LANGUAGE", "de"),
        ("BEXIO_CLIENT_ID", "app"),
        ("BEXIO_CLIENT_SECRET", "hush"),
        ("BEXIO_REDIRECT_URL", "https://example.com/bexio/callback"),
    ])
}

fn without_token() -> Application {
    configured(&[])
}

fn impatient() -> Application {
    configured(&[("BEXIO_TOKEN", "secret"), ("BEXIO_MAX_WAIT_SECONDS", "0")])
}

#[laravel::test(app = create)]
async fn the_configured_client_sends_the_token_and_the_language(_app: Application) {
    let http = client::fake().with(
        "https://api.bexio.com/2.0/contact/7*",
        json!({ "id": 7, "name_1": "Meyer AG" }),
    );

    let contact = bexio::client()
        .await
        .expect("client")
        .contacts()
        .show(7, &Default::default())
        .await
        .expect("contact");

    assert_eq!(contact.id, Some(7));
    assert_eq!(contact.name_1.as_deref(), Some("Meyer AG"));
    http.assert_sent(|request| {
        request.has_header("authorization", "Bearer secret")
            && request.has_header("accept-language", "de")
            && request.has_header("accept", "application/json")
    });
}

#[laravel::test(app = create)]
async fn an_id_stays_one_part_of_the_path_whatever_it_holds(_app: Application) {
    let http = client::fake().with("*", json!({}));
    let bexio = Bexio::with_token("t");

    let _ = bexio.bills().delete("x/../../../../2.0/contact/12").await;
    http.assert_sent(|request| {
        request.method().as_str() == "DELETE"
            && request.url()
                == "https://api.bexio.com/4.0/purchase/bills/x%2F..%2F..%2F..%2F..%2F2.0%2Fcontact%2F12"
    });

    let error = bexio.bills().delete("..").await.expect_err("no request");
    assert!(matches!(error, bexio::Error::Invalid(_)), "{error}");
    http.assert_sent_count(1);
}

#[laravel::test(app = without_token)]
async fn without_a_token_there_is_no_configured_client(_app: Application) {
    let http = client::fake();

    let error = bexio::client().await.expect_err("no client");

    assert!(error.to_string().contains("BEXIO_TOKEN"));
    http.assert_nothing_sent();
}

#[laravel::test(app = create)]
async fn values_are_read_however_bexio_sends_them(_app: Application) {
    let _http = client::fake().with(
        "*",
        json!([{ "id": "12", "nr": 1007, "name_1": "Meyer AG", "is_lead": 0, "something_new": "kept" }]),
    );

    let contacts = Bexio::with_token("t")
        .contacts()
        .list(&Default::default())
        .await
        .expect("contacts");

    assert_eq!(contacts[0].id, Some(12));
    assert_eq!(contacts[0].nr.as_deref(), Some("1007"));
    assert_eq!(contacts[0].is_lead, Some(false));
    assert_eq!(contacts[0].extra["something_new"], "kept");
}

#[laravel::test(app = create)]
async fn every_page_of_a_list_is_fetched(_app: Application) {
    let page: Vec<_> = (0..500).map(|id| json!({ "id": id })).collect();
    let http = client::fake()
        .with("*offset=0*", json!(page))
        .with("*offset=500*", json!([{ "id": 500 }, { "id": 501 }]));

    let contacts = Bexio::with_token("t")
        .contacts()
        .list_all(&Default::default())
        .await
        .expect("contacts");

    assert_eq!(contacts.len(), 502);
    assert_eq!(contacts[501].id, Some(501));
    http.assert_sent_count(2);
    http.assert_sent(|request| request.url().contains("limit=500"));
}

#[laravel::test(app = create)]
async fn a_search_sends_its_criteria(_app: Application) {
    let http = client::fake().with("*", json!([{ "id": 3 }]));
    let search = Search::new()
        .equal("name_1", "Meyer")
        .greater_than("nr", 10)
        .one_of("id", [1, 2]);

    let found = Bexio::with_token("t")
        .contacts()
        .search(&search, &Default::default())
        .await
        .expect("found");

    assert_eq!(found.len(), 1);
    http.assert_sent(|request| {
        request.url() == "https://api.bexio.com/2.0/contact/search"
            && request.data()[0] == json!({ "field": "name_1", "value": "Meyer", "criteria": "=" })
            && request.data()[1]["criteria"] == ">"
            && request.data()[2] == json!({ "field": "id", "value": [1, 2], "criteria": "in" })
    });
}

#[laravel::test(app = create)]
async fn creating_sends_only_what_was_set(_app: Application) {
    let http = client::fake().with(
        "*",
        client::response()
            .status(201)
            .body(json!({ "id": 9 }).to_string()),
    );
    let mut contact = bexio::api::contacts::ContactInput::new(1, "Meyer AG", 1, 1);
    contact.city = Some("Bern".to_owned());

    let created = Bexio::with_token("t")
        .contacts()
        .create(&contact)
        .await
        .expect("created");

    assert_eq!(created.id, Some(9));
    http.assert_sent(|request| {
        request.data()
            == json!({ "contact_type_id": 1, "name_1": "Meyer AG", "user_id": 1, "owner_id": 1, "city": "Bern" })
    });
}

#[laravel::test(app = create)]
async fn an_error_carries_what_bexio_said(_app: Application) {
    let _http = client::fake().with(
        "*",
        client::response()
            .status(422)
            .body(json!({ "error_code": 422, "message": "Could not save the entity", "errors": ["name_1"] }).to_string()),
    );

    let error = Bexio::with_token("t")
        .contacts()
        .delete(1)
        .await
        .expect_err("refused");

    assert!(error.is_invalid());
    assert!(!error.is_not_found());
    assert_eq!(error.status(), Some(422));
    assert_eq!(
        error.to_string(),
        "bexio answered DELETE /2.0/contact/1 with status 422: Could not save the entity"
    );
    let bexio::Error::Api(error) = error else {
        panic!("an API error")
    };
    assert_eq!(error.body["errors"][0], "name_1");
}

#[laravel::test(app = create)]
async fn a_request_turned_away_for_the_limit_is_sent_once_more(_app: Application) {
    let http = client::fake().with(
        "*",
        client::sequence()
            .push(
                client::response()
                    .status(429)
                    .header("ratelimit-reset", "0")
                    .body("{}".to_owned()),
            )
            .push(json!([{ "id": 1 }])),
    );

    let contacts = Bexio::with_token("t")
        .contacts()
        .list(&Default::default())
        .await
        .expect("contacts");

    assert_eq!(contacts.len(), 1);
    http.assert_sent_count(2);
}

#[laravel::test(app = impatient)]
async fn a_used_up_limit_longer_than_the_patience_fails_without_asking_again(_app: Application) {
    let http = client::fake().with(
        "*",
        client::response()
            .header("ratelimit-remaining", "0")
            .header("ratelimit-reset", "40")
            .body("[]".to_owned()),
    );
    let bexio = Bexio::with_token("t");

    bexio
        .contacts()
        .list(&Default::default())
        .await
        .expect("the first request goes through");
    let error = bexio
        .contacts()
        .list(&Default::default())
        .await
        .expect_err("the second would have to wait");

    assert!(error.is_rate_limited());
    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_file_is_uploaded_as_a_form(_app: Application) {
    let http = client::fake().with("*", json!([{ "id": 4, "name": "receipt" }]));

    let files = Bexio::with_token("t")
        .files()
        .create(&Upload::new("receipt.pdf", b"%PDF".to_vec()))
        .await
        .expect("uploaded");

    assert_eq!(files[0].id, Some(4));
    http.assert_sent(|request| request.has_file("file", "receipt.pdf"));
}

#[laravel::test(app = create)]
async fn a_pdf_is_decoded(_app: Application) {
    let _http = client::fake().with(
        "*",
        json!({ "name": "re-1.pdf", "mime": "application/pdf", "content": "JVBERg==" }),
    );

    let pdf = Bexio::with_token("t")
        .invoices()
        .show_pdf(1, &Default::default())
        .await
        .expect("pdf");

    assert_eq!(
        pdf.content
            .as_deref()
            .and_then(bexio::base64::decode)
            .as_deref(),
        Some(b"%PDF".as_slice())
    );
}

#[laravel::test(app = create)]
async fn anything_can_be_asked_untyped(_app: Application) {
    let http = client::fake().with("*", json!({ "anything": true }));

    let answer: serde_json::Value = Bexio::with_token("t")
        .get("/3.0/something/new", &[("page".to_owned(), "2".to_owned())])
        .await
        .expect("answer");

    assert_eq!(answer["anything"], true);
    http.assert_sent(|request| request.url() == "https://api.bexio.com/3.0/something/new?page=2");
}

#[laravel::test(app = create)]
async fn the_authorization_url_names_the_app_and_the_scopes(_app: Application) {
    let url = oauth::authorization_url(&["contact_show", "offline_access"], "a b").expect("url");

    assert_eq!(
        url,
        "https://auth.bexio.com/realms/bexio/protocol/openid-connect/auth?response_type=code&client_id=app\
         &redirect_uri=https%3A%2F%2Fexample.com%2Fbexio%2Fcallback&scope=contact_show%20offline_access&state=a%20b"
    );
}

#[laravel::test(app = create)]
async fn a_code_is_exchanged_and_tokens_are_refreshed(_app: Application) {
    let http = client::fake().with(
        "https://auth.bexio.com/realms/bexio/protocol/openid-connect/token",
        json!({ "access_token": "access", "refresh_token": "refresh", "expires_in": 300, "scope": "contact_show" }),
    );

    let tokens = oauth::exchange("the-code").await.expect("tokens");
    assert_eq!(tokens.access_token, "access");
    assert_eq!(tokens.refresh_token.as_deref(), Some("refresh"));
    assert_eq!(tokens.expires_in, Some(300));
    assert!(
        !format!("{tokens:?}").contains("access"),
        "tokens stay out of debug prints"
    );
    http.assert_sent(|request| {
        request.data()["grant_type"] == "authorization_code"
            && request.data()["code"] == "the-code"
            && request.data()["client_id"] == "app"
            && request.data()["client_secret"] == "hush"
            && request.data()["redirect_uri"] == "https://example.com/bexio/callback"
    });

    oauth::refresh("refresh").await.expect("tokens");
    http.assert_sent(|request| {
        request.data()["grant_type"] == "refresh_token"
            && request.data()["refresh_token"] == "refresh"
    });
}

#[laravel::test(app = create)]
async fn a_refused_code_says_why(_app: Application) {
    let _http = client::fake().with(
        "*",
        client::response().status(400).body(
            json!({ "error": "invalid_grant", "error_description": "Code not valid" }).to_string(),
        ),
    );

    let error = oauth::exchange("old").await.expect_err("refused");

    assert_eq!(error.status(), Some(400));
    assert!(error.to_string().contains("Code not valid"));
}

#[laravel::test(app = without_token)]
async fn the_oauth_flow_needs_the_app_configured(_app: Application) {
    let error = oauth::authorization_url(&["contact_show"], "state").expect_err("not configured");

    assert_eq!(error.to_string(), "BEXIO_CLIENT_ID isn't set.");
}

#[test]
fn every_operation_of_the_api_is_covered() {
    let operations = bexio::api::OPERATIONS;

    assert_eq!(operations.len(), 310);
    assert!(
        operations.iter().any(
            |operation| operation.id == "v2ListContacts" && operation.call == "contacts().list"
        )
    );
}

fn caching() -> Application {
    configured(&[("BEXIO_TOKEN", "secret"), ("BEXIO_CACHE_SECONDS", "60")])
}

#[laravel::test(app = caching)]
async fn what_was_read_is_kept_until_something_changes(_app: Application) {
    let http = client::fake().with("*", json!([{ "id": 1 }]));
    let bexio = Bexio::with_token("cache-a");

    bexio
        .contacts()
        .list(&Default::default())
        .await
        .expect("asked");
    bexio
        .contacts()
        .list(&Default::default())
        .await
        .expect("kept");
    http.assert_sent_count(1);

    bexio
        .fresh()
        .contacts()
        .list(&Default::default())
        .await
        .expect("asked, because fresh");
    http.assert_sent_count(2);

    bexio.contacts().delete(1).await.expect("changed");
    bexio
        .contacts()
        .list(&Default::default())
        .await
        .expect("asked again");
    http.assert_sent_count(4);
}

#[laravel::test(app = caching)]
async fn one_company_never_gets_what_was_kept_for_another(_app: Application) {
    let http = client::fake().with("*", json!([{ "id": 1 }]));

    Bexio::with_token("cache-b")
        .contacts()
        .list(&Default::default())
        .await
        .expect("asked");
    Bexio::with_token("cache-c")
        .contacts()
        .list(&Default::default())
        .await
        .expect("asked");

    http.assert_sent_count(2);
}

fn with_agents() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("BEXIO_TOKEN", "secret"),
            ("MCP_TOKEN", "agent-agent-agent-agent-agent-agent"),
            ("BEXIO_MCP", "true"),
        ])
        .with_providers(|providers| {
            providers.add(BexioServiceProvider);
            providers.add(mcp::McpServiceProvider);
        })
        .create()
}

async fn tool(app: &Application, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let answer: serde_json::Value = app
        .post("/api/mcp")
        .header("authorization", "Bearer agent-agent-agent-agent-agent-agent")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } }))
        .await
        .assert_ok()
        .json();

    answer
}

#[laravel::test(app = with_agents)]
async fn an_agent_finds_operations_and_reads(app: Application) {
    let http = client::fake().with("*", json!([{ "id": 7, "name_1": "Meyer AG" }]));

    let found = tool(
        &app,
        "bexio_operations",
        json!({ "search": "list contacts" }),
    )
    .await;
    let read = tool(
        &app,
        "bexio_get",
        json!({ "path": "/2.0/contact", "query": { "order_by": "name_1" } }),
    )
    .await;

    assert!(
        found["result"]["structuredContent"]["operations"]
            .as_array()
            .expect("operations")
            .iter()
            .any(|operation| operation["path"] == "/2.0/contact" && operation["method"] == "GET")
    );
    assert_eq!(read["result"]["structuredContent"]["count"], 1);
    assert_eq!(
        read["result"]["structuredContent"]["results"][0]["name_1"],
        "Meyer AG"
    );
    http.assert_sent(|request| {
        request.url() == "https://api.bexio.com/2.0/contact?order_by=name_1&limit=50"
    });
}

#[laravel::test(app = with_agents)]
async fn an_agent_searches(app: Application) {
    let http = client::fake().with("*", json!([{ "id": 7 }]));

    let found = tool(
        &app,
        "bexio_search",
        json!({ "path": "/2.0/contact/search", "criteria": [{ "field": "name_1", "value": "Meyer" }], "limit": 5 }),
    )
    .await;

    assert_eq!(found["result"]["structuredContent"]["count"], 1);
    http.assert_sent(|request| {
        request.url() == "https://api.bexio.com/2.0/contact/search?limit=5"
            && request.data()[0]["field"] == "name_1"
    });
}

#[laravel::test(app = with_agents)]
async fn an_agent_can_only_ask_for_what_bexio_documents_and_cant_write(app: Application) {
    let http = client::fake();

    let unknown = tool(&app, "bexio_get", json!({ "path": "/2.0/../admin" })).await;
    let write = tool(
        &app,
        "bexio_write",
        json!({ "method": "DELETE", "path": "/2.0/contact/1" }),
    )
    .await;

    assert_eq!(unknown["result"]["isError"], true);
    assert_eq!(
        write["error"]["code"], -32602,
        "writing is off unless MCP_ALLOW_WRITES is on"
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = create)]
async fn the_connection_is_checked_on_the_command_line(app: Application) {
    let _http = client::fake().with("*", json!([{ "id": 1, "name": "Meyer AG" }]));

    let checked = app.command("bexio:check").await;

    checked.assert_successful();
    checked.assert_error_output_contains("Connected to Meyer AG.");
}

#[laravel::test(app = create)]
async fn an_expired_token_is_explained(app: Application) {
    let _http = client::fake().with(
        "*",
        client::response()
            .status(401)
            .body(json!({ "error_code": 401, "message": "Unauthorized" }).to_string()),
    );

    let checked = app.command("bexio:check").await;

    checked.assert_exit_code(1);
    checked.assert_output_contains("developer.bexio.com/pat");
}

async fn customer() -> laravel::Result<String> {
    let contact = bexio::client()
        .await?
        .contacts()
        .show(7, &Default::default())
        .await?;

    Ok(contact.name_1.unwrap_or_default())
}

fn with_route() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("BEXIO_TOKEN", "secret"),
        ])
        .with_providers(|providers| {
            providers.add(BexioServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/customer", customer);
            });
        })
        .create()
}

#[laravel::test(app = with_route)]
async fn a_handler_uses_the_client_and_its_errors_with_a_question_mark(app: Application) {
    let _http = client::fake().with("*", json!({ "id": 7, "name_1": "Meyer AG" }));

    app.get("/customer")
        .await
        .assert_ok()
        .assert_see("Meyer AG");
}

#[laravel::test(app = with_agents)]
async fn an_agent_that_may_only_read_can_not_write_through_a_search(app: Application) {
    let http = client::fake().with("*", json!({ "id": 1 }));
    let contact = json!({ "name_1": "Planted", "contact_type_id": 1, "user_id": 1, "owner_id": 1 });

    for path in [
        "/2.0/contact?x=/search",
        "/2.0/contact#/search",
        "/2.0/contact",
        "/2.0/kb_invoice/1/payment?/search",
    ] {
        let answer = tool(
            &app,
            "bexio_search",
            json!({ "path": path, "criteria": contact }),
        )
        .await;
        assert_eq!(answer["result"]["isError"], true, "{path}");
    }
    let no_list = tool(
        &app,
        "bexio_search",
        json!({ "path": "/2.0/contact/search", "criteria": contact }),
    )
    .await;
    assert_eq!(no_list["result"]["isError"], true);

    http.assert_nothing_sent();
}
