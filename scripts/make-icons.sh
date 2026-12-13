#!/usr/bin/env bash
# Regenerates the bundle icons from src-tauri/icons/app-icon.svg.
# The icon list comes from bundle.icon in src-tauri/tauri.conf.json.
set -euo pipefail

if [ "$#" -ne 0 ]; then
  echo "usage: make-icons.sh" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pnpm tauri icon src-tauri/icons/app-icon.svg -o "$tmp" >/dev/null

mapfile -t icons < <(node -e 'for (const i of require("./src-tauri/tauri.conf.json").bundle.icon) console.log(i)')
if [ "${#icons[@]}" -eq 0 ]; then
  echo "FAIL: bundle.icon in src-tauri/tauri.conf.json is empty" >&2
  exit 1
fi

failures=0
for icon in "${icons[@]}"; do
  name="$(basename "$icon")"
  if [ -f "$tmp/$name" ]; then
    cp "$tmp/$name" "src-tauri/icons/$name"
  else
    echo "FAIL: tauri icon did not produce $name" >&2
    failures=1
  fi
done

if [ "$failures" -ne 0 ]; then
  exit 1
fi
echo "Icons OK"
