---
id: TASK-1223
title: A control turned off while it has the keyboard focus stays a Tab stop
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T20:01:00Z'
updated_date: '2026-12-27T23:58:00Z'
labels:
  - accessibility
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt won't set activeFocusOnTab to false on the active focus item ("Cannot set activeFocusOnTab to false once item is the active focus item") and keeps the old value without a word. So a control whose activeFocusOnTab is bound to its own state (usable, canConfirm, checked...) and turned off while it has the focus stays a Tab stop after the focus leaves. TASK-0857.03 found it on the meeting form's dialog buttons; a sweep of desktop/qml found 13 more sites.

The sites, by file and name: SectionDialog.qml (the confirm button, root.canConfirm), WebAuthDialog.qml (the primary button, root.primaryOn), TitleBar.qml (the title bar's buttons, btn.usable), SettingsParts.qml (three settings rows, usable), FormatBar.qml (!root.discardInGroup), MeetingRecapsView.qml (root.copilot), ComposeBox.qml (the toolbar rows, !!modelData.stop), and radio-like: CustomizeReactions.qml (checked), WindowCard.qml (two cards, checked), SettingsView.qml (the pages list, sel).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each of the 13 sites (by file and name above; line numbers move) uses `<state> || <id>.activeFocus`, or carries `// focus-stop: <why>` where the pattern would trap the keyboard (the tool rows of FormatBar.qml and ComposeBox.qml), with a test that shows it
- [x] #2 For each kind (button, settings row, radio-like, title bar) one test turns the state off with the focus in it and tabs away; red without the fix
- [x] #3 The radio-like ones move the focus before the pick, or have the pattern; the choice is written down
- [x] #4 qml_keyboard reports `activeFocusOnTab:` bound to anything but enabled, visible or a constant without `activeFocus` in the binding; the rule finds these 13 on today's main
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Qt 6.11 offscreen probe (2026-12-26), a focused item whose activeFocusOnTab is bound:
- to enabled, turned false: Qt drops the focus first, then the binding goes false (safe).
- to visible, turned false: the warning, it stays true; hidden it is no stop anyway, and true is right once shown again (harmless).
- to any other state, turned false: the warning, it stays true after the focus leaves (the bug).
The probe is kept as a test, desktop/tests/tst_qt_focus_stop_binding.qml (TASK-0857.03's pull request), so a Qt update that changes this shows up.
Not affected: MeetingForm.qml's pageStart/pageEnd (focus forwarders). The meeting form's own (FormButton, OutlookSwitch, the Outlook bar buttons, the tab and category dialogs) are fixed in TASK-0857.02/.03.

In work 2026-12-27, not on main yet. The choice for #3: the pattern everywhere. The radio-like tiles, tones and page tabs also say `<state> || <id>.activeFocus`, and keep picking as they did, because a click on another tile leaves the focus where it was, which moving the focus first would not cover. Tests: tst_focus_stop_lets_go.qml. The rule for #4 is stops_that_stick in qml_keyboard.py; three places in MeetingForm.qml that never keep the focus or never change are marked `// focus-stop: <why>`.

Criterion #1 changed on 2026-12-27 (coordinator's decision). Its old words asked for `<state> || <id>.activeFocus` at all 13 sites. That would be a fault at two of them, the tool rows of FormatBar.qml and ComposeBox.qml: a tool is never a Tab stop itself, and made one by its own focus, Shift+Tab goes to the toolbar and straight back. tst_compose_toolbar_keys.qml is red when that is tried. So #1 is not met by the old words; it is met by the new ones.

Evidence (#1208):
- #1: 11 of the 13 sites have the pattern (SectionDialog, WebAuthDialog, TitleBar, three rows in SettingsParts, MeetingRecapsView, CustomizeReactions, two in WindowCard, SettingsView), and so has EventButton.qml, found by the new rule. The two tool rows carry `// focus-stop: <why>`.
- #2: tst_focus_stop_lets_go.qml, one test each for a dialog button, an event button, a settings row, a radio-like tile and the title bar. All five are red without the fix, green on Qt 6.10 and 6.11.
- #3: the pattern everywhere, as written above.
- #4: stops_that_stick in tools/lint/qml_keyboard.py. Run over main 900dcd6b4 (2026-12-27) it reports 21 places: these 13, EventButton, and seven that never keep the focus or never change, now marked with their reason. Nine tests of its own in test_qml_keyboard.py.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A control that is turned off while the keyboard is in it stays a Tab stop only until the focus leaves (#1208). Twelve places say `<state> || <id>.activeFocus`, nine others carry a reason why they need no change, and qml_keyboard.py reports any new one that has neither.
<!-- SECTION:FINAL_SUMMARY:END -->
