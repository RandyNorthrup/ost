#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Unpack an AppImage's files without running it:
#
#   sh desktop/packaging/appimage-extract.sh <file.AppImage> <out dir>
#
# An AppImage (type 2) is the AppImage runtime, an ELF program, followed by
# a SquashFS image of the app's files. --appimage-extract runs that runtime
# to unpack them; here unsquashfs reads the image at its offset instead,
# found as the runtime itself finds it (where the ELF's section headers
# end), so nothing from the file is executed (Q25, TASK-0572: the release
# job checks the AppImage beside its signing key and attestations).
# <out dir> must not exist; it gets the same tree --appimage-extract writes
# to squashfs-root. Needs od and unsquashfs (squashfs-tools 4.4 or newer).
set -eu
f=$1
out=$2
[ -f "$f" ] || { echo "error: no file $f" >&2; exit 1; }
[ ! -e "$out" ] || { echo "error: $out already exists" >&2; exit 1; }
# bytes <offset> <count> <type>: values read from the file, little endian.
bytes() { od -An --endian=little -t "$3" -j "$1" -N "$2" "$f" | tr -d ' \n'; }
# A 64-bit, little-endian ELF file (x86_64's runtime).
[ "$(bytes 0 4 x1)" = 7f454c46 ] || { echo "error: $f isn't an ELF file (not an AppImage)" >&2; exit 1; }
[ "$(bytes 4 2 x1)" = 0201 ] || { echo "error: $f isn't a 64-bit little-endian ELF file" >&2; exit 1; }
# e_shoff + e_shentsize * e_shnum.
shoff=$(bytes 40 8 u8)
shentsize=$(bytes 58 2 u2)
shnum=$(bytes 60 2 u2)
off=$((shoff + shentsize * shnum))
[ "$(bytes "$off" 4 x1)" = 68737173 ] || { echo "error: no SquashFS image at offset $off of $f" >&2; exit 1; }
unsquashfs -q -n -no-xattrs -o "$off" -d "$out" "$f" >/dev/null
