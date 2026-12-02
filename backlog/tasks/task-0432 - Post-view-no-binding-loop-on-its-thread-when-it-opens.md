---
id: TASK-0432
title: 'Post view: no binding loop on its thread when it opens'
status: Done
assignee:
  - '@claude-channel-leftovers'
created_date: '2026-12-01T23:35:00Z'
updated_date: '2026-12-02T00:29:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0421 (2026-12-01) and in logs back to at least 2026-11-23: opening a post view (PostThread: See details, the post window, a thread window) logs "QML PostThread: Binding loop detected for property \"thread\"". A binding loop means the property is re-evaluated while it is being evaluated, so its value can be stale or computed twice. Find the loop and remove it without changing what the view shows or does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opening a post view (main window, post window, thread window) logs no binding loop for thread or any other PostThread property
- [x] #2 The post view shows and behaves as before (post, replies, read marking, deep links, scheduled replies)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Trace what re-enters `thread` with console.trace on threadKey and threadWindowsJson changes (disk QML, OST_QML_DIR).
2. Break the cycle without changing what is opened or when it is shown.
3. Re-run the post view and post window and confirm no binding loop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Trace (testpc2, OST Test 3, --post-view-test with OST_QML_DIR and console.trace in PostThread):
- The loop: a binding (the reply box's `name`, then `post`) reads `thread` while the view is being made; `thread` reads `threadKey`, whose binding (channelId + rootId) is then worked out for the first time and changes; onThreadKeyChanged calls reopen() -> backend.openThreadWindow -> threadWindowsJson changes while `thread` is still being worked out -> "QML PostThread: Binding loop detected for property \"thread\"" (Conversation.qml:6329, twice per post view). The stack: onThreadKeyChanged <- expression for thread <- expression for post <- expression for name.
- It also closed and reopened the same thread right after (Component.onCompleted's reopen() closed the key the threadKey handler had just opened, dropping its timeline, then opened it again).
Fix (PostThread): onThreadKeyChanged still clears the reply box at once but opens the thread from a 0 ms Timer that belongs to the view (so nothing opens after the view is gone); reopen() does nothing when the key is already the opened one.
Live: after the fix, the post view, the post window (thread window) and Main's Activity/quick-view PostThreads log no PostThread binding loop (r2, r9 runs); the thread loads and shows as before (13 replies of TASK-0420's post, deep link state, read marking: readAtOpen and markRead unchanged). Other binding loops in the same logs are elsewhere and older: SettingsParts.qml:113 Loader y (26 times) and ChatList.qml:1048 Flickable height.

- Not exercised live: a deep link (Activity) and a scheduled reply in the view; their code is untouched and only the thread opening moved by one event-loop turn.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Opening a post view no longer logs "Binding loop detected for property thread" (seen since at least 2026-11-23).

## Cause
While the view was being made, a binding read `thread`; `thread` read `threadKey`, whose first evaluation changed it, and `onThreadKeyChanged` called `reopen()`, which opens the thread in the backend. That changes `threadWindowsJson`, which `thread` reads, while `thread` was still being evaluated, so QML reported a loop. `Component.onCompleted` then closed the just-opened thread and opened it again, dropping its loaded timeline once.

## Fix
`onThreadKeyChanged` clears the reply box at once (as before) and opens the thread from a 0 ms Timer owned by the view; `reopen()` returns early when the key is already open. What is opened, and the view's content, are the same; the thread just opens one event-loop turn later.

## Checked
Live on testpc2 (OST Test 3): post view and post window of TASK-0420's post and a file post; no PostThread binding loop in the logs, the thread and its replies show as before.
<!-- SECTION:FINAL_SUMMARY:END -->
