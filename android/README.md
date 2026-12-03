# ZeroTier Manager — Android

Kotlin + Jetpack Compose + OkHttp. Same behaviour as the desktop app, no shared
Rust code: the API contract is simple enough that duplicating it in ~200 lines of
Kotlin was cheaper than an NDK/UniFFI pipeline.

**0.1.4** — signed APK in the [latest release](https://github.com/ibrahimhuycn/zerotier-manager/releases/latest).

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
- About screen: version, GPL-3.0 licence, source link, and the trademark disclaimer (icon from the ZeroTier media kit).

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

## Lock

The app asks for the device's fingerprint **or** screen lock (`BiometricPrompt`
with `BIOMETRIC_WEAK | DEVICE_CREDENTIAL`) on launch, and locks again whenever it
leaves the foreground — switching apps, going home, swiping the task away, the
screen turning off or the device being locked (`onStop`, plus an
`ACTION_SCREEN_OFF` receiver for the instant case). Cancelling keeps it locked;
**Unlock** retries. On a device with neither a fingerprint nor a screen lock, the lock
screen says so and offers *Continue without lock*.

`FLAG_SECURE` is set on the window: the task switcher shows no thumbnail, and
Android refuses screenshots and screen recording of the app. That also blocks your
own screenshots — drop the flag temporarily if you need to file a bug with one.

This is a gate on the UI, not encryption: the token underneath is still sealed by
the Android Keystore. Binding the key itself to authentication
(`setUserAuthenticationRequired` + a `CryptoObject`) would stop an attacker with
code execution on an unlocked device, at the cost of re-authenticating on every
token read unless the token is cached in memory.

## Release APK

Signing material is generated locally and never committed (`.gitignore`):

| File | Contents |
|---|---|
| `keystore/release.jks` | RSA 4096, alias `zerotier-manager`, 10 000 days |
| `keystore.properties` | store/key password, mode `0600` |

```sh
./build.sh assembleRelease
adb install -r app/build/outputs/apk/release/app-release.apk
```

Back up both files: Android identifies an app by its signing key, so losing them
means uninstalling before any future update can be installed. This is a
self-signed sideloading key, not a Play upload key, and R8 is off — enabling
minification and resource shrinking would cut the 14 MB APK roughly in half.

## F-Droid

Metadata for a submission lives in `fastlane/metadata/android/en-US/`, and the
build recipe plus the caveats are in [`FDROID.md`](FDROID.md).

## License

GNU General Public License, version 3 or later — see [`../LICENSE`](../LICENSE).

## Icon

The launcher icon is the **Quantum** ZeroTier mark, deliberately different from
the official ZeroTier mobile app and from the desktop build's Gold mark. See
`docs/resources/icons/README.md`.
