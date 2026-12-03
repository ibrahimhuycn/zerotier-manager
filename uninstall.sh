#!/usr/bin/env bash
# Remove the files install.sh placed. Pass --purge-token to also delete the
# keyring item (asks nothing else).
set -euo pipefail

APP_ID="io.github.ibrahim.ZerotierManager"
PREFIX="${PREFIX:-$HOME/.local}"

rm -f "$PREFIX/bin/zerotier-manager"
rm -f "$PREFIX/share/applications/$APP_ID.desktop"
rm -f "$PREFIX/share/icons/hicolor/scalable/apps/$APP_ID.svg"

command -v update-desktop-database >/dev/null 2>&1 &&
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true

if [ "${1:-}" = "--purge-token" ]; then
  if command -v secret-tool >/dev/null 2>&1; then
    secret-tool clear application zerotier-manager purpose zerotier-central-api-token || true
    echo "Keyring token removed."
  else
    echo "secret-tool not found; remove the keyring item manually." >&2
  fi
fi

echo "Uninstalled from $PREFIX"
