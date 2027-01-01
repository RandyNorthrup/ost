---
id: TASK-1128
title: >-
  Activity: a meeting update and a missed-meeting nudge worded as Teams; an
  unknown type never shows raw text
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-25T00:27:00Z'
updated_date: '2027-01-01T04:22:00Z'
labels:
  - parity
  - desktop
  - activity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in slot A+B (2026-12-25 00:18 UTC, testpc2, OST main be65f3dcb's release harness build against Teams desktop 26334.1708, same account OST Test 2, same feed; TASK-0635 #1's notes). Two Activity items read differently: (1) msGraph/privateMeetingUpdated: OST's headline shows the raw <DateTimeRange><StartDateTime>…</StartDateTime><EndDateTime>…</EndDateTime></DateTimeRange> text, where Teams shows '<person> updated <meeting> <date and time range>' (e.g. 'OST Test 1 updated OST 4:13 PM Dec 25, 3:12 AM - 3:42 AM'); (2) call/missedMeetingNudge: OST shows '<person>: missedMeetingNudge', where Teams shows '<person> asked you to join a meeting' with the meeting's name as its place line ('Meeting with OST Test 3'). Ugly, nothing lost: not a hotfix. The two captured items (names replaced) go in as test fixtures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A meeting update (msGraph privateMeetingUpdated) reads as Teams: '<person> updated <meeting>' with the meeting's date and time range, never the raw DateTimeRange text
- [x] #2 A missed-meeting nudge (call/missedMeetingNudge) reads as Teams: '<person> asked you to join a meeting', with 'Meeting with <person>' as its place line
- [x] #3 An activity type OST doesn't know never shows XML or its internal type name: a neutral sentence with the person and the chat instead
- [x] #4 Unit tests with the two captured items (names replaced) as fixtures, and one for an unknown type
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Nudge: its place is Teams' "Meeting with <who asked>" (activity:k2g2uhdzq), not the chat's topic.
2. Meeting update: the Activity row already words the range (Theme.activityPlace); the banner and the desktop notification show the place as it came: word it there too.
3. Fixtures from slot C3's capture (out/a1128.json, names replaced in OST), a QML test of the banner's place, red drills.
4. The Activity check harness logs the place as the row shows it, and the preview.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built so far (#971): points 3-5 (the missed-meeting nudge in Teams' words, an unknown type neutral, Teams' date markup taken out for those only). Points 1 and 2 need the raw feed item from a live slot; they come as their own PR.

- #2 corrected (2026-12-25): it said the meeting's name is the place line. Teams 26334's call processor gives the nudge the location MissedNudgeName, "Meeting with {{displayName}}", filled with the sender's sourceUserImDisplayName; slot A+B's Teams rows read "OST Test 3 asked you to join a meeting … Meeting with OST Test 3". The criterion now names that line.
- #1: the raw DateTimeRange seen in slot A+B was the check harness's log line, which printed the item's place as it came. The Activity row words it (Theme.activityPlace since TASK-0245). The headline is the Calendar app's "{actor} updated", and the meeting's name is the row's preview (Teams: "OST Test 1 updated" / "Design review" / "Dec 1, 11:00 AM - 12:00 PM"). The banner and the desktop notification did show the markup: fixed in this PR.
- Slot C3's capture holds OST's items, not the service's raw ones, and no preview: the fixture's preview is the meeting name Teams showed for such an item.

State check 2026-12-26 (shell, against origin/main babc5d5f7): #3 ticked: #971 on main, src/api/activity.rs's an_unknown_type_reads_neutrally ("Ann sent you an update", "Someone sent you an update" with no person; no type name, no '<') and only_teams_date_markup_is_taken_out. Not met: #2 (main's a_missed_meeting_nudge_reads_as_teams still gives the meeting's name as the place, not "Meeting with <person>"), #1 (the banner and desktop notification's wording, not on main) and #4 (the two captured items as fixtures). In Progress stays.

2026-12-26 (finisher): branch task-1128-meeting-items-r1, rebased onto main 07b85002e without conflicts.
- Built: the nudge's place is "Meeting with <who asked>"; the banner and the desktop notification word a meeting update's date and time range, never the markup.
- #4: the two captured items (names replaced) and an unknown type are fixtures in src/api/activity.rs's tests; the banner's place in tst_activity_banner_place.qml (4 passed, two drills red at their predicted asserts).
- clippy on GitHub green (run 52018669054).
- On a test tree with this and three other finished branches merged: 6098 Rust tests passed, none failed (run 52023746361); all 172 QML test files on Qt 6.10.2 (run 52022686446); CI's qmllint green.
- #4 ticked. Four Rust drills on that tree, each red at the asserts predicted before the run and nowhere else: the nudge's place back to the chat's topic (GitHub run 52026201984), the time range left as markup (GitHub run 52027902321, and once more on a cloud machine), the end's date dropped when a meeting ends on another day, and markup that can't be read kept (both on a cloud machine at 1c9bec740; the undrilled tree there: all Rust tests passed). The last two redden place_words_words_teams_date_markup.
- #1 and #2 stay open for a look beside Teams: a real meeting update and a real nudge in the Activity feed, the banner and the desktop notification.

- Built so far (#1105): #3 and #4 whole; #1 and #2 built, tested and drilled, open for the look beside Teams.

Measured 2027-01-01 04:15-04:17 UTC with the real program against ost-mock-services (commit 7f7fc5f3db, headless sway, Qt 6.10.2; both items pushed as new feed items, the update with Teams' date markup as its place):
- #1, the meeting update: the Activity row reads "Flow Colleague updated" / "Design review" / "Jan 2, 3:00 PM - 3:30 PM", as Teams' row did in slot A+B ("OST Test 1 updated" / "Design review" / "Dec 1, 11:00 AM - 12:00 PM"). OST's banner has the same three texts. Without OST's own banners the desktop's notification reads "Flow Colleague updated", "1/2/2027 3:00 PM - 3:30 PM", "Design review".
- #2, the nudge: "Flow Colleague asked you to join a meeting" / "Meeting with Flow Colleague", in the row, the banner and the desktop's notification, as Teams' row in slot A+B.
- No markup and no type name in any text of the feed. The pictures of the feed and of both banners were looked at; the banner cuts the nudge's long headline with "…".
Teams' side is the earlier slot's; the two were not on screen at the same time.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A meeting update and a missed-meeting nudge read as in Teams in the Activity feed, in OST's banner and in the desktop's notification: who updated which meeting with its date and time, and who asked you to join, with "Meeting with <person>". An unknown type gives a neutral sentence. Built in #971 and #1105 with the two captured items as fixtures; measured 2027-01-01 with the real program against the mock services.
<!-- SECTION:FINAL_SUMMARY:END -->
