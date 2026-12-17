#!/bin/bash
set -euo pipefail

BINDINGS_FILE="$HOME/.config/hypr/bindings.conf"
BIND_LINE='bindd = SUPER, period, Emojix, exec, omarchy-shell shell toggle suman.emojix'

mkdir -p "$(dirname "$BINDINGS_FILE")"
touch "$BINDINGS_FILE"

if grep -qF "suman.emojix" "$BINDINGS_FILE"; then
  echo "Emojix keybinding already present in $BINDINGS_FILE"
  exit 0
fi

printf '\n# Emojix emoji picker\n%s\n' "$BIND_LINE" >> "$BINDINGS_FILE"
echo "Added Super + . binding to $BINDINGS_FILE"
if command -v hyprctl >/dev/null 2>&1; then
  hyprctl reload >/dev/null 2>&1 || true
fi
