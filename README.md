# zerotier-manager

Two clients, one job: list your ZeroTier networks, list a network's members, and flip one member's `authorized` flag on or off.

- **Desktop** — Rust, GTK4 + libadwaita (GNOME)
- **Android** — Kotlin, Jetpack Compose (minSdk 26)

**Status: 0.1.4, released.** 45 Rust tests, `cargo clippy` clean, a signed APK. One write call to the API, no background service, no tray.

## Download

| Platform | Asset | Requirements |
|---|---|---|
| Android | [`zerotier-manager-0.1.4.apk`](https://github.com/ibrahimhuycn/zerotier-manager/releases/latest) | Android 8+ (`adb install -r …`) |
| Desktop | [`zerotier-manager-0.1.4-linux-x86_64.tar.gz`](https://github.com/ibrahimhuycn/zerotier-manager/releases/latest) | GTK 4.24 / libadwaita 1.10, a Secret Service provider |

Both clients speak the **ZeroTier Central** API (`api.zerotier.com`), so they need a ZeroTier account and an API token. ZeroTier's client and controller are open source (MPL-2.0, with a `nonfree/` directory under a source-available licence) and you can run your own controller with your own planet/moon roots — but a self-hosted controller exposes a different local API (`/controller/...` with `X-ZT1-Auth`), which this client does not speak. **Central itself is a proprietary hosted service.**

Desktop tarball:

```sh
tar xzf zerotier-manager-0.1.4-linux-x86_64.tar.gz -C ~/.local
zerotier-manager
```

## Desktop: build

```sh
sudo dnf install gtk4-devel libadwaita-devel pkgconf   # build
# runtime: any Secret Service provider, e.g. gnome-keyring
cargo build --release --features gui
```

The GUI lives behind the `gui` feature so the API, secret and config layers build and test without GTK.

## Desktop: install

```sh
./install.sh                   # binary, .desktop and icon into ~/.local
./uninstall.sh                 # remove them
./uninstall.sh --purge-token   # also delete the keyring item
```

The ZeroTier mark is a trademark of ZeroTier, Inc.; this app is unofficial. See
[`docs/resources/icons/README.md`](docs/resources/icons/README.md) for provenance and variants.

Launch **ZeroTier Manager** from the app grid. First run asks for an API token, proves it with `GET /network`, and only then stores it in the login keyring.

## Desktop: run

```sh
cargo run --features gui -p zerotier-manager
```

`ZEROTIER_API_BASE_URL` points the app at another endpoint. It accepts `https://` or a loopback `http://` only, so the override cannot be used to send the token somewhere remote in plaintext.

## Android

[`android/`](android/README.md) — Kotlin + Compose, `cd android && ./build.sh` (toolchain in `/opt`).

Collapsible network sidebar, member list with per-IP copy buttons, pessimistic toggle, sort by Name / IP address / Last seen. The token is sealed by the Android Keystore, the app asks for fingerprint or screen lock on launch and whenever it leaves the foreground, and `FLAG_SECURE` keeps members out of the task switcher and screenshots.

Its launcher icon is the **Quantum** ZeroTier mark, deliberately distinct from the official ZeroTier mobile app; desktop uses the Gold mark.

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

For the Android emulator: `ZEROTIER_API_BASE_URL=http://10.0.2.2:9000 ./build.sh`.

## Security, on both platforms

- The token is never written to a config file: Secret Service item on desktop, Keystore-sealed ciphertext on Android. Read per call, zeroized on desktop, never logged.
- It is proven with `GET /network` before being stored — `GET /status` answers `200` even for a rejected token, so it proves nothing.
- Android additionally gates the UI behind the device's fingerprint or screen lock, and sets `FLAG_SECURE`.
- Both clients have an **About** page stating the licence and that they are unofficial: ZeroTier and the ZeroTier logo are trademarks of ZeroTier, Inc., and the icon comes from their [media kit](https://www.zerotier.com/media-kit/).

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
android/              Kotlin + Compose app (APK), Quantum icon, Keystore + biometric gate
data/                 .desktop entry and app icon (SVG + 48–512px PNG)
docs/resources/icons/ ZeroTier brand icon zips and provenance
```

## License

GNU General Public License, version 3 or later — see [`LICENSE`](LICENSE). The
Android app is prepared for F-Droid: [`android/FDROID.md`](android/FDROID.md).

## Docs

- [`docs/prd/0001-member-authorization-toggle.md`](docs/prd/0001-member-authorization-toggle.md) — what and for whom
- [`docs/plans/0001-member-authorization-toggle.md`](docs/plans/0001-member-authorization-toggle.md) — how it was built, and where it diverged
- [`docs/adr/`](docs/adr/README.md) — token storage, toggle commit model, Android as a separate client, the biometric gate
- [`docs/api/zerotier-api-spec-v1.json`](docs/api/zerotier-api-spec-v1.json) — the contract, verbatim
- [`.scratch/member-authz-toggle/map.md`](.scratch/member-authz-toggle/map.md) — the decision map behind the design
