---
id: TASK-1238
title: >-
  Calls: answering when you're called into a running meeting ends the call at
  once
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-27T01:23:00Z'
updated_date: '2026-12-31T20:45:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When someone in a running meeting (a Meet now) adds you from its People pane, OST rings; answering ends the call 7 ms later ("answering a group call: joining its conversation thread=19:meeting_...@thread.v2", then "group call ended: Not a group chat"). Seen 2026-12-27 00:51 UTC with 0.6.8 (test1 in a Meet now in Teams desktop invites test5); main has the same code. The ringing invitation names the meeting's thread; group_thread_of (src/calling/incoming.rs) takes any 19:...@thread.v2, so answer_rung (desktop/src/backend_calling.rs) sends it to start_group_call, which refuses a 19:meeting_ thread (is_group_chat in src/calling/outgoing.rs). Teams' own callee joins the meeting in this case; how (groupChat.threadId plus messageId, the invitation's conversationController or joinUrl, or the attach and media answer as Teams Rooms does) is to be read from Teams' web bundle. A channel meeting (19:...@thread.tacv2) that rings you is the same question: group_thread_of leaves it out today, so what OST does there is to be found out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Answering a ringing invitation into a running meeting puts you in that meeting as Teams does: its call window, roster, and its lobby and consent rules; the invitation's end is not taken as our call's end
- [x] #2 An invitation whose thread is a meeting's (19:meeting_..., also a channel meeting's @thread.tacv2) never goes to the group-chat call path; a test, red on the old code, holds this
- [x] #3 What Teams' callee does with such an invitation (the coordinates it joins with) is written in the task's notes, with where it was read
- [ ] #4 Live: Teams calls OST into a Meet now from its People pane; OST answers and is in the meeting with sound both ways
- [ ] #5 An answered meeting call follows the meeting's lobby and recording-consent rules as a placed or joined one does (recording consent: TASK-1200's answered-call consent on main)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What Teams' callee does with an invitation into a running meeting (read in Teams' web calling bundle, its calling-platform chunk, 2026-12-26):
- acknowledge() sets the call type from the invitation, setCallType(isMultiParty ? 2 : 1), then sends the attach.
- The attach carries additionalActions: [{ name: "join", url: conversationInvitation.conversationController }]; the media answer to the meeting's offer then goes out as in a 1:1 call.
- Nothing there branches on groupChat.threadId: no group-chat join.

OST's attach already sends that body and its answer already answers a meeting processor's offer, so the fix is the routing: group_thread() names group chats only (outgoing::is_group_chat); meeting_thread() names the meeting's thread (19:meeting_...@thread.v2, or a channel meeting's @thread.tacv2) and the desktop gives the answered call the meeting's window.

Evidence (cloud run at 8373ae782, rebased unchanged as c0a7cafda): CI's test command 4735 teams-cli and 1197 ost-desktop tests passed, 0 failed; both clippy commands 0. Drill D1 (the old routing: the is_group_chat filter taken out) turned all three new tests red at their own asserts; D2 (the desktop's meeting mirror emptied) turned only the backend test red.

Open for AC #5: the lobby list (refresh_lobby asks only the placed call's lobby_request), the meeting capability (apply_capability only on the placed call) and join-time checks (enforceConsentToJoin, captcha: only on the join path) don't reach an answered call. Recording consent for answered calls comes with TASK-1200's port to main.

