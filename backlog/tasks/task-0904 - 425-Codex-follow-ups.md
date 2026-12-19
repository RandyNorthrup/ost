---
id: TASK-0904
title: '#425 Codex follow-ups'
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-19T08:03:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Highest priority, right after #425 (TASK-0642) merges and before TASK-0898 and TASK-0901: Codex findings on #425 after the coordinator drew the line (2026-12-19). Each is a further gap in the new masking or notice coverage, not something that makes OST worse than main (main has no masking or compliance notices). Fixed in one small PR straight after #425.

1. PRRT_kwDOVjHDr87Gc9BL (backend_identity_mask.rs, Codex security review of 5fa7ad058): text styled in the host bubble's colour. drawn_unseen() sees only HTML backgrounds; Conversation.qml draws incoming bubbles on a QML #F5F5F5 surface (light theme), so text coloured #F5F5F5 inside a hidden name ("Ann<span style=color:#f5f5f5>X</span> Lee") is matched as AnnX Lee while it is drawn with no contrast. Fix: pass the containing surface colour(s) into matching (every theme), or strip message colours while masking.
2. PRRT_kwDOVjHDr87Gc9BN (backend.rs held-main path, Codex security review of 5fa7ad058): a breakout-room manager demoted while the main meeting is held. The held-main branch records only compliance and rooms, so the self role delta and the demotion cleanup are never applied; on resume the saved pre-hold held_self restores presenter, and the masking exposes raw participant ids to avatar and profile lookups. Fix: apply roster updates (and the demotion cleanup) to the held main call as call_waiting::held_event does, and never overwrite a newer self role with the saved one (see also TASK-0897, the held main meeting's capability updates).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Text coloured like the surface it is drawn on (the bubble's, in every theme) inside a hidden name doesn't keep it from being masked, with a test
- [ ] #2 A demotion while the main meeting is held for a breakout room is applied to it (role, demotion cleanup) and a newer self role is never overwritten by the saved one, with a test
- [ ] #3 Each finding's Codex thread on #425 points here
<!-- AC:END -->
