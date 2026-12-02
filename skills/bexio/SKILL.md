---
name: bexio
description: Works with the bexio API (Swiss business software: contacts, quotes, orders, invoices, accounting, banking, projects, timesheets, payroll, files) in a Laravel for Rust application, through the bexio-for-laravel-rust package. Use when reading from or writing to bexio, when setting up its token or OAuth flow, or when handling its errors and rate limit.
---

# bexio

The `bexio` crate has a method for every one of the 310 operations of bexio's API. Never build requests to `api.bexio.com` by hand.

## Finding the method

- `bexio.<part>().<method>(..)`: the parts are bexio's own sections in snake case (`contacts()`, `invoices()`, `quotes()`, `orders()`, `items()`, `projects()`, `timesheets()`, `manual_entries()`, `bills()`, `payments()`, `files()`, ...).
- Methods are `list`, `list_all`, `search`, `search_all`, `show`, `create`, `edit` (or `update`), `delete`, plus what a part has of its own (`invoices().issue`, `invoices().send`, `quotes().accept`, `orders().create_invoice`).
- `docs/operations.md` in the package lists every method with its request. `bexio::api::OPERATIONS` is the same list in code.
- Read the generated module (`src/api/<part>.rs` of the crate) for the exact fields of a type. Don't guess field names: bexio's are irregular (`name_1`, `kb_item_status_id`, `mwst_type`, `is_valid_from`).

## Connecting

```rust
// One company, with BEXIO_TOKEN (a personal access token) in the environment:
let bexio = bexio::client().await?;

// The tokens of your users, from the OAuth flow:
let bexio = bexio::Bexio::with_token(&user.bexio_access_token);
```

`bexio::Result<T>` is the package's own result. In a handler that returns `laravel::Result`, `?` converts it.

## Reading

```rust
let contacts = bexio.contacts().list_all(&Default::default()).await?;

let open = bexio
    .invoices()
    .search_all(&Search::new().equal("kb_item_status_id", 8), &Default::default())
    .await?;
```

- `list` returns one page (`limit`, `offset` in its params). `list_all` and `search_all` fetch every page.
- Every field of an answer is an `Option`, read leniently (`"12"` and `12` both become `Some(12)`). Fields bexio doesn't document are in `extra`.
- Amounts in answers are `Option<String>` where bexio documents text: parse them as decimals, never as `f32`.
- With `BEXIO_CACHE_SECONDS` set, reads are answered from the cache. Use `bexio.fresh()` where the answer must be current.

## Writing

```rust
use bexio::api::contacts::ContactInput;

let mut contact = ContactInput::new(1, "Meyer AG", user_id, owner_id);
contact.mail = Some("info@meyer.example".to_owned());

let created = bexio.contacts().create(&contact).await?;
```

- `Input::new(..)` takes what bexio requires; set the rest on the fields. Fields left `None` aren't sent.
- Deleting in bexio is permanent.

## Errors

```rust
match bexio.contacts().show(id, &Default::default()).await {
    Ok(contact) => ..,
    Err(error) if error.is_not_found() => ..,
    Err(error) => return Err(error.into()),
}
```

`is_invalid()` (422/400, `ApiError::body` names the fields), `is_unauthorized()` (token expired: refresh it), `is_forbidden()` (missing scope), `is_rate_limited()`.

## Rate limit

Requests of one `Bexio` leave one after the other and wait when bexio's limit is used up. Don't add your own retry on 429: bexio bans clients that keep asking. For many requests, run them in a queued job and reuse one `Bexio`.

## OAuth

`bexio::oauth::authorization_url(&scopes, &state)`, then `exchange(code)` in the callback, then `refresh(refresh_token)` when the access token has run out. Ask for `offline_access` to get a refresh token, and store the new refresh token after every refresh.

## Testing

Fake the HTTP client; never call bexio in a test:

```rust
let http = client::fake().with("https://api.bexio.com/2.0/contact*", json!([{ "id": 1, "name_1": "Meyer AG" }]));
// ...
http.assert_sent(|request| request.url().contains("/2.0/contact"));
```

## Agents

With `mcp-for-laravel-rust` registered and `BEXIO_MCP=true`, agents get `bexio_operations`, `bexio_get`, `bexio_search`, and with `MCP_ALLOW_WRITES=true`, `bexio_write`.
