---
id: TASK-1221
title: >-
  Pre-join masking: updates lost while the pre-join is open make its role and
  masking word unknown again
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T15:05:00Z'
updated_date: '2026-12-26T15:07:00Z'
labels:
  - rust
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex security review on #803 (TASK-0901, thread on desktop/src/backend_calling.rs, PrejoinMasking::lost). If the event hub lags or Trouter loses messages while a meeting's pre-join is open, lost() only treats a masking word we haven't had yet as the strict one (hides names). A word already had (the meeting doesn't hide names) and a role already had (you're its presenter) stay as they were. So if the lost updates were the service turning name hiding on, or making you an attendee, step() still lifts or forgets the meeting's kept masking, and its chat shows names to an attendee. The getAllParticipants read after a loss brings no roles and no capability, so it can't correct that.

Rare: the loss and the change have to fall in the same window, while the pre-join is open, so a normal meeting doesn't show a hidden name. A joined call has the same gap on main today: its roster and capability updates come over the same channel, and a lost one is skipped. Nothing reads the call's capability or your role again after a loss.

The way the coordinator proposed: after a loss, anything that ALLOWS names (a role above attendee, the capability off) counts as unknown. No new Lift or Forget comes from it, and one fresh answer that carries both (the pre-join's own preheat request, asked again) decides. Until that answer the chat stays as it is on screen. If it fails, the chat is masked. Asking for the preheat again is a call placement of its own, so this is more than a small change to #803.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a loss, a masking word and a role that allow names, had before the loss, count as not known: no Lift or Forget comes from them, and a lift not done yet waits
- [ ] #2 One fresh answer carrying the capability and your role (the pre-join's preheat asked again) decides; if it fails, the meeting's chat is masked as for a meeting that hides names
- [ ] #3 The joined call does the same after a loss (its capability and your role read again), or the task says why it needn't
- [ ] #4 Tests for a loss after 'doesn't hide' and after 'you're presenter' (pre-join and joined call), each red-drilled
<!-- AC:END -->
