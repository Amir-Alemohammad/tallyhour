#!/usr/bin/env bash
# Regenerates the bundle icons from src-tauri/icons/app-icon.svg.
# The icon list comes from bundle.icon in src-tauri/tauri.conf.json.
set -euo pipefail

if [ "$#" -ne 0 ]; then
  echo "usage: make-icons.sh" >&2
  exit 1
fi

die() {
  echo "FAIL: $1" >&2
  exit 1
}

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || die "cannot resolve the repo root"
cd "$root" || die "cannot enter $root"

tmp="$(mktemp -d)" || die "cannot create a temp dir"
trap 'rm -rf "$tmp"' EXIT

pnpm tauri icon src-tauri/icons/app-icon.svg -o "$tmp" >/dev/null || die "pnpm tauri icon failed"

icon_list="$(node -e 'for (const i of require("./src-tauri/tauri.conf.json").bundle.icon) console.log(i)')" || {
  echo "FAIL: could not read src-tauri/tauri.conf.json" >&2
  exit 1
}
if [ -z "$icon_list" ]; then
  echo "FAIL: bundle.icon in src-tauri/tauri.conf.json is empty" >&2
  exit 1
fi

failures=0
while IFS= read -r icon; do
  name="$(basename "$icon")"
  if [ -f "$tmp/$name" ]; then
    cp "$tmp/$name" "src-tauri/icons/$name" || die "cannot copy $name into src-tauri/icons"
  else
    echo "FAIL: tauri icon did not produce $name" >&2
    failures=1
  fi
done <<EOF
$icon_list
EOF

if [ "$failures" -ne 0 ]; then
  exit 1
fi
echo "Icons OK"
