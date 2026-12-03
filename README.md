# zerotier-manager

A small GNOME app (Rust, GTK4 + libadwaita) that lists your ZeroTier networks, lists a network's members, and flips one member's `authorized` flag on and off.

**Status: implemented.** 43 tests, `cargo clippy` clean. One write call to the API, no background service, no tray.

## Build

```sh
sudo dnf install gtk4-devel libadwaita-devel pkgconf   # build
# runtime: any Secret Service provider, e.g. gnome-keyring
cargo build --release --features gui
```

The GUI lives behind the `gui` feature so the API, secret and config layers build and test without GTK.

## Install

```sh
./install.sh               # binary, .desktop and icon into ~/.local
./uninstall.sh             # remove them
./uninstall.sh --purge-token   # also delete the keyring item
```

The ZeroTier mark is a trademark of ZeroTier, Inc.; this app is unofficial. See
[`docs/resources/icons/README.md`](docs/resources/icons/README.md) for provenance and variants.

Then launch **ZeroTier Manager** from the app grid. First run asks for an API token, proves it with `GET /network`, and only then stores it in the login keyring.

## Run

```sh
cargo run --features gui -p zerotier-manager
```

`ZEROTIER_API_BASE_URL` points the app at another endpoint. It accepts `https://` or a loopback `http://` only, so the override cannot be used to send the token somewhere remote in plaintext.

## Develop against the mock API

No ZeroTier account or real token needed.

```sh
cargo run -p zt-mock &                      # http://127.0.0.1:9000
ZEROTIER_API_BASE_URL=http://127.0.0.1:9000 cargo run --features gui -p zerotier-manager
```

- Any non-empty token works; the literal `invalid` returns `401`.
- `X-Mock-Fault: 401|403|404|429|500` on a request reproduces each failure class.
- Three seeded networks: "Home lab" (12 members, 9 authorized), "Guest wifi" (4), "Empty net" (0).
- `POST /__mock__/reset` restores the fixtures.

## Android

A Kotlin + Compose app with the same behaviour lives in [`android/`](android/README.md)
(collapsible network sidebar, member list, pessimistic toggle, Keystore-backed token).
Build it with `cd android && ./build.sh` (toolchain in `/opt`, see that README).

## Test

```sh
cargo test --workspace                            # API, models, config, secrets, mock
cargo test -p zerotier-manager --features gui     # + UI helpers
cargo clippy --workspace --features gui --all-targets
```

`wiremock` covers every status-code path of the client; `app/tests/against_mock.rs` drives the real client against the mock server over TCP.

## Layout

```
app/src/api.rs        ApiClient: list_networks, list_members, set_authorized, validate_token
app/src/models.rs     hand-derived wire models (the spec declares no list schemas)
app/src/secret.rs     Token (zeroizing, redacting) + SecretStore over oo7
app/src/config.rs     TOML: window size, last network. Never the token.
app/src/ui/           NavigationSplitView, member ListView, token dialog, status pages
mock/                 axum mock of the four endpoints the app uses
android/              Kotlin + Compose app (APK), Quantum icon
data/                 .desktop entry and app icon (SVG + 48–512px PNG)
docs/resources/icons/ ZeroTier brand icon zips and provenance
```

## Docs

- [`docs/prd/0001-member-authorization-toggle.md`](docs/prd/0001-member-authorization-toggle.md)
- [`docs/plans/0001-member-authorization-toggle.md`](docs/plans/0001-member-authorization-toggle.md)
- [`docs/adr/`](docs/adr/README.md) — token storage, toggle commit model
- [`docs/api/zerotier-api-spec-v1.json`](docs/api/zerotier-api-spec-v1.json)
- [`.scratch/member-authz-toggle/map.md`](.scratch/member-authz-toggle/map.md) — the decision map behind the design
