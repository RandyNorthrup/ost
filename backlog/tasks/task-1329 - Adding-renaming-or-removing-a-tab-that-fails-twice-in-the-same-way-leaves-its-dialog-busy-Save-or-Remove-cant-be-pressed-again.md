---
id: TASK-1329
title: >-
  Adding, renaming or removing a tab that fails twice in the same way leaves its
  dialog busy: Save or Remove can't be pressed again
status: Done
assignee:
  - '@close-out-agent'
created_date: '2026-12-27T17:48:00Z'
updated_date: '2026-12-28T01:12:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not run; 0.6.9 has it too. A tab dialog waits for channelTabResultChanged. The second failure of the same change gives channelTabResult the very same text, and a property set to the text it has doesn't signal. So the dialog never hears of it, and stays at saving or removing until it is closed and opened again.

Waiting this way: TabConfigDialog.qml (saving), MeetingTabDialog.qml (busy: rename and remove), Conversation.qml's rename and remove dialogs (saving, removing), ExistingPageDialog.qml (busy), TabConversationPane.qml (starting).

The outcomes are made in backend_app_host.rs (channel_tab_change, tab_added, add_website_tab). A number that is another one for each outcome would make each of them a change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each outcome of a tab change reaches the dialog that waits for it, also when it has the same text as the one before
- [x] #2 After a second equal failure each of the dialogs shows its failure and can be used again
- [x] #3 A test gives two equal failures and is red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Give each outcome a number of its own in the backend, so that an equal failure is another text; tests on both sides.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Each outcome of a tab change has a number of its own (`count`, numbered() in desktop/src/backend_app_host.rs), so a second equal failure is another text and signals. All outcomes go through one function (tell_tab_outcome); a picked meeting app's own number is this one now.
- The link pasted in "Add an existing page" (pageLinkJson) had the same fault and has the same fix.
- #1, #2: tst_tab_dialogs_fail_twice.qml lets each dialog that waits fail twice and be used again (a website, a meeting's tab renamed and removed, a channel's tab renamed and removed, an existing page, a tab's conversation): 9 of 9 on Qt 6.11 and 6.10.
- #3: the_same_failure_twice_is_two_answers (Rust). Cloud run of 2026-12-28 at d44812f09: 1596 desktop tests passed, both clippys clean; red with the number left out, and red with the page link's answer set past it, each at its own assertion. The QML test is red in 7 of its 9 without the number (initTestCase and cleanupTestCase are the other two).
- Not tried in the running app against a real refusal.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A tab dialog hears of every failure: each outcome carries a number of its own, so the second equal one still changes the property the dialogs wait for.
<!-- SECTION:FINAL_SUMMARY:END -->
