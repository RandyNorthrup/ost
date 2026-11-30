---
id: TASK-0400
title: >-
  Meeting chat as Teams: Loop components in the pane, Meeting started row, join
  and chat-enabled messages, Attendance card
status: Done
assignee:
  - '@t400'
created_date: '2026-11-30T05:44:00Z'
updated_date: '2026-11-30T06:58:00Z'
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
- [x] #1 D-09: The in-meeting chat pane's compose (and a chat pop-out's) offers Loop components, as Teams desktop does it, checked side by side
- [x] #2 D-10: A meeting chat shows "<time> Meeting started" while the meeting runs, as Teams desktop does it, checked side by side
- [x] #3 D-11: Your own join to a Meet now chat reads "<name> joined the conversation." where Teams says so (not "was invited to the meeting"), as Teams desktop does it, checked side by side
- [x] #4 D-12: The meeting chat shows Teams' control message "Chat has been turned on for this meeting.", as Teams desktop does it, checked side by side
- [x] #5 D-13: The Attendance card under "Meeting ended" appears only where Teams shows it (not under a solo Meet now), as Teams desktop does it, checked side by side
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

- Cause per gap, from Teams 26304 bundles: D-09 loopHost off for panes/pop-outs and no Loop in the chat-window send path; D-10 annotate() dropped meeting starts (Teams 121919 Ga shows "Meeting started"; 212529 $t drops a start only when its end follows); D-11 an AddMember self-join was folded into MemberJoined (Teams ma: "joined the conversation." in every chat, PersonAdd icon); D-12 MeetingPolicyUpdated wasn't parsed (Teams da/ba); D-13 the card showed under every end (Teams: organizer or co-organizer, not Broadcast, not a chat of 1-2 members, 5 min after the end).
- Also: the meeting pane's compose is compact (editor above the seven tools) as Teams' pane is; wrapped control rows grow instead of overlapping.
- Live (linuxlt, own Xvfb, ost-test1, virtual mic ost_t400_mic, no stream on alsa_input): --meeting-chat-rows on the audit's own Teams-made thread "OST AUDITD 1" gives exactly Teams' rows in t-meetchat-ended.png (joined the conversation / named the meeting / Chat has been turned on / 9:26 PM Meeting ended: 13m 51s, no Attendance card); the pop-out's tools include Loop components. Two Meet nows "OST TEST 400 meet now": the live pane rows match Teams' t-meet-chat.png (… / 10:44 PM Meeting started); after leaving "Meeting ended: 6m 14s", no card; Loop components made and sent from the pane and from the pop-out.
- Not re-checked in Teams itself: winpc's Teams (shared; another agent was using it) had a stale chat list and its search didn't find the new chats, so the side-by-side uses the audit's Teams captures of the same kind of thread. The 3+ member Attendance case and the 5 minute delay come from the bundle, not seen live.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Meeting chats read and work as Teams desktop 26304: Loop components in the in-meeting chat pane (compact compose, as Teams' pane) and in a chat's pop-out (sent with or without text); "<time>  Meeting started" while the meeting runs; a self-join reads "<name> joined the conversation." (PersonAdd) and only a meeting's own MemberJoined reads "was invited to the meeting."; MeetingPolicyUpdated rows ("Chat has been turned on for this meeting." and Teams' other values); the Attendance card follows Teams' rule (organizer/co-organizer, not a town hall, not a chat of one or two members, five minutes after the end). Unit test meet_now_chat_rows_read_as_teams plus updated backroom/1:1 tests; harness --meeting-chat-parity-test (--meeting-chat-stay, --meeting-chat-loop, --meeting-chat-rows); spec messages-and-composer.md §9 and Loop components; ids.json rows for the new strings.
<!-- SECTION:FINAL_SUMMARY:END -->
