---
name: bexio
description: Reads from and writes to bexio (Swiss business software for contacts, quotes, orders, invoices, items, accounting, banking, purchase, projects, timesheets, payroll, files) from a Laravel for Rust application, through the bexio-for-laravel-rust package (the `bexio` crate), which has a typed method for each of the 310 operations of bexio's API. Use when the user asks to create or look up a contact or customer in bexio, create, issue, send, or search an invoice, quote, or order, list open or unpaid invoices, book a payment, record hours on a timesheet, download an invoice PDF, sync or import data with bexio, set up `BEXIO_TOKEN` or "connect with bexio" (OAuth), or when a call to bexio fails with 401, 403, 422, or 429.
---

# bexio

Reach for the `bexio` crate for every call to bexio's API. Never build requests to `api.bexio.com` with the HTTP client: the package waits for bexio's rate limit (bexio bans clients that keep asking after a `429`), fetches every page, and reads bexio's irregular answers.

It is not the right tool for these:

- A local copy of bexio's data, or reports over it: the package only calls the API. Store what you need in your own models.
- Learning of changes made in bexio: the package has no webhooks, because bexio's API description has none. Ask again on a schedule.
- Credit notes: the package has no methods for them.

## Connecting

```rust
// One company, with BEXIO_TOKEN (a personal access token) in .env:
let bexio = bexio::client().await?;

// The token of one of your users, from the OAuth flow:
let bexio = bexio::Bexio::with_token(&user.bexio_access_token);
```

- `bexio::BexioServiceProvider` must be registered in `src/app.rs`. `laravel bexio:check` prints `Connected to Meyer AG.`, or the reason it isn't.
- Calls return `bexio::Result<T>`. In a handler that returns `laravel::Result`, `?` converts the error.
- Configuration: `BEXIO_TOKEN` (without it `bexio::client()` fails), `BEXIO_LANGUAGE` (such as `de`), `BEXIO_MAX_WAIT_SECONDS` (`60`), `BEXIO_CACHE_SECONDS` (`0`, which keeps nothing), `BEXIO_MCP` (`false`). The README's "Configuration" section has the rest.

## Finding the method

`bexio.<part>().<method>(..)`. The 56 parts are bexio's sections in snake case: `contacts()`, `invoices()`, `quotes()`, `orders()`, `items()`, `projects()`, `timesheets()`, `manual_entries()`, `bills()`, `taxes()`, `files()`, and so on.

- Methods are `list`, `list_all`, `search`, `search_all`, `show`, `create`, `edit` (or `update`), `delete`, plus a part's own: `invoices().issue`, `send`, `show_pdf`, `create_payment`; `quotes().accept`, `create_order`; `orders().create_invoice`.
- `docs/operations.md` of the package lists every method with its request. `bexio::api::OPERATIONS` is the same list in code (`call`, `method`, `path`, `summary`, `scopes`).
- Read `src/api/<part>.rs` of the crate for a method's exact arguments and a type's fields before you write the call. Don't guess: signatures differ between parts (`contacts().show(7, &Default::default())`, but `invoices().show(42)`), and bexio's field names are irregular (`name_1`, `kb_item_status_id`, `is_valid_from`, `document_nr`).

## Reading

```rust
use bexio::Search;
use bexio::api::contacts::ListParams;

let page = bexio.contacts().list(&ListParams { limit: Some(100), offset: Some(200), ..Default::default() }).await?;
let everyone = bexio.contacts().list_all(&Default::default()).await?;   // every page, 500 at a time

// The open invoices of contact 14. `kb_item_status_id` is one of 7, 8, 9, 16, 19, 31; in bexio 8 is pending (7 draft, 9 paid, 16 partial, 19 canceled, 31 unpaid).
let open = bexio
    .invoices()
    .search_all(&Search::new().equal("contact_id", 14).equal("kb_item_status_id", 8), &Default::default())
    .await?;

for invoice in &open {
    invoice.document_nr.as_deref();                // Some("RE-00042")
    invoice.total_remaining_payments.as_deref();   // Some("1250.000000")
}
```

- `Search` has `equal`, `not_equal`, `greater_than`, `greater_or_equal`, `less_than`, `less_or_equal`, `like`, `not_like`, `is_null`, `not_null`, `one_of`, `none_of`. A result matches all of them. The doc comment of each `search` method names the fields it can search.
- `list` and `search` return one page. Use `list_all` and `search_all` for everything; they ignore `limit` and `offset`.
- Every field of an answer is an `Option`, read leniently (`"12"` and `12` both become `Some(12)`). What bexio sends and doesn't document is in `extra`.
- Amounts are `Option<String>` with up to six decimals. Parse them as decimals (`laravel::numeric::Decimal`), never as floats.
- A PDF comes as base64: `bexio.invoices().show_pdf(42, &Default::default()).await?.content.as_deref().and_then(bexio::base64::decode)` is `Option<Vec<u8>>`.

## Writing

