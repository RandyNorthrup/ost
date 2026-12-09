#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Install OST's .deb packages with apt and check that they run, on the
# Debian or Ubuntu release they were built for (as root, in its container):
#
#   sh desktop/packaging/test-deb-install.sh <dir with ost-desktop_*.deb and teams-cli_*.deb>
#
# - apt installs both packages, with their dependencies from the
#   distribution's own repositories (a package built for another release
#   stops here: its Qt private-ABI or library dependencies aren't there);
# - then test-installed-app.sh: both apps name Cargo.toml's version, ldd
#   finds all their libraries, and the desktop app starts headless with no
#   missing library, Qt plugin or QML module.
set -eu
D=${1:?usage: test-deb-install.sh <dir with the .deb files>}
SRC=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=/dev/null  # the build container's, read at run time
. /etc/os-release
echo "== $PRETTY_NAME"

export DEBIAN_FRONTEND=noninteractive
apt-get -o Acquire::Retries=3 update -q
D=$(cd "$D" && pwd)
set -- "$D"/ost-desktop_*.deb "$D"/teams-cli_*.deb
[ $# = 2 ] && [ -f "$1" ] && [ -f "$2" ] || { echo "::error::$D needs one ost-desktop_*.deb and one teams-cli_*.deb"; exit 1; }
# Absolute paths: apt takes them as files, not package names.
apt-get -o Acquire::Retries=3 install -y -q "$1" "$2"
dpkg-query -W ost-desktop teams-cli

sh "$SRC/desktop/packaging/test-installed-app.sh"
