#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Pack the release tarball: the AppImage with the install scripts (menu
# entry, icon, metainfo, Bluetooth headset setup), INSTALL notes, and the
# AppImage's own licence files beside it: LICENSE, the third-party notices
# and the list of the libraries it bundles (their copyright files stay
# inside the AppImage, usr/share/doc).
#
#   sh desktop/packaging/build-tarball.sh <version> <AppImage> [out dir]
#
# Writes <out dir>/ost-<version>-linux-x86_64.tar.gz (default: the
# AppImage's directory).
set -eu
V=$1
APP=$(readlink -f "$2")
SRC=$(cd "$(dirname "$0")/../.." && pwd)
. "$SRC/desktop/packaging/reproducible.sh"
reproducible_env "$SRC"
OUT=$(readlink -f "${3:-$(dirname "$APP")}")
N="ost-$V-linux-x86_64"
P="$SRC/desktop/packaging"
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/$N/packaging"
cp "$APP" "$T/$N/OST-$V-x86_64.AppImage"
chmod 755 "$T/$N/OST-$V-x86_64.AppImage"
# The licence files from the AppImage itself, so they match what it holds.
(cd "$T" && "$APP" --appimage-extract 'usr/share/doc/ost/*' >/dev/null)
for f in LICENSE THIRD-PARTY-NOTICES.md THIRD-PARTY-NOTICES-teams-cli.md BUNDLED-LIBRARIES.md; do
  [ -f "$T/squashfs-root/usr/share/doc/ost/$f" ] || { echo "error: the AppImage has no usr/share/doc/ost/$f" >&2; exit 1; }
  cp "$T/squashfs-root/usr/share/doc/ost/$f" "$T/$N/"
done
rm -rf "$T/squashfs-root"
for f in install-user.sh install-hfp-calls.sh ost-hfp-calls.dbus.conf ost-hfp-calls.wireplumber.conf \
         install-hid-uaccess.sh udev/70-ost-hid-telephony.rules udev/ost-hid-telephony \
         io.github.RandyNorthrup.ost.desktop io.github.RandyNorthrup.ost.png io.github.RandyNorthrup.ost.metainfo.xml; do
  cp "$P/$f" "$T/$N/packaging/"
done
cat > "$T/$N/INSTALL.md" <<EOF
# OST $V

Run OST directly:

    ./OST-$V-x86_64.AppImage

Or add it to your app menu (~/.local/bin/ost-desktop, menu entry and icon):

    sh packaging/install-user.sh ./OST-$V-x86_64.AppImage
    ost-desktop

The terminal client is in the same file: \`./OST-$V-x86_64.AppImage teams-cli tui\`.

Bluetooth headset answer and hang-up buttons need a one-time PipeWire setup:
\`sh packaging/install-hfp-calls.sh\` (\`--uninstall\` undoes it).

USB headset call buttons (answer, hang up, mute) need access to the headset's
HID device: \`sh packaging/install-hid-uaccess.sh\` (sudo; \`--uninstall\` undoes it).

Needs 64-bit x86 Linux with glibc 2.43 or newer, FUSE 3 (\`fuse3\`), PipeWire and a
Secret Service keyring. The release also has .deb and .rpm packages and a Flatpak
bundle. More: https://github.com/RandyNorthrup/ost/wiki/Installation
EOF
# Reproducible (docs/security/reproducible-builds.md): entries sorted by
# name, every time SOURCE_DATE_EPOCH, root's owner, fixed modes, no
# extended attributes, and gzip without the file's own name and time.
chmod -R u+rwX,go+rX,go-w "$T/$N"
tar -C "$T" --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner \
  --format=gnu --no-xattrs --no-acls --no-selinux -cf "$T/$N.tar" "$N"
gzip -9n < "$T/$N.tar" > "$OUT/$N.tar.gz"
ls -la "$OUT/$N.tar.gz"
