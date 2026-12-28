---
id: TASK-1228
title: 'Threads pane: a thread whose first message has no text can be answered'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-26T23:12:00Z'
updated_date: '2026-12-27T00:53:00Z'
labels:
  - bug
  - desktop
  - channels
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a Threads channel, opening a thread whose first message is only a file, a forward without a note or deleted, or whose first message isn't loaded (a link to an old reply), shows no reply box: nobody can answer there. The box needs the conversation's name to be there (Conversation.qml, the compose's visible: chatName.length > 0), and ThreadsPane gives it the thread's title, the first line of the first message's text: empty in these cases (src/api/messages.rs view_of). Found while testing TASK-0957.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The reply box shows in every open thread, whatever its first message is
- [x] #2 A thread without a text of its own has Teams' title in the pane, in its list and in Replied in thread
- [x] #3 Tests for a first message that is only a file, a forward without a note, a deleted one and one that isn't loaded
- [ ] #4 Seen live: a reply goes out under a first message that is only a file, a forward without a note and a deleted one, with the titles Teams shows
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A test that opens threads whose first message has no text, or isn't loaded
2. The reply box shows in every open thread
3. The title as Teams makes it, in the pane, its list and Replied in thread
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: the backend gives an empty text for a message that is only a file, a forward without a note and a deleted one (src/api/messages.rs view_of), and for a meeting's row; a picture or GIF ("Image"), a clip and a card get words. The compose box in Conversation.qml shows in an open thread now, whatever the thread is called. Teams keeps the box under a deleted first message: its thread compose is turned off by moderation and by a channel being converted only (26334's code), and a deleted post keeps Reply in thread (measured on winpc for TASK-0410).

AC #2: Conversation.threadTitle names a thread as Teams 26334's code does: the text, else "Forwarded a message" or "Sent a file", else "Thread" (deleted, not loaded, nothing to name). The pane's header, its list and "Replied in thread: …" use it; all three were empty. A first message the channel hasn't loaded is taken from the thread's own messages. Not affected: the reply box's placeholder ("Reply in thread" in any thread) and a thread's own window (titled "team | channel").

AC #3: desktop/tests/tst_threads_pane_no_text.qml, 7 cases. On main 6 fail: no reply box (`'its reply box is there' returned FALSE`) for a file, a forward, a deleted message, a meeting's row and a first message that isn't loaded, and an empty row in the list. With the fix all pass, here and on GitHub's Qt 6.10 (run 52027087805, all QML tests). Rust tests: 6096 passed (run 52027084772).

Not checked live in OST, and the titles not measured in Teams.

Live look (with the compose slot):
1. In a Threads channel: a message that is only a file, a forward without a note, and one with a reply that is then deleted. Reply in thread on each: the reply box is there and a reply goes out; the header says "Sent a file", "Forwarded a message", "Thread".
2. The same three in Teams, for the titles.

Built so far: A thread whose first message has no text (only a file, forwarded, deleted, or not loaded) can be answered: its reply box was missing. It is called what Teams calls it: "Sent a file", "Forwarded a message" or "Thread".
Open: the live look.
<!-- SECTION:NOTES:END -->
