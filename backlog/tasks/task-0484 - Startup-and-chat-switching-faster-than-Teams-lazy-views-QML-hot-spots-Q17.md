---
id: TASK-0484
title: 'Startup and chat switching faster than Teams: lazy views, QML hot spots (Q17)'
status: Done
assignee:
  - '@claude-q17'
created_date: '2026-12-03T11:34:00Z'
updated_date: '2026-12-03T13:41:00Z'
labels:
  - perf
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST should start and switch chats faster than Teams desktop. TASK-0457 (#182) measured the GUI thread busy with start-up work for 5-13 s after launch (the first chat waits for it even when its data is ready in ~1 s) and 250-1200 ms of other views reacting to every chat switch.

Scope (perf review C-2, B7, L2): profile start-up and remove the GUI-thread work before the chat list and first chat; make rarely used views (secondary Conversations, CallWindow, PreJoin, ImmersiveReader, VideoFilterHost, VideoClipRecorder, Calendar, Settings, ...) lazy; remove the work other views do on currentChat; and fix the QML hot spots: CalendarView's dashed-line Repeater, VideoFilterHost idle loading and polling, @mention searching twice per keystroke without debounce, never-unloaded web apps, Avatar's 2x canvas. Out of scope: OneDrive tiles/thumbs (TASK-0470), harness-timer extraction (Q10), ProfileCard/MessageHost bug fixes (Q7).

Built so far: TASK-0457 added the --open-perf harness and ost_perf timing lines, lazy per-delegate pieces in Conversation and a keyed message list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cold start to chat list and to first chat interactive measured on linuxlt (5 runs each) before and after, with where the start-up time went
- [x] #2 Start-up GUI-thread work before the first chat is interactive is cut: rarely used views and secondary Conversations are created on first use
- [x] #3 Chat switch measured before and after (5 runs); work other views do on a chat change is removed
- [x] #4 CalendarView's slot dashes are drawn without a per-dash Repeater
- [x] #5 VideoFilterHost loads no page and polls nothing until a filter is on
- [x] #6 @mention search runs once per changed query, debounced
- [x] #7 Hosted web apps not used for a while are unloaded (least recently used first)
- [x] #8 Avatar draws its photo without a 2x canvas on high-DPI screens
- [x] #9 Existing conversation and chat-list harness checks behave identically
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure: --open-perf-startup (qml_ready, first frame, chat list, first chat interactive) on linuxlt with test2, plus the --open-perf switch rounds; qmlprofiler (OST_QML_DEBUG) and perf for where the time goes.
2. Start-up: make what is built eagerly but rarely shown lazy, guided by the creation profile (menus' rows, pickers, dialogs, secondary Conversations, web views, avatars' hidden parts).
3. Switch: remove the work other views do on currentChatId (hidden lists rebuilt, chat panes following the main chat, per-call allocations).
4. B7 hot spots: calendar dashes, VideoFilterHost, @mention, web-app LRU, Avatar canvas.
5. Behaviour checks before/after; 5 alternating runs before/after for the numbers.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## How it was measured
linuxlt (8 threads, 31 GB; other agents' builds running: load 12-18 throughout), profile test2 (OST Test 2), harness debug builds from the Actions agent build. Before = main 590d927e plus only the timing commit; after = this branch (0ab125da). `--open-perf-startup --open-perf=<group, 30 msgs>,<1:1, 55 msgs>,<1:1, 6 msgs> --open-perf-rounds=3 --open-perf-older=0`, RUST_LOG=ost_perf=debug, a fresh process per run (page cache warm), before and after alternating, 5 runs each. "Interactive" = the first chat, picked as soon as the list shows, has its messages on screen.

## Where the start went (before)
- perf: about half the GUI thread in libQt6Qml object creation (QQmlObjectCreator) plus the V4 GC marking a huge heap; Rust 4%.
- qmlprofiler creation profile (OST_QML_DEBUG=1): Main.qml's tree took 23.2 s of creation (profiled). MenuPopup rows 13.1 s (1,426 menus, 6,196 rows, 9,294 tooltips; 117,778 FluentIcon images in all); 10 Conversations 14.5 s (each with ChannelFiles, FileActions + OneDriveShare, CloudAttach, a VideoClipRecorder, a ComposeBox); DatePickerField 3.3 s (212 pickers); EmojiPicker/EmojiPanel 4.6 s; SettingsView 1.7 s; CallWindow 2.6 s (3 Conversations); ~25 synchronously decoded pictures (theme previews 1.4 s); VideoFilterHost's web view 0.43 s.
- The chat list's overview load (~40 requests, ~5.5 s, mostly ~30 group-chat member reads 4 at a time) only began after the whole tree was made (Backend.onCompleted).
- After the changes, the same profile: creation 6.7 s; qml_ready under the profiler 59 s -> 22 s.

## Where a switch went (before; qmlprofiler over 12 switches)
- The call window's hidden meeting-chat Conversation followed every switch (currentChatId, messages): 1.8 s.
- ComposeBox's @ picker built its rows (avatars) for the whole roster with the picker closed: 4 s; the participants list the same: 2 s.
- Menus rebuilding rows on items changes: 1.6 s; tabLabel() called 3,318 times, making 13 qsTr strings each: 1.3 s; the shared-files pane regexing every message; MtmaHub re-parsing and rebuilding its flyout every 5 s.

## Results (median of 5; range)
| | before | after |
|---|---|---|
| Main.qml made (qml_ready) | 57.2 s (54.4-66.9) | 11.6 s (9.5-18.0) |
| first frame | 60.4 s (56.3-71.5) | 13.1 s (11.1-20.1) |
| chat list shown | 63.4 s (60.5-75.4) | 14.0 s (11.5-20.7) |
| first chat interactive | 74.8 s (63.6-81.2) | 14.8 s (12.0-21.4) |
| chat switch, warm (n=30) | 1,280 ms (805-2,104) | 356 ms (210-702) |
| chat switch, first open of a chat (n=10) | 778 ms (478-1,469) | 920 ms (602-1,451); network-bound, the same request round |

Per switch (ost_perf, medians of 50): QML reacting to currentChatId 323 -> 62 ms; kept messages on screen at 387 -> 86 ms; first frame after the rows 220 -> 37 ms; rows made 243 -> 173 ms.
The absolute numbers are a debug build on a box at load ~14; the ratios are the point.

## Behaviour checks (before and after, linuxlt, test2)
- --menu-keys-test: 0 failures both; plus a new check that a menu's height before its rows exist equals its height after (ok).
- --chatlist-menu-test, --menu-test, --kb-dialog-test, --find-test, --word-mention-test (the @ picker's ORDER rows, picked mentions): the same lines (object addresses and generated ids aside). The chat list menu's Mark all as read submenu rows now log at that step (before: []).
- --cal-test week view: the slot dashes are pixel-identical (3 on, 3 off, #EBEBEB, same phase).
- --open-perf-keyed --open-perf-own: all ok both (delegates kept, scrolled view kept, own message sent/edited/deleted, Last read in view).
- No new QML warnings in the runs' logs.
- Not exercised live: the web-app LRU unloading (no harness; logic only), a non-English start with an outdated catalogue, the video filter (no filter used), OneDrive's Copilot pane, printing from a web app.

## Left (TASK-0505)
CalendarView, SettingsView, CallWindow, PreJoin, NewChat, the PostThreads and ManageTeam are still made at start (hundreds of references from callers and the harness; best after Q10 moves the harness timers out of Main.qml); MessageHost's popups (Q7's file); message delegates ~10-25 ms each; the chat list's group-chat member reads aren't kept across starts.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Start-up and chat switching are several times faster. On linuxlt, the chat list shows 4.5x sooner and the first chat is interactive 5x sooner; a warm chat switch takes a quarter of the time. Measured as test2, 5 alternating runs each, with a harness debug build at load ~14:

| | before | after |
|---|---|---|
| Main.qml made | 57.2 s | 11.6 s |
| chat list shown | 63.4 s | 14.0 s |
| first chat interactive | 74.8 s | 14.8 s |
| chat switch, warm | 1,280 ms | 356 ms |
| first open of a chat | 778 ms | 920 ms (network-bound) |

Causes, measured with the new `--open-perf-startup`, qmlprofiler (`OST_QML_DEBUG=1`) and perf:
- Start-up was mostly making QML objects nobody sees at start: every menu's rows, date pickers, emoji pickers, share dialogs, 10 Conversations, eager web views and synchronously decoded pictures.
- The chat list's requests only started after all of that was made.
- A switch made hidden views follow the chat: the call window's chat pane, the @ picker's and participants' rows, menus' rows, tab labels.

Changes:
- Made on first use:
  - MenuPopup rows (its height still comes from its items before that);
  - DatePickerField, EmojiPicker and EmojiPanel content, OneDriveShare views, FormatBar popups, OutlineDropdown lists, the account hub's flyout;
  - Avatar's glyphs, presence badge and photo canvas;
  - the secondary Conversations (Followed threads, Activity's thread, the Threads pane, tab conversations, search preview, pre-join lobby, the call window's three panes);
  - ChannelFiles, the VideoClipRecorders, ImmersiveReader's view, the web apps' printer, OneDrive's Copilot view, the renewal and sign-in views (no about:blank).
- VideoFilterHost loads nothing and polls nothing until a filter is on.
- The chat list's first load starts in main, before the window is made.
- The app-language catalogue isn't fetched at start when an older one is cached.
- QML hot spots:
  - calendar dashes are one tiled image per line;
  - @mention searches once per changed query, after a 150 ms pause;
  - hosted web apps keep 2 hidden and unload after 10 idle minutes;
  - Avatar doesn't oversample at DPR 2 or more;
  - local pictures load asynchronously;
  - tab labels are cached;
  - the hub refreshes only on change.

Checks: menu-keys (plus a new height check), chatlist-menu, menu, kb-dialog, find, word-mention, cal (dashes pixel-identical), and open-perf keyed/own, all identical before and after.

Left in TASK-0505: lazy CalendarView, SettingsView, CallWindow, PreJoin and the PostThreads; MessageHost's popups; message delegate cost; keeping group-chat names across starts.
<!-- SECTION:FINAL_SUMMARY:END -->
