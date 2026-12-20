#!/usr/bin/env bash
# Mounts a .dmg read-only and checks the licenses inside its Tallyhour.app.
# The .dmg is the file people download; Tauri deletes bundle/macos/Tallyhour.app after
# packing it, so the check reads the app from the image itself. macOS only (hdiutil).
# Portable to macOS: bash 3.2.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: inspect-dmg.sh <dmg>" >&2
  exit 1
fi

die() {
  echo "FAIL: $1" >&2
  exit 1
}

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || die "cannot resolve the scripts directory"
[ -f "$1" ] || die "$1 is not a file"
mount="$(mktemp -d)" || die "cannot create a mount point"
trap 'hdiutil detach -quiet "$mount" >/dev/null 2>&1 || true; rmdir "$mount" 2>/dev/null || true' EXIT

hdiutil attach -nobrowse -readonly -noautoopen -mountpoint "$mount" "$1" >/dev/null ||
  die "hdiutil could not mount $1"
[ -d "$mount/Tallyhour.app" ] || die "$1 has no Tallyhour.app"
"$here/inspect-licenses.sh" "$mount/Tallyhour.app"
echo "DMG OK: $(basename "$1")"
