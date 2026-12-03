# Decide delivery and run shape

Type: grilling
Status: resolved
Blocked by: —

## Question

How is the app built, installed and launched, and what may it depend on at run time?

Settle: `cargo build --release` by hand versus a small install script versus `cargo install`; a `.desktop` entry and icon under `~/.local/share` versus system-wide; Flatpak (portal indirection for secrets, sandboxing work) versus native; autostart at login; single-instance behaviour; and which dependencies are acceptable to declare.

## Answer

**Native, per-user, no packaging.**

- Build: `cargo build --release`. The plan documents the build deps `gtk4-devel`, `libadwaita-devel`, `pkgconf`.
- Install: `install.sh` copies the binary to `~/.local/bin/zerotier-manager`, the `.desktop` file to `~/.local/share/applications/`, and a scalable icon to `~/.local/share/icons/hicolor/scalable/apps/`, then refreshes the desktop database when `update-desktop-database` exists.
- Uninstall: `uninstall.sh` removes those three and, only when asked, the keyring item (`secret-tool clear application zerotier-manager`).
- Run: launched from the app grid or `zerotier-manager`. **No autostart**, no systemd user unit, no background service.
- **Single instance** via `GApplication`/`GtkApplication` app-id behaviour; a second launch raises the existing window.
- **Not Flatpak, not RPM.** Flatpak would force the secret through the portal and add sandbox configuration for no benefit to a single-user local tool.
- Declared runtime deps: `gtk4`, `libadwaita`, `gnome-keyring` (the last one following from [Decide how the API token is stored and unlocked](03-token-storage-policy.md)).
