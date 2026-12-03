# 0001 — Implementation plan: member authorization toggle

Companion to [`docs/prd/0001-member-authorization-toggle.md`](../prd/0001-member-authorization-toggle.md). Every choice below traces to a resolved ticket on `.scratch/member-authz-toggle/map.md`.

## 1. Repository shape

A Cargo workspace with two members: the app and the mock API it is developed against.

```
Cargo.toml                 [workspace] members = ["app", "mock"]
app/Cargo.toml             package `zerotier-manager`, binary
app/src/main.rs            GtkApplication/AdwApplication, window wiring
app/src/api.rs             ApiClient: list_networks, list_members, set_authorized, validate_token
app/src/models.rs          serde models (hand-derived; list endpoints declare no schema)
app/src/secret.rs          oo7 item: read, store, delete
app/src/config.rs          TOML: window size, last network id
app/src/ui/mod.rs          surface plumbing, error → toast/banner mapping
app/src/ui/network_list.rs sidebar rows, counts, refresh
app/src/ui/member_list.rs  ListView + row widget + filter/sort models
app/src/ui/token_dialog.rs first-run/replace dialog
app/src/ui/status_page.rs  loading / empty / error pages
mock/Cargo.toml            package `zt-mock`, binary
mock/src/main.rs           axum router, X-Mock-Fault middleware
mock/src/state.rs          in-memory RwLock state, merge-on-POST
mock/src/fixtures.rs       three seeded networks
install.sh  uninstall.sh  io.github.ibrahim.ZerotierManager.{desktop,svg}
```

## 2. Dependencies

| Crate | Version | Why |
|---|---|---|
| `gtk4` | 0.11, features `v4_22` | GTK bindings; system GTK is 4.24.2, `v4_22` keeps the MSRV at 1.92 |
| `libadwaita` | 0.9, features `v1_10` | `NavigationSplitView`, `ActionRow`, `Toast`, `Banner`, `StatusPage` |
| `tokio` | 1 (`rt-multi-thread`) | global runtime for HTTP only, two workers |
| `reqwest` | 0.12, `rustls-tls` + `json`, no default features | no OpenSSL dependency; JSON bodies |
| `serde`, `serde_json` | 1 | models; tolerant of `null`/unknown fields |
| `toml` | 0.9 | config file |
| `oo7` | 0.7 | Secret Service item, default `tokio` + `native_crypto` |
| `async-channel` | 2 | tokio task → GTK main loop hand-off |
| `thiserror` | 2 | one error enum across api/secret |
| `zeroize` | 1 | wiping the token after each call |
| `chrono` | 0.4 | epoch-millis → local "last seen" strings |
| `tracing`, `tracing-subscriber` | 0.1 / 0.3 | diagnostics with a redaction filter; no token may reach a field |
| `wiremock` | 0.6 (dev) | client tests |
| `axum` | 0.8 (mock) | mock server |

No `blueprint-compiler`: UI is built in Rust (ticket *Decide the technical backbone for the plan*).

## 3. Milestones

### M1 — Mock API, models, client

Workspace scaffold; `models.rs`; `ApiClient` with the four calls; error enum mapping `401/403/404/429/5xx/network`; `mock/` serving `GET /status`, `GET /network`, `GET /network/{id}`, `GET /network/{id}/member`, `POST /network/{id}/member/{node}` with fixtures and `X-Mock-Fault`.

**Acceptance**
- `cargo test` green, covering each method's success path and every error class against `wiremock`.
- `cargo run -p mock` then `curl localhost:9000/network` returns a bare array of three networks; `.../member` returns 12 members for "Home lab".
- `POST` with `{"config":{"authorized":true}}` flips the flag and leaves name/IPs intact; `X-Mock-Fault: 403` returns 403 for one request only.
- Model tests deserialize the spec's own examples, including `null` fields and unknown keys.

### M2 — Secrets and first run

`secret.rs` over `oo7`; token dialog with *Test token* → `GET /status`; keyring-missing/locked status page; menu actions *Replace token…* / *Remove token*; config file.

**Acceptance**
- AC1, AC2, AC3, AC13, AC14 of the PRD pass by hand against the mock.
- `secret-tool search application zerotier-manager` shows exactly one item after storing, none after removing.
- `~/.config/zerotier-manager/config.toml` never contains the token (grep in the test checklist).
- With `gnome-keyring` stopped, launch shows the install/unlock page and no network list.

