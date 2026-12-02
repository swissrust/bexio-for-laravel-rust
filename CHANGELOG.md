# Changelog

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
