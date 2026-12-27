---
id: TASK-1058
title: A roamed draft carries its quote as Teams' does
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T04:01:00Z'
updated_date: '2026-12-27T19:30:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams keeps a draft's quote in its HTML: the compose card <card class="skipProofing" itemscope="QuotedReplyCard" itemid="<32 hex>" data-itemprops="{from, messageId, preview, timestamp, userName, quotedMessageReplyChainId, emojis}"> </card> ahead of the text (measured on Teams desktop 2026-12-24, see TASK-1034's notes). OST's draft_teams_form leaves the quote out, so a quoted draft roamed from OST loses its quote on the other device, and one roamed from Teams is read without the card. Write and read the card the way Teams does, so the draft's HTML alone says whether it quotes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A draft with a quote roams with the QuotedReplyCard card before its text, the same attributes and data-itemprops fields as Teams'
- [x] #2 A roamed draft whose HTML holds that card shows the quote; one without it shows none
- [x] #3 Tests cover both directions, with drills
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Priority high: today a quoted draft loses its quote both ways wherever roaming is on. OST to Teams: draft_teams_form leaves the quote out. Teams to OST: message_view reads the sent form's quote, not the draft's QuotedReplyCard card (nothing in src/api or desktop/src reads it). Comes right after TASK-1034.

Built so far: branch parked/local-1058 (in ~/coding/ost), on a trial merge of the 0.6.4 line, not on main: be55bfead "a roamed draft carries its quote as Teams' does" (the QuotedReplyCard before the text, both directions), with the draft decision as a pure function (d114d49e1, 35173c46c). Missing: the port onto main (which already has the options part, c3fcd51ec), tests on main and drills.

State check 2026-12-26 (main babc5d5f7): none of this task's code is on main (be55bfead is on parked/local-1058, on the 0.6.4 line; main has only the options part, c3fcd51ec, from another task), so no criterion can be proven yet; In Progress is right. Missing: the port onto main, tests and drills.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A draft that quotes a message keeps its quote where drafts roam, both ways. src/api/draft_quote.rs writes and reads Teams' QuotedReplyCard ahead of the text; desktop/src/backend_roam_step.rs decides what another device's draft means for the one here, with a table of cases as its test. When only the quote changed there, the draft here takes the quote alone and keeps its own pictures. A quote whose author is hidden stays on this device. Tests in both directions, with eight drills (R1 to R8), each red at the assert named beforehand; cloud run of 2026-12-27 on 703604984 (these commits on the pull requests ahead of them).

Not seen with Teams itself: roaming is off in our test organization (TASK-1034's notes), so whether Teams shows OST's card as a quote is open. OST writes quotedMessageReplyChainId and emojis empty.
<!-- SECTION:FINAL_SUMMARY:END -->
