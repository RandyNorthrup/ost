---
id: TASK-0431
title: >-
  Channels: the post view lists a reply Meet Now's Meeting started rows in the
  thread as Teams
status: Done
assignee:
  - '@claude-channel-leftovers'
created_date: '2026-12-01T23:35:00Z'
updated_date: '2026-12-02T00:29:00Z'
labels:
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0424 (2026-12-01). When a reply's Meet Now starts a meeting in a post's thread, Teams desktop's post view lists the call's "Meeting started" rows among the replies, where they came. OST's post view (PostThread: the main window's See details, the post window, thread windows) drops every started call event from the replies and folds it into the post, so the meeting's start never shows in the thread. Match Teams, checked side by side.

Built so far: PostThread draws a call's end as Teams' row ("Meeting ended: {length}", the video glyph, the Attendance card for the organizer) and treats a channel meeting's own post (a call start as root) as the meeting post. Conversation.qml draws a meeting chat's "Meeting started" row (TASK-0400).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A reply Meet Now's Meeting started row shows in the post view's thread where it came, drawn as Teams draws it (glyph, time, text, sizes), checked side by side with Teams desktop
- [x] #2 A channel meeting's own post (its call start as root) still shows as the meeting post, with no extra start row for it
- [x] #3 The meeting's Meeting ended row and Attendance card are unchanged
- [x] #4 No new meeting or test post is left behind (checked on TASK-0420's existing post; no meeting was started for this task)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' post view for TASK-0420's post (OST test channel), which has a reply Meet Now's starts and ends, in my own pop-out over CDP.
2. PostThread: keep call starts in the replies (only a channel meeting's own start, the post, stays out) and draw them as Teams' start row.
3. Harness --post-view-test to log the view's rows; compare side by side; check a channel meeting post (General) too.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams 26304 on winpc, ost-test1, my own "Open conversation in new window" pop-out of "OST TEST 420 post for reply compose tests", read over CDP, 588 x 493):
- Teams lists every call event of the thread where it came: 8:09 Meeting started, 8:12 Meeting ended: 2m 22s, 8:59 Meeting started, 9:23 Meeting started, 2:20 PM Meeting started, 2:20 PM Meeting ended: 31s (control-message-renderer rows). A start with no end (8:59, 9:23) still shows, with no Join.
- Start row: 48 tall (content 20, padding 8 18, margin 4 0), the filled video glyph (video-20-filled) 20 px at 18, 16 in the brand colour (#5B5FC7), the time 12/16 #242424 at 54, 14 down, then "Meeting started" 12 px after an em space. An end row is 52 tall with the outline glyph in #616161 (as OST already drew it). Control rows have no message chrome (no status bar, no self mark).
Change (PostThread): replies keep call starts (only a start with the meeting post's own call id, in a channel meeting's thread, stays out); a start is drawn as Teams' row (filled brand glyph, "Meeting started", 48 tall); call rows get no highlight mark (OST drew its "mine" brand bar beside OST's own call rows; Teams draws none).
Live (testpc2 WSL, OST Test 3, harness --post-view-test, OST_QML_DIR, virtual mic ost_chleft_mic, own XDG_CONFIG_HOME, BROWSER=/bin/true):
- TASK-0420's post: the post view (main window, 1280 x 680) and the post window (588 x 493) list started 8:09, ended 8:12, started 8:59, started 9:23, started 2:20 PM, ended 2:20 PM in Teams' places, starts 48 tall and ends 52; shots match Teams' pop-out (glyph, time and text places).
- General's newest channel meeting post (1795764829760): still the meeting post ("Meeting in \"General\""), its one row the Meeting ended (52), no start row. OST test channel's newest meeting post (1796163601499): the meeting post, no rows.
- No meeting was started and no post was made for this task.
Left over, not this task: Teams shows three "This message has been deleted." tombstones in that thread (after the post, after 8:12, at the end) that OST's post view doesn't list.

- #3: the end row's glyph, text, 52 height and the Attendance card rule are untouched (code unchanged; the Attendance card itself wasn't seen live, as OST Test 3 organized none of the meetings checked). The one visible change to an end row is that OST's own no longer has the brand "mine" bar, which Teams doesn't draw on control rows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The post view (PostThread: the main window's post view, the post window, thread windows) now lists a meeting's "Meeting started" rows in the thread where they came, as Teams desktop 26304 does, instead of folding them into the post.

## Cause
`replies` dropped every call start (`call_state === "started"`) on the assumption that a start is always the meeting's post. For a reply Meet Now in an ordinary post's thread, the starts are replies, and Teams lists them (winpc, TASK-0420's post: 8:09, 8:59, 9:23 and 2:20 PM starts between the replies and ends).

## Fix
- `replies` keeps call starts; only a start carrying the meeting post's own call id, in a channel meeting's thread, stays out.
- A start row is Teams' control row: filled video glyph (20, brand) at 18, 16, "{time}  Meeting started" (12/16) at 54, 14 down, 48 tall. End rows are unchanged (52, outline glyph #616161).
- Call rows get no highlight mark: Teams' control rows have no message chrome, so OST's brand "mine" bar beside OST's own call rows is gone.

## Checked
Side by side with Teams' own pop-out of "OST TEST 420 post for reply compose tests" (588 x 493) and OST's post view (1280 x 680) and post window (588 x 493) on testpc2: the same six call rows in the same places, starts 48 and ends 52. A channel meeting post in General and one in OST test channel still show as meeting posts with no start row. Harness: `--post-view-test` (`--post-view-text=`, `--post-view-kind=call`).

## Not verified
The Attendance card wasn't seen live (no meeting organized by the test account was checked); its code is unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
