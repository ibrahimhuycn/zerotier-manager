# 0003 — The Android app is a separate Kotlin client

The Android app restates the API layer in Kotlin (OkHttp + `org.json`) rather than sharing the Rust core through UniFFI/JNI. The whole contract is four endpoints and two JSON shapes; a facade, code generation, a JNI bridge and an NDK toolchain cost more than the ~200 lines of Kotlin it replaces, and the Kotlin client can use the platform's own Keystore, lifecycle and `BiometricPrompt` idioms directly. The shared contract becomes the **mock API plus the PRD's acceptance criteria**, both of which already exist.

**Considered options:** UniFFI + Kotlin Compose (the Mozilla pattern — best if the core were large or likely to grow); hand-written JNI (same result, more unsafe glue); Flutter + `flutter_rust_bridge` (another toolkit and language); Slint/egui in pure Rust (one language, but non-native widgets and weaker platform integration).

**Consequences:** two implementations of the status-code mapping and the token rules, which can drift. Both are exercised against the same mock; a behavioural change must be made twice. If the API surface grows beyond a handful of calls, this decision should be revisited — the cost curve crosses over quickly.
