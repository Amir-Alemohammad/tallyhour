#!/usr/bin/env bash
# Checks that a package tree carries every license listed in bundle.resources.
# The expected names are the targets in src-tauri/tauri.conf.json (single source).
# Portable to macOS: bash 3.2 and BSD find.
# The scripts' first full run is Task 9 (deb) and the first release (AppImage, .app).
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: inspect-licenses.sh <dir>" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || { echo "FAIL: cannot resolve the repo root" >&2; exit 1; }
dir="$1"

output="$(cd "$root" && node -e 'for (const t of Object.values(require("./src-tauri/tauri.conf.json").bundle.resources)) console.log(t)')" || {
  echo "FAIL: could not read src-tauri/tauri.conf.json" >&2
  exit 1
}

count=0
failures=0
while IFS= read -r target; do
  [ -n "$target" ] || continue
  count=$((count + 1))
  found="$(find "$dir" -path "*/$target" -print | sed -n 1p)" || {
    echo "FAIL: could not search $dir" >&2
    exit 1
  }
  if [ -z "$found" ]; then
    echo "FAIL: missing $target" >&2
    failures=1
  elif [[ "$target" == *-OFL.txt ]] && ! grep -qF "SIL Open Font License" "$found"; then
    echo "FAIL: $target is not the OFL text" >&2
    failures=1
  fi
done <<EOF
$output
EOF

if [ "$count" -eq 0 ]; then
  echo "FAIL: bundle.resources in src-tauri/tauri.conf.json is empty" >&2
  exit 1
fi
if [ "$failures" -ne 0 ]; then
  exit 1
fi
echo "Licenses OK ($count files)"
