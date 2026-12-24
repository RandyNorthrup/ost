---
id: TASK-1034
title: >-
  A draft from another device keeps this device's post fields, quote, delivery
  option and schedule
status: To Do
assignee: []
created_date: '2026-12-23T16:52:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When another device's draft arrives for a chat or channel that has a draft here, OST shows it as a conflict ("There's a draft saved from another platform"). "Use this version" builds a new draft from the remote one, so the local draft's post fields (subject, headline, banner, reply setting, other channels), quote, delivery option and schedule are dropped without a word. A lost schedule matters most: the message then goes at once when sent. A local draft with a post's fields and no text (TASK-1024) also becomes a conflict, where adopting the remote text and keeping the fields would fit better. Found in the 0.6.4 audit of drafts with post fields only (Codex on #901). Not new: 0.6.3 drops the quote, delivery option and schedule the same way. Before building it, compare what Teams desktop does in the same conflict (which version's options it keeps, and whether it says so).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop's behaviour in the same conflict is recorded in the task (options kept, dropped or shown)
- [ ] #2 "Use this version" keeps the local draft's post fields, quote, delivery option and schedule, or says plainly which it drops, matching Teams where Teams decides
- [ ] #3 A local draft with post fields and no text takes another device's text and keeps its fields, with no conflict
- [ ] #4 Tests for each option kept or named, and for the fields-only case; red drills
<!-- AC:END -->
