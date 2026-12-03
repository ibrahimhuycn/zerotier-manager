# 0001 — Member authorization toggle

**Status:** accepted · **Stack:** Rust, GTK4 (`gtk4` 0.11) + libadwaita (`libadwaita` 0.9) · **Target:** Linux/GNOME on Wayland

## 1. Problem and context

A ZeroTier network controller decides, per network, whether a member's node may join: one boolean, `config.authorized`, written through `POST /network/{networkID}/member/{memberID}`. It is the single write the app performs, and it is hard to reach: the ZeroTier Central web UI needs a browser, a login and several clicks, while `curl` needs a 32+ character token pasted into a shell history.

The operation is routine for anyone who lets devices on and off a private network: add the laptop before a trip, take it out afterwards. Two facts about the API shape the product:

- **Deauthorize ≠ remove.** `authorized:false` keeps the member record and its history; only `DELETE` removes it. The app never removes members.
- **Members exist only after contact.** A record appears once a node first reaches the controller, so a network's member list can be empty while a device is still trying to join.

This PRD is the destination of the wayfinder map in `.scratch/member-authz-toggle/map.md`; each decision below traces to a resolved ticket.

## 2. Users and jobs

One user: a ZeroTier account owner administering their own networks on a GNOME desktop. Not a multi-tenant administrator, not a help-desk operator acting for others.

Jobs, in the user's words:

1. "Show me my networks and who is allowed on them."
2. "Let this node in, right now" / "Take it out."
3. "Don't make me store an API token in a text file."

## 3. Goals and non-goals

**Goals**

- List the account's networks, then a chosen network's members with enough detail to identify a node.
- Flip one member's `authorized` flag safely, reflecting the server's answer.
- Keep the API token off disk in anything but the login keyring.
- Explain failures in terms of ZeroTier's model (token, permission, member existence).

**Non-goals**

- Editing any other member field (name, description, IP assignments, tags, capabilities).
- Network CRUD, organization and invitation management, SSO configuration.
- Background operation: no tray icon, no autostart, no polling, no notifications.
- Multi-account, multi-token, or team use.

## 4. Scope

In scope: the account's network list, one network's member list, the per-member authorize toggle, token entry/replacement/removal through the Secret Service, and a development-time mock API.

Out of scope items are listed in §11.

## 5. Flows

**5.1 First run.** Launch → no keyring item → modal token dialog. The user pastes a token minted in ZeroTier Central (out of band), presses **Test token**, which proves it with `GET /network` — the authenticated call the app needs anyway. `GET /status` is read only for the account email: it answers `200` even for a token the controller will reject (the spec declares no `401` for it), so it can never be the proof. Failure stays in the dialog with the classified message. Success reports the account email (when the API discloses one) and how many networks the token can read; **Store** writes the keyring item and the dialog closes into the network list. Nothing is stored before validation succeeds, and the dialog cannot be dismissed into the app — a **Quit** button exits instead.

**5.2 Launch with a token.** The token is read from the keyring only when a call needs it; the sidebar loads networks immediately.

**5.3 Open a network.** Selecting a sidebar row loads that network's members, always fresh — no cache, no polling. Rows are disabled until the load completes.

**5.4 Toggle.** The row's switch is disabled, a request is sent, and the row is re-rendered from the response (`authorized` and the `last*Time` fields). Failures are toasts; a `401` escalates to the banner.

**5.5 Replace or remove.** The sidebar menu offers **Replace token…** (same dialog, empty) and **Remove token** (deletes the keyring item, returns to 5.1).

## 6. UX

**Window.** `Adw.ApplicationWindow` holding an `Adw.NavigationSplitView`. App name "ZeroTier Manager", application ID `io.github.ibrahim.ZerotierManager`. Size remembered in config; position not stored (Wayland). Single instance: a second launch raises the existing window.

**Sidebar — networks.** One `Adw.ActionRow` per network: title = network name (fallback: network ID), subtitle = "N of M members authorized". `onlineMemberCount` is **never** displayed: the API spec warns it may be `0` on list endpoints. Headerbar menu: *Replace token…*, *Remove token*, *About*; a refresh action reloads the network list.

