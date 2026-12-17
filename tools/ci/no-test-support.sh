#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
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
  # (absolute before any cd below)
  abs=$(realpath "$a")
  work=$(mktemp -d)
  # Each unpacking's failure ends the run (exit 2), never a clean verdict.
  unpacked=0
  case "$a" in
    *.deb) dpkg-deb -x "$abs" "$work/x" && unpacked=1 ;;
    *.rpm)
      # (no pipefail in sh: the cpio archive goes through a file)
      mkdir "$work/x" && rpm2cpio "$abs" >"$work/payload.cpio" \
        && (cd "$work/x" && cpio -idm --quiet <"$work/payload.cpio") && unpacked=1 ;;
    *.AppImage)
      cp "$abs" "$work/app" && chmod 755 "$work/app" \
        && (cd "$work" && ./app --appimage-extract >/dev/null) && mv "$work/squashfs-root" "$work/x" && unpacked=1 ;;
    *.tar|*.tar.gz|*.tgz|*.tar.xz|*.tar.zst)
      mkdir "$work/x" && tar -xf "$abs" -C "$work/x" && unpacked=1 ;;
    *.flatpak)
      ostree init --repo="$work/repo" --mode=archive-z2 >/dev/null \
        && flatpak build-import-bundle --no-update-summary "$work/repo" "$abs" >/dev/null \
        && ref=$(ostree refs --repo="$work/repo" | head -n 1) && [ -n "$ref" ] \
        && ostree checkout --repo="$work/repo" -U "$ref" "$work/x" && unpacked=1 ;;
    *) if [ -d "$abs" ]; then ln -s "$abs" "$work/x"; else mkdir "$work/x" && cp "$abs" "$work/x/"; fi && unpacked=1 ;;
  esac
  files=$(find -L "$work/x/" -type f 2>/dev/null | wc -l)
  if [ "$unpacked" != 1 ] || [ "$files" = 0 ]; then
    echo "no-test-support: $a: couldn't be unpacked (or held no files)" >&2
    rm -rf "$work"; exit 2
  fi
  hits=$(grep -rlaE 'OST_MOCK_SERVICES(_CA)?' "$work/x/" || true)
  if [ -n "$hits" ]; then
    echo "::error::$a carries test-support code (OST_MOCK_SERVICES):" >&2
    printf '%s\n' "$hits" | sed "s|^$work/x/|  |" >&2
    found=1
  else
    echo "no-test-support: $a: clean ($files files scanned)"
  fi
  rm -rf "$work"
done
exit $found
