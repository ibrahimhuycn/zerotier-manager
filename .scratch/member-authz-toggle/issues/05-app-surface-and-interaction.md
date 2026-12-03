# Decide the app surface and interaction

Type: grilling
Status: resolved
Blocked by: 01

## Question

A window-only libadwaita app (no tray) with three surfaces: network list → member list → toggle. What is the navigation shape, what does each surface show, and how does the user move between them?

## Answer

**Navigation: `Adw.NavigationSplitView`.**

- **Sidebar**: the account's networks, one `Adw.ActionRow` each — title = network name, subtitle = "N members" (`authorizedMemberCount` of `totalMemberCount`). **Not** `onlineMemberCount`: the spec warns it may be `0` on list endpoints.
- **Content**: the selected network's member list, with an `Adw.HeaderBar` whose title is the network name and whose subtitle-style caption carries the counts.
- **Collapsed**: at narrow widths the split view collapses to push/pop, so a network opens full-width with a back button — no separate navigation code needed at Adw 1.10.

**Chrome.** The sidebar's headerbar carries the menu: *Replace token…*, *Remove token*, *About*. The content headerbar carries the search entry (see the member-list ticket). App name **ZeroTier Manager**; application ID `io.github.<dev>.ZerotierManager`, finalised in the plan; window title follows the network name, and "ZeroTier Manager" when nothing is selected.

**States, per surface.**

- Before a token exists: the first-run dialog only; no split view behind it.
- Networks loading: `Adw.StatusPage` with a spinner. Empty account: "No networks — this token can't see any" with a *Replace token* action.
- Members loading: spinner in the content pane. Empty network: `Adw.StatusPage` explaining members appear after a node first contacts the controller.
- Error on load: `Adw.StatusPage` with the classified message and a Retry button.

**Freshness.** Members are re-read every time a network is opened; no cross-session or cross-network cache. Networks are re-read on launch and when the sidebar's refresh action is used. No polling, no focus-triggered refresh.

**Wording.** The switch is *Authorized* / *Not authorized*; the app never says enabled, active, or approved.

**Window.** Size remembered in `config.toml`; position not stored (Wayland). Single instance raises the existing window.
