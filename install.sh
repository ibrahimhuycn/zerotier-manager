#!/usr/bin/env bash
# Build and install ZeroTier Manager for the current user.
set -euo pipefail

cd "$(dirname "$0")"

APP_ID="io.github.ibrahim.ZerotierManager"
PREFIX="${PREFIX:-$HOME/.local}"

if ! pkg-config --exists gtk4 libadwaita-1; then
  echo "Missing GTK4/libadwaita development files." >&2
  echo "Install them first: sudo dnf install gtk4-devel libadwaita-devel pkgconf" >&2
  exit 1
fi

cargo build --release --features gui -p zerotier-manager

install -Dm755 target/release/zerotier-manager "$PREFIX/bin/zerotier-manager"
install -Dm644 "$APP_ID.desktop" "$PREFIX/share/applications/$APP_ID.desktop"
install -Dm644 "$APP_ID.svg" "$PREFIX/share/icons/hicolor/scalable/apps/$APP_ID.svg"

command -v update-desktop-database >/dev/null 2>&1 &&
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 &&
  gtk-update-icon-cache -f -t "$PREFIX/share/icons/hicolor" >/dev/null 2>&1 || true

echo "Installed to $PREFIX/bin/zerotier-manager"
echo "Runtime dependency: gnome-keyring (sudo dnf install gnome-keyring)"
