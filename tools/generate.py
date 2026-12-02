#!/usr/bin/env python3
"""Writes src/api/ and tests/operations.rs from bexio's API description.

    python3 tools/generate.py            # from spec/bexio.json
    python3 tools/generate.py --fetch    # downloads the description first

bexio publishes its API description inside of its documentation page. `--fetch` takes it from
there and keeps it in spec/bexio.json, which isn't committed: it is bexio's.

Everything under src/api/ is written by this script. Change the script, not the files.
"""

import json
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec" / "bexio.json"
DOCS = "https://docs.bexio.com/"

KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
    "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
}
VERBS = ["get", "post", "put", "patch", "delete"]
# The names of what a tag's operations are about, where the tag's own words don't say it.
SINGULAR = {"User Management": "User", "Reports": "Journal", "Permissions": "Permission"}
# Which operation's answer gets the plain name, such as `Contact`.
# The methods whose names bexio's operation IDs don't give well.
NAMES = {
    "v3ReadFiles": "list", "v3ReadFile": "show", "v3ShowFile": "show_usage",
    "Permissions": "show",
    "NewFetchAllPayments": "list", "NewGetPayment": "show",
    "getEmployees": "list", "getEmployeeOnDate": "show",
    "getEmployeeAbsenceInYear": "list", "createAbsenceForEmployee": "create", "getAbsence": "show",
    "downloadPaystubPdf": "download_paystub", "getPdfForEmployeeInMonth": "download_salary_certificate",
    "ApiBillActions_POST": "run_action", "ApiBillBookings_PUT": "update_booking_status",
    "ApiExpenseActions_POST": "run_action", "ApiExpenseBookings_PUT": "update_booking_status",
    "ApiPurchaseDocumentNumbers_GET": "validate_document_number",
    "ApiExpenseDocumentNumbers_GET": "validate_document_number",
    "v2CreateDeliveryFromOrder": "create_delivery", "v2CreateInvoiceFromOrder": "create_invoice",
    "v2CreateInvoiceFromQuote": "create_invoice", "v2CreateOrderFromQuote": "create_order",
    "v2RMarkAsSentInvoiceReminder": "mark_reminder_as_sent",
    "v2RMarkAsUnsentInvoiceReminder": "mark_reminder_as_unsent",
    "ListExchangeRatesForCurrency": "list_exchange_rates",
    "v2ListTimeSheetStatus": "list_status",
    "v2ListSubpositionPositions": "list", "v2CreateSubpositionPosition": "create",
    "v2ShowSubpositionPosition": "show", "v2EditSubpositionPosition": "edit",
    "v2DeleteSubpositionPosition": "delete",
}
# Stands for the answer of a download in the tests: bytes, not JSON.
RAW = object()
RESPONSE_ORDER = ["show", "get", "list", "search", "create", "edit", "update"]


def fetch():
    request = urllib.request.Request(DOCS, headers={"User-Agent": "bexio-for-laravel-rust generator"})
    page = urllib.request.urlopen(request, timeout=60).read().decode("utf8", errors="replace")
    start = page.index("{", page.index("__redoc_state"))
    state, _ = json.JSONDecoder().raw_decode(page[start:])
    spec = state["spec"]["data"]
    spec["info"]["description"] = "The general documentation is at https://docs.bexio.com."
    SPEC.parent.mkdir(exist_ok=True)
    SPEC.write_text(json.dumps(spec, indent=1, ensure_ascii=False))


# --- Names -------------------------------------------------------------------------------------


def words_of(name):
    name = re.sub(r"[^A-Za-z0-9]+", " ", name)
    name = re.sub(r"([a-z0-9])([A-Z])", r"\1 \2", name)
    name = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1 \2", name)
    return [word for word in name.split() if word]


def snake(name):
    text = "_".join(word.lower() for word in words_of(name)) or "value"
    if text[0].isdigit():
        text = "n_" + text
    return text + "_" if text in KEYWORDS else text


def pascal(name):
    text = "".join(word[:1].upper() + word[1:].lower() for word in words_of(name)) or "Value"
    return "N" + text if text[0].isdigit() else text


def singular(word):
    lower = word.lower()
    if lower.endswith("ies"):
        return word[:-3] + "y"
    if lower.endswith(("sses", "xes")):
        return word[:-2]
    if lower.endswith(("ss", "us")) or not lower.endswith("s"):
        return word
    return word[:-1]