**Content — members.** `Gtk.ListView` over a `Gio.ListStore` (virtualised), filtered by `Gtk.FilterListModel` and ordered by `Gtk.SortListModel`. A `Gtk.SearchEntry` in the content headerbar filters case-insensitively over name and node ID.

**Row anatomy.** Title = `name`, fallback "Unnamed member". Meta line = node ID, `clientVersion` and "last seen" when present. IP assignments get their own line, one address at a time, each followed by a copy button that puts that address on the clipboard and confirms with a toast. Trailing `Gtk.Switch` with accessible label "Authorize <name or node ID>". No `description`: arbitrary length, unusable in a row.

**Ordering.** Members are ordered by **name** (case-insensitive) by default; a sort selector in the content header offers **Name**, **IP address** (numeric, members without an address last) and **Last seen** (newest first). Authorization is never a sort key, so toggling it never moves a row. The network sidebar is ordered by name.

**Wording.** *Authorized* / *Not authorized*. Never enabled, active, approved or registered.

**About.** The header menu opens an About dialog with the version, the GPL-3.0 licence, the project and issue URLs, and the disclaimer: unofficial, ZeroTier and its logo are trademarks of ZeroTier, Inc., the icon is taken from their media kit and identifies the service this client talks to.

**States.**

| Surface | Loading | Empty | Error |
|---|---|---|---|
| Networks | status page + spinner | "No networks — this token can't see any" + *Replace token* | status page, message, Retry |
| Members | spinner in content pane | "No members yet — a member appears here after its node first contacts the network controller." | status page, message, Retry |
| Token | — | — | keyring missing/locked: install command + Retry |
| Row | disabled switch | — | toast, switch reverts |

## 7. Security and secret handling

**Threat model.** Defends the token at rest on disk, in backups, and against other unprivileged local users. Does not defend an unlocked, compromised session, root, or a keylogger — the login keyring's own guarantee, inherited.

