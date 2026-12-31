---
id: TASK-1212
title: Sign out asks first, as Teams does
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T12:46:00Z'
updated_date: '2026-12-31T12:09:00Z'
labels:
  - desktop
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 asks before every sign-out (its signoutdialog, component ehK in the async-entry bundle): header "Sign out of Teams", or "End call and sign out?" in a call; the body says the offline data goes, with ", including message drafts" when drafts don't roam (Teams' enableRoamMessageDraft); Cancel, Sign out, and "Add another account" when not in a call and not turned off (disableAddAccountWhenSigningOut); a "Learn more" link (fwlink 2163993). OST signs out at once from the profile menu (TitleBar.qml), so queued sends, drafts and a person's own actions still waiting out a hold go without a word.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every Sign out asks first with Teams' own strings by id: the header by whether a call is on, the body by whether OST roams drafts at that moment (off unless ECS or OST_ROAM_DRAFTS turns it on, so by default the variant with "including message drafts"); Cancel keeps everything as it was, Sign out signs out as today
- [x] #2 "Add another account" shows when Teams shows it (not in a call, not turned off by policy) and starts adding an account; "Learn more" opens Teams' link in the browser as OST's other help links do
- [x] #3 Fully by keyboard: focus starts where Teams puts it, Tab moves in Teams' order, Escape cancels; every control has an accessible name
- [x] #4 In a call, Sign out leaves the call through the normal teardown on the way out; the dialog itself hangs up nothing
- [x] #5 tst_*.qml tests for the dialog, and a drill that signs out without asking turns them red
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. SignOutDialog.qml: Teams 26334's signoutdialog (component ehK) with its auth strings by id: header by call, body by draft roaming, Learn more, the tip and Add another account (not in a call, not turned off by ECS disableAddAccountWhenSigningOut), Cancel, Sign out (focus); keyboard: Tab order Learn more, Add another account, Cancel, Sign out; Enter/Space press, Escape cancels; accessible names.
2. Main.qml: the profile menu's Sign out asks (askSignOut); only the dialog's Sign out calls backend.signOut(); Cancel puts the focus back on the profile button (Teams: me-menu-avatar); Learn more through openExternal; ECS signoutLearnMoreLink only as https.
3. Backend: draftsRoam() invokable (api::drafts::roaming_enabled, ECS or OST_ROAM_DRAFTS).
4. ids.json rows for the auth ids.
5. Tests: tst_sign_out_dialog.qml; sign_out_ask_tests.rs (wiring, ids, no hang-up in the dialog). Drill: Main.qml signs out without asking -> red.
6. Later, in a booked slot: a look at Teams' real dialog (order, focus, sizes); Cancel only.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- In a call as Teams 26334 counts it for clientState VeryActive (checkUserActivity: a call in EarlyMedia, InLobby, Connected, LocalHold, RemoteHold or Staging, not Connecting, not a probe; or Observing on server hold): OST's lobby or connected call, or any call on hold; an incoming call only ringing doesn't count. Live: the dialog binds the call state and the held calls, so a call taken or ended while it is open changes its words.
- The Learn more stop takes its line's height (the first QML run was red on its ring geometry).
- Still to do: the live look of #3 (focus and Tab order against Teams) in the next Teams slot, Cancel only.

- Where Teams 26334 decides it (local bundle, ~/.cache/ost-agents/teams26334): 648378-c36a2a5617be94fe.js checkUserActivity / isOngoingCall (sends "calling:ongoing" with inCall); 548791's list of call states (in 309543-33d5dc74955fe5e1.js); 799000-8a73c2026b67439e.js handleCallingClientStateEvent, which turns inCall (or a screen share) into updateClientStateVeryActive with source "Calling".

