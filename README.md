# bexio for Laravel Rust

[![Tests](https://github.com/swissrust/bexio-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/bexio-for-laravel-rust/actions/workflows/tests.yml)
[![Crates.io](https://img.shields.io/crates/v/bexio-for-laravel-rust.svg)](https://crates.io/crates/bexio-for-laravel-rust)
[![License](https://img.shields.io/crates/l/bexio-for-laravel-rust.svg)](LICENSE.md)

The whole [bexio](https://www.bexio.com) API for [Laravel for Rust](https://laravel.com/rust) applications. Every one of its 310 operations is a typed method: contacts, quotes, orders, invoices, accounting, banking, purchase, projects, timesheets, payroll, and files.

Your application takes orders, tracks hours, or signs up customers, and the books are kept in bexio. A new customer should become a contact there, a finished job an invoice, and your dashboard should show what is still owed. bexio's API can do all of it. By hand, you write the paging, look up names like `kb_item_status_id` and `name_1`, find out that an ID documented as `12` arrives as `"12"`, and get banned for asking again after a `429`.

With the package, the open invoices of a customer are one call:

```rust
use bexio::Search;

let bexio = bexio::client().await?;

// Contact 14, status 8 (pending). Every page, not only the first 500.
let open = bexio
    .invoices()
    .search_all(&Search::new().equal("contact_id", 14).equal("kb_item_status_id", 8), &Default::default())
    .await?;

for invoice in &open {
    println!(
        "{} {} due {}",
        invoice.document_nr.as_deref().unwrap_or_default(),
        invoice.total_remaining_payments.as_deref().unwrap_or_default(),
        invoice.is_valid_to.as_deref().unwrap_or_default(),
    );
}
```

```
RE-00042 1250.000000 due 2026-12-31
RE-00057 480.500000 due 2027-01-15
```

Writing is as short. This turns a draft into an invoice the customer owes:

```rust
bexio.invoices().issue(43).await?;
```

What you get over calling the API yourself:

- **Complete.** The methods are generated from bexio's own API description, so none is missing. [docs/operations.md](docs/operations.md) lists them all.
- **Checked by the compiler.** A field is `invoice.total_remaining_payments`, not a key in a JSON object that you spelled from memory.
- **Kind to the rate limit.** Requests leave one after the other and wait when the limit is used up. bexio bans clients that keep asking after a `429`; this one doesn't.
- **Forgiving.** bexio sends `"12"` where it documents `12`, and fields it doesn't document at all. Answers are read either way, and nothing is lost.
- **Every page.** `list_all` and `search_all` ask page after page until they have everything.
- **Ready for agents.** Claude Code can query your bexio through the application's MCP server: "Which invoices over 5000 francs are still open?"

What it is not:

- It doesn't keep a copy of bexio in your database. Every call asks bexio, unless you turn on the [cache](#cache).
- It doesn't tell you when something changes in bexio. The API description the package is generated from has no webhooks, so you ask again.
- It doesn't share the rate limit between servers. See [Rate limit](#rate-limit).

> This package isn't made or endorsed by bexio AG.

## Installation

```sh
cargo add bexio-for-laravel-rust
```

Register the service provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(bexio::BexioServiceProvider);
});
```

Create a personal access token on [developer.bexio.com/pat](https://developer.bexio.com/pat) and put it in `.env`:

```ini
BEXIO_TOKEN=eyJraWQiOiI2ZGM2...
```

Then check the connection:

```sh
laravel bexio:check
```

```
Connected to Meyer AG.
```

With a token that has expired, it prints this and exits with `1`:

```
bexio answered GET /2.0/company_profile with status 401: Unauthorized
A personal access token lasts 60 days. Create a new one on https://developer.bexio.com/pat.
```

In production, run the binary you built with the same argument: `./app bexio:check`.

A personal access token has access to everything in your company and lasts 60 days. It is meant for your own company. For an application that other bexio customers connect to, use [OAuth](#oauth).

## Usage

`bexio::client()` returns the connection of the company whose token is configured. Each part of bexio is a method on it, and each operation a method on the part:

```rust
let bexio = bexio::client().await?;

bexio.contacts()      // list, list_all, search, show, create, bulk_create, edit, delete, restore
bexio.invoices()      // … issue, send, cancel, copy, show_pdf, create_payment, create_reminder
bexio.quotes()        // … accept, decline, create_order, create_invoice
bexio.orders()        // … create_delivery, create_invoice, show_repetition
bexio.items()
bexio.projects()      // … archive, list_milestones, create_work_package
bexio.timesheets()
bexio.manual_entries()
bexio.bills()
bexio.payments()
bexio.files()
```

There are 56 parts. The crate's documentation and [docs/operations.md](docs/operations.md) have them all.

### Lists

`list` returns one page. Its parameters hold what bexio lets you ask for:

```rust
use bexio::api::contacts::ListParams;

let page = bexio
    .contacts()
    .list(&ListParams { limit: Some(100), offset: Some(200), order_by: Some("name_1".to_owned()), ..Default::default() })
    .await?;
```

`list_all` asks page after page, 500 at a time, until it has everything:

```rust
let everyone = bexio.contacts().list_all(&Default::default()).await?;

println!("{} contacts", everyone.len());   // 1834 contacts, from four requests
```

Both return a `Vec` of the part's type, here `Vec<bexio::api::contacts::Contact>`.

### Search

```rust
use bexio::Search;

let search = Search::new()
    .equal("contact_id", 14)
    .greater_or_equal("is_valid_from", "2026-01-01")
    .one_of("kb_item_status_id", [8, 9]);

let invoices = bexio.invoices().search_all(&search, &Default::default()).await?;
```

These are the invoices of contact 14 that are valid from 2026 on and pending or paid. A result matches every criterion. There are `equal`, `not_equal`, `greater_than`, `greater_or_equal`, `less_than`, `less_or_equal`, `like`, `not_like`, `is_null`, `not_null`, `one_of`, and `none_of`. Each operation's documentation at [docs.bexio.com](https://docs.bexio.com) names the fields it can search.

### Creating and changing

What you send has its own type. Where bexio requires fields, the type usually has a `new` that takes exactly those, and the rest are fields:

```rust
use bexio::api::contacts::ContactInput;

let mut contact = ContactInput::new(1, "Meyer AG", 1, 1); // type, name, user, owner
contact.mail = Some("info@meyer.example".to_owned());
contact.city = Some("Bern".to_owned());

let created = bexio.contacts().create(&contact).await?;

created.id;   // Some(1835): the contact as bexio stored it
```

Types whose fields are all optional have no `new`, and neither do `BillInput`, `BillUpdate`, and `OutgoingPaymentInput`, which have many required fields. Write those as a struct with `..Default::default()`. An invoice starts from its default, and its positions are JSON, since bexio has several kinds of them:

```rust
use bexio::api::invoices::InvoiceInput;
use serde_json::json;

let invoice = bexio
    .invoices()
    .create(&InvoiceInput {
        contact_id: created.id,
        user_id: Some(1),
        title: Some("Website, December 2026".to_owned()),
        positions: Some(vec![json!({
            "type": "KbPositionCustom",
            "text": "Design and development",
            "amount": "12.5",
            "unit_price": "140.00",
            "tax_id": 16,
        })]),
        ..Default::default()
    })
    .await?;

invoice.total;   // Some("1891.750000") when tax 16 is 8.1 %: amounts come back as text
```

The IDs of users, taxes, accounts, and units are your company's own. Read them with `bexio.taxes().list_all(&Default::default())` and its siblings.

Fields you leave at `None` aren't sent, so bexio keeps what it has. Deleting in bexio is permanent.

### Answers

Every field of an answer is an `Option`: bexio leaves fields out depending on the operation and the company's settings. Values are read in whatever form they come, so an ID is `Some(12)` whether bexio sent `12` or `"12"`. What bexio sends but doesn't document ends up in `extra`:

```rust
let contact = bexio.contacts().show(7, &Default::default()).await?;

contact.name_1;                 // Option<String>
contact.extra.get("new_field"); // Option<&serde_json::Value>
```

### PDFs and files

bexio sends a document's PDF as base64 text:

```rust
let pdf = bexio.invoices().show_pdf(42, &Default::default()).await?;
let bytes = pdf.content.as_deref().and_then(bexio::base64::decode);   // Option<Vec<u8>>, starting with %PDF
```

Files are uploaded with their name and contents, and downloaded as bytes:

```rust
use bexio::Upload;

let uploaded = bexio.files().create(&Upload::new("receipt.pdf", contents)).await?;
let bytes = bexio.files().download(12).await?;
```

### Anything else

When bexio adds an operation before this package has it, call it by path:

```rust
let answer: serde_json::Value = bexio
    .get("/3.0/something/new", &[("page".to_owned(), "2".to_owned())])
    .await?;

answer["anything"].as_str();   // plain JSON, read by key
```

There are `get`, `post`, `put`, `patch`, and `delete`. They wait for the rate limit and return the same errors as the typed methods.

## Errors

A call returns `bexio::Result`. Its error tells you what happened:

```rust
match bexio.contacts().show(id, &Default::default()).await {
    Ok(contact) => println!("{:?}", contact.name_1),
    Err(error) if error.is_not_found() => println!("No such contact."),
    Err(bexio::Error::Api(error)) if error.status == 422 => println!("bexio refused it: {}", error.body),
    Err(error) => return Err(error.into()),
}
```

| | |
| --- | --- |
| `is_not_found()` | `404`: it doesn't exist |
| `is_invalid()` | `400` or `422`: bexio refused what was sent; `ApiError::body` holds its answer |
| `is_unauthorized()` | `401`: the token is wrong or has expired |
| `is_forbidden()` | `403`: the token lacks a scope, or the user a right |
| `is_rate_limited()` | `429`: the limit is used up for longer than the request may wait |

An error prints as a sentence, such as `bexio answered POST /2.0/contact with status 422: Could not save the entity`. In a handler that returns `laravel::Result`, `?` passes it on.

`Error::Decode` means bexio answered with something its documentation doesn't describe and the lenient reading couldn't handle. Please open an issue with the operation's name; meanwhile `bexio.get` reads the answer as plain JSON.

## Rate limit

bexio allows each company a number of requests per minute, tells you with every answer how many are left, and bans clients that keep asking after a `429`.

The requests of a connection therefore leave one after the other. When bexio says none are left, the next request waits until the minute is over. A request that got a `429` anyway is sent once more after the wait bexio names, and never a third time. A request that would have to wait longer than `BEXIO_MAX_WAIT_SECONDS` fails with `is_rate_limited()` instead of keeping a visitor waiting.

The waiting happens within one process. For imports and other large amounts of requests, run them in a [queued job](https://laravel.com/rust/docs/queues) on one worker, so they wait in the queue instead of a request.

## Cache

Reading the same thing again costs a request each time. With `BEXIO_CACHE_SECONDS`, what was read is kept in your application's [cache](https://laravel.com/rust/docs/cache):

```ini
BEXIO_CACHE_SECONDS=300
```

- Whatever you change through the package discards everything kept for that company, so you read your own changes at once.
- What somebody changes in bexio itself shows up when the time is over.
- `bexio.fresh()` always asks bexio. Use it where an old answer won't do:

```rust
let invoice = bexio.fresh().invoices().show(42).await?;
```

The cache is off unless you turn it on.

## OAuth

For an application whose users connect their own bexio companies, register an app on [developer.bexio.com](https://developer.bexio.com) and configure it:

```ini
BEXIO_CLIENT_ID=...
BEXIO_CLIENT_SECRET=...
BEXIO_REDIRECT_URL=https://example.com/bexio/callback
```

Send the person to bexio, with the scopes you need and a random `state` you remember in their session:

```rust
let url = bexio::oauth::authorization_url(&["contact_show", "kb_invoice_edit", "offline_access"], &state)?;
```

When they come back to your redirect URL, compare the `state` and exchange the `code`:

```rust
let tokens = bexio::oauth::exchange(&code).await?;
// Store tokens.access_token and tokens.refresh_token with the user, encrypted.
```

Call the API with their token:

```rust
let bexio = bexio::Bexio::with_token(&access_token);
```

An access token expires after `tokens.expires_in` seconds. When a call fails with `is_unauthorized()`, get a new one, and store the new refresh token too, since it changes each time:

```rust
let tokens = bexio::oauth::refresh(&refresh_token).await?;
```

Without the `offline_access` scope there is no refresh token. A refresh token that isn't used for a year stops working.

## AI agents

With [MCP for Laravel Rust](https://github.com/swissrust/mcp-for-laravel-rust) in your application, Claude Code and other agents can query your bexio:

```sh
cargo add mcp-for-laravel-rust
laravel mcp:install
```

```ini
BEXIO_MCP=true
```

The tools are off until you set `BEXIO_MCP=true`: your bexio holds your customers and your books, and that is nothing an agent should reach by accident.

```
> Which invoices over 5000 francs are still open?

● app - bexio_search (path: "/2.0/kb_invoice/search", criteria: [...])
```

| Tool | |
| --- | --- |
| `bexio_operations` | Finds operations by words |
| `bexio_get` | Reads, with a `GET` request |
| `bexio_search` | Searches, with criteria |
| `bexio_write` | Creates, changes, and deletes. Only with `MCP_ALLOW_WRITES=true`. |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `bexio.read` for `bexio_operations`, `bexio_get`, `bexio_search`; `bexio.write` for `bexio_write`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all.

The tools use `BEXIO_TOKEN` and only send what bexio documents. Lists are cut to 50 results unless the agent asks for more. An agent that reads your bexio reads your customers and your books: think about who can reach the server before you set `MCP_TOKEN`, and about what you allow before you allow writing.

`mcp:install` also writes a [skill](skills/bexio/SKILL.md) that tells coding agents how to use this package.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `BEXIO_TOKEN` | | The token `bexio::client()` uses |
| `BEXIO_LANGUAGE` | | The language of translated values, such as `de` |
| `BEXIO_TIMEOUT_SECONDS` | `30` | How long a request may take |
| `BEXIO_MAX_WAIT_SECONDS` | `60` | How long a request waits for the rate limit before it fails |
| `BEXIO_CACHE_SECONDS` | `0` | How long what was read is kept. `0` keeps nothing. |
| `BEXIO_CACHE_STORE` | | The cache store, instead of the default one |
| `BEXIO_MCP` | `false` | Whether AI agents get the bexio tools |
| `BEXIO_CLIENT_ID` | | The OAuth app's client ID |
| `BEXIO_CLIENT_SECRET` | | The OAuth app's client secret |
| `BEXIO_REDIRECT_URL` | | Where bexio sends a person back to |
| `BEXIO_URL` | `https://api.bexio.com` | The API's address |
| `BEXIO_AUTH_URL` | `https://auth.bexio.com/realms/bexio` | The identity provider's address |

## Testing

Fake the HTTP client in your tests, so they never reach bexio:

```rust
use laravel::http::client;
use serde_json::json;

let http = client::fake().with("https://api.bexio.com/2.0/contact*", json!([{ "id": 1, "name_1": "Meyer AG" }]));

app.get("/customers").await.assert_see("Meyer AG");

http.assert_sent(|request| request.url().contains("/2.0/contact"));
```

## How it is made

`tools/generate.py` reads bexio's API description and writes `src/api/`, a test that calls every operation with the answer bexio documents, and `docs/operations.md`. When bexio changes its API:

```sh
python3 tools/generate.py --fetch
cargo fmt && cargo test
```

The client, the rate limit, the cache, the search, and OAuth are written by hand.

## What to know

- The types follow bexio's documentation, which is not always what bexio sends. The lenient reading covers the differences known so far.
- Amounts are text where bexio documents text, with up to six decimals. Parse them as decimals.
- The package has no methods for credit notes and none for webhooks. bexio's API description names paths for credit notes, but documents no operation on them, and it has no webhooks at all.
- The waiting for the rate limit is per process and connection. Several servers share the company's limit without knowing of each other, and then rely on the one retry.

## License

MIT. See [LICENSE.md](LICENSE.md).