```rust
use bexio::api::contacts::ContactInput;
use bexio::api::invoices::{InvoiceInput, PaymentInput};
use serde_json::json;

let mut contact = ContactInput::new(1, "Meyer AG", 1, 1);   // type (1 company, 2 person), name, user, owner
contact.mail = Some("info@meyer.example".to_owned());
let contact = bexio.contacts().create(&contact).await?;

let invoice = bexio
    .invoices()
    .create(&InvoiceInput {
        contact_id: contact.id,
        user_id: Some(1),
        title: Some("Website, December 2026".to_owned()),
        positions: Some(vec![json!({
            "type": "KbPositionCustom", "text": "Design", "amount": "12.5", "unit_price": "140.00", "tax_id": 16,
        })]),
        ..Default::default()
    })
    .await?;

let id = invoice.id.unwrap_or_default();
bexio.invoices().issue(id).await?;                                         // draft to pending
bexio.invoices().create_payment(id, &PaymentInput::new("1891.75")).await?;
```

- Where bexio requires fields, an input type usually has `new(..)`, which takes exactly those (`ContactInput`, `PaymentInput`). Types whose fields are all optional (`InvoiceInput`) have no `new`, and neither do `BillInput`, `BillUpdate`, and `OutgoingPaymentInput`: use a struct literal with `..Default::default()`.
- Fields left `None` aren't sent, so bexio keeps what it has.
- The IDs of users, taxes, units, accounts, and bank accounts are the company's own. Read them (`bexio.taxes().list_all(&Default::default())`) or ask the user; don't make them up.
- Deleting in bexio is permanent. Ask before you write code that deletes.
- An operation the package doesn't have yet: `bexio.get::<serde_json::Value>("/3.0/path", &[]).await?`, and `post`, `put`, `patch`, `delete`.

## Errors

```rust
match bexio.contacts().show(id, &Default::default()).await {
    Ok(contact) => Some(contact),
    Err(error) if error.is_not_found() => None,
    Err(error) => return Err(error.into()),
}
```

| Method | Status | What to do |
| --- | --- | --- |
| `is_not_found()` | 404 | It doesn't exist |
| `is_invalid()` | 400, 422 | Match `bexio::Error::Api(error)` and read `error.body`, bexio's answer |
| `is_unauthorized()` | 401 | The token is wrong or expired. A personal token lasts 60 days; refresh an OAuth one |
| `is_forbidden()` | 403 | The token lacks a scope, or the user a right |
| `is_rate_limited()` | 429 | The wait was longer than `BEXIO_MAX_WAIT_SECONDS` |

`Error::Decode` means bexio answered differently from its documentation: read the answer with `bexio.get` as JSON meanwhile.

## Rate limit and cache

- Requests of one `Bexio` and its clones leave one after the other and wait when the limit is used up. Don't add a retry on 429, and don't send requests in parallel to be faster.
- For imports and syncs, use a queued job on one worker and one `Bexio`, not a web request.
- `BEXIO_CACHE_SECONDS=300` answers repeated reads from the application's cache. Any write through the package discards what was kept. Use `bexio.fresh()` where the answer must be current, such as before booking a payment.

## OAuth

For applications whose users connect their own bexio company. Needs `BEXIO_CLIENT_ID`, `BEXIO_CLIENT_SECRET`, and `BEXIO_REDIRECT_URL`.

```rust
let url = bexio::oauth::authorization_url(&["contact_show", "kb_invoice_edit", "offline_access"], &state)?;
let tokens = bexio::oauth::exchange(&code).await?;            // in the callback, after comparing `state`
let tokens = bexio::oauth::refresh(&refresh_token).await?;    // when a call fails with is_unauthorized()
```

`Tokens` has `access_token`, `refresh_token`, `id_token`, `expires_in`, and `scope`. Without the `offline_access` scope there is no refresh token. The refresh token changes with every refresh: store the new one each time, encrypted.

## Testing

The package has no test helpers of its own. Fake the framework's HTTP client; never call bexio in a test:

```rust
use laravel::http::client;
use serde_json::json;

let http = client::fake().with("https://api.bexio.com/2.0/contact*", json!([{ "id": 1, "name_1": "Meyer AG" }]));

app.get("/customers").await.assert_see("Meyer AG");

http.assert_sent(|request| request.url().contains("/2.0/contact"));
```

An error is `client::response().status(422).body(json!({ "message": "Could not save the entity" }).to_string())`. A search is a `POST` to `/2.0/contact/search`; `request.data()` is its criteria.

## MCP tools

With `mcp::McpServiceProvider` registered and `BEXIO_MCP=true`: `bexio_operations` (find an operation's path by words), `bexio_get` (a `GET` by path), `bexio_search` (criteria to a `/search` path), and with `MCP_ALLOW_WRITES=true`, `bexio_write` (`POST`, `PUT`, `PATCH`, `DELETE`). Lists are cut to 50 results unless `limit` is given. They use `BEXIO_TOKEN`, and are for looking at the live data while you work, not for the application's own code.