- GitHub runs at c7061fa15: clippy green; full harness tests at 2a0b1eec2 (only the dialog's QML differs) 5939 ran, 0 failed; sign_out_ask tests, the 3 QML test files (24 passed) and qmllint green at c7061fa15. Drills red as written: no-question at the profile menu's line, escape-signs-out in test_escape_and_cancel_sign_nobody_out ([confirmed] for [cancelled]), held-not-counted in test_what_counts_as_a_call (state '', held one: false), read-once at "callState: callBackend.callState in".
- #3 stays open for the live look against Teams (focus and Tab order), in the next Teams slot, Cancel only.

- Teams' own question read live on 2026-12-31 (Teams 26334 on Windows, OST Test 5, account menu > Sign out, answered with Cancel only; Test 5 stayed signed in). The same as OST's, read in the app on 2026-12-29: the focus starts on Sign out; Tab goes Learn more, Add another account, Cancel, Sign out and round again, Shift+Tab the other way; Cancel puts the focus back on the profile button; Learn more has the same address.
- One difference stays: Escape does nothing in Teams' question. Its dialog (component ehK in async-entry-272c02b0234e0841.js) is held open by a state of its own and has no handler for a close, so only its buttons end it. OST's Escape cancels, as #3 says: it signs nobody out, and a dialog that Escape closes is what a keyboard user expects.
- Sizes: Teams' box is 500 px wide and 253 px high with Add another account; OST's was 600 wide. Now each part stands where Teams has it. Without Add another account (in a call, or turned off) the places are from Teams' styles, not measured: 224 px high, 27 px above the title, 32 px round it. When a language's three buttons don't fit side by side in 500 px, Add another account gets a line of its own, as Teams does in a narrow window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Sign out now asks first, as Teams 26334 does (TASK-1212). Before this, OST signed out at once from the profile menu, and queued sends, drafts and the person's own waiting changes went without a word.

## What it does
- Every **Sign out** opens Teams' sign-out question (`SignOutDialog.qml`), using Teams' own strings by id (`auth:` namespace):
  - Header: "Sign out of OST", or "End call and sign out?" in a call.
  - Body: says the offline data goes, with ", including message drafts." unless drafts roam (ECS `enableRoamMessageDraft` / `OST_ROAM_DRAFTS`), plus **Learn more** (ECS `signoutLearnMoreLink` if it is https, else Teams' fwlink).
  - Out of a call, and unless `disableAddAccountWhenSigningOut` is set: the multiple-accounts tip and **Add another account**.
  - Then **Cancel** and **Sign out**.
- **In a call** follows the rule Teams uses for its clientState VeryActive:
  - It counts: a lobby or connected call, or any call on hold.
  - It doesn't count: an incoming call that is only ringing, or one still being set up.
  - It is live: a call taken or ended while the question is open changes the words and hides or shows Add another account.
- **Cancel** and **Escape** keep everything, and focus goes back to the profile button. **Sign out** signs out exactly as before. A call ends through the normal teardown on the way out; the dialog hangs up nothing.
- **Keyboard:** Sign out has the focus when the dialog opens. Tab goes Learn more, Add another account, Cancel, Sign out. Enter and Space press the button that has focus. Every stop has a focus ring, an accessible role and a name.

## Tests
- `desktop/tests/tst_sign_out_dialog.qml` checks:
  - the words for each call and drafts state;
  - what counts as a call (11 states, including held only and ringing);
  - a call taken while the question is open;
  - Add another account only out of a call and where allowed;
  - focus, Tab order, names and roles;
  - Enter;
  - Escape and Cancel;
  - Learn more.
- `desktop/src/sign_out_ask_tests.rs` checks:
  - the profile menu asks first, and only the dialog's answer signs out;
  - the call state is bound live;
  - the dialog never hangs up;
  - its strings are Teams', by id.
- Red drills (GitHub runs):
  - signing out without asking;
  - Escape signing out;
  - a held call not counted;
  - the call state read once.

## Sizes and the live look (2026-12-31)
- Teams' own question was read live: focus, Tab order both ways and the focus after Cancel are the same as in OST. Escape cancels in OST and does nothing in Teams; that difference is on purpose.
- The dialog has Teams' size (500 px wide instead of 600) and Teams' places for its parts; long buttons get a second line.
- Two more tests in `tst_sign_out_dialog.qml` (the places, the long buttons), run on Qt 6.10.2 and 6.11.2. Five wrong values in the dialog each turn at least one of them red.
<!-- SECTION:FINAL_SUMMARY:END -->
