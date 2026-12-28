---
id: TASK-1100
title: >-
  Global call keys: a key nobody assigned counts as not active, and OST says how
  to assign it
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-24T13:30:00Z'
updated_date: '2026-12-27T14:42:00Z'
labels:
  - parity
  - desktop
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found live 2026-12-24 13:11-13:20 UTC (TASK-0620 #4 slot, linuxlt KDE Plasma, xdg-desktop-portal 1.21.1, xdg-desktop-portal-kde 6.6.6, GlobalShortcuts version 2): OST's six call keys are registered with KDE (component io_github_RandyNorthrup_ost active), but none has a key assigned (kglobalshortcutsrc decline=,Ctrl+Shift+D,...: current empty, default Ctrl+Shift+D). OST still counts all six as bound (globalShortcutsBound lists them; src/calling/global_shortcuts.rs only logs each reply's trigger_description and passes every id to bound()). Ctrl+Shift+D while ringing with another window focused did nothing; the call ended at Teams' 30 s timeout.

Why the state stays (xdg-desktop-portal-kde, src/globalshortcuts.cpp, Plasma/6.6 and master): BindShortcuts shows its dialog only for ids the component doesn't know yet; when the dialog is rejected it registers the new ids with no key "so we don't prompt on next application start". From then on every new session loads them from kglobalaccel (loadActions), they come back as returning shortcuts, and BindShortcuts answers Success with an empty trigger_description and no dialog. A new session never brings the dialog back. Someone who closed KDE's dialog once has no global call keys from then on and isn't told. KDE's ConfigureShortcuts (interface version 2) opens systemsettings://kcm_keys/<component>: the way out from inside OST.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Only ids whose trigger_description is non-empty count as bound; ShortcutsChanged updates the bound list while OST runs
- [x] #2 Where Teams lists its keyboard shortcuts, OST shows for each call key the key that is really assigned, or not assigned
- [x] #3 An Assign button calls the portal's ConfigureShortcuts when the GlobalShortcuts version property is 2 or more; with version 1, a sentence says where to assign them in the desktop's settings
- [x] #4 No notice pops up by itself, and the keys inside OST's windows go on working as they do
- [ ] #5 After answering a call by a global key, OST brings its call window to the front, as Teams does (measured on Teams desktop: S and A with Notepad focused bring Teams' call window to the front)
- [ ] #6 Ctrl+Shift+D ends the ringing for the caller at once, not at the 30 s timeout: focused measured, unfocused live on a compositor where the person assigns the key in their own config (Hyprland bind = ..., global, <app>:<id> in the nested sandbox with its own portal)
- [x] #7 The stand-in portal gives an empty trigger, ShortcutsChanged and version 2; tests for each case, with a red drill for an empty trigger counting as bound
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Count a key as bound only with a trigger, follow ShortcutsChanged, show each key and Assign in Keyboard shortcuts, stand-in portal and tests (#1, #2, #3, #4, #7).
2. #5: raise the call window after answering by a global key.
3. #6: Ctrl+Shift+D while ringing with another window focused, live in the nested compositor sandbox with its own portal.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams desktop 26334.1708.5530.6563 (testpc2, ost-test2) with Notepad focused, keys by SendInput: Ctrl+Shift+D dismissed the toast and sent the caller to voicemail at once; Ctrl+Shift+S and Ctrl+Shift+A answered and brought Teams' call window to the front. OST focused: D declines, S answers with audio, A answers. KDE's dialog is not clicked by us and its config is not edited.

Version 1 sentence, KDE's way by hand (read on linuxlt 2026-12-24, Plasma 6.6.6, read only): System Settings, Keyboard, Shortcuts, then OST (kcm_keys "Shortcuts" sits under the "keyboard" category next to kcm_keyboard "Keyboard"; OST's component is listed as _k_friendly_name=OST). The coordinator's wording: System Settings → Keyboard → Shortcuts → OST.

Built so far (#1142): #1, #2, #3, #4 and #7; #5 and #6 are open.
- #1: src/calling/global_shortcuts.rs counts a key as bound only with a non-empty trigger_description, and ShortcutsChanged keeps the list current: the keys it lists take their new trigger or "not assigned", the ones it leaves out keep theirs. Tests only_a_key_with_a_trigger_is_assigned, a_change_of_some_keys_keeps_the_others, and the fixture tests a_key_nobody_assigned_isnt_bound and a_key_assigned_or_taken_away_while_ost_runs_changes_whats_bound.
- #2: Keyboard shortcuts (Ctrl+.) lists the six keys under "Calls while you use another app", each with the key the desktop has or "Not assigned" (tst_call_keys_assigned.qml, Qt 6.10.2 and 6.11).
- #3: Assign calls ConfigureShortcuts from version 2 on; with version 1, or when the settings didn't open, a sentence says where to assign them. Fixture tests assign_opens_the_desktops_page_and_shows_whats_assigned_there and assign_says_when_the_desktops_page_doesnt_open; tst_call_keys_assigned.qml test_version_1_says_where_instead.
- #4: nothing asks by itself after a closed dialog or a portal lost during one (fixture tests after_the_dialog_was_closed_only_assign_asks_again and a_portal_that_restarts_during_its_dialog_waits_for_assign); no file that handles the keys inside OST's windows is changed.
- #7: the stand-in portal (tools/coverage/mock_portal.py) gives empty and missing triggers, ShortcutsChanged and version 2. All 22 global_shortcuts tests ran, 17 of them fixtures, 0 ignored. Red drills, each red only where predicted: an empty trigger counting as bound (2 tests), ShortcutsChanged replacing the whole list (1), a portal lost during its dialog asked again by itself (1).
- Not shown: a real desktop. Everything here ran against the stand-in portal.
- Open: #5, OST's call window to the front after answering by a global key; #6, Ctrl+Shift+D ending the ringing at once with another window focused, live on a compositor.
<!-- SECTION:NOTES:END -->
