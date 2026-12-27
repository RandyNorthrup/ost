---
id: TASK-1148
title: >-
  KWin: the sharing bar keeps the keyboard after its menu closes, so the letters
  typed next are lost
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-25T12:28:00Z'
updated_date: '2026-12-27T14:47:00Z'
labels:
  - wayland
  - sharing
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in nested KWin on linuxlt (s1152, 2026-12-25 11:57 UTC, main ef4901c70 with #945): after one click in Give control's search, the sharing bar has the keyboard (on-demand). When the pointer leaves the menu, OST asks for no keyboard (keyboard interactivity none, committed), but KWin sends no keyboard leave: the letters typed with the pointer off go into the search, Escape goes to the bar and closes the menu, and the letters after Escape go to the bar with no field, so they are lost until the user clicks somewhere. On sway and Hyprland the keyboard goes back to the window it came from. Not proven for a real KDE session (it isn't injected into); nested KWin settles focus between its own clients with its own code, so it isn't the sandbox.

The keyboard must go back to whatever had it, not to OST's main window: while sharing, the window being typed in is usually another program's (an editor, a browser), and activating OST would take the typing away from there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Why KWin keeps the keyboard is written down: KWin's layer-shell code for the version tested, and the same steps with a layer-shell probe without OST in nested KWin
- [x] #2 On KWin, when the sharing bar's menu closes (Escape, a choice, a click elsewhere) after it had the keyboard, the keyboard goes back to the window that had it before, never to OST's main window unless that one had it
- [x] #3 Checked in nested KWin with another program's window as the one typed in: the letters typed after Escape land there
- [ ] #4 Sway and Hyprland keep their behaviour (the menu legs run again)
- [x] #5 A check that fails when the bar keeps the keyboard after the menu closes (red drill)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. AC #1: KWin's layer-shell focus code (read) plus the 17:00 UTC slot's nested-KWin probe without OST (none set, then the surface destroyed) and KWin's version.
2. Pick the hand-back from that slot's legs: the bar's menu on a surface of its own that goes when the menu closes (KWin then activates the focus chain's next window, the one typed in), never by activating OST's main window.
3. Native side (desktop/src/native.cpp layer keys) and the bar's QML for KWin only; sway and Hyprland keep the current path.
4. A check that fails while the bar keeps the keyboard after the menu closes (layer-keys state machine test plus a red drill).
5. Live: nested KWin with another program typed in (letters after Escape land there); the sway and Hyprland menu legs again.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-25, KWin's code read (invent.kde.org, Plasma/6.5 and master), for AC #1:
  - src/wayland/layershell_v1.cpp: set_keyboard_interactivity writes the pending acceptsFocus (on for exclusive and on-demand, off for none); the commit applies it and emits acceptsFocusChanged when it changed.
  - src/layershellv1window.cpp, handleAcceptsFocusChanged(): on the top and overlay layers it activates the surface when it wants input (workspace()->activateWindow). Nothing is done when it turns off: no deactivation, no activateNextWindow. So a layer surface that was activated stays the active window, with the keyboard, after it commits none, until something else is activated or it closes.
  - src/activation.cpp, activateNextWindow() (the active window closed or hidden): the window under the pointer if NextFocusPrefersMouse, else the transient leader, else the focus chain's next for the desktop, else the desktop. Nothing handles "the active window no longer wants input".
  - The same steps with a layer-shell probe without OST in nested KWin, and the KWin version on linuxlt, still to be added from the 17:00 UTC slot.

Built (2026-12-27; written with Gemini Neon, reviewed and corrected with Claude): on KWin the bar never asks for the keyboard, and Give control, Layout and More open in an overlay window of their own under it (native.cpp ost_item_layer_menu_prepare, SharingControlBar.qml menuWin). It takes the keyboard as it shows and hides with its menu, so KWin gives the keyboard back to the window that had it. KWin is known by its Wayland global kde_output_order_v1. sway, Hyprland, X11 and GNOME keep the menus in the bar's window.
- #1, KWin's code: also read at Plasma/6.6 (70838cd0d), unchanged in what matters: handleAcceptsFocusChanged acts only when a surface starts to want keys. Open: the same steps with a layer-shell probe without OST; the cloud agent reports one in nested KWin 6.6.7, which nobody has repeated.
- #2 and #3, headless KWin 6.6.7 with the app's test harness, a stand-in for the call and another program's editor (cloud runs n1148b, n1148c and n1148d): what is typed after Mic, after crossing the bar, after Escape, a choice and a click elsewhere lands in the editor; OST gets the keyboard back when it had it; More, Chat brings the meeting window forward. With main's three files the same run is red at Escape in Give control and seven more checks.
- #4: sway 1.11 passes the menu legs. Hyprland's weren't run again; its code path isn't changed.
- #5: tst_sharing_control_bar.qml; 12 single changes each turn it red at the check named beforehand.
- The runs found two faults of place. A window without a position is shown on the first screen whatever its screen property says, so the menu of a bar on a second screen came up on the first (fixed before the PR). And a bar dragged on a second screen jumped to the first, on main too: its drag position counts from its screen's corner but was read as the desktop's coordinate (a commit of its own). Read in KWin with a second screen at 125 % (n1148d): hidden and shown again the bar stays there, while main's files put it on the first.
- Open: a look on a real Plasma session, Teams' own bar beside it, Hyprland's menu legs, the probe of #1.

Built so far (#1145): everything above under Built, on main since 2026-12-27 14:42 UTC. Open: a look on a real Plasma desktop beside Teams' own bar, Hyprland's menu legs, and criterion #1's probe without OST.
<!-- SECTION:NOTES:END -->
