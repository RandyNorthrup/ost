#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Install ost-desktop for the current user: binary, desktop entry, icon,
# AppStream metainfo. Into ~/.local by default; PREFIX picks another
# location (e.g. PREFIX=/usr/local, as root), and DESTDIR stages the files
# under a directory instead (for packaging), as `make install` does.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
id=io.github.RandyNorthrup.ost
bin=${1:-"$here/../../target/release/ost-desktop"}

# `path` as one argument of a desktop entry's Exec key (the Desktop Entry
# Specification): in double quotes with ", `, $ and \ escaped, then every \
# doubled again because the key's value is itself an escaped string, as
# OST's own entries have it (desktop/src/launcher_badge.rs exec_value).
# Fails for a path an entry can't hold: a control character (a line break
# would end the key), "%" (the specification's "%%" launches, but GLib
# looks for a binary named with the "%%" and hides the entry) or bytes
# that aren't UTF-8.
desktop_exec_arg() {
  case $1 in *%*) return 1 ;; esac
  [ "$(printf '%sx' "$1" | LC_ALL=C tr -d '\000-\037\177')" = "${1}x" ] || return 1
  if command -v iconv >/dev/null; then
    printf '%s' "$1" | iconv -f UTF-8 -t UTF-8 >/dev/null 2>&1 || return 1
  fi
  printf '%s\n' "$1" | sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g' -e 's/^/"/' -e 's/$/"/'
}
if [ -n "${PREFIX:-}" ]; then
  prefix=$PREFIX
  data=$PREFIX/share
else
  prefix=$HOME/.local
  data=${XDG_DATA_HOME:-$HOME/.local/share}
fi
# Exec needs an absolute path: a relative PREFIX is taken from here, and
# trailing slashes are dropped (PREFIX=/usr/ is /usr).
case $prefix in /*) ;; *) prefix=$PWD/$prefix ;; esac
while [ "$prefix" != / ] && [ "${prefix%/}" != "$prefix" ]; do prefix=${prefix%/}; done
dest=${DESTDIR:-}
data=$dest$data
install -Dm755 "$bin" "$dest$prefix/bin/ost-desktop"
# The identity broker's sign-in plugin (TASK-0773), built beside the binary
# where Qt WebEngine's headers were found; ost-desktop looks for it in
# lib/ost-desktop beside bin.
plugin=$(dirname "$bin")/libost-websso.so
if [ -f "$plugin" ]; then
  install -Dm755 "$plugin" "$dest$prefix/lib/ost-desktop/libost-websso.so"
fi
# The menu entry starts the binary by its full path (GitHub #288): the
# desktop session's PATH often lacks ~/.local/bin or $PREFIX/bin, and GLib
# then hides an entry whose command it can't find. Only /usr, where the
# system packages put it, keeps the bare name.
entry=$(mktemp)
trap 'rm -f "$entry"' EXIT
if [ "$prefix" = /usr ]; then
  exec_arg=ost-desktop
elif ! exec_arg=$(desktop_exec_arg "$prefix/bin/ost-desktop"); then
  echo "warning: $prefix/bin can't be written into a desktop entry; the menu entry starts ost-desktop through PATH" >&2
  exec_arg=ost-desktop
fi
found=
while IFS= read -r line || [ -n "$line" ]; do
  case $line in
    'Exec=ost-desktop' | 'Exec=ost-desktop '*)
      printf 'Exec=%s%s\n' "$exec_arg" "${line#Exec=ost-desktop}"
      found=1 ;;
    *) printf '%s\n' "$line" ;;
  esac
done < "$here/$id.desktop" > "$entry"
[ -n "$found" ] || { echo "error: $here/$id.desktop has no Exec=ost-desktop line" >&2; exit 1; }
install -Dm644 "$entry" "$data/applications/$id.desktop"
install -Dm644 "$here/$id.png" "$data/icons/hicolor/256x256/apps/$id.png"
install -Dm644 "$here/$id.metainfo.xml" "$data/metainfo/$id.metainfo.xml"
# Before 0.2.1 the entry and icon were named ost-desktop.
rm -f "$data/applications/ost-desktop.desktop" "$data/icons/hicolor/256x256/apps/ost-desktop.png"
if [ -z "$dest" ]; then
  command -v update-desktop-database >/dev/null && update-desktop-database "$data/applications" || true
fi
case ":$PATH:" in
  *":$prefix/bin:"*) run=ost-desktop ;;
  *) run="$prefix/bin/ost-desktop" ;;
esac
echo "Installed. Launch OST from your app launcher or run $run."
echo "Bluetooth headset answer and hang-up buttons: sh $here/install-hfp-calls.sh (uses sudo once)."
