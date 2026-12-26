---
id: TASK-0901
title: A hidden-name meeting's chat opened before joining is masked (after TASK-0642)
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-19T05:54:00Z'
updated_date: '2026-12-25T19:40:00Z'
labels:
  - meetings
  - chat
  - privacy
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gap left by #425 (TASK-0642), from Codex security review thread PRRT_kwDOVjHDr87EOsHa (2026-12-15): OST learns a meeting's masking (maskIdentitiesForRole and the roster's isIdentityMasked) only from a joined call (identity_mask::set runs from the call's remasking), so an attendee who opens a hidden-name meeting's chat before ever joining it gets no mask: for_chat() is empty and the chat's messages, members, typing, reactions and search show as the service gives them. Not a regression (before #425 OST masked nothing). Failing closed on every meeting chat would make OST worse than Teams for everyone, so the meeting's masking has to be learned at chat open.

Teams' bundle (read-only pass, 2026-12-19, the Teams web chunks extracted 2026-12-15 in ~/.cache/ost-agents/passkey/twjs; not the 26334 desktop build itself): Teams knows a meeting hides names only from the call: isMeetingAnonymized(call) = !!call.meetingDetails.meetingCapability.maskIdentitiesForRole (chunk 793351, used by handleAnonymizedAttendees to raise the attendee alert), and each participant's isIdentityMasked / nonMaskedId / nonMaskedDisplayName / maskedIdSeqNumber from the roster (calling-roster, calling-electron, 648378). No chat or thread property is read for it: no chat chunk references maskIdentitiesForRole, isIdentityMasked or an anonymized flag, and nothing reads a mask flag from the conversation's properties or meetingInfo. So Teams itself does no client-side masking of a meeting chat before joining; whatever an attendee sees there is what the chat service gives. Next step: check live (once a tenant offers Hide attendee names) whether the chat service masks members and messages for an attendee before join; if it does, OST already matches Teams and this closes with that evidence; if not, learn maskIdentitiesForRole at chat open from the meeting's details (the call's meetingDetails as the pre-join reads it) and mask by it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Live, re-confirmed on the current Teams desktop build: what the chat service gives an attendee in a hidden-name meeting's chat before joining (members, messages, typing) is recorded against Teams desktop (the bundles, Teams 26304 desktop and Teams web, show Teams does no client-side masking there)
- [ ] #2 If the service doesn't mask it: OST learns the meeting's maskIdentitiesForRole at chat open and masks the chat by it before any join, without masking chats of meetings that don't hide names
- [ ] #3 A test covers a hidden-name meeting chat opened before joining
<!-- AC:END -->
