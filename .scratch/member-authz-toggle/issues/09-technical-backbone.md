# Decide the technical backbone for the plan

Type: grilling
Status: resolved
Blocked by: —

## Question

The choices the implementation plan will be built on: HTTP client and runtime, GTK hand-off, API client shape, config, testing, and module layout.

## Answer

- **HTTP:** `reqwest` with `rustls-tls` (no OpenSSL), on a single global `tokio` multi-thread runtime held in a `OnceLock`, sized to two worker threads.
- **Hand-off to GTK:** requests are spawned on the tokio runtime; results come back over an `async_channel` consumed inside `glib::spawn_future_local`. The tokio runtime never drives the main loop, and no GTK type crosses a thread.
- **Base URL:** `ApiClient { http, base_url, token_source }`, with `base_url` from `ZEROTIER_API_BASE_URL` when set (this is what points the app at the mock API) and `https://api.zerotier.com/api/v1` otherwise.
- **Client:** one `ApiClient { http, base_url, token_source }` exposing `list_networks() -> Vec<NetworkSummary>`, `list_members(network_id) -> Vec<Member>`, `set_authorized(network_id, node_id, bool) -> Member`, and `validate_token() -> Status` (backed by `GET /status`). The token is fetched from the keyring inside each call.
- **Models:** hand-derived `serde` structs carrying only the fields the UI reads — `NetworkSummary { id, config.name, authorizedMemberCount, totalMemberCount }`, `Member { node_id, name, description, config.authorized, config.ip_assignments, last_seen, client_version }` — all `#[serde(default)]` and tolerant of `null`, because the list endpoints have no schema in the spec. Unknown fields are ignored.
- **Errors:** one enum with variants `Unauthorized | Forbidden | NotFound | RateLimited | Server(code) | Network | Keyring`, mapped from status codes; the UI never sees a `reqwest::Error`.
- **Config:** TOML at `~/.config/zerotier-manager/config.toml`, holding at most window geometry and the last-opened network ID. It contains **no token** and nothing the app cannot recover from; deleting it is harmless. (The pinned-target role from the original scope is gone — see [Decide what the single toggle acts on](01-scope-of-the-toggle.md).)
- **Layout:** single binary crate; `src/main.rs`, `src/api.rs`, `src/models.rs`, `src/secret.rs`, `src/config.rs`, `src/ui/mod.rs`, `src/ui/network_list.rs`, `src/ui/member_list.rs`, `src/ui/token_dialog.rs`.
- **UI built in Rust** — no `.blp`/`blueprint-compiler` dependency.
- **Tests:** `wiremock` for the client's happy paths and each failure class, plain unit tests for status→error mapping and for model deserialization of the spec's examples. No GTK-level tests, no live network calls.
