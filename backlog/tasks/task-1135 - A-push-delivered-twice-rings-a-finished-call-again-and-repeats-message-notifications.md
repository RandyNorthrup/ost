---
id: TASK-1135
title: >-
  A push delivered twice rings a finished call again and repeats message
  notifications
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-25T04:45:00Z'
updated_date: '2026-12-26T00:11:00Z'
labels:
  - calling
  - notifications
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Trouter confirms each push it gets and publishes it once per delivery; it keeps no record of push ids across sessions (src/trouter/mod.rs handle_frame). If a push is delivered again, which can happen when a socket drops after a push was sent but before Trouter took the confirmation, the app's consumers get it a second time. A read-only look (2026-12-24, for TASK-0657.22) found four places where the person would see or hear it twice:

1. The incoming call rings again (desktop/src/backend.rs:13520, on_call_event's IncomingCall::parse branch). A second delivery of the invitation while the same call still rings or is answered is recognised (call_slot's is_current_call, backend.rs:1961, and unanswered_while_busy). Once that call has ended (declined, missed, answered on another device, hung up), the slot is free, and nothing remembers the call id nor checks the invitation's age: the finished call rings again with its toast and ringtone.
2. A desktop (system) notification for a chat message is shown twice. When OST's in-app banners aren't available, maybe_notify (desktop/src/backend_chat.rs:6806-6838) sends a new notify_bus Toast each time, with no message id and no replacement of the first.
3. The in-app banner plays its sound again, and shows a second card when the first is already gone. NotificationBanners.qml add() (desktop/qml/NotificationBanners.qml:205-234) replaces a card with the same id ("msg:<chat>:<message id>", backend_chat.rs:6749) but plays the sound on every add, and a card that was dismissed or timed out (5 s by default) is forgotten, so a delivery a few seconds later shows it as new.
4. The in-call chat bubble shows the message twice (maybe_chat_bubble, desktop/src/backend_chat.rs:6553): it has no message id.

Not affected: the open chat's timeline (newer_versions keeps one version per message id, backend.rs:8676), the chat list's unread state (a set), the Activity feed (read again), the urgent message's repeats (claimed once per message id, backend_chat.rs:16155) and typing indicators.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An incoming call invitation delivered again after its call has ended does not ring; one delivered again while it rings or is answered stays one call (as now)
- [x] #2 A chat message delivered again shows no second desktop notification, no second in-app card and no second sound, also after the first card has gone
- [x] #3 A chat message delivered again during a call shows one chat bubble
- [x] #4 Each of these has a behaviour test that delivers the same push twice, red-drilled
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One in-memory set (desktop/src/delivered.rs): first_delivery(key), at most 1000 keys and 30 minutes, nothing on disk, not in Trouter. Key: the signed-in account's MRI, then a call's id and a hash of its invitation, or a message's chat id, message id and version; an empty id never counts as seen.
2. Asked at the two entries: on_call_event's invitation with a free slot (a busy slot stays as now), and the push loop's messages (no bubble, no desktop toast, no in-app card or sound for one seen). Not inside maybe_notify: the urgent repeats call it again on purpose.
3. Never swallows a real one: a new call id rings, a changed invitation with the same call id rings, an edit is a new version (and dropped before as now), a transfer goes its own way (replacementRequested).
4. Tests: each of the four delivers the same push twice; red drill each by bypassing its ask. An age check: written down only (the captured invitation carries no time).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The calls archive (calls0606-archive r1to1b, rbisect R1a/R1b, r652y): the forked callNotification's debugContent carries callStartTime (for example 2026-12-20T16:44:47.0294079Z), so an age check would be possible; written down only, not built. The body reaches on_call_event already decoded; the key hashes it parsed, keys sorted, without debugContent's ecsEtag and potentialCallNotificationSent (neither names the call; either might differ on a resend). No real double delivery has been captured (each capture holds one invitation per call), so that choice rests on reading the fields, not on a sample.

- Built so far (#975): a call is no longer noted as unanswered when it is only a repeat (an ended call's invitation delivered again during another call). A call let go on our side on an error, without ending at the service, is forgotten, so its invitation delivered again rings again. That covers an answer that failed (not withdrawn, not taken elsewhere). A call that rang out (RING_TIMEOUT) was announced in full and stays remembered. The other places that take the ringing call are real ends: the service's end event, a decline, and the group call joined from its chat. A reconnect doesn't reset the call slot. Red drills: 11.
- Open question: a message whose push is lost for good shows only its unread mark. Teams' Trouter layer reports trouter.message_loss to its listeners. Neither the captures nor the bundles read so far show whether Teams then notifies for the messages it reads back. If it does, that's its own task.

- Codex on #975: a second call that call waiting couldn't ring (another call ringing, a consult, a breakout room, the lobby, three held) was marked as announced and so never rang, not even when its invitation came again on a free slot. It now has its own result (Busy): noted as unanswered as before, and not marked. A waiting call is marked only once can_wait says yes, under the slot lock that call waiting's ring then runs under. Red drills: 12.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
GitHub PR #975. A push delivered twice is announced once. desktop/src/delivered.rs keeps an in-memory record of what was announced: at most 1000 keys for 30 minutes, nothing on disk.
- A call's key is the account, the call id and a hash of its decoded invitation, without debugContent.ecsEtag and potentialCallNotificationSent.
- A message's key is the account, chat id, message id and version, so an edit is a new version.
- A free slot rings only the first delivery. A repeat of an ended call is not noted as missed while busy.
- A second call over ours is marked only once call waiting can ring it. One it can't ring (Busy) is noted as unanswered and not marked, so it rings when delivered again on a free slot.
- A call let go here on a failed answer is forgotten and rings again when delivered again. One that rang out stays remembered.
- The push loop runs the in-call bubble and maybe_notify only on a message's first delivery. Typing still updates on every delivery, and the urgent repeats are unchanged.
- At 0171fdfc2 all of CI's tests passed on GitHub (run 51746262922: 949, 146, 4359 with 15 ignored, 0, 10; 0 failed), and clippy passed at 1ac0ff527 (run 51746332289).
- Not run against live Teams, and no real double delivery has been captured, so what the call hash leaves out rests on reading the captured invitations. A push lost for good still shows only its unread mark; whether Teams notifies after trouter.message_loss is open.
<!-- SECTION:FINAL_SUMMARY:END -->
