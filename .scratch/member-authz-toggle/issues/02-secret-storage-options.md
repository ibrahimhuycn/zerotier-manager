# Research: GNOME-native secret storage options for Rust

Type: research
Status: resolved
Blocked by: —

## Question

Which mechanisms can hold a 32+ character ZeroTier API token on Fedora/GNOME from Rust, how do they behave at session start (unlock prompts, locked collections), and what does each require to build and run?

## Answer

**Three families, all viable; they differ in who owns the encryption key.**

1. **Secret Service via `oo7` 0.7.3** (crates.io `oo7`, repo `linux-credentials/oo7`, MIT). MSRV **1.95** (have 1.100). Default features `tokio` + `native_crypto`; optional `schema` (typed item schemas via `oo7-macros`), `openssl_crypto`, `tracing`, `unstable`. Talks to the Secret Service directly and can go through the XDG portal (`ashpd`) when sandboxed, so the same code works native and Flatpak. Keyring/collection-level API (`Keyring::Login`) — the highest-level of the three.
2. **Secret Service via `secret-service` 6.0.0** (MSRV 1.89, MIT/Apache-2.0). Lower level: you set item attributes/labels yourself and drive collection **unlock** explicitly. Features `rt-tokio`/`rt-default`, `crypto-rust` (pure) or `crypto-openssl`. More control, more code; pick it only if oo7's abstraction gets in the way.
3. **`libsecret` 0.9.0** — bindings to the C library; needs `libsecret-devel` and gives nothing oo7 lacks. Not recommended.
4. **Password-derived file encryption, no daemon**: `argon2` 0.6 (Argon2id) + `chacha20poly1305` 0.11 (XChaCha20-Poly1305), or `age` 0.13 (passphrase mode, scrypt). Suits a *separate app password*; costs a prompt per unlock and puts nonce/salt/atomic-write correctness on us.

**Behaviour on this target machine.** `gnome-keyring` is **not installed**; `org.freedesktop.secrets` is name-owned by a process that no longer exists and rejects `ListCollections` with `UnknownMethod`; no `/usr/share/dbus-1/services` entry registers the name. So Secret Service is currently unusable here and must be installed and declared a runtime dependency. Once installed, GNOME Keyring's login keyring is unlocked at session start with the login password (PAM); with autologin it stays locked until first use, so a locked-collection path is mandatory, not theoretical. `libsecret` (and `secret-tool`) is already installed, which is *not* the daemon.

**Build-side facts.** gtk4 0.11.5 (MSRV 1.92) exposes features through `v4_24`; system GTK is 4.24.2, so `gnome_50`/`v4_22`+ compile. libadwaita 0.9.2 exposes features through `v1_10`; system Adw is 1.10.0, so `v1_10` compiles. Neither needs `blueprint-compiler` unless `.blp` files are used. Neither Secret Service crate needs C libraries — both are pure D-Bus (`zbus`), so `gtk4-devel` + `libadwaita-devel` + `pkgconf` are the only build deps.

**Consequence for the token decision.** Secret Service is the best practice *when a keyring daemon is present*: the token is encrypted at rest with the login keyring, the app never implements crypto, and no extra password is demanded. On this machine that means adding `gnome-keyring` as a dependency. The password-derived file is the honest alternative only if the threat model is "protect from an unlocked session", since it is the only path that works with nothing installed.
