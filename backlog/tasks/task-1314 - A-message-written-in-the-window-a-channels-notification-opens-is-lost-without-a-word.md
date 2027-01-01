---
id: TASK-1314
title: >-
  A message written in the window a channel's notification opens is lost without
  a word
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T15:54:00Z'
updated_date: '2027-01-01T03:30:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code, then shown by tests; not seen in a running app yet. With Settings > General > Opening content on New window (not the default), a click on a channel's notification opens a chat's window for the channel. The backend loads chats only there (open_chat_window), so the window stays empty, but its message box works. Its sends (send_chat_window_message, send_chat_window_files, send_chat_window_files_html) return without a word for a channel, ComposeSend.go takes no answer as sent, and the box empties itself: the text and the files are gone. Every channel, since 2026-11-14 (dbebd0384); the 0.6 line has it too.

Backend sends that returned without a word, and what happens to them:
- the three of a chat's window: a channel or a post's thread. Fixed here, they say why and the box keeps everything.
- send_channel_post, send_channel_clip_post (a channel's window), send_thread_reply, send_thread_clip, send_thread_files_html (a post's reply boxes, thread panes and windows): a legacy @thread.skype channel the teams list doesn't have. The same cure, here.
- send_thread_reply_as after its pictures uploaded, the teams list changed since: back in its box, here.
- send_reply, and send_thread_reply from the small reply fields (a channel window's inline reply, Activity's post view, Discover, a card's button), which hand their text over by a signal and empty themselves: the same condition, a task of its own.
- Looked at and fine: the main box's sends (no chat open: no box), a clip's message (answers true or false), scheduled messages (back in the box when not scheduled), forwarding and sharing an app (a toast says what happened), quick messages (given back as not sent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chat's window whose conversation its sends can't write to keeps the text and the files and says why (tests, red without the fix)
- [x] #2 A channel's notification opens the channel's own window with Opening content on New window; a channel whose team isn't listed yet shows in the main window (test, red without the fix)
- [x] #3 The channel's and the thread's sends say why too, and their boxes keep everything (tests, red without the fix)
- [x] #4 Looked at in the running app: a mention in a channel, New window, the click, a reply written and sent there
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Every send that returned without a word says why, and its box keeps the text and the files.
2. A channel's notification opens the channel's own window with Opening content on New window.
3. Tests for each, red on the code before.
4. Look at it in the running app.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: every send that returned without a word in a chat's window, a channel's window and a post's replies says why, and the box keeps its text and files (backend_chat.rs, ComposeSend.qml, ComposeBox.qml, ChannelWindow.qml, ChatSharedTab.qml); a channel's notification opens the channel's window (Main.qml). Tests: two in backend_chat_refusal_tests.rs, six in send_says_no.test.mjs and conversation_window.test.mjs, and tst_compose_box_refusal.qml and tst_compose_send.qml; each red on the code before, and red with a fault put in: a chat's window that takes a channel, a window's file send without its answer, a channel's post that doesn't ask. Open: #4, the look in the running app.

#4, two tries (2026-12-29 and 2026-12-31, OST Test 2 writes in OST test channel and mentions OST Test 3, whose OST shows Notes and has Opening content on New window): NOT RUN, OST Test 3 got no notification in 40 s, so there was nothing to click. On 2026-12-31 its log shows three chat pushes 2 s after the post, at least one of them for the channel, none with a new message from somebody else (new=0): the code that makes the notification was never given the post. Not known yet: what those pushes held, whether the service took the mention, and how that account has the channel set (hidden, notifications). A next try logs the pushes (debug, "chat push classes") and reads the channel settings of the account first.

#4, looked at in the running app against the mock (2027-01-01, cloud run mockrun, the real program against ost-mock-services; main f3593b13b1 with e78431b9dd, the message box's next change, on it): with Opening content on New window a colleague's post in a channel mentions the account. Two ways, each looked at in its pictures: OST's own banner, and the desktop's notification (a stand-in notification server that presses its Open). Both times the channel's own window opened and no chat's window, a reply was typed into the post's box and sent, the box was empty after it, the reply stood once under the post, and the service got exactly one message, in the mention's thread. With the fault put back in (a channel's notification opens a chat's window) the same run failed at the window, as predicted before it. Not checked live: the real service gave OST Test 3 no notification in two tries (above), and why isn't known; the mock can't tell.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
With Opening content on New window, a click on a channel's notification opens that channel's own window, where a reply can be written and sent, instead of a chat's window that took the message and lost it. Every send that used to return without a word, in a chat's window, a channel's window and a post's replies, now says why, and its box keeps the text and the files. Looked at in the running app against the mock services, for OST's own banner and for the desktop's notification. Not explained yet, and a task of its own: in two live tries the service's pushes held no new post for a mention in a channel, and OST showed no notification.
<!-- SECTION:FINAL_SUMMARY:END -->
