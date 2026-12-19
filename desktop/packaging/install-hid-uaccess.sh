#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
#
# Headset call controls (answer, hang up, mute and their lights) for OST's
# AppImage, the release tarball and the Flatpak. The .deb, .rpm and AUR
# packages install the same rule themselves.
#
# A headset's call buttons are a HID device; its /dev/hidraw* node is
# root's alone unless a udev rule gives the person at the computer access.
# This installs OST's rule, which gives the active local session's user
# access ("uaccess", as browsers' WebHID and FIDO keys' rules do) to the
# hidraw nodes of USB HID devices whose report descriptor has the
# Telephony usage page (0x0B), and to no other HID device:
#   /etc/udev/rules.d/70-ost-hid-telephony.rules
#   /usr/local/libexec/ost-hid-telephony   (reads a device's descriptor)
# Both need sudo; the script lists them and asks first. Replug the headset
# afterwards (or it applies at the next boot).
#
# The Flatpak also needs to see the device nodes, which Flatpak grants only
# with all devices: flatpak override --user --device=all io.github.RandyNorthrup.ost
#
# Usage: install-hid-uaccess.sh [--dry-run] [--yes] | --uninstall [--dry-run]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
rule=/etc/udev/rules.d/70-ost-hid-telephony.rules
helper=/usr/local/libexec/ost-hid-telephony
# The packaged rule and helper: beside this script (tarball: packaging/),
# or in udev/ beside it (the source tree's desktop/packaging).
src_rule=$here/70-ost-hid-telephony.rules
src_helper=$here/ost-hid-telephony
[ -f "$src_rule" ] || src_rule=$here/udev/70-ost-hid-telephony.rules
[ -f "$src_helper" ] || src_helper=$here/udev/ost-hid-telephony
yes=0
dry=0
mode=install
for a in "$@"; do
  case "$a" in
    --yes|-y) yes=1 ;;
    --dry-run|-n) dry=1 ;;
    --uninstall) mode=uninstall ;;
    *) echo "usage: $0 [--dry-run] [--yes] | --uninstall [--dry-run]" >&2; exit 2 ;;
  esac
done

run() {
  if [ "$dry" = 1 ]; then echo "would run: $*"; else "$@"; fi
}
ask() {
  [ "$yes" = 1 ] && return 0
  printf '%s [y/N] ' "$1"
  read -r answer || return 1
  case "$answer" in y|Y|yes|Yes) return 0 ;; *) return 1 ;; esac
}
reload() {
  if command -v udevadm >/dev/null 2>&1; then
    run sudo udevadm control --reload
    run sudo udevadm trigger --subsystem-match=hidraw --action=change
  else
    echo "Reload udev's rules (or reboot) to apply."
  fi
}

if [ "$mode" = uninstall ]; then
  echo "This removes OST's headset rule:"
  echo "  $rule"
  echo "  $helper"
  ask "Remove them (sudo)?" || { echo "Nothing changed."; exit 0; }
  run sudo rm -f "$rule" "$helper"
  reload
  echo "Removed. Replug the headset."
  exit 0
fi

[ -f "$src_rule" ] && [ -f "$src_helper" ] || { echo "OST's udev rule or its helper isn't beside this script ($here)" >&2; exit 1; }
echo "OST's headset call buttons need access to the headset's HID device."
echo "This installs (with sudo):"
echo "  $rule"
echo "      the logged-in user's access to USB HID devices with telephony"
echo "      controls (headsets, speakerphones), and no other HID device"
echo "  $helper"
echo "      reads a device's HID report descriptor for the rule"
ask "Install them?" || { echo "Nothing changed."; exit 0; }
# The packaged rule names the helper by its name (udev's own folder); here
# it is in /usr/local/libexec.
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
sed "s|PROGRAM==\"ost-hid-telephony |PROGRAM==\"$helper |" "$src_rule" > "$tmp"
grep -q "PROGRAM==\"$helper " "$tmp" || { echo "the rule's PROGRAM line wasn't found" >&2; exit 1; }
run sudo install -Dm755 "$src_helper" "$helper"
run sudo install -Dm644 "$tmp" "$rule"
reload
echo "Installed. Replug the headset (or restart the computer)."
if command -v flatpak >/dev/null 2>&1 && flatpak info io.github.RandyNorthrup.ost >/dev/null 2>&1; then
  echo "For the Flatpak, also: flatpak override --user --device=all io.github.RandyNorthrup.ost"
fi
