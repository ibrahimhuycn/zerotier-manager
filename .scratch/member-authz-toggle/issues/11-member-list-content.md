# Decide the member list's content, ordering and large-network behaviour

Type: grilling
Status: resolved
Blocked by: —

## Question

The member list is the app's main surface. Which fields per row, what ordering, is there search or filtering, which widget, and what does an empty network show?

## Answer

**Widget:** `Gtk.ListView` with a `SignalListItemFactory` over a `Gio.ListStore` — virtualised, so a network with thousands of members stays responsive. Filtering goes through `Gtk.FilterListModel` + `Gtk.CustomFilter`, sorting through `Gtk.SortListModel` + `Gtk.CustomSorter`, so no manual list rebuilding.

**Row** (a custom row widget, not a stock `ActionRow`, because the switch must be disableable independently):

- Title: `name`, falling back to "Unnamed member".
- Subtitle: node ID, then `config.ipAssignments` joined by commas when present.
- Second detail line: "Last seen <relative>" and `clientVersion` when present.
- Trailing: `Gtk.Switch`, right-aligned, with an accessible label "Authorize <name or node ID>".
- No `description` field: it is free text of arbitrary length and does not fit a list row.

**Ordering:** authorized members first, then most recently seen, then name (case-insensitive). Fixed, no user-sortable columns.

**Search:** one `Gtk.SearchEntry` in the content headerbar (wrapped in `Adw.SearchBar`), filtering case-insensitively over name and node ID. No "authorized only" filter in v1 — the ordering already brings authorized members to the top, and a second filter would need its own state model.

**Empty state:** `Adw.StatusPage`, icon `network-offline-symbolic`, title "No members yet", body "A member appears here after its node first contacts the network controller." This is the expected state for a brand-new network, not an error.

**Density:** single-line subtitles only, `Adw.Clamp` maximum width unset (list fills the pane); no grouping of authorized/unauthorized into sections — that would double the model for no gain over ordering.
