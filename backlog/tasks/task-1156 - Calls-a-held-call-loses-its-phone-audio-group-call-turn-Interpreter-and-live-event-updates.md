---
id: TASK-1156
title: >-
  Calls: a held call loses its phone audio, group-call turn, Interpreter and
  live event updates
status: To Do
assignee: []
created_date: '2026-12-25T14:46:00Z'
labels:
  - calls
dependencies: []
priority: medium
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While a call is held (call waiting), held_event keeps its capability, processing, recording consent, compliance recorders, content and (TASK-1149) its unmute link. The other conversationUpdate kinds the call shown applies are dropped for a held call, so after Resume it shows them as they were when it was held: phone audio (Teams mutes the computer once the phone carries the meeting audio), the 1:1 call turning into a group call (isMultiParty), the Interpreter (apply_interpretation) and the town hall or webinar live event (apply_event).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A held call keeps each of these updates as they come, read as the call shown reads them
- [ ] #2 On Resume the window shows them as the call has them then, not as they were when it was held
- [ ] #3 A row for each kind (held, update, Resume), with a red drill for each
<!-- AC:END -->
