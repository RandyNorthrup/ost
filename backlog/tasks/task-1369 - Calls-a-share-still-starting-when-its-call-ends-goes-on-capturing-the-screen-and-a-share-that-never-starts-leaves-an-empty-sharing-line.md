---
id: TASK-1369
title: >-
  Calls: a share still starting when its call ends goes on capturing the screen,
  and a share that never starts leaves an empty sharing line
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-28T01:29:00Z'
updated_date: '2026-12-28T14:12:00Z'
labels:
  - bug
  - calls
  - privacy
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A share in a 1:1 call starts in two steps: the capture runs once you have picked a screen, and sending starts when the other side answers our re-offer. #1211 ends a share between the two steps when you press Hold. Four things around it are left; nothing of the screen is sent in any of them.

- The call ends (either side hangs up, it is transferred or parked) before the answer: nothing ends the capture. The desktop goes on being captured, with its sharing indicator on, until another share starts or a later re-offer is answered. It is the most important of the four. Read in the code: every release from 0.6.0 to 0.6.11 has this one; nothing is sent, and it hasn't been seen on a running OST.
- The other side takes our screen but nothing starts: your meeting policy no longer allows it, the capture doesn't start, or recording consent is asked meanwhile (#1139). Its window keeps an empty share. After a Hold the call is told that we don't share; the same way fits here.
- You join a breakout room while the main meeting is still being told of your new share: the share ends, but the room's window can show that you're sharing.
- Hold ended a share that was starting, and the other side then refuses the re-offer or never answers it: the status line says that the call didn't take your screen, though you ended the share yourself.

An open question, with no code until it is answered: when Camera was pressed just before Hold and the other side answers during the hold, OST opens the camera then, sends nothing, and the picture comes after Resume. Does Teams open the camera during the hold, or only after Resume?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 However a call ends while its share is still starting, the capture stops with the call, before anything else is shared or offered; a share starting in another call goes on
- [ ] #2 A call that takes our screen when nothing starts (policy, a capture that doesn't start, recording consent) is told at once that we don't share, and its sharing line closes
- [x] #3 A breakout room joined while the main meeting's share is still being announced never shows that you're sharing
- [x] #4 After Hold ended a share that was starting, a refusal or no answer shows no message about it; without a Hold the message stays
- [x] #5 Each of the four has a test that fails without its fix
- [ ] #6 What Teams does with a camera whose turn on is still pending at Hold is looked at and written in the notes; if OST should differ from today, it has a task of its own
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: #1, the share that ends with its call. The rest follows after #1139, which changes the same code.

- #1: each time the call slot is let go, a share still starting ends when the call it was offered to isn't in the slot any more. A hang-up by either side, a transfer, a park and a merge all take the call out of the slot, so none of them can miss it. A call on hold for another one stays in the slot and keeps its share, and so does a call that goes on when another one ends. Accepting a waiting call holds the first one, and that hold already ends a share that is starting (TASK-1220). Test: a_share_still_starting_ends_with_its_call.
- #5 in part: that test was red with each of two faults put in on purpose: the slot no longer asks as it is let go, and the question for the call turned round. No other test it ran with was red.
- Run on 2026-12-28 on main 0fcfceb7e with this change: teams-cli 5173 tests, ost-desktop 1683 and ost-vfx 156, none failed; both clippys clean. Not tried in a live call.
- #2, #3, #4 and #6 are open.

Built (2026-12-28), on #1139's code:
- #2: one rule for every reason. The call took our screen and nothing of it runs (ended by Hold, recording consent asked, the policy, a capture that doesn't start): that call is told that we don't share, once its answer is acknowledged. When a newer share is on that call by then, the line stays owed: the newer share's start settles it, and if that one fails or ends, the call is told. Tests: only_a_taken_screen_opens_a_sharing_line, a_share_that_ended_before_its_answer_is_taken_back, an_idle_line_closes_unless_a_newer_share_runs, a_line_left_open_is_closed_once_the_newer_share_fails.
- #3: joining a breakout room takes a share turn as it ends the main meeting's share, so a start still on its way there doesn't show in the room's window. Test: a_breakout_rooms_main_meeting_ends_our_share_and_camera_before_its_hold.
- #4: refused, given up after glare or never answered, for a share that no longer waits because we ended it (Hold, Stop): sharing shows off and nothing is said. While it still waits, the message stays. Tests: a_failed_offer_of_a_share_we_ended_says_nothing, a_share_we_ended_isnt_reported_as_refused, a_reoffers_answer_starts_what_the_call_took_and_shows_the_rest.
Not tried in a live call. #6 is open.

Run on 2026-12-28 on a cloud machine, at the code commit before its rebase onto main (the rebase changed nothing in it): ost-desktop 1851 tests, teams-cli 5256 and ost-vfx 156, none failed; both clippys clean. Seven faults put in on purpose, one each: every one turned its own test red and no other. That covers #3 to #5, by the tests and the source text; the desktop tests have no call with media.
#2 stays open: that the call is told is tested, that the other side's sharing line closes hasn't been seen in a live call.

Owed lines (2026-12-28, found by Codex in #1274): a line left open under a newer share was never closed when that share failed. Each call whose line is open with nothing of ours on it is noted, and asked for each time the call slot is let go, until the line is closed, a share runs on it or the call is gone.
Run on 2026-12-28 on a cloud machine, at the code commit (78a447d435): ost-desktop 1896 tests, teams-cli 5272, ost-vfx 157 and the command-line tests 10, none failed; both clippys clean. Ten faults put in on purpose in three groups: each turned its own test red, no other test was red. Not tried in a live call; #2 and #6 stay open as above.
<!-- SECTION:NOTES:END -->
