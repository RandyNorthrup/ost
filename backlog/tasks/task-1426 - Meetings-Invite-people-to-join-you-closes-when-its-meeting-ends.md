---
id: TASK-1426
title: 'Meetings: "Invite people to join you" closes when its meeting ends'
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-31T09:08:00Z'
updated_date: '2027-01-01T02:12:00Z'
labels:
  - desktop
  - calls
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When you start a meeting on your own (Calendar > Meet now), OST opens "Invite people to join you" over the stage. If the meeting ends while that box is still open, for example because you hang up or End meeting is chosen on your other device, the box isn't closed. The call window is used again for the next call, and the box is still there, with the window dimmed behind it. Until it's closed with X, Escape or a click beside it, it takes the keyboard: push-to-talk (Ctrl+Space) does nothing in the next meeting.

Seen in a test with 0.6.14 on 2026-12-31: a meeting of one's own ended with the box open, the next meeting was joined in the same window, and Ctrl+Space there did nothing.

By reading the code: apart from the person closing it, only a call that moves to another device closes the box (onHandoffChanged in CallWindow.qml); nothing does so at a call's end. 0.6.13 and main have the same code.

Steps:
1. Calendar > Meet now, start the meeting. "Invite people to join you" opens by itself.
2. Leave it open and let the meeting end.
3. Join another meeting.

Not part of this: whether the box closes when somebody joins (TASK-1040).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The box closes when its call ends, however it ends (Leave, End meeting, the other side, an error), and when another call takes the window
- [x] #2 In the next meeting the window isn't dimmed, push-to-talk and the other shortcuts work at once, and the box, opened again there, shows that meeting's link
- [ ] #3 It still opens by itself in a meeting of your own that nobody else is in, and stays open while that meeting goes on
- [x] #4 A QML test covers the end of a call with the box open and fails without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1651): the box closes whenever the window's call is no longer connected (CallWindow.qml: Leave, End meeting, the other side, an error, a new call placed, answered or joined) and when its link changes (InviteDialog.qml: a held call that comes back takes the window while it stays connected, so the first rule doesn't see it). When it opens hasn't changed.

Evidence for #1, #2 and #4: desktop/tests/tst_call_invite_closes.qml opens the box in the real call window with stand-in backends, ends the call in each of these ways, brings a held call back and starts a next meeting: the window isn't dimmed, push-to-talk works at once, and the box opened again shows the new link. 12 of 12 pass on Qt 6.10 and on OST's own Qt. Without the first change 6 fail, without the second 2, without both 9.

Open: #3, a look in a live meeting. A Meet now alone: the box opens by itself, stays 10 s, and goes with its meeting, once by Leave and once by End meeting.

#3 stays open. Not checked live: needs OST signed in to a test account.
<!-- SECTION:NOTES:END -->
