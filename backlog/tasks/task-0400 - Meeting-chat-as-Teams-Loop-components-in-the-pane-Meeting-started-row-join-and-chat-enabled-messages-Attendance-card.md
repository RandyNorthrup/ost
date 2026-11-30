---
id: TASK-0400
title: >-
  Meeting chat as Teams: Loop components in the pane, Meeting started row, join
  and chat-enabled messages, Attendance card
status: In Progress
assignee:
  - '@t400'
created_date: '2026-11-30T05:44:00Z'
updated_date: '2026-11-30T06:27:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope D), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditD.md, under its D-number, with screenshots and text dumps in audit/shots-D/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 D-09: The in-meeting chat pane's compose (and a chat pop-out's) offers Loop components, as Teams desktop does it, checked side by side
- [ ] #2 D-10: A meeting chat shows "<time> Meeting started" while the meeting runs, as Teams desktop does it, checked side by side
- [ ] #3 D-11: Your own join to a Meet now chat reads "<name> joined the conversation." where Teams says so (not "was invited to the meeting"), as Teams desktop does it, checked side by side
- [ ] #4 D-12: The meeting chat shows Teams' control message "Chat has been turned on for this meeting.", as Teams desktop does it, checked side by side
- [ ] #5 D-13: The Attendance card under "Meeting ended" appears only where Teams shows it (not under a solo Meet now), as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 bundles (121919 control messages ma/za/da/Ga, 212529 $t, 591536 attendance chiclet, services-meeting-artifacts recalcHasAttendanceReport, config-prod).
2. Rust: AddMember self-join as its own kind (SelfJoined: "joined the conversation." everywhere, PersonAdd icon); MeetingPolicyUpdated parsed and worded as Teams ba; unit tests.
3. QML: Meeting started row in meeting chats until the call ends; Attendance card only for organizer/co-organizer, chat > 2 members, 5 min after the end; Loop components in the meeting pane and chat pop-out (chat window send carries the component).
4. ids.json rows for the new strings; spec in messages-and-composer.md.
5. Harness --meeting-chat-parity-test (+ --meeting-chat-rows, --meeting-chat-stay, --meeting-chat-loop); live check OST (ost-test1, linuxlt Xvfb) vs Teams desktop on winpc (ost-test1).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the meeting chat pane, Loop compose in the main chat (ComposeBox popup-semo; Conversation.qml turns it off with loopHost: !popout && !threadRoot && !pane), the MemberJoined / TopicUpdate system messages (messages.rs: meeting chats always use "was invited to the meeting"), the call-ended row and AttendanceCard (shown for every meeting-chat call end you can see attendance for). Conversation.qml annotate() drops a call's "started" event unless it is a huddle or an event chat; nothing renders the chat-enabled control message.
<!-- SECTION:NOTES:END -->
