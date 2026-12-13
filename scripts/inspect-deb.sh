#!/usr/bin/env bash
# Inspects a built .deb: metadata, binary, desktop entry, icon and licenses.
# The scripts' first full run is Task 9 (deb) and the first release (AppImage, .app).
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: inspect-deb.sh <deb>" >&2
  exit 1
fi

die() {
  echo "FAIL: $1" >&2
  exit 1
}

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || die "cannot resolve the scripts directory"
deb="$1"
tmp="$(mktemp -d)" || die "cannot create a temp dir"
trap 'rm -rf "$tmp"' EXIT

failures=0
fail() {
  echo "FAIL: $1" >&2
  failures=1
}

package="$(dpkg-deb -f "$deb" Package)" || die "cannot read $deb with dpkg-deb"
[ "$package" = "tallyhour" ] || fail "Package is '$package', expected tallyhour"

depends="$(dpkg-deb -f "$deb" Depends)" || die "cannot read Depends from $deb"
for lib in libayatana-appindicator3-1 libwebkit2gtk-4.1-0; do
  found=0
  while IFS= read -r entry; do
    entry="${entry#"${entry%%[![:space:]]*}"}"
    entry="${entry%%[[:space:]]*}"
    [ "$entry" = "$lib" ] && found=1
  done <<EOF
$(printf '%s\n' "$depends" | tr ',' '\n')
EOF
  [ "$found" -eq 1 ] || fail "Depends lacks $lib"
done

dpkg-deb -x "$deb" "$tmp" || die "cannot extract $deb"

{ [ -f "$tmp/usr/bin/tallyhour" ] && [ -x "$tmp/usr/bin/tallyhour" ]; } || fail "usr/bin/tallyhour is missing or not executable"

shopt -s nullglob
desktops=("$tmp"/usr/share/applications/*.desktop)
if [ "${#desktops[@]}" -ne 1 ]; then
  fail "expected exactly one .desktop file, found ${#desktops[@]}"
else
  for line in Exec=tallyhour Icon=tallyhour StartupWMClass=tallyhour; do
    grep -qxF "$line" "${desktops[0]}" || fail "desktop file lacks $line"
  done
  if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "${desktops[0]}" || fail "desktop-file-validate rejected the desktop file"
  fi
fi

icons=("$tmp"/usr/share/icons/hicolor/*/apps/tallyhour.png)
[ "${#icons[@]}" -ge 1 ] || fail "no usr/share/icons/hicolor/*/apps/tallyhour.png"

"$here/inspect-licenses.sh" "$tmp" || failures=1

if [ "$failures" -ne 0 ]; then
  exit 1
fi
echo "deb OK: $(basename "$deb")"
