---
id: TASK-1138
title: >-
  A second incoming call while the first still rings: Teams rings both, OST only
  notes it missed
status: In Progress
assignee: []
created_date: '2026-12-25T07:08:00Z'
updated_date: '2027-01-01T05:45:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-1135's review (#975). When an invitation comes while another call still rings and no call is on, OST's on_call_event (incoming_action) finds the slot busy and call waiting refusing (can_wait: a call already rings). So the second call is only noted as unanswered while busy, with no toast and no ringer. If the first call is then answered and the second call's invitation is delivered again, it is "Again" (already noted) and still doesn't ring, although call waiting could ring it now. This was the same before #975.

Teams 26334 keeps one incoming-call notification per call (CallingNotificationService: callIncomingNotifications, keyed by teamsCallId, in 648378-c36a2a5617be94fe.js; createOrUpdateNotification adds one per incoming call and dismissIncomingCallNotification takes off only its own). That suggests Teams shows a toast for each of two calls ringing at once. It hasn't been measured live yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334 desktop is measured with test accounts only: two calls ringing at once (what each shows, toast and ringer), answering one while the other still rings, and the other's invitation delivered again after that
- [ ] #2 OST treats a second call that comes while the first still rings the way the measurement shows Teams does, instead of only noting it as unanswered
- [ ] #3 A second call noted while the first rang, whose invitation is delivered again after the first was answered, rings as a waiting call when Teams would ring it then
- [x] #4 Each has a behaviour test, red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Measured 2026-12-25 21:20–21:36 UTC (slot s1138, test accounts only): Teams 26334.1708.5530.6563 desktop (WebView2 159.0.4402.78) on testpc2 signed in as OST Test 5; callers OST Test 1 and OST Test 3 (OST, testpc1), called about 1.2 s apart, each hanging up after 15 s. Read by UI Automation (Windows' toasts, about every 0.6 s), by CDP (Teams' own page) and by Teams' audio-session level meter, with the speakers muted. Test 5's ring time wasn't read (its settings path wasn't found): Teams' default 20 s assumed. Neither caller had a 1:1 chat with Test 5.
- Control (Test 3 alone): one toast; the meter moved (level above 0) in 21/21 toast samples; no toast from 4 s after the hang-up.
- Both ring, nothing pressed: two toasts at once (UIA, Test 1's first, together 11.7 s). Teams' in-page toast (CDP) showed one at a time. Ringing went on while both showed (20/20) and while one was left (3/3). Both calls became missed entries (History, Activity).
- Test 1's toast Decline, 3.4 s after both showed: Test 1's call went to voicemail (its caller connected after 9.0 s); Test 3's toast stayed and rang on (16/16 samples) to its caller's hang-up; both missed entries.
- Test 1's toast Accept with audio, 3.2 s after both showed: Test 1 connected (8.0 s) and stayed on after Test 3 hung up; Test 3's toast stayed until its caller hung up (15 s) and Test 3 became a missed entry. (The level meter can't tell ringing from the call's own audio once Test 1 was connected.)
- Ctrl+Shift+S with both toasts showing: not measured (the key went before both showed 3 s; the leg is INVALID).
- Not measured: an invitation delivered again after the first call was answered (#3).
What OST does today (main f4d56f19f, code and tests):
- #1/#2: a second invitation while the first rings and no call is on: on_call_event finds slot.busy() (a call rings), notes it unanswered (note_unanswered) and hands it to call_waiting::ring, which returns at once because can_wait() is false while a call rings (call_waiting_logic_tests a_second_call_waits_only_in_a_call; backend unanswered_while_busy_tests). So no second toast and no ringing for it: Teams shows both.
- Declining the first: the first's toast and ringer go; the second, only noted, never shows: Teams keeps ringing it with its own toast.
- Accepting the first: the second still doesn't show (no waiting toast over the call): Teams keeps its toast up for its full ring.
- Missed entries for both: from the service (Activity's missed call, TASK-0481) as in Teams; OST adds none of its own.
- With a call on, a new invitation already rings as the waiting call over it (call_waiting::ring, `waiting`, TASK-0502); after a first call that rang and was answered, the second's invitation delivered again is "again" (already noted) and isn't rung (#3).
Change (small, with drills): a call that comes while another rings and no call is on is kept as the waiting call and shown with its own toast; declining or ending the first leaves it ringing (as the call now ringing), accepting the first leaves it as the waiting call over the call, until its own end or ring time. #3 follows from that, since the second is no longer only noted.

Measured 2026-12-28 08:35–08:47 UTC (slot s1138f, test accounts only): Teams' accept key. Teams 26334 desktop on testpc2 as OST Test 5; one call from OST Test 3 per leg (OST offscreen in the same PC's WSL), the key pressed once Windows' toast had shown for 3 s; the caller hangs up after about 15 s.
- Ctrl+Shift+S sent by CDP into Teams' focused main page: not taken. The toast stayed to the caller's hang-up; History has a missed call. So a key sent this way says nothing about what Teams' keys do. That withdraws the run of 2026-12-26 18:40 UTC (s1138c), where neither Ctrl+Shift+S nor Ctrl+Shift+D, sent the same way with two toasts up, took a call: it is no finding about the keys.
- Ctrl+Shift+S as a real key press (SendInput) with Teams' main window in front, focus on a row of the chat list: taken. Key 08:44:26.30, the caller's log "callee answered" 08:44:26.53, the toast gone by the next reading; History has this call as incoming, 10 s. One press measured.
- The runner's own verdict for that leg ("taken: none") is wrong: it asked for the caller to be connected. Teams accepted, but the call's media didn't come up (ICE connected, then OST's DTLS handshake timed out after 10 s with 0 datagrams from Teams), and OST left the call. The next reader has to take "callee answered" and Teams' History.
- Not measured: which of two ringing calls Ctrl+Shift+S or Ctrl+Shift+D takes. Because of the wrong verdict the runner left those two legs out. From Teams' code (one handler kept per key, a later one replaces the earlier) the newer call is expected; not proven.

Measured 2026-12-29 14:09-14:15 UTC (slot s1138g, test accounts only): which of two ringing calls Teams' keys take. Teams 26334 desktop on testpc2 as OST Test 5, its main window in front; callers OST Test 1 and OST Test 3 (OST offscreen in the same PC's WSL), 1.0 s apart; the key pressed as a real key press once both of Windows' toasts had shown for 3 s. Four legs, the callers' order swapped for two of them.
- Ctrl+Shift+S took the call that rang FIRST in both orders (its caller's log "callee answered"; History: incoming, 10 s). Ctrl+Shift+D declined the one that rang first in both orders (its caller went to voicemail).
- The second call rang on to its caller's hang-up (15 s) in all four and is a missed call in History and Activity. Both toasts showed side by side for 3.0 to 3.7 s.
- So the newer call, expected on 2026-12-28 from Teams' code, is not what the keys take.
- Not read: the ring's sound (the level meter didn't move, in the control either). The answered calls' media didn't come up (that has a task of its own, with the numbers).

Built so far:
- A call that comes while another rings and no call is on is the waiting call from then on, with a toast of its own; the ringer goes on as long as one is left. The first declined, rung out, given up or taken elsewhere: the second is the call in the window. The first accepted: the second waits over the call. The second accepted: the first takes its place. The second accepted while the first still connects: answered once that is on, which then goes on hold.
- Accept, Decline and Leave act on the call they were pressed for: the call's id and its generation are compared under the slot's lock, so an end that comes late leaves another call's window alone.
- Leave while an answered, placed, group or meeting call connects always ends that call: in the last moment before it was on, it used to close the window while the call came on.
- A call placed right after such a Leave keeps its window when the left one ends; a call on hold behind them comes back once the placed call is over.
- A call put on hold just as it came on keeps its audio, camera, dial pad and sharing on its way back.
- OST's call keys and the headset's buttons take the call that rang first, as Teams' do.
- A meeting that called us in and asks something before it lets anyone in (its consent, a CAPTCHA) opens its Join page only while no other call has the window: one that rings there, is being answered, is on or was placed since keeps it. One accepted over a call: that call comes back from hold, and the page opens beside it (Teams asks only on its pre-join).
- A transferred call that replaces none of the calls here rings through the same function as every other call: beside the one that rings, over the one that's on. The first call isn't touched, neither then nor when the transferred one is declined.
- Checked in cloud runs: all desktop tests on the final code, with the other changes of the same pull request (2185 passed, none failed), format and clippy clean; the window test files this change and the next one reach on Qt 6.10.2 and 6.11.2 (127 files, 1340 passed, none failed), before the last rebase. Every new rule was broken on purpose and turned a test red.
Open:
- #1, #3: the other's invitation delivered again after the first was answered isn't measured in Teams. OST rings it then if there's room, up to 60 s after it first came.
- Not tried live yet: two real calls into this build (each toast's Accept and Decline, the first accepted while the second rings on). It waits for test accounts signed in by a person. A transferred call beside another one isn't part of that check; tests cover it.
- Known limit: someone accepts a meeting, then a second call while the meeting still connects. If the meeting asks something first, its Join page opens and the second call is answered too, so both are on screen. From the code, not tried.
- A call held in the moment between its answer and its "connected" can show the other call's time in its clock when it comes back from hold. Seen in the code, not on screen; cosmetic.

- Accept, Decline, the time a call rings and our answer go by the invitation itself (a number it gets as it is taken in, on its toast too), not by the call's id as said above: not every invitation names one, and two without were taken for the same call. One delivered again stays one toast: told by the call's id, or by its link when it names none.
<!-- SECTION:NOTES:END -->
