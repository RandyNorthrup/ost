---
id: TASK-1401
title: In a right-to-left language a field's hint stands at the start of the field
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T11:03:00Z'
updated_date: '2026-12-31T01:19:00Z'
labels:
  - bug
  - desktop
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by looking at OST in Arabic without an account (TASK-1396, 2026-12-28). In an empty field the hint stands at the left end, while the icon beside it and the cursor are on the right: Find a contact on the people page, the filter in Keyboard shortcuts, the details box in Report a concern.

OST turns the whole window around for these languages and then each text back about its own centre (RtlLayout in desktop/src/i18n.cpp). It doesn't go into a text field. A hint is a text drawn inside the field, so it keeps its left-to-right place. By a count in the source that is 163 hints in 113 places, among them the message box.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In Arabic a hint starts at the right end of its field, with and without an icon beside it, in one line and in a box with several
- [x] #2 Text typed into a field, Arabic and Latin, stands where Teams has it
- [x] #3 A field that is made later, by a Loader or in a list, is right too
- [x] #4 In left-to-right languages nothing changes, and starting OST takes no longer
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. RtlLayout (desktop/src/i18n.cpp) goes into fields and moves a hint to where the field's text starts.
2. What is written starts at the right too, as in Teams.
3. A test of its own (--rtl-text-test), on an English and on an Arabic system; pictures and the cost of a start with the code before and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams (web build 26334): its fields and its message editor take the document's direction, so Latin letters start at the right too. Only the status message and the prompt of a recap template follow their content (dir="auto"); RecapTemplateEditor.qml says so for its box.

Cloud run rtl-hints-1 (2026-12-28, Qt 6.10.2, base 47aacbaec3), this change against main's i18n.cpp:
- #1 to #3: --rtl-text-test, 33 checks: 33 pass on the English and on the Arabic system; with the old layout 19 fail on the English one and 24 on the Arabic one. It covers a hint with and without an icon, one line and several, Arabic and Latin, a field a Loader makes later, a later row of a list, and texts filled later.
- Pictures in Arabic of the message box, the search box, New chat, People, Settings, Report a concern, Create a channel and the tag dialog, all looked at: hint and written text start at the right in each, and both systems give the same picture. The Arabic texts were made up from the English ones.
- #4: with English as the app's language all 37 pictures are identical to the old layout's. A start took 1866 ms against 1864 in English and 1956 against 1939 in Arabic (medians of 12; the single starts lie within 1851-1879 and 1827-1886, 1922-1974 and 1922-1987).

In the pictures with text in a field the hint is still there, with the old layout and in English too. That comes from the way the look filled the fields (the harness's js command): the same search box filled the same way in a QML test keeps its hint, filled from the test itself it hides it.

Not looked at: a real Arabic desktop, and the field for a meeting's ID (closed in the pictures). Seen beside it: a field whose two paddings differ keeps them unswapped, so the text in the name field of Create a channel starts 34 px from the right instead of 12; it did before too (also AgentStore.qml:204 and SectionDialog.qml:132).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In Arabic, Hebrew and Persian a field's hint and what is written in it start at the right, in one line and in boxes with several, in the message box and in fields made later. Left to right nothing changes. --rtl-text-test checks it in CI on an English and on an Arabic system.
<!-- SECTION:FINAL_SUMMARY:END -->
