---
id: TASK-1212
title: Sign out asks first, as Teams does
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T12:46:00Z'
updated_date: '2026-12-26T12:47:00Z'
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
- [ ] #1 Every Sign out asks first with Teams' own strings by id: the header by whether a call is on, the body by whether OST roams drafts at that moment (off unless ECS or OST_ROAM_DRAFTS turns it on, so by default the variant with "including message drafts"); Cancel keeps everything as it was, Sign out signs out as today
- [ ] #2 "Add another account" shows when Teams shows it (not in a call, not turned off by policy) and starts adding an account; "Learn more" opens Teams' link in the browser as OST's other help links do
- [ ] #3 Fully by keyboard: focus starts where Teams puts it, Tab moves in Teams' order, Escape cancels; every control has an accessible name
- [ ] #4 In a call, Sign out leaves the call through the normal teardown on the way out; the dialog itself hangs up nothing
- [ ] #5 tst_*.qml tests for the dialog, and a drill that signs out without asking turns them red
<!-- AC:END -->
