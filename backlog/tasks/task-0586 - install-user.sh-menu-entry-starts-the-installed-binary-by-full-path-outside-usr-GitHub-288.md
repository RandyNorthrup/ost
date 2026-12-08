---
id: TASK-0586
title: >-
  install-user.sh: menu entry starts the installed binary by full path outside
  /usr (GitHub #288)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-07T20:36:00Z'
updated_date: '2026-12-07T22:21:00Z'
labels:
  - packaging
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/packaging/install-user.sh installs into ~/.local by default (or PREFIX) and copied the desktop entry unchanged with Exec=ost-desktop %u. When the graphical session's PATH lacks that prefix's bin folder, GLib/GIO can't find ost-desktop and hides OST from app launchers (GitHub issue #288, filed by the owner).

Built so far: the runtime side already writes full quoted Exec paths for its own generated entry (desktop/src/launcher_badge.rs exec_value) and autostart entry (backend.rs desktop_exec_arg); the install script did not. The packaged entry has no TryExec and OST ships no D-Bus activation (.service) file. No uninstall script exists for install-user.sh; the tarball installs through the same install-user.sh.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 For a prefix other than /usr (default ~/.local, PREFIX=/opt/...), the installed entry's Exec is the full installed path, quoted and escaped per the Desktop Entry Specification, followed by %u
- [x] #2 PREFIX=/usr installs keep Exec=ost-desktop %u; the .deb, .rpm, AUR and Flatpak entries are unchanged
- [x] #3 A path an entry can't hold (%, control characters) falls back to the bare command with a warning
- [x] #4 A CI test installs into a temporary prefix containing a space, checks the Exec line, runs desktop-file-validate and the GIO app list with a PATH lacking the prefix
- [x] #5 The issue's GIO check reproduced before the fix (OST missing) and passes after it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. install-user.sh: for a prefix other than /usr, rewrite Exec to the quoted, escaped full path of $prefix/bin/ost-desktop (relative PREFIX made absolute, trailing slashes dropped); fall back with a warning for paths an entry can't hold.
2. Check TryExec, D-Bus activation, uninstall and the tarball's install path.
3. desktop/tests/install_user.test.mjs: temp prefix with a space; Exec parsed back, desktop-file-validate, GIO app list with a restricted PATH; CI installs desktop-file-utils and python3-gi for it.
4. Reproduce the issue's GIO check before/after on this laptop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- install-user.sh writes Exec="<prefix>/bin/ost-desktop" %u for every prefix but /usr: quoted, with ", `, $ and \ escaped and then every \ doubled (same rules as launcher_badge.rs exec_value). A relative PREFIX is made absolute; trailing slashes are dropped (PREFIX=/usr/ counts as /usr). A path with %, a control character or non-UTF-8 bytes keeps the bare command and warns (GLib hides an entry whose Exec has %%).
- TryExec: the packaged entry has none. D-Bus activation: OST ships no DBusActivatable key and no dbus-1/services file, so nothing else needs the path.
- Uninstall: install-user.sh has no uninstall counterpart (install-hfp-calls.sh --uninstall only touches PipeWire config). The tarball has no separate install.sh: build-tarball.sh ships this same install-user.sh, so the fix covers it.
- .deb (debian/rules), .rpm (spec), AUR (PKGBUILDs), Flatpak and the AppImage copy the entry themselves and never run install-user.sh: unchanged. Runtime-written entries (launcher_badge.rs, autostart in backend.rs) already used full quoted paths.
- GIO check on this laptop (env -i, PATH=/usr/local/sbin:/usr/local/bin:/usr/bin, XDG_DATA_DIRS emptied, HOME with a space): origin/main script -> Exec=ost-desktop %u, Gio.AppInfo.get_all() -> []; this branch -> Exec="/.../home with space/.local/bin/ost-desktop" %u, -> ['io.github.RandyNorthrup.ost.desktop']. desktop-file-validate clean both ways. A GIO launch_uris through the entry started the exact path with the msteams: link as $1, also for a prefix containing " $ ` \.
- desktop/tests/install_user.test.mjs (5 tests; red drill against the old script: 4 fail, the /usr case passes as intended). CI js-test installs desktop-file-utils, python3-gi, gir1.2-glib-2.0 and sets OST_REQUIRE_DESKTOP_TOOLS=1 so the checks cannot skip.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
install-user.sh (and so the release tarball) now writes the installed binary's full path into the menu entry's Exec for every prefix but /usr, so GLib/GIO launchers list OST when the session PATH lacks ~/.local/bin or $PREFIX/bin (GitHub #288).

Changes:
- desktop/packaging/install-user.sh: Exec quoted and escaped per the Desktop Entry Specification; relative PREFIX made absolute; /usr keeps Exec=ost-desktop %u; paths an entry cannot hold (%, control characters, non-UTF-8) keep the bare command with a warning; the closing message names the full path when its bin folder is not on PATH.
- desktop/tests/install_user.test.mjs + CI js-test: installs into temp prefixes (space, reserved characters, relative, /usr with DESTDIR, %), desktop-file-validate, GIO app list and launch with a restricted PATH.
- docs/desktop.md: one paragraph.

Tests: node --test desktop/tests/install_user.test.mjs (5 pass; 4 fail on the old script); issue's GIO check: [] before, ['io.github.RandyNorthrup.ost.desktop'] after.
<!-- SECTION:FINAL_SUMMARY:END -->
