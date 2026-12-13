#!/usr/bin/env bash
# Extracts an AppImage and checks the licenses inside it.
# NOTE: this executes the given file (--appimage-extract); run it only on images you built.
# The scripts' first full run is Task 9 (deb) and the first release (AppImage, .app).
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: inspect-appimage.sh <AppImage>" >&2
  exit 1
fi

die() {
  echo "FAIL: $1" >&2
  exit 1
}

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || die "cannot resolve the scripts directory"
imagedir="$(cd "$(dirname "$1")" && pwd)" || die "cannot find the directory of $1"
image="$imagedir/$(basename "$1")"
[ -f "$image" ] || die "$image is not a file"
tmp="$(mktemp -d)" || die "cannot create a temp dir"
trap 'rm -rf "$tmp"' EXIT

chmod +x "$image" || die "cannot make $image executable"
(cd "$tmp" && "$image" --appimage-extract >/dev/null) || die "--appimage-extract failed on $image"
"$here/inspect-licenses.sh" "$tmp/squashfs-root"
echo "AppImage OK: $(basename "$image")"
