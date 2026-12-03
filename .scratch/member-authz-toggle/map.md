# Member authorization toggle (GNOME) — PRD & implementation plan

## Destination

A **PRD** (`docs/prd/`) and an **implementation plan** (`docs/plans/`) for a GNOME app in Rust with gtk4-rs + libadwaita-rs that lists the account's networks, lists a chosen network's members with their details, and flips one member's `authorized` flag on and off — with the API token held securely. Writing those two documents ends this map; building the app does not.

## Notes

- Domain: ZeroTier Central API v1, contract at `docs/api/zerotier-api-spec-v1.json`. Three calls carry the whole app: `GET /network`, `GET /network/{networkID}/member`, `POST /network/{networkID}/member/{memberID}` with `{"config":{"authorized":true|false}}`. `memberID` is the 10-hex node ID. No `PUT`/`PATCH`. `404` means the member record never existed. Deauthorize ≠ remove.
- **`GET /status` answers `200` for an invalid token** (the spec declares no `401` on it), so it proves nothing; only `GET /network` is evidence.
- **The two list endpoints declare no response schema** (`200` with no `content`), so list models are hand-derived. Plan risk.
- Stack fixed by the dev: Rust 1.100; gtk4 0.11.5 (MSRV 1.92; system GTK 4.24.2); libadwaita 0.9.2 (system Adw 1.10.0). Build needs `gtk4-devel` + `libadwaita-devel` + `pkgconf`, none installed yet.
- Skills every session should consult: `grilling`, `domain-modeling`.
- Execution override: the default "decisions only" is lifted **only** for writing the PRD and plan. Building, packaging or shipping the app stays out.
- Testing needs no live account: a mock API (workspace member `mock/`, axum) reproduces the four endpoints and every failure class by header.
- Tracker: local markdown. The repo is a git repository (branch `main`); the map and every ticket are committed.
- Target machine: Fedora 45, GNOME Shell 51.1, Wayland.
- Secret Service **does** answer on this machine's session bus: a probe stored, read back and deleted an item through `oo7`. The `gnome-keyring` RPM is not installed, so the missing-keyring path is code-complete but untested here.

## Decisions so far

- [Decide what the single toggle acts on](issues/01-scope-of-the-toggle.md): a three-step browser — networks, then that network's members with details, then a per-member authorize switch. Nothing pinned in config; two reads, one write per toggle; the missing list schemas make the list models hand-derived.
- [Research: GNOME-native secret storage options for Rust](issues/02-secret-storage-options.md): two viable Secret Service clients — oo7 0.7.3 (MSRV 1.95, portal-capable) and secret-service 6.0.0 (MSRV 1.89) — plus password-derived file encryption. A Secret Service provider answers here, but the `gnome-keyring` RPM is absent — the dependency stands.
- [Decide how the API token is stored and unlocked](issues/03-token-storage-policy.md): Secret Service via `oo7`, one item keyed by `application=zerotier-manager`; `gnome-keyring` declared a runtime dependency; missing/locked keyring is a blocking error, never plaintext; token read per call and zeroized. Threat model excludes an unlocked session.
- [Decide token entry, validation and lifecycle](issues/04-token-provisioning-lifecycle.md): first-run modal with `GET /status` validation before anything is stored; token minted out of band (never via `POST /user/{id}/token`); menu offers replace/remove; mid-session `401` is a persistent banner with a Fix action, `403` is reported as a permission problem; the value is never displayed again.
- [Decide the app surface and interaction](issues/05-app-surface-and-interaction.md): `Adw.NavigationSplitView` — networks in the sidebar (counts, never `onlineMemberCount`), members in the content pane, collapsing to push/pop when narrow; per-surface loading/empty/error states; members re-read on every open, no cache, no polling; wording is Authorized / Not authorized.
- [Decide delivery and run shape](issues/07-delivery-and-run-shape.md): `cargo build --release` plus `install.sh` into `~/.local/bin`, `.desktop` and icon into `~/.local/share`; no Flatpak, RPM or autostart; single instance via `GApplication`.
- [Decide the docs structure and depth](issues/08-docs-structure-and-depth.md): a 12-section PRD ending in testable acceptance criteria, a plan with layout, dependency reasons, four milestones and risks, and two ADRs — token storage, and how a toggle commits.
- [Decide the technical backbone for the plan](issues/09-technical-backbone.md): `tokio` + `reqwest`/rustls on a global runtime, results to the UI over `async_channel` inside `glib::spawn_future_local`; `ApiClient { http, base_url, token_source }` with three calls and an error enum; base URL overridable by `ZEROTIER_API_BASE_URL`; tolerant hand-derived `serde` models; tokenless TOML config; module layout fixed; `wiremock` tests, no GTK tests, no `.blp`.
- [Decide the member list's content, ordering and large-network behaviour](issues/11-member-list-content.md): `Gtk.ListView` + factory over a `Gio.ListStore`, filtered/sorted by `Gtk.FilterListModel`/`SortListModel`; row = name (or "Unnamed member"), node ID + IPs, last seen + client version, trailing switch; order authorized-first, then recently seen, then name; one search entry over name and node ID; empty network gets a status page.
- [Decide the mock API's role and shape](issues/12-mock-api.md): workspace member `mock/` (axum) covering the four calls the app makes, faithful to the spec's quirks (bare arrays, merge-on-POST, 10-hex IDs, ephemeral `lastSeen`), failures injected by `X-Mock-Fault`, three seeded networks, reset endpoint; milestone 1 of the plan, not a prerequisite for the documents.
- [Decide failure and state semantics](issues/06-failure-and-state-semantics.md): pessimistic commit with authoritative render from the returned `Member`; `401` escalates to the token banner, `403`/`404`/`429`/`5xx`/offline are toasts that leave the state at truth, and a failed write never replaces the list.
- [Write the PRD and implementation plan](issues/10-write-prd-and-plan.md): `docs/prd/0001-member-authorization-toggle.md`, `docs/plans/0001-member-authorization-toggle.md`, and ADRs 0001–0002 written and indexed. Every ticket closed; the destination is reached.

## Not yet specified

- Token rotation or expiry reminders.
- Localisation, accessibility audit, app icon and branding.
- Logging beyond the token rules already decided.
- Update mechanism.

## Out of scope

- Building, packaging or shipping the app — the destination is the two documents; the build is a later effort.
- Tray icon, AppIndicator/KStatusNotifierItem, GNOME Shell extension, Quick Settings tile.
- Any member field other than `authorized` being editable (name, IP assignments, tags, capabilities); network CRUD; orgs; invitations; SSO.
- Toolkits other than GTK4/libadwaita; non-Linux platforms.

## Beyond this map

The map closed when the PRD and plan were written. For the record, what happened
afterwards:

- Both clients were implemented and released as 0.1.2 — see the git history.
- One decision here proved wrong in practice: validating a token with
  `GET /status`. The API answers `200` even for a rejected token, so the desktop
  app accepted garbage; validation moved to `GET /network` (PRD §5.1, `4524908`).
- Android was built as a separate Kotlin client rather than a shared Rust core
  (ADR 0003), and its lock is a UI gate rather than an auth-bound key (ADR 0004).