def singular_of(tag):
    if tag in SINGULAR:
        return SINGULAR[tag]
    words = words_of(tag)
    return pascal(" ".join(words[:-1] + [singular(words[-1])]))


def method_name(operation, tag):
    """A method's name within its tag: `v2ListContacts` is `list` among the contacts."""
    identifier = operation["operationId"]
    if identifier in NAMES:
        return NAMES[identifier]
    tag_words = {singular(word).lower() for word in words_of(tag)}
    mentions_tag = lambda word: singular(word).lower() in tag_words

    generic = re.match(r"^Api(.+)_(GET|POST|PUT|DELETE)$", identifier)
    if generic:
        rest = [word for word in words_of(generic.group(1)) if not mentions_tag(word)]
        if [word.lower() for word in rest] == ["list"]:
            return "list"
        one = operation["path"].rstrip("/").endswith("}")
        verb = {"GET": "show" if one else "list", "POST": "create", "PUT": "update", "DELETE": "delete"}[generic.group(2)]
        return snake(" ".join([verb] + rest))

    words = words_of(re.sub(r"^v\d+", "", identifier))
    if words and words[0] in ("New", "R"):
        words = words[1:]
    kept = [word for word in words if not mentions_tag(word)]
    return snake(" ".join(kept or words))


# --- Reading the description -------------------------------------------------------------------


class Spec:
    def __init__(self, data):
        self.data = data

    def resolve(self, node):
        while isinstance(node, dict) and "$ref" in node:
            target = self.data
            for part in node["$ref"].lstrip("#/").split("/"):
                target = target[part]
            node = target
        return node

    def flattened(self, schema):
        """A schema with its `allOf` parts merged into one object."""
        schema = self.resolve(schema or {})
        if "allOf" not in schema:
            return schema
        merged = {key: value for key, value in schema.items() if key != "allOf"}
        merged.setdefault("properties", {})
        merged["properties"] = dict(merged["properties"])
        required = list(merged.get("required", []))
        for part in schema["allOf"]:
            part = self.flattened(part)
            merged["properties"].update(part.get("properties", {}))
            required += part.get("required", [])
            for key in ("description", "nullable"):
                if key in part and key not in merged:
                    merged[key] = part[key]
        merged["type"] = "object"
        merged["required"] = required
        return merged

    def operations(self):
        found = []
        for path, item in self.data["paths"].items():
            shared = item.get("parameters", [])
            for verb in VERBS:
                if verb not in item:
                    continue
                operation = dict(item[verb])
                operation["verb"] = verb.upper()
                operation["path"] = plain(path, "path", r"(/[A-Za-z0-9_.{}\-]+)+")
                parameters = {}
                for parameter in shared + operation.get("parameters", []):
                    parameter = self.resolve(parameter)
                    parameters[(parameter.get("in"), parameter.get("name"))] = parameter
                operation["parameters"] = list(parameters.values())
                found.append(operation)
        return found


def kind_of(schema):
    """`object`, `array`, `string`, `integer`, `number`, `boolean`, or `any`."""
    if not isinstance(schema, dict) or "anyOf" in schema or "oneOf" in schema:
        return "any"
    declared = schema.get("type")
    if declared == "object" or (declared is None and "properties" in schema):
        return "object" if schema.get("properties") else "any"
    if declared in ("array", "string", "integer", "number", "boolean"):
        return declared
    return "any"


def plain(text, what, allowed=r"[A-Za-z0-9_.\- ]+"):
    """The description is downloaded, and what it says ends up in Rust source. Anything written
    into a string, an attribute or a comment as it is has to be made of harmless characters,
    or nothing is generated."""
    if not re.fullmatch(allowed, str(text)):
        sys.exit(f"The description holds a {what} that can't be written into source: {text!r}")
    return text


def one_line(text, limit=400):
    text = re.sub(r"<[^>]+>", " ", text or "")
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"\s+", " ", text).strip()
    text = text.replace("`", "'").replace("[", "(").replace("]", ")")
    text = text[:limit].rstrip()
    return re.sub(r"https?://[^\s)>']*[^\s)>'.,;:]", lambda url: f"<{url.group(0)}>", text)


def doc(lines, indent=""):
    lines = [line for line in lines if line is not None]
    return "".join(f"{indent}///{' ' + line if line else ''}\n" for line in lines)


def rust_string(text):
    return json.dumps(text, ensure_ascii=False)


