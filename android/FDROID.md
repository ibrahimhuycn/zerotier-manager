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

## Fastlane state

Complete for the minimum: `title.txt`, `short_description.txt` (40 chars),
`full_description.txt` (single-line basic HTML, ~1 kB), `images/icon.png`
(512×512), `images/featureGraphic.png` (1024×500), and
`changelogs/<versionCode>.txt`. **Phone screenshots are still missing** —
`FLAG_SECURE` blocks capture, so they need a debug build with the flag disabled.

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

## Trademark permission email

Send to `pr@zerotier.com` (address from the media kit). Kept here so the thread
and the tracking issue can point at it.

```text
Subject: Permission request — unofficial GPL-3.0 client using the ZeroTier mark

Hello,

I maintain an unofficial, free-software client called "ZeroTier Manager"
(GPL-3.0-or-later) for the ZeroTier Central API: it lists networks and members
and toggles one member's "authorized" flag. GNOME desktop (GTK4) and Android
(Compose, minSdk 26).

  https://github.com/ibrahimhuycn/zerotier-manager

Your media kit publishes the logo assets, but I could not find any usage terms
or brand guidelines document, so I would rather ask than assume. Specifically:

1. May I use the Quantum-branded icon as the Android launcher icon, and the
   Gold icon for the desktop app?
2. May the app be called "ZeroTier Manager"? The About screen and store
   description already state: "Unofficial client. Not affiliated with,
   endorsed by, or sponsored by ZeroTier, Inc. ZeroTier and the ZeroTier logo
   are trademarks of ZeroTier, Inc."
3. Is there a brand-guidelines or trademark policy document you can point me
   to? The media kit page mentions "brand guidelines" but does not link one.
4. Any required disclaimer wording or placement you would prefer?

Distribution is GitHub releases (source + signed APK), with submission planned
to F-Droid (their policy requires trademark permission) and IzzyOnDroid. If you
would prefer a neutral name and icon, I will change both — it is a small edit,
not an argument.

Thank you,
Ibrahim Hussain
```

## Ready-to-paste RFP text

Open <https://gitlab.com/fdroid/rfp/-/issues/new> and paste the body below.
(An MR to `fdroiddata` with the drafted recipe is the other route; the RFP gives
you the automated review first.)

Verified before filling the boxes: the package is not in the F-Droid index
(`/api/v1/packages/…` → 404), not in `fdroiddata`, and no RFP issue exists.

The issue body lives in **[`RFP.md`](RFP.md)** — open it, copy the whole file, paste
into the issue. It is a plain file rather than a block in this document so that
copying from a rendered viewer cannot mangle it (the YAML block inside would
otherwise close the enclosing fence).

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
