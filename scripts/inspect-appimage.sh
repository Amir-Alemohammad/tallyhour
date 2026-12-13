#!/usr/bin/env bash
# Extracts an AppImage and checks the licenses inside it.
# The scripts' first full run is Task 9 (deb) and the first release (AppImage, .app).
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: inspect-appimage.sh <AppImage>" >&2
  exit 1
fi

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
image="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

chmod +x "$image"
(cd "$tmp" && "$image" --appimage-extract >/dev/null)
"$here/inspect-licenses.sh" "$tmp/squashfs-root"
echo "AppImage OK: $(basename "$image")"
