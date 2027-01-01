---
id: TASK-1419
title: >-
  Tab skips plain text fields: Edit channel and other forms can't be filled in
  by keyboard
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-31T01:36:00Z'
labels:
  - accessibility
  - keyboard
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Edit channel can't be filled in by keyboard: Tab stops neither at the channel's name nor at its description. A click is the only way in.

Both are a plain TextInput and TextEdit. Qt makes a TextField and a TextArea a Tab stop by itself, but not these two: they need activeFocusOnTab. A test with one of each in an open dialog, on CI's Qt 6.10.2, shows Tab passing both over and stopping only at a field that sets it.

How many: the rule below counts 153 fields in 92 files, three of them in files for tests, on 2026-12-31. Most of them get the focus another way, as their view opens or from a control around them, and only Tab passes them over. A rough search for fields with no such way in found about 78; that is the upper limit of those the keyboard can't reach at all.

The keyboard lint (tools/lint/qml_keyboard.py, TASK-0857) doesn't see them for two reasons. It looks for buttons made with a pointer handler, and a field has none. And it lists TextInput and TextEdit with the Controls that handle focus and keys themselves, which is right for the keys but not for Tab.

To do, in this order:

1. The rule: a TextInput or TextEdit that can be typed in is a Tab stop, or says on its line why not. With a count per file that may only shrink, as for the buttons.
2. One shared text field in Fluent's look that is a Tab stop by itself, used in place of the single fields.
3. The fields, file by file, the dialogs first. The calendar form and its dialogs belong to TASK-0857.01, .02 and .04; TASK-1095 has done the new meeting's form.

Found by TASK-1271's test for its live look, against stand-in services.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In Edit channel, Tab goes to the name, then the description, then the buttons, and Shift+Tab goes back: a test, red without the change
- [x] #2 tools/lint fails for a new TextInput or TextEdit that can be typed in and isn't a Tab stop, with a reason on the line as the only exemption and a count per file that may only shrink
- [ ] #3 One shared text field is a Tab stop by itself and shows the focus as Fluent's does; the dialogs use it
- [ ] #4 Every field in the baseline is a Tab stop or has its reason, and the baseline is empty
- [ ] #5 Tab and Shift+Tab leave a field of several lines and type no tab into it, where Teams does so
- [ ] #6 A field that only shows text to select, and one that can't be edited just now, behave as in Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. First PR: the rule with its baseline, the shared fields (FieldLine, FieldLines) and Edit channel with its layouts and buttons, which had no key either.
2. Then the dialogs with a plain form, a few files a PR, each with a test that presses Tab through them.
3. The rest: search and picker fields, the panes, the call windows. A field that Teams reaches with the arrow keys gets its reason on the line.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1655): Edit channel by keyboard with its test, the shared fields FieldLine and FieldLines, and the lint's rule with its baseline (147 fields in 89 files). #1 and #2 are ticked with the second PR; #3 to #6 are open.

Built so far (second PR): twelve dialogs and two pickers by keyboard, each with a test that presses Tab through it, and five single fields. The baseline is down to 106 fields in 58 files, TASK-0857's own work included; eleven of those gone are hidden fields that only copy a text, which the rule now leaves out. The shared parts are FieldLine, FieldLines, DialogStop and LinkStop.
- tst_form_dialogs_keys.qml: a breakout room's name and announcement, your own name in a meeting, the two reports, the check that you're a real person.
- tst_channel_dialogs_keys.qml: sharing a channel, an existing page, people for a chat, the timer's numbers, a quantity.
- tst_create_files_keys.qml: naming a new file, adding a link.
- tst_tab_and_channel_pickers_keys.qml: a website as a tab, an app's tab, the channels a post also goes to (one stop, as Fluent's tree).
- tst_meeting_chat_and_app_pickers_keys.qml: whom a private chat in a meeting is with, an app's commands and results.
Without its change each test is red. Pictures of the dialogs before and after are the same to the byte, but for three: the tab dialog's focus line is one pixel shorter at each end, as the shared one is, the list of team owners marks the person Enter takes, and an app's search field shows the focus it now has when it opens.

The other files left in the baseline are in work for TASK-0857 and others.

Open: a browser selects the text of a one-line field when Tab gets into it, so in Teams typing replaces it. Qt's TextInput puts the cursor there and selects nothing; FieldLine does the same for now.
<!-- SECTION:NOTES:END -->
