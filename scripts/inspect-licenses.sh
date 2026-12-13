#!/usr/bin/env bash
# Checks that a package tree carries every license listed in bundle.resources.
# The expected names are the targets in src-tauri/tauri.conf.json (single source).
# The scripts' first full run is Task 9 (deb) and the first release (AppImage, .app).
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: inspect-licenses.sh <dir>" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dir="$1"

mapfile -t targets < <(cd "$root" && node -e 'for (const t of Object.values(require("./src-tauri/tauri.conf.json").bundle.resources)) console.log(t)')
if [ "${#targets[@]}" -eq 0 ]; then
  echo "FAIL: bundle.resources in src-tauri/tauri.conf.json is empty" >&2
  exit 1
fi

failures=0
for target in "${targets[@]}"; do
  found="$(find "$dir" -path "*/$target" -print -quit)"
  if [ -z "$found" ]; then
    echo "FAIL: missing $target" >&2
    failures=1
  elif [[ "$target" == *-OFL.txt ]] && ! grep -q "SIL Open Font License" "$found"; then
    echo "FAIL: $target is not the OFL text" >&2
    failures=1
  fi
done

if [ "$failures" -ne 0 ]; then
  exit 1
fi
echo "Licenses OK (${#targets[@]} files)"
