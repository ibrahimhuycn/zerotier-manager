#!/usr/bin/env bash
# Build and install ZeroTier Manager for the current user.
set -euo pipefail

cd "$(dirname "$0")"

APP_ID="io.github.ibrahim.ZerotierManager"
PREFIX="${PREFIX:-$HOME/.local}"
ICON_DIR="$PREFIX/share/icons/hicolor"

if ! pkg-config --exists gtk4 libadwaita-1; then
  echo "Missing GTK4/libadwaita development files." >&2
  echo "Install them first: sudo dnf install gtk4-devel libadwaita-devel pkgconf" >&2
  exit 1
fi

if [ "${SKIP_BUILD:-0}" != "1" ]; then
  cargo build --release --features gui -p zerotier-manager
fi

install -Dm755 target/release/zerotier-manager "$PREFIX/bin/zerotier-manager"
# Absolute paths: the graphical session's PATH may not include ~/.local/bin.
mkdir -p "$PREFIX/share/applications"
sed -e "s|^Exec=zerotier-manager$|Exec=$PREFIX/bin/zerotier-manager|" \
    -e "s|^Categories=Network;$|Categories=Network;\nTryExec=$PREFIX/bin/zerotier-manager|" \
    "data/$APP_ID.desktop" > "$PREFIX/share/applications/$APP_ID.desktop"
chmod 644 "$PREFIX/share/applications/$APP_ID.desktop"
install -Dm644 "data/$APP_ID.svg" "$ICON_DIR/scalable/apps/$APP_ID.svg"

for size in 48 64 128 256 512; do
  install -Dm644 "data/icons/${size}.png" "$ICON_DIR/${size}x${size}/apps/$APP_ID.png"
done

command -v update-desktop-database >/dev/null 2>&1 &&
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 &&
  gtk-update-icon-cache -f -t "$ICON_DIR" >/dev/null 2>&1 || true

echo "Installed to $PREFIX/bin/zerotier-manager"

# Any Secret Service implementation will do (gnome-keyring, KWallet's compat
# shim, ...). Probe the interface rather than naming a package.
if command -v gdbus >/dev/null 2>&1 &&
   gdbus introspect --session --dest org.freedesktop.secrets \
     --object-path /org/freedesktop/secrets 2>/dev/null |
     grep -q 'org\.freedesktop\.Secret\.Service'; then
  echo "Secret Service: available"
else
  echo "Secret Service: not found on the session bus."
  echo "  Install one (e.g. sudo dnf install gnome-keyring) and log in again."
fi
