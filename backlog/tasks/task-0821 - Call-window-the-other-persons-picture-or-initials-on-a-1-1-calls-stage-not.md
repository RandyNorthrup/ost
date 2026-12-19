---
id: TASK-0821
title: >-
  Call window: the other person's picture or initials on a 1:1 call's stage, not
  ?
status: Done
assignee:
  - '@claude'
created_date: '2026-12-15T05:39:00Z'
updated_date: '2026-12-15T15:40:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the same run (OST placed the 1:1 call with --call-person=<OST Test 2's id>) the stage's avatar showed "?": CallWindow.qml's stage Avatar takes its name from win.peer and its picture from callBackend.callPeerId, and Avatar asks for no picture and draws "?" while the name is empty. Teams shows the person's photo, or their initials when they have none. Find which call paths leave the 1:1 peer's name empty (a call placed or answered by id alone: the harness, a link, the calls list?), fill it in from the person's profile or the call's roster once known, and show the photo or initials as Teams does. It may not need Teams at all if it's a missing name or initials fallback.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cause is found: which 1:1 call paths leave the other person's name empty
- [x] #2 A 1:1 call placed or answered by id alone shows the other person's photo, or their initials when they have none, as Teams 26334 does
- [x] #3 A test covers the name filled in after the call starts
- [x] #4 Checked live against Teams 26334
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Cause (2026-12-15): a 1:1 call takes the other person's name from the chat's title when it's placed (place_and_show's peer). A call placed by id alone has none: the harness's --call-person opens the chat with openChatWith(oid, "") and calls at once, and a link or notification without a name would do the same. win.peer stays empty, so the stage's Avatar draws "?" and asks for no picture (canAsk needs a name). Fix: once the callee is known, an unnamed call looks up the person's name (api::messages::person_name: the session's name cache, else their short profile / Graph) and sets it if the call is still with that person and still unnamed (calling_logic::names_unnamed_peer, unit-tested); the avatar then shows their picture or initials.

Built so far: the name lookup for a 1:1 call placed by id alone, with its unit test. Left: the live check against Teams 26334 (ACs #2, #4) in the 2026-12-15 15:30 UTC slot (OST Test 1 calling Teams' OST Test 2 with the harness's --call-person).

Live check (2026-12-15 15:33 UTC, Teams 26304 on testpc2 as OST Test 2, OST as OST Test 1 in testpc1's WSL with the #631 harness build, a call placed by id alone with --call-person): OST's window title, the stage's name tag and its avatar all read OST Test 2, the avatar is OST Test 2's profile picture (no "?"); Teams' stage showed OST Test 1's picture the same way.

Answered calls take the caller's name from Teams' call notification (incoming::IncomingCall::caller_name, the caller's displayName), which this change doesn't touch; the live check covered a call placed by id alone. Checked against Teams 26304, the reference version since 2026-12-15 (the criteria were written for 26334).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A 1:1 call placed by id alone (the harness's --call-person, a link or a notification without a name) started with no peer name, so the call stage drew "?" and asked for no picture. #631: once the callee is known, an unnamed call looks up the person's name (the session's name cache, else their short profile or Graph, as chats do) and sets it if the call is still with them and still unnamed (calling_logic::names_unnamed_peer, unit-tested); the stage then shows their picture, or initials when they have none. Checked live against Teams 26304: OST's stage showed OST Test 2's picture and name.
<!-- SECTION:FINAL_SUMMARY:END -->
