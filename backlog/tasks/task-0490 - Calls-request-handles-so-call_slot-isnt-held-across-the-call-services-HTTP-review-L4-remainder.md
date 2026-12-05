---
id: TASK-0490
title: >-
  Calls: request handles so call_slot() isn't held across the call service's
  HTTP (review L4 remainder)
status: Done
assignee:
  - '@perf-callslot'
created_date: '2026-12-03T11:56:00Z'
updated_date: '2026-12-05T16:31:00Z'
labels:
  - perf
  - calling
dependencies:
  - TASK-0489
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review finding perf L4 (C-1): background tasks hold the global call_slot() lock across network awaits at ~50 scopes, so call events (rosters, renegotiations, ends) and user actions queue behind any in-flight request (lobby poll, describe_media, answer_renegotiation, publish_captions_pref, roster actions, hold, consult/merge, content join_content/update_content_state, recorder, timers, notes, rooms). TASK-0489 took the Qt thread off the lock and moved the work that doesn't need the call (CallAuth/token loads, the merge's chat client) out of it. The rest are methods of OutgoingCall/ActiveCall (src/calling/outgoing.rs, incoming.rs), which other in-flight work (TASK-0478/0480) owned at the time: they need a prepare/send split (clone the link, token, body and http client under the lock; await without it; apply the reply under the lock again), with a per-call operation queue where order matters (hold/resume, offer_media, answer_renegotiation, update_content_state).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OutgoingCall/ActiveCall expose request handles (prepare under the lock, send without it) for the pure-HTTP methods: lobby, describe_media, publish_captions_pref, mute/spotlight/role/remove, park, transfer, recorder, timers, notes, rooms, join_content
- [x] #2 Stateful operations (hold/resume, offer_media, answer_renegotiation, update_content_state, remove_state) keep their order through a per-call operation queue, not the global lock
- [x] #3 No call_slot() scope in desktop awaits the network; a scan of lock scopes shows only local awaits
- [x] #4 Live: a lobby poll or share start on a slow network doesn't delay roster or renegotiation handling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Library (src/calling/call_request.rs): Request<T> (an owned, boxed request future: link, token, body and client cloned out of the call), OpQueue (a per-call FIFO turn) and Op<C, T> (a stateful operation: its request resolves to what applies the reply to the call).
2. OutgoingCall/ActiveCall: the pure-HTTP methods return Request<T> (prepared under the caller's lock, sent without it); the stateful ones (hold/resume, offer_media, answer_renegotiation, update_content_state, remove_state and the other published states, content sharing, invites, Call me, rooms) get *_op variants returning Op; the old async methods stay as thin wrappers for the CLI and the net tests. State an event may look for (a pending Call me, room, invite, content session, share) is set when the request is prepared and rolled back on failure.
3. Desktop: a queued() helper takes the call's turn, locks the slot to prepare, sends unlocked and locks again to apply (the call found again by its queue); every lock scope that awaited a call request is rewritten to take the request out of the scope.
4. A unit test (desktop) scans desktop/src for call_slot() lock scopes and fails on any .await in them but an allow-list of local ones; the lock logs how long a holder made others wait (harness).
5. A dev-hooks delay for named call requests (OST_SLOW_CALL_REQUESTS) to check live on linuxlt that a slow lobby poll and share start don't hold up roster and renegotiation handling.
6. Tests on a build box, clippy, PR, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-03: TASK-0478/0480/0481 merged (197c890b), so outgoing.rs/incoming.rs are free to change now. TASK-0489 moved cancel_placing out of CallSlot (CallSlot::busy reads cancel_placing()).

- 2026-12-04 (perf-callslot): library: src/calling/call_request.rs (Request<T>, Op<C,T> with Applied::Then steps, OpQueue, the OST_SLOW_CALL_REQUESTS dev hook); OutgoingCall/ActiveCall *_request and *_op handles, the old async names kept as wrappers for the net tests; answer_renegotiation split into prepare (the re-answer made from the session), send (LocalAudio::prepare + the POST), apply (the old session lets the camera go), then the new session connects without the call and is installed. State an event may look for (Call me, a room, invitees, our content session, a share waiting for its answer) is set when the request is prepared and taken back if it fails.
- Desktop: queued_op / outgoing_op / active_op / media_op (the call's turn, prepare under the slot lock, send unlocked, apply under it, the call found again by its queue) and outgoing_request; every lock scope that awaited a call request rewritten (backend.rs, content_share.rs, presenting.rs, call_waiting.rs); a forked call's early attach (probe_video) sent without the slot, Accept waiting on a small ringing_probe lock instead; consult_ended no longer resumes under the lock (resume_first after letting go). CallSlotLock logs waits and holds of 200 ms or more with where.
- call_slot_scopes test (desktop/src/call_slot_scopes.rs) reads desktop/src/*.rs for lock scopes and fails on any await in them but lock/stats/seed_roster (seed_roster: TASK-0497 takes its participants request out).

- Live, linuxlt (2026-12-04 23:28-23:43 UTC; load 3-7 on 8 threads from another agent's perf run and my test build). Harness builds: after = this branch (ghbuild 9b6e3331); before = origin/main 333457b6 plus only the same OST_SLOW_CALL_REQUESTS hook and call-slot wait/hold logging. A test meeting made by OST Test 3 with its lobby OrganizerOnly (meeting_options), deleted afterwards.
  - Lobby poll on a slow network: OST Test 3 (organizer, OST_SLOW_CALL_REQUESTS=Lobby=6000, --join-admit-each) and OST Test 2 waiting in its lobby (--join-lobby-wait), admitted, staying 40 s, leaving.
    - after: 8 slow lobby polls; 6 roster updates handled, 2 of them while a 6 s poll was out; OST Test 2 admitted 0.3 s after the roster showed them waiting; 0 call-slot waits or holds of 200 ms or more.
    - before: 16 slow polls; each held the slot about 6.1 s (refresh_lobby); 51 waits of 200 ms or more, the longest 24.6 s in on_call_event (roster handling), 18 s in the admit; the admit went out 6.3 s after the roster showed them waiting, and the roster update for their admission was handled about 50 s late.
  - 1:1 call OST Test 3 -> OST Test 2 with --hold-test and Hold/Resume/Re-answer delayed 3 s: held, resumed, tones sent in both builds; before: the hold and the resume held the slot 3.4 s each (the stats logger waited 2.4-2.9 s); after: none. OST Test 2's first media description got a 504 after 11 s in both builds (the service); after this, an answered meeting's first description is sent on its own so the call is stored at once.

- Codex review on c1f998d8 (5 findings, fixed in df3a1d22): the new media session takes the camera, mute and hold as they are once it has connected; a content session being joined is followed from the start (settle_join keeps newer updates); replies find their call by queue wherever it went (outgoing_by_queue, active_by_queue, media_by_queue); a merge that succeeds after the consult ended changes nothing; offer_capture installs its capture only for a re-offer that was made (Op::is_failed). Also a raised hand's id from the roster isn't cleared by a reply without one.
- Tests: calling:: lib tests on the MacBook box (876 passed); the PR's CI Build and test (with call_slot_scopes) and clippy passed on c1f998d8; clippy on the fixes passed (ghbuild).

- 2026-12-05: rebased onto TASK-0529's move of the QObject block (backend_qobject.rs): the branch was squashed into one commit and its backend.rs hunks split between backend.rs and backend_qobject.rs (same +1141/-498 lines). Earlier fix hashes in these notes are from before the squash.
- Codex rounds 2-12 (fixed, threads replied and resolved):
  - Operations: an operation is prepared on its call found by its queue only while it is still where it was asked (PrepareOn::Asked); re-answers wherever the call went (Anywhere). A held call's media is re-held after any reply (call_waiting::keep_held), and a Resume answered after a waiting-call switch doesn't unhold it even once it is back (OpQueue hold epoch, force_hold).
  - Results: shown only for the call they were asked in (call_generation; take control, presenting and content state go to the held meeting's saved content when it's held). Camera, share, hold and hand turns are numbered so a stale completion doesn't overwrite a newer one. Lobby polls are numbered (a roster update outdates those asked so far). The transcript, consent, phone disconnect and Leave on all devices are bound to their call, and a merge after the consult ended changes nothing.
  - Steps: multi-step meeting actions stay in their meeting (outgoing_op_in). A re-answer's unclaimed new media session ends superseded. A failed share re-offer leaves the waiting capture alone (Op::is_failed).

- 2026-12-05: Codex rounds 13 and later fixed (threads replied and resolved):
  - A camera or share that started while recording consent became required stops again (undo_unconsented).
  - The held call's saved mute is read from its mic at the waiting-call switch.
  - Camera, hold, share and Content from camera clicks act only on the call they were made in (shown_call_id/is_expected).
  - A consult goes on only if its first call was held and is still shown.
  - An unnumbered content join reply supplies the state when nothing came meanwhile.
  - A started content session is read off its own meeting (Op::then_on_call).
  - Roster content joins go to their meeting wherever it is (queued_op_on).
  - Share starts don't overlap (ShareStarting).
  - A re-answer's outcome is shown only for its call.
- Rebased onto main after TASK-0538 (a hold ends our share: its share watch keeps the share-turn and generation guards), TASK-0541, TASK-0542, TASK-0543 and TASK-0545.
- Box tests at a9bf0c59 on testpc2: calling lib 877, desktop 183. Desktop clippy clean on linuxlt at 75f599c9.

- 2026-12-05: after #240 (TASK-0497) landed, seed_roster awaits nothing: it is a plain function now and is no longer an exception in call_slot_scopes' LOCAL list (lock, stats, audio_stats, video_stats only). More Codex fixes: a held call's re-answer follows it by its queue even once it is back on screen (PrepareOn removed; queued_op_on); stop sharing and camera off stop the local capture before any token refresh; a superseded Take control is not installed; Accept answers only the call accepted.

- 2026-12-05 live recheck of AC #4 at 3202851f (linuxlt, harness build from testpc2): OST Test 3 organizes a lobby-held meeting with every Lobby request delayed 6 s (OST_SLOW_CALL_REQUESTS=Lobby=6000), OST Test 2 waits in the lobby and is admitted (--join-admit-each). 7 slow lobby polls; 5 roster updates handled, 2 of them while a poll was out (including the admission's, 2.6 s after Admit); Admit sent 1.8 s after OST Test 2 showed in the lobby (the harness's step timer), while a poll was out; call slot waits >= 200 ms: 0, holds >= 200 ms: 0. Meeting deleted, linuxlt folder removed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Call requests are prepared under call_slot() and sent without it; operations that change a call keep their order in that call's own queue (review perf L4, the part TASK-0489 left). Measured on linuxlt: a slow lobby poll no longer holds up roster handling (before: waits up to 24.6 s).

Changes:
- teams_cli::calling::call_request (new):
  - Request<T>: an owned request future (link, token, body and client cloned out of the call).
  - Op<C, T>: an operation whose request resolves to the step that applies its reply; a step may go on (Applied::Then).
  - OpQueue: each call's FIFO turn.
  - OST_SLOW_CALL_REQUESTS: a dev-hooks delay for named requests.
- OutgoingCall/ActiveCall:
  - *_request handles for the HTTP-only methods: lobby, admit/deny/admit all, mute, role, remove, park, transfer, recorder, captions, timers, agenda, notes, rooms, reactions, media descriptions, acknowledgements, interpreter groups, merge.
  - *_op handles for the stateful ones: hold/resume, offer_media, answer_renegotiation, update_content_state, remove_state, the other published states, content sharing, invites, Call me, rooms, meeting settings and layouts.
  - The old async names stay as wrappers for the CLI and the net tests.
  - State an event may look for (a pending Call me, a room, invitees, our content session, a share waiting for its answer) is set when the request is prepared and taken back if it fails.
  - answer_renegotiation:
    1. Prepare: the re-answer is made from the session.
    2. Send: LocalAudio::prepare and the POST.
    3. Apply: the old session lets the camera go. A new offer's session then connects without the lock and is installed.
  - A forked call's early attach is sent without the slot (Accept waits on a small ringing_probe lock).
- Desktop:
  - queued_op/outgoing_op/active_op/media_op and outgoing_request.
  - Every lock scope that awaited the network is rewritten (backend.rs, content_share.rs, presenting.rs, call_waiting.rs).
  - The consult's resume, call waiting's hold and the merge no longer run under the lock.
  - An answered meeting's first media description is sent on its own.
  - CallSlotLock logs waits and holds of 200 ms or more.
- call_slot_scopes test: reads desktop/src for lock scopes and fails on any await in them except local ones (another lock, media stats, and seed_roster until TASK-0497 lands). A synthetic test checks the scan.

Tests:
- call_request unit tests and call_slot_scopes.
- calling:: lib tests (the net tests through the wrappers) and the desktop call_slot tests on a build box.
- clippy (workspace and desktop with test-harness) clean.

Live (linuxlt, after vs. origin/main with the same hook and logging):
- Lobby poll delayed 6 s, OST Test 2 admitted from OST Test 3's lobby:
  - after: 0 slot waits or holds of 200 ms or more; OST Test 2 admitted 0.3 s after they showed in the lobby.
  - before: each poll held the slot 6.1 s; 51 waits, the longest 24.6 s in roster handling; the admit went out 6.3 s late.
- 1:1 call with hold/resume delayed 3 s: both builds held, resumed and sent tones; before: the slot was held 3.4 s each time; after: never.

Not verified live: a share start on a slow network (it needs the desktop's picker), consult/transfer/merge, Call me and adding a room.

Codex review (12 rounds): the lock no longer serialized call actions, so each result is now bound to its call and turn:
- call generation and per-action turn numbers;
- the per-call queue with prepare placement;
- a hold epoch that keeps a call held for a waiting call held;
- numbered lobby polls.

seed_roster is no longer a lock-scope exception (since #240 it awaits nothing).
<!-- SECTION:FINAL_SUMMARY:END -->
