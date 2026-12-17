#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Install wlinject for the current user and let KWin hand it org_kde_kwin_fake_input:
# KWin gives that restricted interface only to a client whose executable is the Exec of a .desktop
# file listing it in X-KDE-Wayland-Interfaces. Usage: install.sh <built wlinject> [prefix]
# (default prefix ~/.local/libexec/ost-testinfra). Prints the installed path.
set -eu
src=${1:?built wlinject}
prefix=${2:-$HOME/.local/libexec/ost-testinfra}
mkdir -p "$prefix" "$HOME/.local/share/applications"
install -m 0755 "$src" "$prefix/wlinject"
bin=$(readlink -f "$prefix/wlinject")
cat > "$HOME/.local/share/applications/ost-testinfra-wlinject.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=OST test input injector
Comment=Synthetic pointer and keyboard input for OST's automated UI tests
Exec=$bin
NoDisplay=true
X-KDE-Wayland-Interfaces=org_kde_kwin_fake_input
DESKTOP
# KWin looks the executable up through KSycoca; rebuild it so the entry is seen at once.
if command -v kbuildsycoca6 >/dev/null 2>&1; then kbuildsycoca6 >/dev/null 2>&1 || true; fi
echo "$bin"
