#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Build wlinject. Needs: gcc, pkg-config, libwayland-dev, libxkbcommon-dev, wayland-protocols,
# plasma-wayland-protocols (fake-input.xml is read from the system, not vendored).
# Usage: build.sh [out-dir]   (default ./out)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-$here/out}
mkdir -p "$out/gen"
wp=$(pkg-config --variable=pkgdatadir wayland-protocols)
pp=/usr/share/plasma-wayland-protocols
for x in "$pp/fake-input.xml" "$wp/unstable/xdg-output/xdg-output-unstable-v1.xml" \
         "$here/protocol/wlr-virtual-pointer-unstable-v1.xml" "$here/protocol/virtual-keyboard-unstable-v1.xml"; do
  [ -f "$x" ] || { echo "build.sh: missing $x" >&2; exit 1; }
  b=$(basename "$x" .xml)
  wayland-scanner client-header "$x" "$out/gen/$b-client-protocol.h"
  wayland-scanner private-code "$x" "$out/gen/$b-protocol.c"
done
# shellcheck disable=SC2046 # pkg-config prints several flags, split on purpose
${CC:-cc} -O2 -Wall -Wextra -Werror -std=c11 -I"$out/gen" -o "$out/wlinject" "$here/wlinject.c" "$out"/gen/*-protocol.c \
  $(pkg-config --cflags --libs wayland-client xkbcommon)
echo "$out/wlinject"