**Storage.** One Secret Service item through `oo7`, attributes `application=zerotier-manager`, `purpose=zerotier-central-api-token`, `user=<login>`, label "ZeroTier Central API token". A Secret Service provider (`gnome-keyring` on a stock GNOME; KWallet's compat shim also works) is a runtime dependency; a missing or locked keyring is a blocking status page naming the `dnf install gnome-keyring` command, never a plaintext fallback.

**Use.** The token is read immediately before each call, held in a zeroizing wrapper, and dropped when the call completes. It is never cached for the process lifetime.

**Never.** Written to `config.toml`; accepted as a CLI argument; included in a log line, toast, window title, clipboard, or error text; redisplayed after entry.

**Transport.** TLS via `rustls`. `ZEROTIER_API_BASE_URL` exists so the app can be pointed at the mock API; it accepts only `https://` or a loopback `http://127.0.0.1[:port]` base URL, so a hostile environment variable cannot redirect the token to a remote plaintext endpoint.

**Token provenance.** Minted by the user in ZeroTier Central. The app never calls `POST /user/{userID}/token` — that would mint a second, unrecoverable token and require a user ID.

## 8. Failure behaviour

Failures are classified by status code only; the spec declares no error-body schema and no `429`.

| Situation | Presentation | Effect on the switch |
|---|---|---|
| `401` | Persistent banner "Token rejected" + **Fix** (opens token dialog) | Reverts to truth; writes blocked while shown |
| `403` | Toast: "This token can't authorize members on this network (needs the authorize permission)" | Reverts |
| `404` | Toast: "This member no longer exists" + list refresh | Row disappears on refresh |
| `429` | Toast: "Rate limited by ZeroTier — try again in a moment"; no auto-retry | Reverts |
| `5xx` | Toast: "ZeroTier returned an error (500)" | Reverts |
| Offline | Toast: "No connection to ZeroTier" | Reverts, re-enabled |
| `200` with an unexpected `authorized` | Row shows the server's value + toast that the change was not applied | Server value |

A failed **write** never replaces the list; only a failed **list read** shows the error status page.

## 9. Non-functional

- **Startup:** network list visible within 1 s of launch on the reference machine (warm).
- **Idle:** no CPU use, no polling, no timers; network traffic only on launch, on network open, and on toggle.
- **Memory:** under 150 MB resident with a 12-member network open.
- **Accessibility:** every switch has an accessible name; the list is keyboard-navigable; no information conveyed by colour alone.
- **i18n:** all user-visible strings in translatable resources from the first commit, even though only English ships.
- **Robustness:** malformed or absent JSON fields never panic the UI; models tolerate `null` and unknown fields.

## 10. Acceptance criteria

- [ ] **AC1** With no keyring item, launch shows the token dialog and no network list behind it.
- [ ] **AC2** An invalid token fails *Test token*, shows the classified message, and stores nothing — including when `GET /status` answers `200` for it.
- [ ] **AC3** A valid token shows the account email and, on *Store*, survives an app restart without re-entry.
- [ ] **AC4** The sidebar lists the account's networks with "N of M members authorized" and never shows an online count.
- [ ] **AC5** Opening a network lists every member with name, node ID, IP assignments, last seen and client version when available.
- [ ] **AC6** Members sort by name by default; the header offers Name / IP address / Last seen, and toggling authorization does not move the row.
- [ ] **AC7** Search filters by name and node ID, case-insensitively, without a network round-trip.
- [ ] **AC8** A network with no members shows the empty status page, not an error.
- [ ] **AC9** Toggling disables only that row's switch, then renders the server's `authorized` and `lastAuthorizedTime`/`lastDeauthorizedTime`.
- [ ] **AC10** `403` produces the permission toast and leaves the member's state unchanged.
- [ ] **AC11** `404` produces "member no longer exists" and refreshes the list.
- [ ] **AC12** `401` produces the banner, blocks writes, and **Fix** opens the token dialog.
- [ ] **AC13** *Remove token* deletes the keyring item and returns the app to first run.
- [ ] **AC14** A missing keyring shows the install command and a Retry action; no token is ever written to disk.
- [ ] **AC15** A second launch raises the existing window instead of starting a second instance.
- [ ] **AC16** `install.sh` then `uninstall.sh` leaves no binary, desktop entry, icon or keyring item behind.
- [ ] **AC17** Each IP address has a copy button that puts that address on the clipboard and shows a "Copied <address>" toast.
- [ ] **AC18** The Android client satisfies AC1–AC13 (snackbars in place of toasts) and keeps the member list out of the task switcher.
- [ ] **AC19** Both clients have an About page with the version, the GPL-3.0 licence, the source URL and the trademark disclaimer.

## 11. Out of scope

Tray icon, AppIndicator/KStatusNotifierItem, GNOME Shell extension, Quick Settings tile. Member CRUD beyond `authorized` (removal included). Network creation or settings. Organizations, invitations, SSO. Multi-account. Windows, macOS, other toolkits. Packaging as Flatpak or RPM. Autostart and background monitoring. Notifications on state changes made elsewhere.

## 12. Android (0.1.2)

A second client ships the same behaviour in Kotlin + Jetpack Compose — see
[`android/README.md`](../../android/README.md); [ADR 0003](../adr/0003-android-is-a-separate-kotlin-client.md)
records why it does not share the Rust core. Where it necessarily differs:

- **Secret storage**: Android Keystore (AES-256-GCM, ciphertext in private prefs) instead of the Secret Service.
- **UI gate**: fingerprint or screen lock on launch and whenever the app leaves the foreground, plus `FLAG_SECURE` so members never appear in the task switcher or a screenshot ([ADR 0004](../adr/0004-biometric-gate-is-ui-level.md)).
- **Navigation**: `ModalNavigationDrawer` opened from the header, instead of `NavigationSplitView`.
- **Sort control**: a dropdown in the app bar.
- **Failure presentation**: the same classification and wording, shown as snackbars rather than toasts.
- **About**: a screen from the drawer, carrying the same disclaimer and licence links.

Flows (§5), wording (§6), the failure table (§8) and the acceptance criteria (§10)
apply to both clients.

## 13. Open questions

None. Every question that shaped this document is closed on the wayfinder map, each with its answer recorded in its ticket. Anything that resurfaces during implementation becomes a new ticket on a new map, not an assumption here.
