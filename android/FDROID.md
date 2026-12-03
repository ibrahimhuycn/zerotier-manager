# F-Droid submission

F-Droid does not accept APK uploads: it builds from source on its own server and
signs with its own key. Either file a
[Request For Packaging](https://gitlab.com/fdroid/rfp/-/issues/new) or open a
merge request against [`fdroiddata`](https://gitlab.com/fdroid/fdroiddata) adding
`metadata/mv.nis.zerotier.manager.yml`.

## Prerequisites

- [x] Free licence: GPL-3.0-or-later (`LICENSE`).
- [x] Only free dependencies: AndroidX/Compose (Apache-2.0), OkHttp (Apache-2.0). No Play Services, no trackers, no analytics.
- [x] Metadata in `fastlane/metadata/android/en-US/` (title, descriptions, icon, per-version changelog).
- [x] Version tags (`v0.1.2`), which the recipe uses for updates.
- [ ] **Public source repository** — the repo is currently **private**, and F-Droid only builds publicly available source.
- [ ] Signing change acknowledged: F-Droid's APK is signed with *their* key, so anyone running a locally built APK must uninstall it first.

## Antifeatures

The app requires an account on **ZeroTier Central**, a proprietary service, so it
should be submitted with the `NonFreeNet` antifeature — F-Droid allows this when
declared.

## Draft recipe

```yaml
Categories:
  - Connectivity
License: GPL-3.0-or-later
AuthorName: Ibrahim Hussain
SourceCode: https://github.com/ibrahimhuycn/zerotier-manager
IssueTracker: https://github.com/ibrahimhuycn/zerotier-manager/issues
Changelog: https://github.com/ibrahimhuycn/zerotier-manager/releases
Donate: https://github.com/sponsors/ibrahimhuycn

RepoType: git
Repo: https://github.com/ibrahimhuycn/zerotier-manager.git

Builds:
  - versionName: 0.1.2
    versionCode: 3
    commit: v0.1.2
    subdir: android
    gradle:
      - assembleRelease
    output: app/build/outputs/apk/release/app-release-unsigned.apk
    prebuild:
      - sed -i -e 's/versionCode = .*/versionCode = $$VERCODE$$/' \
               -e 's/versionName = .*/versionName = "$$VERNAME$$"/' app/build.gradle.kts
    ndk: null

AutoUpdateMode: Version
UpdateCheckMode: Tags
CurrentVersion: 0.1.2
CurrentVersionCode: 3
```

Notes for whoever writes the recipe:

- `subdir: android` — the repository also contains the Rust desktop app.
- No signing config is committed, so `assembleRelease` produces
  `app-release-unsigned.apk`; F-Droid signs it.
- `keystore.properties` is gitignored, so the build works without it.
- The Gradle wrapper pins 8.13 and needs JDK 17–21 (F-Droid's server has 21).

## Ready-to-paste RFP text

Open <https://gitlab.com/fdroid/rfp/-/issues/new> and paste:

```markdown
### App details
- **Name**: ZeroTier Manager
- **Package**: mv.nis.zerotier.manager
- **Source**: https://github.com/ibrahimhuycn/zerotier-manager (Android app in `android/`)
- **Licence**: GPL-3.0-or-later
- **Categories**: Connectivity
- **Issue tracker**: https://github.com/ibrahimhuycn/zerotier-manager/issues

### Description
Unofficial client for the ZeroTier Central API. It lists the networks an API
token can see, lists a network's members, and toggles one member's authorization.
The token is proven with GET /network before storage, sealed by the Android
Keystore, and the UI sits behind the device's fingerprint or screen lock.
FLAG_SECURE keeps members out of the task switcher and screenshots.

### Antifeatures
- **NonFreeNet**: requires a ZeroTier Central account and an API token.

### Build
Gradle (wrapper 8.13, JDK 21), `subdir: android`, `assembleRelease`, output
`app/build/outputs/apk/release/app-release-unsigned.apk`. No signing config is
committed, so the release build is unsigned and F-Droid can sign it. Versions are
tagged (`v0.1.3`) and the recipe can sed `versionCode`/`versionName`.

### Notes
- No proprietary dependencies, no trackers, no Play Services, no analytics.
- The repository also contains a Rust/GTK desktop client; only `android/` is needed.
- Trademark: "ZeroTier" is a trademark of ZeroTier, Inc. The app is unofficial,
  says so in its About screen, and uses the distinct "Quantum" ZeroTier mark.
```

## Name and trademark

"ZeroTier" is a trademark of ZeroTier, Inc., and this app is unofficial. F-Droid
review may ask for a name or icon that cannot be mistaken for the official client;
the Android build already uses the distinct "Quantum" mark, and the description
states the non-affiliation. If asked, a rename such as "ZT Members" is a two-line
change (`applicationId`, `strings.xml`) plus the metadata in this directory.