# --- Types -------------------------------------------------------------------------------------

SCALARS = {"string": "String", "integer": "i64", "number": "f64", "boolean": "bool"}
LENIENT = {"String": "text", "i64": "integer", "f64": "number", "bool": "boolean"}


class Module:
    """One tag's file: its types and its methods."""

    def __init__(self, spec, tag):
        self.spec = spec
        self.tag = tag
        self.name = snake(tag)
        self.singular = singular_of(tag)
        # The plain name is for the thing itself, such as a `CompanyProfile`.
        self.resource = pascal(tag) if pascal(tag) != self.singular else pascal(tag) + "Api"
        self.types = {}
        self.names = {self.resource}
        self.code = []
        self.answers = {}
        self.uses_success = False
        self.methods = []
        self.uses_search = False
        self.uses_upload = False
        self.uses_value = False

    def unique(self, hint):
        name, number = hint, 2
        while name in self.names:
            name, number = f"{hint}{number}", number + 1
        self.names.add(name)
        return name

    def type_for(self, schema, hint, direction):
        """The Rust type of a schema. `direction` is `answer` or `request`."""
        schema = self.spec.flattened(schema)
        kind = kind_of(schema)
        if kind == "object":
            return self.struct_for(schema, hint, direction)
        if kind == "array":
            return f"Vec<{self.type_for(schema.get('items', {}), hint + 'Item', direction)}>"
        if kind == "string" and schema.get("format") == "binary" and direction == "request":
            self.uses_upload = True
            return "Upload"
        if kind in SCALARS:
            return SCALARS[kind]
        self.uses_value = True
        return "Value"

    def struct_for(self, schema, hint, direction):
        required = set(schema.get("required", []))
        fields, used = [], set()
        for original, property_schema in schema.get("properties", {}).items():
            property_schema = self.spec.flattened(property_schema)
            if direction == "request" and property_schema.get("readOnly"):
                continue
            if direction == "answer" and property_schema.get("writeOnly"):
                continue
            name = snake(original)
            while name in used or name == "extra":
                name += "_"
            used.add(name)
            if direction == "answer" and original == "data" and hint.endswith("List"):
                # A page of things: its items are the things themselves.
                items = self.spec.flattened(property_schema.get("items", {}))
                rust = self.type_for(property_schema, hint, direction)
                if kind_of(property_schema) == "array" and kind_of(items) == "object":
                    rust = f"Vec<{self.struct_for(items, hint[:-4], direction)}>"
            else:
                rust = self.type_for(property_schema, hint + pascal(original), direction)
            must = original in required and not property_schema.get("nullable")
            fields.append((name, original, rust, must, property_schema))

        if direction == "answer":
            return self.answer_struct(schema, hint, fields)
        shape = (direction, tuple((name, original, rust, must) for name, original, rust, must, _ in fields))
        if shape in self.types:
            return self.types[shape]
        name = self.unique(hint)
        self.types[shape] = name
        self.code.append(self.render_struct(name, schema, fields, direction))
        return name

    def answer_struct(self, schema, hint, fields):
        """The type of an answer. Answers that are about the same thing share one type: bexio
        describes a contact in a list and a contact on its own with slightly different fields,
        and every field is optional anyway."""
        if [field[1] for field in fields] == ["success"]:
            self.uses_success = True
            return "Success"
        self.uses_value = True
        for name, known in self.answers.items():
            if known["hint"] != hint:
                continue
            # Where bexio describes a field in one place and leaves it open in another, the
            # description wins.
            same = all(
                "Value" in (known["fields"][original][2], rust) or known["fields"][original][2] == rust
                for _, original, rust, _, _ in fields
                if original in known["fields"]
            )
            if same:
                for field in fields:
                    if known["fields"].get(field[1], (None, None, "Value"))[2] == "Value":
                        known["fields"][field[1]] = field
                return name
        name = self.unique(hint)
        self.answers[name] = {"hint": hint, "schema": schema, "fields": {field[1]: field for field in fields}}
        self.code.append(name)
        return name

    def render_struct(self, name, schema, fields, direction):
        answer = direction == "answer"
        out = doc([one_line(schema.get("description")) or (f"What bexio answers with." if answer else "What to send.")])
        derives = "Debug, Clone, Default, PartialEq, Serialize" + (", Deserialize" if answer else "")
        out += f"#[derive({derives})]\npub struct {name} {{\n"
        for field, original, rust, must, property_schema in fields:
            lines = [one_line(property_schema.get("description")) or f"`{original}`."]
            if property_schema.get("enum"):
                values = ", ".join(f"`{value}`" for value in map(one_line, map(str, property_schema["enum"][:20])) if value != "None")
                lines += ["", f"One of: {values}."]
            if property_schema.get("deprecated"):
                lines += ["", "Deprecated by bexio."]
            out += doc(lines, "    ")
            rename = f'rename = "{plain(original, "property name")}", ' if field != original else ""
            if answer:
                reader = LENIENT.get(rust, "nested")
                out += f'    #[serde({rename}default, deserialize_with = "lenient::{reader}")]\n'
                out += f"    pub {field}: Option<{rust}>,\n"
            elif must:
                if rename:
                    out += f"    #[serde({rename.rstrip(', ')})]\n"
                out += f"    pub {field}: {rust},\n"
            else:
                out += f'    #[serde({rename}skip_serializing_if = "Option::is_none")]\n'
                out += f"    pub {field}: Option<{rust}>,\n"
        if answer:
            self.uses_value = True
            out += doc(["Whatever else bexio sent that its documentation doesn't mention."], "    ")
            out += "    #[serde(flatten)]\n    pub extra: serde_json::Map<String, Value>,\n"
        out += "}\n"

        musts = [(field, rust) for field, _, rust, must, _ in fields if must]
        if not answer and 0 < len(musts) <= 7:
            arguments = ", ".join(
                f"{field}: impl Into<String>" if rust == "String" else f"{field}: {rust}" for field, rust in musts
            )
            sets = "".join(
                f"            {field}: {field}.into(),\n" if rust == "String" else f"            {field},\n"
                for field, rust in musts
            )
            out += f"\nimpl {name} {{\n"
            out += doc(["With what bexio requires. Set the rest on the fields."], "    ")
            rest = "" if len(musts) == len(fields) else "            ..Self::default()\n"
            out += f"    pub fn new({arguments}) -> Self {{\n        Self {{\n{sets}{rest}        }}\n    }}\n}}\n"
        return out

    # --- Operations ----------------------------------------------------------------------------

    def add(self, operation, name):
        verb, path = operation["verb"], operation["path"]
        title = pascal(name)
        arguments, calls, samples = [], [], []

        path_format, path_arguments, encoded = path, [], []
        for parameter in operation["parameters"]:
            if parameter.get("in") != "path":
                continue
            schema = self.spec.resolve(parameter.get("schema", {}))
            argument = snake(parameter["name"])
            if kind_of(schema) == "integer":
                arguments.append(f"{argument}: i64")
                samples.append("1")
            else:
                arguments.append(f"{argument}: &str")
                encoded.append(argument)
                samples.append(rust_string(str((schema.get("enum") or ["sample"])[0])))
            path_format = path_format.replace("{" + parameter["name"] + "}", "{" + argument + "}")
            path_arguments.append(argument)
        named = "".join(f", {argument} = segment({argument})" for argument in encoded)
        path_expression = f'format!("{path_format}"{named})' if path_arguments else f'"{path}".to_owned()'

        payload = "Payload::None"
        content = self.spec.resolve(operation.get("requestBody", {})).get("content", {})
        if "multipart/form-data" in content:
            schema = self.spec.flattened(content["multipart/form-data"].get("schema", {}))
            field = next(iter(schema.get("properties", {"file": {}})))
            self.uses_upload = True
            arguments.append("file: &Upload")
            samples.append('&Upload::new("sample.pdf", b"sample".to_vec())')
            payload = f'Payload::File("{plain(field, "field name")}", file)'
        elif "application/json" in content:
            schema = self.spec.flattened(content["application/json"].get("schema", {}))
            kind = kind_of(schema)
            items = self.spec.flattened(schema.get("items", {})) if kind == "array" else {}
            if kind == "array" and set(items.get("properties", {})) >= {"field", "value"}:
                self.uses_search = True
                arguments.append("search: &Search")
                samples.append('&Search::new().like("name", "sample")')
                payload = "json_payload(search)?"
            elif kind == "array":
                hint = f"{self.singular}Input" if name in ("create", "bulk_create") else f"{title}Item"
                item = self.type_for(items, hint, "request")
                arguments.append(f"body: &[{item}]")
                samples.append("&[]")
                payload = "json_payload(&body)?"
            elif kind == "object":
                thing = self.thing_of(name)
                action = name.partition("_")[0]
                if thing and action == "create":
                    hint = f"{thing}Input"
                elif thing and action in ("edit", "update"):
                    hint = f"{thing}Update"
                else:
                    hint = f"{title}Body"
                arguments.append(f"body: &{self.struct_for(schema, hint, 'request')}")
                samples.append("&Default::default()")
                payload = "json_payload(body)?"
            else:
                self.uses_value = True
                arguments.append("body: &Value")
                samples.append("&serde_json::json!({})")
                payload = "json_payload(body)?"

        query = [parameter for parameter in operation["parameters"] if parameter.get("in") == "query"]
        params_type, pages = None, False
        if query:
            params_type = self.params_for(query, f"{title}Params")
            arguments.append(f"params: &{params_type}")
            samples.append("&Default::default()")
            names = {parameter["name"] for parameter in query}
            pages = {"limit", "offset"} <= names
        query_expression = "&params.to_query()" if query else "&[]"

        returns, reader, example = self.answer_of(operation, name)

        lines = [one_line(operation.get("summary")) or f"`{one_line(operation['operationId'])}`."]
        description = one_line(operation.get("description"), 600)
        if description and description != lines[0]:
            lines += ["", description]
        lines += ["", f"`{verb} {path}`"]
        scopes = sorted({scope for entry in operation.get("security", []) for scope in entry.get("bearerAuth", [])})
        if scopes:
            lines += ["", "Scopes: " + ", ".join(f"`{scope}`" for scope in map(one_line, scopes)) + "."]
        if operation.get("deprecated"):
            lines += ["", "Deprecated by bexio."]

        signature = ", ".join(["&self"] + arguments)
        body = f"        let path = {path_expression};\n"
        if reader == "json":
            body += f"        self.bexio.json(Method::{verb}, &path, {query_expression}, {payload}).await\n"
        elif reader == "bytes":
            body += f"        self.bexio.bytes(Method::{verb}, &path, {query_expression}, {payload}).await\n"
        else:
            body += f"        self.bexio.json::<serde_json::Value>(Method::{verb}, &path, {query_expression}, {payload}).await?;\n        Ok(())\n"
        method = doc(lines, "    ") + f"    pub async fn {name}({signature}) -> Result<{returns}> {{\n{body}    }}\n"

        if pages and returns.startswith("Vec<"):
            passed = ", ".join([argument.split(":")[0] for argument in arguments[:-1]] + ["&params"])
            method += "\n" + doc(
                [
                    f"Every result of [`{self.resource}::{name}`], however many there are: it asks page after page.",
                    "",
                    "`limit` and `offset` in the parameters are ignored.",
                ],
                "    ",
            )
            method += (
                f"    pub async fn {name}_all({signature}) -> Result<{returns}> {{\n"
                "        let mut params = params.clone();\n"
                "        let mut all = Vec::new();\n\n"
                "        loop {\n"
                "            params.limit = Some(PAGE);\n"
                "            params.offset = Some(all.len() as i64);\n"
                f"            let page = self.{name}({passed}).await?;\n"
                "            let last = (page.len() as i64) < PAGE;\n"
                "            all.extend(page);\n\n"
                "            if last {\n                return Ok(all);\n            }\n"
                "        }\n    }\n"
            )
            self.pages = True

        self.methods.append(method)
        return {
            "id": operation["operationId"],
            "verb": verb,
            "path": path,
            "module": self.name,
            "method": name,
            "samples": samples,
            "sample_path": re.sub(r"\{[^}]+\}", "*", path),
            "example": example,
            "scopes": scopes,
            "deprecated": bool(operation.get("deprecated")),
            "summary": one_line(operation.get("summary")),
        }

    def params_for(self, query, hint):
        fields, used = [], set()
        for parameter in query:
            schema = self.spec.resolve(parameter.get("schema", {}))
            kind = kind_of(schema)
            name = snake(parameter["name"])
            while name in used:
                name += "_"
            used.add(name)
            if kind == "array":
                rust = "Vec<String>"
            else:
                rust = SCALARS.get(kind, "String")
            fields.append((name, parameter["name"], rust, parameter, schema))

        shape = ("params", tuple((name, original, rust) for name, original, rust, _, _ in fields))
        if shape in self.types:
            return self.types[shape]
        name = self.unique(hint)
        self.types[shape] = name

        out = doc(["What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults."])
        out += f"#[derive(Debug, Clone, Default, PartialEq)]\npub struct {name} {{\n"
        pushes = ""
        for field, original, rust, parameter, schema in fields:
            lines = [one_line(parameter.get("description")) or f"`{original}`."]
            if schema.get("enum"):
                lines += ["", "One of: " + ", ".join(f"`{one_line(str(value))}`" for value in schema["enum"][:20]) + "."]
            out += doc(lines, "    ") + f"    pub {field}: Option<{rust}>,\n"
            if rust == "Vec<String>":
                pushes += (
                    f"        for value in self.{field}.iter().flatten() {{\n"
                    f'            query.push(("{original}".to_owned(), value.clone()));\n        }}\n'
                )
            else:
                pushes += (
                    f"        if let Some(value) = &self.{field} {{\n"
                    f'            query.push(("{original}".to_owned(), value.to_string()));\n        }}\n'
                )
        out += "}\n\n"
        out += f"impl {name} {{\n    fn to_query(&self) -> Vec<(String, String)> {{\n        let mut query = Vec::new();\n{pushes}        query\n    }}\n}}\n"
        self.code.append(out)
        return name

    def thing_of(self, name):
        """What a method is about: `list_reminders` is about a `Reminder`, `list` about the
        tag's own thing."""
        verb, _, rest = name.partition("_")
        if verb not in RESPONSE_ORDER + ["copy"]:
            return None
        return pascal(singular_of(rest)) if rest else self.singular

    def answer_of(self, operation, name):
        """What an operation returns: its Rust type, how to read it, and an example answer."""
        responses = operation.get("responses", {})
        code = next((code for code in sorted(responses) if code.startswith("2")), None)
        response = self.spec.resolve(responses.get(code, {})) if code else {}
        content = response.get("content", {})
        if not content:
            return "()", "nothing", None
        if "application/json" not in content:
            return "Vec<u8>", "bytes", RAW

        media = content["application/json"]
        schema = self.spec.flattened(media.get("schema", {}))
        if schema.get("format") == "binary":
            return "Vec<u8>", "bytes", RAW
        kind = kind_of(schema)
        example = self.example_of(schema)
        title = pascal(name)
        hint = self.thing_of(name) or f"{title}Answer"
        if kind == "object":
            data = self.spec.flattened(schema.get("properties", {}).get("data", {}))
            if kind_of(data) == "array" and self.thing_of(name):
                hint += "List"
            return self.struct_for(schema, hint, "answer"), "json", example
        if kind == "array":
            items = self.spec.flattened(schema.get("items", {}))
            return f"Vec<{self.type_for(items, hint, 'answer')}>", "json", example
        if kind in SCALARS:
            return SCALARS[kind], "json", example
        self.uses_value = True
        return "Value", "json", example

    def example_of(self, schema, depth=0):
        """An answer as bexio's description says it looks, to test that it can be read."""
        schema = self.spec.flattened(schema)
        kind = kind_of(schema)
        if kind == "object" and depth < 8:
            return {
                name: self.example_of(property_schema, depth + 1)
                for name, property_schema in schema.get("properties", {}).items()
            }
        if kind == "array" and depth < 8:
            return [self.example_of(schema.get("items", {}), depth + 1)]
        if "example" in schema:
            return schema["example"]
        if schema.get("enum"):
            return schema["enum"][0]
        return {"string": "sample", "integer": 1, "number": 1.5, "boolean": True}.get(kind, {})

    def render(self):
        uses = ["use laravel::http::Method;", "use serde::{Deserialize, Serialize};"]
        if self.uses_value:
            uses.append("use serde_json::Value;")
        crate_uses = ["Bexio", "Result", "lenient"]
        if self.uses_search:
            crate_uses.append("Search")
        if self.uses_success:
            crate_uses.append("Success")
        if self.uses_upload:
            crate_uses.append("Upload")
        uses.append("use crate::client::{Payload, json_payload, segment};")
        uses.append("use crate::{" + ", ".join(sorted(crate_uses)) + "};")

        out = f"//! {self.tag}.\n//!\n//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.\n\n"
        out += "#![allow(clippy::too_many_arguments, unused_imports)]\n\n"
        out += "\n".join(uses) + "\n\n"
        if getattr(self, "pages", False):
            out += "/// How many results the methods that fetch everything ask for at a time.\nconst PAGE: i64 = 500;\n\n"
        out += doc([f"The operations on {self.tag.lower()}. Get it with [`Bexio::{self.name}`]."])
        out += f"#[derive(Debug, Clone)]\npub struct {self.resource} {{\n    pub(crate) bexio: Bexio,\n}}\n\n"
        out += f"impl {self.resource} {{\n" + "\n".join(self.methods) + "}\n\n"
        rendered = []
        for code in self.code:
            if code in self.answers:
                known = self.answers[code]
                fields, used = [], set()
                for field, original, rust, must, property_schema in known["fields"].values():
                    while field in used:
                        field += "_"
                    used.add(field)
                    fields.append((field, original, rust, must, property_schema))
                code = self.render_struct(code, known["schema"], fields, "answer")
            rendered.append(code)
        out += "\n".join(rendered)
        return out


