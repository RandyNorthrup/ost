---
id: TASK-1179
title: User actions under a hold wait it out as Teams' do, background reads don't
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T00:10:00Z'
updated_date: '2026-12-26T12:29:00Z'
labels:
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's chat-service transport retries every call after a 429: its retry policy (web worker inner~4, ECS ChatService defaults) treats THROTTLED as always retryable, up to maxRetryCount 4, each wait max(Retry-After, min(300 s, 1 s x 2^n)). OST's client::chat_gate (TASK-0728) refuses a chat_* call at once when more than 2 s of a hold are left, which is right for background reads (it protects the service and the gate's waiters) but makes a person's own action fail where Teams' goes through: a reaction, a message's edit or delete, a pin, a rename, mark unread, a member change. Only message sends have their own retry (the outbox). Seen 2026-12-25: a 180 s hold refused a scheduled message's cancel (that one is covered by the wait built for it in its own task; this task reuses the same helper for the rest).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A person's own chat-service actions wait out a hold (up to Teams' 4 tries, each max(Retry-After, backoff)) through the one wait helper, instead of being refused at once; background reads keep being refused as TASK-0728 has them
- [ ] #2 While an action waits, its place in the UI says so (as Teams shows it, read from the bundle first); a final failure says so where the action was made
- [ ] #3 A wait ends early at quit, sign-out or an account change, and the action never runs with another account's client
- [ ] #4 Tests with a 429 then 200 for each action kind (one request reaches the server once), red-drilled
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One wrapper at the desktop call site (the API functions stay single-try, so the CLI and their tests keep their behaviour): a person's chat-service action goes through client::user_action::run (TASK-1178's helper: a hold waited out, a 429 asked again up to 4 times, each max(Retry-After, 1 s doubling up to 300 s)); only a real 429 is asked again, never a timeout or a 5xx (it may have gone through: a forward or a member change would happen twice).
2. Each try takes the sign-in as it is then and only if it is still the action's account; the wait ends at a new sign-in session (sign-out, another account). Background reads keep chat_gate's refusal (TASK-0728).
3. Actions: reactions, a message's edit, delete and undelete, pin, mark unread, save, follow, a chat's rename, mute, hide, leave, clear history, member add and remove, forward, a chat request's answer.
4. Words as Teams 26334's: while an edit or delete waits on a hold, the message's status says "Retrying... You've reached the current limit. Please wait a moment." ("Retrying..." otherwise); Teams shows nothing while a reaction, pin, rename, unread or member change waits, so OST neither; a final failure is said where the action was made (Teams' failure words).
5. Quit (tray Quit, SIGTERM/SIGINT/SIGHUP, log-out, and the restart for another account, which goes through the same teardown): no dialog, no last try. Actions still waiting are written as a note per account (0600: kind, chat, time, a short piece of the message; an edit's new text in full), a desktop notification is tried, and the next start of that same account shows once "These changes weren't saved: ..." with the chats to open. A sign-out ends the waits the same way.
6. Tests: a 429 then 200 for each action kind (one request reaches the server once); a 500 then 200 and a timeout: one request, the error returned; a wait ended by a sign-out or the restart writes the note under the old account; the next start of that account shows it once, another account's doesn't. Red drills.
<!-- SECTION:PLAN:END -->
