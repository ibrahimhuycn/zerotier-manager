#!/usr/bin/env bash
# Remove the files install.sh placed. Pass --purge-token to also delete the
# keyring item.
set -euo pipefail

APP_ID="io.github.ibrahim.ZerotierManager"
PREFIX="${PREFIX:-$HOME/.local}"
ICON_DIR="$PREFIX/share/icons/hicolor"

rm -f "$PREFIX/bin/zerotier-manager"
rm -f "$PREFIX/share/applications/$APP_ID.desktop"
rm -f "$ICON_DIR/scalable/apps/$APP_ID.svg"
for size in 48 64 128 256 512; do
  rm -f "$ICON_DIR/${size}x${size}/apps/$APP_ID.png"
done

command -v update-desktop-database >/dev/null 2>&1 &&
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 &&
  gtk-update-icon-cache -f -t "$ICON_DIR" >/dev/null 2>&1 || true

if [ "${1:-}" = "--purge-token" ]; then
  if command -v secret-tool >/dev/null 2>&1; then
    secret-tool clear application zerotier-manager purpose zerotier-central-api-token || true
    echo "Keyring token removed."
  else
    echo "secret-tool not found; remove the keyring item manually." >&2
  fi
fi

echo "Uninstalled from $PREFIX"