Built so far (#1131): the routing fix and its three tests, rebased onto aa9513c17 unchanged (fcb27f8da); run p1238c at 9cdd135f0: cargo check engine, desktop, workspace and audio-only 0, both clippy commands 0, the three tests' modules 6 and 76 passed, 0 failed. Left: the live leg (AC #4, Sunday's slot) and AC #5.

Added in #1131 (three findings in its review): the attendance list, Raise hand and reactions, and what a meeting asks before it lets anyone in.

What reset_meeting_view() clears for a joined meeting, on an answered one:
- Cleared now, by the same clear_meeting_state() (also for a call placed and a chat's group call): end reason, attendance list, lobby people, videos, speakers, speaking, signing, who shares, muted by the meeting, speaking while muted, lock, attendee restrictions, renaming, timer, the AI, Copilot and Facilitator flags, Interpreter, the town hall's stream, transcript. The raised hand too (a held meeting's).
- Cleared before already: join link, options, chat link, invite link, meeting info, phone, event, notes link, lobby thread, controls (MeetingLinks::answered); policy state, sharing rules, consent, captions, recording and transcription (answer_rung); roster and the hand's pending state (as it rings); thread, chat members, kind of call, title, mute (the answer's own).
- Not needed: the lobby join's switch (kept by meeting; no lobby is shown), the notes pane's flag (a joined meeting's), the stream's proxy (a held town hall needs it on its way back).
- Known: the breakout rooms' list of a meeting joined before can stay; its controls aren't offered on an answered meeting.
A meeting held for the answered one takes its attendance list along and brings it back.

What the meeting toolbar and its menus offer on an answered meeting:
- Over the answered call's own links now: Raise hand, Lower hand, reactions. So before already: captions, chat, People, invite, recording consent, screen and window share, camera, give and take control of a screen, mute, dial pad, joining what others share.
- Not offered (they need a join's links): Controls and Meeting options, Meeting info, Notes, Copilot, Facilitator, Interpreter, breakout rooms, recording and transcription, the transcript pane, timer, RTT, Call me, starting or ending an event, Sign language mode (its role and signing events), Mute all, mute, spotlight, role, remove, attendee limits, lower hands, lock, the lobby's Admit and Deny, renaming, presenter modes, Whiteboard, PowerPoint Live, Excel Live, Annotate, Leave on all my devices, End meeting.

A meeting that asks before it lets anyone in (enforceConsentToJoin, enableCaptcha): Teams reads both flags on any call, but its question is part of the pre-join only (calling-app: its dialogs open in the PreJoin, TransferPreJoin and CompanionSelection screens, and the answer goes out with that join). Its callee has no question in the call. So OST doesn't answer such an invitation: when the attach's answer, or an update while it rings, names a check, the invitation is declined, no media starts, and the meeting's Join page opens and asks. Closed there, nothing is joined.

That question can come at any time after the attach, so it is looked for while the invitation rings, again before the answer goes out and before its media opens, and once more under the lock the call is stored under. Asked while the answer is out, the mic is shut, the call isn't taken on and the Join page asks.

The meeting's capability on an answered call (lock, attendee restrictions, sharing rules, reactions, presenter limits, hidden attendee names): from the attach's answer, then the updates kept while it rang and was answered, then its own, also while it is held. Copilot, Facilitator and renaming stay off, as they go over a join's links. Nobody of a meeting being joined or answered is listed (roster, chat members, suggestions, shared content) before it has said whether it hides attendee names.

A recording's question that comes before the answered call is stored (while the invitation rings, or while the answer is out) shuts the mic its media starts with at once; an unmute can't open it until the call is here and its window asks.

Left for AC #5: the lobby list of an answered call.
Left for later: Sign language mode on an answered meeting. The published role (Signer or Interpreter, with its pairing) and the "is signing" events go over a join's links today; the answered call has a publishState link of its own (Raise hand uses it), so both can be sent over that, and the mode offered again.

An offer with SDES keys (no DTLS) is answered the same way: its media has the answer's mute from its first frame, so a question that comes while the answer is out shuts it before anything is sent.

#1131 is on main (2026-12-31, 5209f03c04). Checked at its head: CI and CodeQL green, Coverage green one test line earlier. State check 2026-12-31 (main 5209f03c04): In Progress is right, as AC #4 waits for a live call from Teams and AC #1 and #5 for the lobby list of an answered call.

Known: a recording's question that comes while the answer is out shuts the mic at once, but until the answered call is stored the call window can still show the mic as on.
<!-- SECTION:NOTES:END -->
