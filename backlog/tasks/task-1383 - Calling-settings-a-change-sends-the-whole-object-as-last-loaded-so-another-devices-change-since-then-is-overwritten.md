---
id: TASK-1383
title: >-
  Calling settings: a change sends the whole object as last loaded, so another
  device's change since then is overwritten
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-28T04:12:00Z'
updated_date: '2026-12-31T16:31:00Z'
labels:
  - settings
  - calls
  - bug
dependencies: []
references:
  - desktop/src/backend_settings.rs
  - src/api/preferences.rs
  - src/api/call_forwarding.rs
  - src/api/call_delegation.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Forwarding, the call group, voicemail, the ringtones, a delegate's permissions, the personal attendant and its booking page are saved by change_setting (desktop/src/backend_settings.rs) as a whole object, built from what Settings shows at the click. Settings reads them at sign-in and each time it opens. What Teams or another device changed since then is written back to the older value: a call group member added on the phone goes when the delay is changed here, for example.

Before the settings have loaded (up to 20 s after the start) there is nothing to build on: forwarding and the call group start from the defaults (call_forwarding::normalized), so a change in that time could clear the saved call group. Whether the controls can be used by then is to be checked.

Read in the code on 2026-12-28, not seen live. The user properties had the same fault; they are read again before a change since TASK-0883 (the team order) and later.

set_voice_setting's own comment says that voicemail takes only the changed fields, the others null; change_setting sends them all.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A change to forwarding, the call group, the ringtones, a delegate's permissions, the attendant or its booking page starts from the settings as the service has them at that moment, or sends only the changed fields where the service takes them; a test per kind has another device change a field in between, and it stays
- [ ] #2 When that read fails nothing is written, and the error is shown as for a failed save
- [ ] #3 Two changes made right after each other are both saved
- [ ] #4 A change made before the settings are loaded never writes defaults over saved ones
- [ ] #5 What Teams does is noted: whether it reads again before it saves, or builds on its store
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One module saves the calling settings (desktop/src/backend_settings_calling.rs): read, change, write, one change after the other for each whole.
2. The page sends only what a choice changes, and offers a setting only once it was read.
3. A delegate's permission (saved from the read since 0.6.14) the same on main.
4. Tests per kind against the test server, drills, a cloud run; what Teams does goes into docs/spec/settings.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- A delegate's permissions (#1 to #3 for this one kind): 0.6.14 reads them from Teams right before the change, writes nothing when they can't be read, and sends one change after the other (3dc12827c2, with its tests). Main gets it with that release's merge. The other kinds are open.
<!-- SECTION:NOTES:END -->
