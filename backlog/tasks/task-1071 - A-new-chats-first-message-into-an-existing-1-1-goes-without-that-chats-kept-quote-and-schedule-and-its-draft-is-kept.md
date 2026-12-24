---
id: TASK-1071
title: >-
  A new chat's first message into an existing 1:1 goes without that chat's kept
  quote and schedule, and its draft is kept
status: To Do
assignee: []
created_date: '2026-12-24T06:23:00Z'
updated_date: '2026-12-24T06:31:00Z'
labels:
  - compose
  - new-chat
  - 0.6.5
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f). When the New chat form's first message goes into a 1:1 that already exists, opening that chat loads its kept draft's quote and schedule into the main box (Conversation.qml:1310-1318, :1667-1679). adoptAndSend replaces only the text, pictures, importance, files and clip (:1112-1116), so the message goes with the old draft's quote and is scheduled for the old draft's time (ComposeSend.qml:39, :135-138). The form offers neither. The draft's own text is overwritten.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The first message from the New chat form goes with only what the form set: no quote and no schedule from the chat's kept draft
- [ ] #2 The chat's kept draft (text, quote, schedule, files) is still there after the form's message has gone
- [ ] #3 Tests: an existing 1:1 with a draft holding a quote and a schedule; the form's message goes at once without the quote, and the draft is unchanged. Red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed in the code (coordinator, 2026-12-24); not yet reproduced live.
<!-- SECTION:NOTES:END -->
