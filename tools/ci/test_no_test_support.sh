#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Tests for tools/ci/no-test-support.sh: it passes artifacts without the
# mock-services names and fails the ones with them, packed or not.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
fails=0
expect() { # expect <0|1> <artifact>
  if sh "$here/no-test-support.sh" "$2" >"$t/out" 2>&1; then got=0; else got=$?; fi
  if [ "$got" != "$1" ]; then echo "FAIL: $2 gave $got, expected $1"; cat "$t/out"; fails=1; else echo "ok: $2 -> $got"; fi
}

mkdir -p "$t/clean/usr/bin" "$t/dirty/usr/bin"
printf 'a release binary\0OST_PROFILE\0' >"$t/clean/usr/bin/ost-desktop"
printf 'a test build\0OST_MOCK_SERVICES_CA\0' >"$t/dirty/usr/bin/ost-desktop"
printf 'x\0OST_MOCK_SERVICES\0' >"$t/plain-dirty"

expect 0 "$t/clean/usr/bin/ost-desktop"
expect 1 "$t/dirty/usr/bin/ost-desktop"
expect 1 "$t/plain-dirty"
expect 0 "$t/clean"
expect 1 "$t/dirty"

# An artifact that can't be unpacked is an error (2), never clean.
printf 'not a tarball' >"$t/broken.tar.xz"
expect 2 "$t/broken.tar.xz"
# Given by a relative path, from another directory.
cd "$t"
expect 1 "plain-dirty"
cd - >/dev/null

# Packed: the names are compressed away until the archive is unpacked.
tar -C "$t/clean" -cJf "$t/clean.tar.xz" .
tar -C "$t/dirty" -cJf "$t/dirty.tar.xz" .
expect 0 "$t/clean.tar.xz"
expect 1 "$t/dirty.tar.xz"
if grep -qa OST_MOCK_SERVICES "$t/dirty.tar.xz"; then echo "(the packed name was visible: the test proves less)"; fi

if command -v dpkg-deb >/dev/null; then
  for k in clean dirty; do
    mkdir -p "$t/deb-$k/DEBIAN"
    cp -r "$t/$k/usr" "$t/deb-$k/"
    printf 'Package: ost-check\nVersion: 1\nArchitecture: all\nMaintainer: none <none@example.test>\nDescription: x\n' >"$t/deb-$k/DEBIAN/control"
    dpkg-deb -Zxz --build "$t/deb-$k" "$t/$k.deb" >/dev/null
  done
  expect 0 "$t/clean.deb"
  expect 1 "$t/dirty.deb"
fi

[ "$fails" = 0 ] && echo "no-test-support.sh: all cases pass"
exit $fails
