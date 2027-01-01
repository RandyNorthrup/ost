---
id: TASK-1426
title: 'Meetings: "Invite people to join you" closes when its meeting ends'
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-31T09:08:00Z'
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
- [ ] #1 The box closes when its call ends, however it ends (Leave, End meeting, the other side, an error), and when another call takes the window
- [ ] #2 In the next meeting the window isn't dimmed, push-to-talk and the other shortcuts work at once, and the box, opened again there, shows that meeting's link
- [ ] #3 It still opens by itself in a meeting of your own that nobody else is in, and stays open while that meeting goes on
- [ ] #4 A QML test covers the end of a call with the box open and fails without the fix
<!-- AC:END -->
