---
id: TASK-1038
title: >-
  The form shows a relative or numbered series as another rule, and saves that
  rule when its repeat is edited
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-23T17:51:00Z'
updated_date: '2026-12-31T11:05:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MeetingForm's fromGraph reads Graph's relativeMonthly and relativeYearly patterns as absolute ones on the series' start day, and drops a numbered range's count: "the first Monday of each month, 12 times" opens as "Occurs every month on day 4" with no end (seen in MeetingForm.qml's fromGraph and summary, 2026-12-23). So the panel shows a rule the series doesn't have. Any edit of the repeat other than moving its Start date (Until, Remove end date, the interval, the unit, the weekdays) builds the form's reading and sends it, turning the series into that absolute, endless one. Teams 26334's own panel is the reference for what it shows for such a series and what it lets you change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A relative monthly or yearly series opens showing its own rule (which weekday of the month, and the month), or a plain statement that the form can't show it, never another rule
- [ ] #2 A numbered series shows its count, or says it ends after N times
- [ ] #3 Editing such a series' Until, or removing its end, keeps its pattern; an edit the form can't express keeps the series as it is and says so
- [ ] #4 Tested at the request level on your own calendar, team events and Teams for personal use, with red drills
- [ ] #5 One live save on a team's calendar: a channel meeting's relative series gets another end (Until) in OST, for all events in the series; read back, it has the rule and the end the form said; then it's deleted
- [ ] #6 One live save with a Teams for personal use account: an event of a relative series gets another title in OST; read back, the series still has its rule; then it's deleted
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 (coverage, at the coordinator's request): the form's words in 0.6.5 (kept_repeat_text, 14b6f8319) always come from kept_ews (ews_kept_recurrence, Outlook's update). A channel meeting's series saves through team_event_changes, and a personal account's through personal_update_body; both use mt_kept_pattern and mt_kept_range. The two agree except where Outlook refuses and the middle tier doesn't. Example: yearly every 2 years. ews_kept_recurrence returns None for a yearly rule with interval other than 1, so the words show the rule as read; mt_kept_pattern writes interval 2 where the pattern holds one, so a channel meeting's save does change it. This task's summary takes its words from the path the save will use (team or personal: the mt_* result in Graph's words), not only from kept_ews.

2026-12-25 (calendar): the ACs read against the branches (1098 at 95c996b4b, the count-left work on top at a23f068f8; code read, no new run).
- #1, your own calendar: met by the day-of-month choices work (1098): fromGraph reads a relativeMonthly or relativeYearly rule through RepeatChoices.readChoice and the panel shows it ("On the fourth Thursday"); a shape it can't show stays as read (tst_calendar_repeat_choices). A team's event is read through Graph too (lowercase Graph names), the same code. A personal account's form gets recurrence null (calendar.rs, "the middle tier's repeat isn't the form's Graph shape; the form shows none"): neither its rule nor a plain statement, so #1 is open there.
- #2: open. meeting_info::recurrence_text has no words for a numbered range: "12 times" shows as no end. Teams' own words for a numbered series are what slot tl1 (2026-12-26 00:05 UTC) reads, under the task on Outlook's time line saying a kept series in its own words. The number LEFT for this and following is done in the task that measures this-and-following of a numbered series.
- #3, your own calendar: met by the task that keeps a series' rule and count when its interval changes (SeriesKept.marked, kept_ews; Rust kept tests and tst_calendar_kept_words); an edit Outlook refuses errors with KEPT_REPEAT_REFUSED and nothing is sent. A team's event and a personal account's: the save keeps the pattern and the range as read (mt_kept_pattern, mt_kept_range; calendar_kept_rule_tests.rs has RelativeMonthly cases), but the form's words still come from kept_ews, Outlook's path (coverage's note above): open.
- #4: request-level Rust tests for all three paths; red drills on your own calendar's (rel1/rel2 live). Team and personal have no drills and no live run yet.
Left: the personal form's statement (#1), numbered words after tl1 (#2), words from the save's own path for team and personal (#3), their drills (#4).

2026-12-25 (calendar), on task-1038-mt-words (466d05a1c, ca756586a): #3 for channel meetings, the words and the update follow one savePath (outlook, middleTier, form). #1 for a personal account's series: it says "Repeats by this series' own rule, which can't be shown here" instead of "Does not repeat"; these are OST's words, Teams' wording for a series whose rule it can't show is not measured. The sent meeting's channel field is locked; Teams' own is an open point in the date-popups keyboard task's notes.

2026-12-26 (finisher), on main's shape: task-1038-mt-words-r1, on top of the count-left branch; ported from 939f9823f, 798c24d19, 3d281413c and the two-yearly test (e462e07ea). Main's row and time line words are kept.
- #3, a channel meeting: the form's words come from the rule its own save sends (savePath), so every two years with a new Until says the new end, as the save sends it.
- #1, a personal account's series: "Repeats by this series' own rule, which can't be shown here", never "Does not repeat" (OST's words; Teams' aren't measured).
- A series every two years keeps that when edited on all three paths (test).
- #2 stays open: the repeat box's sentence (recurrence_text) has no words for "12 times"; the time line says its last day.
- QML drills (2026-12-26, each red at its predicted assert, nothing else red): the iCalUId sent whatever the path, the middle tier never named, kept words on the form's own path, a sent meeting's channel field left open, "Does not repeat" for an unread series.
- Rust, cloud run on Ubuntu 26.04, 2026-12-27, on the tree with this and the form's words together: 1199 desktop and 4741 engine tests passed, clippy both ways, qmllint nothing above the baseline, all 168 QML test files on Qt 6.10.2. Four drills, red at their predicted asserts: the middle tier never asked, its words taken from Outlook's rule (this also reddened the form's own test of the same words, not predicted), the range without its kind, and a yearly rule sent whatever its count.
- Not checked: no live save on a team's calendar or a personal account (#4's live half).

- Built so far: #1, #3 and the tests of #4 are built; open are #2 (words for the count in the repeat box) and a live save on a team's calendar and a personal account.

2026-12-27 (coordinator): #5 and #6 are the live halves of #4, each a line of its own. The live save planned for 2026-12-28 is on a work account's own calendar (for the this-and-following task's open point) and ticks neither.

Read on 2026-12-31 (slot s1184): for a series of 12 Tuesdays Teams 26334's repeat box says "Occurs every Tuesday. Choose an end date.", with no count; its time line says "until Tue 3/23/2027", the twelfth meeting. Teams never says "12 times" in this form.
<!-- SECTION:NOTES:END -->