### M3 — Browser UI

`Adw.NavigationSplitView` with the network sidebar and member content; row widget; `Gtk.FilterListModel`/`SortListModel`; search entry; loading/empty/error status pages; window size persistence.

**Acceptance**
- AC4–AC8 pass by hand against the mock's three seeded networks.
- The empty network renders the status page, not an error.
- Sorting is authorized-first, then last-seen, then name — verified with a fixture whose orders disagree.
- Keyboard navigation reaches every row and the search entry.

### M4 — Toggle, failures, packaging

Pessimistic switch commit and per-status presentation; toasts; the `401` banner; `install.sh`/`uninstall.sh`; `.desktop` + icon; `GApplication` single instance; i18n scaffolding; accessibility pass.

**Acceptance**
- AC9–AC12, AC15, AC16 pass by hand; every row of the PRD's failure table is reproduced via `X-Mock-Fault`.
- A `200` whose body reports the opposite `authorized` shows the server value plus the "not applied" toast.
- `install.sh` then `uninstall.sh` leaves no file behind and `gio launch` resolves the desktop entry.
- Second launch raises the existing window; no second process persists.

## 4. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| List endpoints have no schema; field names guessed | Wrong/blank rows | Capture one real response per endpoint, assert it against the models, keep `#[serde(default)]` everywhere; the mock mirrors the captured shape |
| Secret Service unavailable or locked | App unusable | Blocking status page with the exact `dnf install`/unlock instruction and Retry; never a plaintext fallback |
| `403` is ambiguous (no read vs no write) | Misleading message | Classify per call site; the message names the missing authorize permission |
| `GET /network/{id}/member` is unpaginated | Huge networks slow or memory-heavy | `Gtk.ListView` virtualisation for the UI; document the response-size ceiling; no workaround exists in the API |
| Rust/MSRV mismatch (gtk4 needs 1.92, oo7 1.95) | Build fails on older toolchains | Toolchain pinned in the plan's README; Fedora 45 ships 1.100 |
| Tokio swallowed by the GTK main loop | Frozen UI or panics | One hand-off pattern only: spawn on the runtime, deliver over `async-channel`, consume in `spawn_future_local`; no GTK type crosses a thread |
| `ZEROTIER_API_BASE_URL` used to exfiltrate the token | Token theft | Accept only `https://` or loopback `http://127.0.0.1[:port]` |
| `authorized:false` mistaken for removal | User believes access is revoked vs. removed | Wording is *Not authorized*; the switch is never labelled "remove" |

## 5. Test strategy

- **Unit:** status→error mapping, base-URL validation, config round-trip, model deserialization from the spec's examples.
- **`wiremock`:** one test per call per outcome; assert the `POST` body carries only `config.authorized` (merge semantics are the server's, not ours).
- **Mock server:** manual UI runs and scripted `curl` checks; not part of `cargo test`.
- **No GTK-level tests.** The PRD's acceptance criteria are the manual checklist, executed against `zt-mock` with `X-Mock-Fault`.
- **No live ZeroTier calls in any automated test.**

## 6. Development loop

```
cargo run -p zt-mock &                      # 127.0.0.1:9000
ZEROTIER_API_BASE_URL=http://127.0.0.1:9000 cargo run -p zerotier-manager
```

Build prerequisites: `gtk4-devel`, `libadwaita-devel`, `pkgconf`. Runtime: `gtk4`, `libadwaita`, `gnome-keyring`.

## 7. Outcome (0.1.2)

All four milestones shipped. Where the build diverged from the plan:

| Planned | Built | Why |
|---|---|---|
| one binary | `gui` cargo feature | lets `cargo test` run without GTK development files |
| `chrono` | a 12-line `relative_time` helper | one fewer dependency, covered by a test |
| search entry in the headerbar | `Gtk.SearchBar` behind a toggle button | stable binding, same behaviour |
| config unused | `last_network_id` restores the last network | the field already existed |

An **Android client** was added after the map closed
([ADR 0003](../adr/0003-android-is-a-separate-kotlin-client.md)): same API rules,
Kotlin UI, no shared Rust core. Its acceptance is the same checklist as §10 of the
PRD, exercised on device.
