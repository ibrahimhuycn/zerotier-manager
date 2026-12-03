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

The app needs an account on **ZeroTier Central** (`api.zerotier.com`), a
proprietary hosted service, so it should be submitted with the `NonFreeNet`
antifeature — F-Droid allows this when declared.

Worth stating precisely, because reviewers know the difference: ZeroTier's client
and controller are open source (MPL-2.0), with a `nonfree/` directory under a
source-available licence, and you can run your own controller plus your own
planet/moon roots. That self-hosted controller exposes a *different* API —
`/controller/network/...` authenticated with `X-ZT1-Auth`, and `authorized` at the
top level of a member rather than under `config` — which this client does not
speak. So `NonFreeNet` is accurate today, and supporting the controller API would
remove both the dependency and the antifeature.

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

Open <https://gitlab.com/fdroid/rfp/-/issues/new> and paste the body below.
(An MR to `fdroiddata` with the drafted recipe is the other route; the RFP gives
you the automated review first.)

Verified before filling the boxes: the package is not in the F-Droid index
(`/api/v1/packages/…` → 404), not in `fdroiddata`, and no RFP issue exists.

```markdown
* [x] The app complies with the [inclusion criteria](https://f-droid.org/docs/Inclusion_Policy/?title=Inclusion_Policy).
* [x] The app is not already [listed](https://gitlab.com/search?scope=issues&group_id=28397) in the repo or issue tracker.
* [x] The app has not already [been requested](https://gitlab.com/search?scope=issues&project_id=2167965)
* [x] The upstream app source code repo contains the app metadata _(summary/description/images/changelog/etc)_ in a [Fastlane](https://gitlab.com/snippets/1895688) or [Triple-T](https://gitlab.com/snippets/1901490) folder structure
* [x] The original app author has been notified, and does not oppose the inclusion.
* [ ] Optionally [donated](https://f-droid.org/donate/) to support the maintenance of this app in F-Droid.

#### APPLICATION ID: mv.nis.zerotier.manager

```yaml
Categories:
 - Connectivity
License: GPL-3.0-or-later

AuthorName: Ibrahim Hussain
AuthorWebSite: https://github.com/ibrahimhuycn

WebSite: https://github.com/ibrahimhuycn/zerotier-manager
SourceCode: https://github.com/ibrahimhuycn/zerotier-manager
IssueTracker: https://github.com/ibrahimhuycn/zerotier-manager/issues

AutoName: ZeroTier Manager

RepoType: git
Repo: https://github.com/ibrahimhuycn/zerotier-manager.git
```

Why do you want this app added to F-Droid:

> F-Droid has no client for ZeroTier network administration. The official
> ZeroTier app is not here, and flipping a member's authorization from a phone
> otherwise means the proprietary web console. This app does exactly one job with
> one API call, has no trackers, no proprietary dependencies and no Play Services,
> and is small enough to audit in an afternoon.

Summary:

> Toggle a ZeroTier member's authorization

Description:

> Unofficial client for the ZeroTier Central API. It lists the networks an API
> token can see, lists a network's members, and flips one member's "authorized"
> flag on or off.
>
> * Collapsible network sidebar with authorized/total counts
> * Member list with node ID, IP assignments, client version and last seen
> * Copy any IP address with one tap
> * Sort by name, IP address or last seen; search by name or node ID
> * The switch only moves after the server confirms the change
>
> The API token is proven with GET /network before being stored, then sealed by
> the Android Keystore. The UI sits behind the device's fingerprint or screen
> lock on launch and whenever the app leaves the foreground, and FLAG_SECURE
> keeps members out of the task switcher and screenshots.
>
> Requires a ZeroTier account and an API token from ZeroTier Central
> (NonFreeNet). A self-hosted controller exposes a different API and is not
> supported. Not affiliated with, endorsed by, or sponsored by ZeroTier, Inc.
```

### Build notes for the recipe

- The Android app lives in `android/` — the repository also contains a Rust/GTK
  desktop client, so the build entry needs `subdir: android`.
- `gradle: [assembleRelease]`, output
  `app/build/outputs/apk/release/app-release-unsigned.apk`; no signing config is
  committed, so the build is unsigned and F-Droid signs it.
- The Gradle wrapper pins 8.13 and needs JDK 17–21.
- Versions are tagged (`v0.1.3`) and `versionCode`/`versionName` are literals in
  `android/app/build.gradle.kts`, ready for a `sed` in `prebuild`.

## Name and trademark

"ZeroTier" is a trademark of ZeroTier, Inc., and this app is unofficial. F-Droid
review may ask for a name or icon that cannot be mistaken for the official client;
the Android build already uses the distinct "Quantum" mark, and the description
states the non-affiliation. If asked, a rename such as "ZT Members" is a two-line
change (`applicationId`, `strings.xml`) plus the metadata in this directory.
