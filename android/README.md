# ZeroTier Manager — Android

Kotlin + Jetpack Compose + OkHttp. Same behaviour as the desktop app, no shared
Rust code: the API contract is simple enough that duplicating it in ~200 lines of
Kotlin was cheaper than an NDK/UniFFI pipeline.

## What it does

- First run asks for an API token, proves it with `GET /network` (`GET /status`
  answers `200` even for a rejected token, so it proves nothing), then stores it
  sealed by the **Android Keystore** (AES-256-GCM; ciphertext in private prefs).
- Collapsible sidebar (`ModalNavigationDrawer`) listing networks with
  "N of M authorized"; tap one to load its members.
- Member rows: name, node ID, client version, last seen, each IP with a copy
  button, and the authorize switch.
- The switch commits only after the `200` and renders the server's copy; `401`
  raises a banner with **Fix**, `403`/`404`/`429`/`5xx`/offline are snackbars,
  `404` also refreshes the list.
- Sort: Name (default), IP address, Last seen. Authorization is never a sort
  key, so toggling never moves a row.
- Search over name and node ID.

## Build

The toolchain is installed system-wide, not in a home directory:

| Tool | Location |
|---|---|
| JDK 21 (Temurin) | `/opt/jdk-21` — Fedora 45 packages only JDK 25 |
| Android SDK (platform 35, build-tools 35.0.0) | `/opt/android-sdk` |
| Gradle 8.13 | fetched and pinned by `gradle/wrapper` |

`build.sh` sets `JAVA_HOME`/`ANDROID_HOME` for you:

```sh
cd android
./build.sh                                  # assembleDebug
./build.sh installDebug                     # to a connected device
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Point it at the mock (the emulator reaches the host at `10.0.2.2`):

```sh
cargo run -p zt-mock &                     # from the repo root
ZEROTIER_API_BASE_URL=http://10.0.2.2:9000 ./build.sh
```

Only `https` and plaintext loopback (`10.0.2.2`, `127.0.0.1`, `localhost`) are
accepted; `res/xml/network_security_config.xml` allows cleartext for exactly
those hosts and nothing else.

## Icon

The launcher icon is the **Quantum** ZeroTier mark, deliberately different from
the official ZeroTier mobile app and from the desktop build's Gold mark. See
`docs/resources/icons/README.md`.
