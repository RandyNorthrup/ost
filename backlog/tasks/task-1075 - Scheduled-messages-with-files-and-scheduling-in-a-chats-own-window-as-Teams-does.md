---
id: TASK-1075
title: >-
  Scheduled messages with files, and scheduling in a chat's own window, as Teams
  does
status: In Progress
assignee:
  - '@close-out-agent'
created_date: '2026-12-24T06:30:00Z'
updated_date: '2026-12-28T03:59:00Z'
labels:
  - compose
  - schedule
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
0.6.4 refuses at Send what OST couldn't schedule, instead of sending it at once without a word (ComposeSend.go: files without a clip; a chat in its own window, whose sends take no schedule; a thread reply with files, clip or not; ComposeBox.sendAsReply). The window no longer offers Schedule message. This task builds what Teams desktop 26334 does instead, measured first: whether Teams schedules a message with files (and how its scheduled draft carries them), whether a scheduled thread reply can carry files, and whether a chat popped out into its own window offers Schedule message and how it sends one. Main only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334 measured on a test PC with test accounts: files with a schedule in a chat and in a thread reply, and Schedule message in a chat's own window; written into this task
- [ ] #2 OST does what was measured: a schedule Teams takes there is taken (no refusal), one Teams doesn't offer isn't offered
- [x] #3 Tests for each path, with red drills; a set schedule is never dropped (ComposeSend.plan carries it on every path)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Files with a time go through the code that schedules a message without files: in a chat, a channel, a thread's reply and a chat's own window.
2. A chat's own window offers Schedule message, keeps the time in its draft and lists the messages waiting.
3. Nothing is sent when the time passes during the upload or another account signs in; the box says why.
4. What is still to be read in Teams (#1), then a live look at each path.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1219): 2026-12-28, together with TASK-1030.
- #3: a_chats_and_a_threads_files_are_scheduled, a_files_message_takes_what_its_box_set, a_chat_windows_message_takes_its_schedule and every_way_with_files_takes_its_time (reads the source: each way a message with files goes hands on the time); in QML test_every_path_carries_a_set_schedule, test_a_scheduled_reply_takes_its_files, test_a_window_schedules_and_its_box_is_empty_after and test_a_windows_draft_keeps_its_time. Our own drills: a window's message without its time, the box's time kept for the next message, and a window's files without their time turned exactly the tests red that were named before. The other paths' drills are listed as red in the report of the cloud agent that wrote the code.
- #2 is built for what is known so far, and stays open until #1 is measured: files with a time are taken in a chat, a channel, a reply and a chat's own window; a chat with a bot no longer offers Schedule message. A Loop component with files and a time is refused, because it would go at once.
- #1 is open, and nothing was sent to Microsoft's servers.

To look at live: a scheduled message of each kind arriving with its file and picture, a scheduled reply with a file, and a window's schedule in both lists.

Known limit: a file from the cloud is shared with the chat when the message is scheduled, not when it goes out, and cancelling the message doesn't take that back. What Teams does there wasn't seen.

#1, read in the code of Teams 26334 on 2026-12-28 (its bundles, not seen live): a scheduled message is an ordinary sendMessage with scheduledSendTime in it, so its files go the same way as any message's. In a chat, each file without a link of its own is shared with the other members (getMessageWithFileShareLinks, an invite) before the message is posted: when it is scheduled, not when it goes out. Deleting a scheduled message calls deleteDraftMessage and nothing else; no take-back of the file's access was found on that path. What the service itself does with the access then can't be read there.

OST does the same with a file from the cloud. A file from this device is shared from the moment it is attached, scheduled or not. Cancelling a scheduled message leaves either shared: the known limit above, kept on purpose as Teams' own behaviour (coordinator, 2026-12-28).

A scheduled message of files alone (Codex on #1219): it goes to the service as a draft without content, and OST took a draft without content for one that was sent or deleted. Once scheduled, it wasn't in the list, so it couldn't be edited or deleted. Now its files tell it apart: it is listed until its time. After its time OST can't know whether it went, because nobody has seen whether the service takes the files off a draft it sent, as it does the text. So it isn't listed or edited from then on; a delete that was already waiting still goes out. Tests: a_message_of_files_alone_waits_until_its_time, files_alone_are_in_the_scheduled_list and a case in a_cancel_whose_time_came_goes_unless_the_list_proves_it_sent. All three are red with the old reading of the list.

To look at live as well: a message of files alone while it waits, and its draft once the service has sent it.
<!-- SECTION:NOTES:END -->
