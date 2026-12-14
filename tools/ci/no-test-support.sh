#!/bin/sh
# no-test-support.sh ARTIFACT...: fail if any release artifact carries teams-cli's
# test-support code: the integration flows' mock-services route, whose environment
# names (OST_MOCK_SERVICES, OST_MOCK_SERVICES_CA) are compiled only into test-support
# builds (docs/testing/coverage.md, "Integration coverage").
#
# Each artifact is unpacked first (a package's payload is compressed, so its
# file as such would never show the names) and every file in it scanned:
#   *.deb (dpkg-deb -x), *.rpm (rpm2cpio | cpio), *.AppImage (--appimage-extract),
#   *.tar.gz / *.tar.xz / *.tar.zst / *.tar (tar -x), *.flatpak (its OSTree
#   commit checked out with ostree), a directory (as is), or any other file
#   (scanned as is, e.g. a binary).
# Exit 0: none of them has the names; 1: one does (named on stderr); 2: an
# artifact couldn't be read.
set -eu

[ $# -ge 1 ] || { echo "usage: $0 ARTIFACT..." >&2; exit 2; }

found=0
for a in "$@"; do
  [ -e "$a" ] || { echo "no-test-support: $a: not found" >&2; exit 2; }
  work=$(mktemp -d)
  case "$a" in
    *.deb) dpkg-deb -x "$a" "$work/x" ;;
    *.rpm) mkdir "$work/x" && (cd "$work/x" && rpm2cpio "$(realpath "$a")" | cpio -idm --quiet) ;;
    *.AppImage)
      cp "$a" "$work/app" && chmod 755 "$work/app"
      (cd "$work" && ./app --appimage-extract >/dev/null) && mv "$work/squashfs-root" "$work/x" ;;
    *.tar|*.tar.gz|*.tgz|*.tar.xz|*.tar.zst)
      mkdir "$work/x" && tar -xf "$a" -C "$work/x" ;;
    *.flatpak)
      ostree init --repo="$work/repo" --mode=archive-z2 >/dev/null
      flatpak build-import-bundle --no-update-summary "$work/repo" "$a" >/dev/null
      ref=$(ostree refs --repo="$work/repo" | head -n 1)
      ostree checkout --repo="$work/repo" -U "$ref" "$work/x" ;;
    *) if [ -d "$a" ]; then ln -s "$(realpath "$a")" "$work/x"; else mkdir "$work/x" && cp "$a" "$work/x/"; fi ;;
  esac
  hits=$(grep -rlaE 'OST_MOCK_SERVICES(_CA)?' "$work/x/" || true)
  if [ -n "$hits" ]; then
    echo "::error::$a carries test-support code (OST_MOCK_SERVICES):" >&2
    printf '%s\n' "$hits" | sed "s|^$work/x/|  |" >&2
    found=1
  else
    echo "no-test-support: $a: clean ($(find -L "$work/x/" -type f | wc -l) files scanned)"
  fi
  rm -rf "$work"
done
exit $found