# --- Writing -----------------------------------------------------------------------------------


def main():
    if "--fetch" in sys.argv:
        fetch()
    spec = Spec(json.loads(SPEC.read_text()))

    modules, manifest = {}, []
    for operation in spec.operations():
        tag = plain((operation.get("tags") or ["Other"])[0], "tag", r"[A-Za-z0-9_.&,()/\- ]+")
        modules.setdefault(tag, {"module": Module(spec, tag), "operations": []})["operations"].append(operation)

    for tag, entry in modules.items():
        module = entry["module"]
        named, taken = [], {}
        for operation in entry["operations"]:
            name = method_name(operation, tag)
            taken[name] = taken.get(name, 0) + 1
            named.append((name, operation))
        final, used = [], set()
        for name, operation in named:
            if taken[name] > 1 or name in used or f"{name}_all" in used:
                name = snake(re.sub(r"^v\d+", "", operation["operationId"]))
            used.add(name)
            final.append((name, operation))
        # The operations whose answers name the tag's main type come first.
        order = lambda pair: RESPONSE_ORDER.index(pair[0]) if pair[0] in RESPONSE_ORDER else len(RESPONSE_ORDER)
        results = {}
        for name, operation in sorted(final, key=order):
            results[operation["operationId"]] = module.add(operation, name)
        # But the methods are written in the order of bexio's documentation.
        ordered_methods = {name: method for (name, _), method in zip(sorted(final, key=order), module.methods)}
        module.methods = [ordered_methods[name] for name, _ in final]
        manifest += [results[operation["operationId"]] for _, operation in final]

    api = ROOT / "src" / "api"
    api.mkdir(exist_ok=True)
    for old in api.glob("*.rs"):
        old.unlink()
    ordered = sorted(modules.values(), key=lambda entry: entry["module"].name)
    for entry in ordered:
        (api / f"{entry['module'].name}.rs").write_text(entry["module"].render())

    out = "//! Every part of bexio's API, one module for each.\n//!\n//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.\n\n"
    out += "use crate::Bexio;\n\n"
    out += "".join(f"pub mod {entry['module'].name};\n" for entry in ordered)
    out += "\nimpl Bexio {\n"
    for entry in ordered:
        module = entry["module"]
        out += doc([f"{module.tag}: {len(entry['operations'])} operations."], "    ")
        out += f"    pub fn {module.name}(&self) -> {module.name}::{module.resource} {{\n        {module.name}::{module.resource} {{ bexio: self.clone() }}\n    }}\n\n"
    out = out.rstrip("\n") + "\n}\n\n"
    out += doc(["One operation of bexio's API, and where the package has it."])
    out += "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct Operation {\n"
    out += "    /// The operation's ID in bexio's documentation, such as `v2ListContacts`.\n    pub id: &'static str,\n"
    out += "    /// The HTTP method.\n    pub method: &'static str,\n"
    out += "    /// The path, such as `/2.0/contact/{contact_id}`.\n    pub path: &'static str,\n"
    out += "    /// What it does, in bexio's words.\n    pub summary: &'static str,\n"
    out += "    /// The package's method for it, such as `contacts().show`.\n    pub call: &'static str,\n"
    out += "    /// The scopes bexio's documentation names for it.\n    pub scopes: &'static [&'static str],\n}\n\n"
    out += doc([f"All {len(manifest)} operations of bexio's API. The package has a method for each."])
    out += "pub const OPERATIONS: &[Operation] = &[\n"
    for item in manifest:
        scopes = ", ".join(rust_string(scope) for scope in item["scopes"])
        out += (
            f"    Operation {{ id: {rust_string(item['id'])}, method: \"{item['verb']}\", path: {rust_string(item['path'])}, "
            f"call: \"{item['module']}().{item['method']}\", summary: {rust_string(item['summary'])}, scopes: &[{scopes}] }},\n"
        )
    out += "];\n"
    (api / "mod.rs").write_text(out)

    write_tests(manifest)
    write_reference(manifest, ordered)
    print(f"{len(manifest)} operations in {len(ordered)} modules")


