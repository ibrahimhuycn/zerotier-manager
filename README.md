# zerotier-manager

A small GNOME desktop app (Rust, GTK4 + libadwaita) that lists your ZeroTier networks, lists a network's members, and flips one member's `authorized` flag on and off.

**Status: planned.** No application code exists yet. The PRD and implementation plan are written; building is a separate effort.

## Documents

| Path | What it is |
|---|---|
| [`docs/prd/0001-member-authorization-toggle.md`](docs/prd/0001-member-authorization-toggle.md) | The PRD: problem, users, scope, flows, UX, security, failures, acceptance criteria |
| [`docs/plans/0001-member-authorization-toggle.md`](docs/plans/0001-member-authorization-toggle.md) | Implementation plan: workspace layout, dependencies, four milestones, risks |
| [`docs/adr/`](docs/adr/README.md) | Two decisions recorded: token storage, toggle commit model |
| [`docs/api/zerotier-api-spec-v1.json`](docs/api/zerotier-api-spec-v1.json) | ZeroTier Central API v1 OpenAPI spec, verbatim |
| [`.scratch/member-authz-toggle/map.md`](.scratch/member-authz-toggle/map.md) | The wayfinder map the documents came from, with every decision ticket |
| [`GLOSSARY.md`](GLOSSARY.md) | The project's vocabulary |

## Stack

- Rust 1.100, `gtk4` 0.11 (GTK 4.24), `libadwaita` 0.9 (Adw 1.10)
- `tokio` + `reqwest` (rustls) behind a `glib` main-loop hand-off
- Secret storage: Secret Service via `oo7`; `gnome-keyring` is a runtime dependency
- Target: Fedora 45 / GNOME Shell 51 / Wayland
- Build deps: `gtk4-devel`, `libadwaita-devel`, `pkgconf`
