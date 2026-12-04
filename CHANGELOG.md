# Changelog

## 2.0.0

- Needs Laravel for Rust 0.2 and MCP for Laravel Rust 2. An application on Laravel for Rust 0.1 stays on version 1 of this package. Nothing else changes: no code or configuration of an application needs to be touched for this package.

## 1.1.0

- The tools for agents need an ability from callers with a token of their own: `bexio.read` for `bexio_operations`, `bexio_get`, `bexio_search`; `bexio.write` for `bexio_write`. Nothing changes for `MCP_TOKEN` and for `mcp:serve`.
- Needs MCP for Laravel Rust 1.2.

## 1.0.1

Security fixes from an audit of the package, and the first version numbered as stable.

- A text ID was written into the request's path as it was. One such as `x/../../../../2.0/contact/12` given to `bills().delete` deleted a contact, and one holding `?` cut the path short. IDs are percent-encoded now, and a call whose path holds `.`, `..`, or an empty part fails with the new `Error::Invalid` before anything is sent. This covers bills, expenses, payments, outgoing payments, employees, absences, documents, comments, and positions.
- An answer of bexio's can ask for a wait of an hour at most. A larger number locked the client until the process restarted.
- A token answer that can't be read is reported without its beginning, which held the access token.
- `BexioConfig` no longer shows the token and the client secret in its debug form.
- The generator refuses a description whose paths, names, or tags hold anything but plain characters, since they are written into source.

## 0.1.1

Security fixes. Update if `BEXIO_MCP` is on.

- `bexio_search` could be made to send any `POST` request, and so create contacts, invoices, or payments, by an agent that was only allowed to read: a path such as `/2.0/contact?x=/search` passed both checks. The tools now take a path without a query, accept only plain IDs in it, and `bexio_search` only sends to operations that are searches, with a list of criteria.
- Cache keys are SHA-256 instead of a 64-bit hash, so a chosen request can't collide with another one's kept answer, or another company's.

## 0.1.0

- A typed method for each of the 310 operations of bexio's API, in 56 parts: contacts, quotes, orders, deliveries, invoices, positions, items, accounting, banking, purchase, projects, timesheets, payroll, files, and the rest.
- `list_all` and `search_all` fetch every page.
- `Search` builds search criteria.
- Answers are read leniently, and keep what bexio doesn't document in `extra`.
- Requests wait when bexio's rate limit is used up, instead of failing or getting the client banned.
- `BEXIO_CACHE_SECONDS` keeps what was read; a change through the package discards it, and `fresh()` skips it.
- `bexio::oauth` has the authorization code flow and token refresh.
- `bexio:check` checks the connection.
- Tools for AI agents through `mcp-for-laravel-rust`: `bexio_operations`, `bexio_get`, `bexio_search`, `bexio_write`. They are off until `BEXIO_MCP=true`.
- An agent skill, installed by `mcp:install`.