def write_tests(manifest):
    out = "//! One call for every operation, answered as bexio's description says bexio answers.\n//!\n"
    out += "//! Written by `tools/generate.py`. Don't edit it by hand.\n\n"
    out += "#![allow(clippy::needless_borrows_for_generic_args)]\n\n"
    out += "use bexio::{Bexio, BexioServiceProvider, Search, Upload};\nuse laravel::http::client;\nuse laravel::testing::prelude::*;\n\n"
    out += "fn create() -> Application {\n    Application::configure()\n        .for_testing(env!(\"CARGO_MANIFEST_DIR\"))\n"
    out += "        .with_envs([(\"APP_KEY\", \"base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\"), (\"BEXIO_TOKEN\", \"token\")])\n"
    out += "        .with_providers(|providers| {\n            providers.add(BexioServiceProvider);\n        })\n        .create()\n}\n\n"
    out += "/// Answers every request with `answer`, and checks afterwards that the right one was sent.\n"
    out += "fn answering(answer: &str) -> client::HttpFake {\n"
    out += "    client::fake().with(\"*\", client::response().header(\"content-type\", \"application/json\").body(answer.to_owned()))\n}\n\n"
    out += "fn sent(http: &client::HttpFake, method: &str, path: &str) {\n"
    out += "    http.assert_sent(|request| {\n        request.method().as_str() == method\n            && request.url().split('?').next().unwrap_or_default() == format!(\"https://api.bexio.com{path}\")\n"
    out += "            && request.has_header(\"authorization\", \"Bearer token\")\n    });\n}\n\n"
    out += "#[allow(unused_imports)]\nuse Search as _;\n#[allow(unused_imports)]\nuse Upload as _;\n\n"

    by_module = {}
    for item in manifest:
        by_module.setdefault(item["module"], []).append(item)
    for module, items in sorted(by_module.items()):
        out += f"#[laravel::test(app = create)]\nasync fn {module}(_app: Application) {{\n    let bexio = Bexio::with_token(\"token\");\n"
        for item in items:
            if item["example"] is RAW:
                answer = "%PDF-sample"
            else:
                answer = "null" if item["example"] is None else json.dumps(item["example"], ensure_ascii=False)
            sample_path = re.sub(r"\{[^}]+\}", "{}", item["path"])
            values = [sample.strip('"') for sample in item["samples"] if sample == "1" or sample.startswith('"')]
            for value in values:
                sample_path = sample_path.replace("{}", value, 1)
            arguments = ", ".join(item["samples"])
            out += f"\n    let http = answering({rust_string(answer)});\n"
            out += f"    bexio.{module}().{item['method']}({arguments}).await.expect({rust_string(item['id'])});\n"
            out += f"    sent(&http, \"{item['verb']}\", {rust_string(sample_path)});\n    drop(http);\n"
        out += "}\n\n"
    (ROOT / "tests" / "operations.rs").write_text(out.rstrip("\n") + "\n")


def write_reference(manifest, ordered):
    out = "# Every operation\n\nAll operations of bexio's API, and the method the package has for each. "
    out += "Written by `tools/generate.py`.\n\n"
    by_module = {}
    for item in manifest:
        by_module.setdefault(item["module"], []).append(item)
    for entry in ordered:
        module = entry["module"]
        out += f"## {module.tag}\n\n`bexio.{module.name}()`\n\n| Method | Does | Request |\n| --- | --- | --- |\n"
        for item in by_module[module.name]:
            note = " *(deprecated)*" if item["deprecated"] else ""
            out += f"| `{item['method']}` | {item['summary']}{note} | `{item['verb']} {item['path']}` |\n"
        out += "\n"
    (ROOT / "docs").mkdir(exist_ok=True)
    (ROOT / "docs" / "operations.md").write_text(out.rstrip("\n") + "\n")


if __name__ == "__main__":
    main()
