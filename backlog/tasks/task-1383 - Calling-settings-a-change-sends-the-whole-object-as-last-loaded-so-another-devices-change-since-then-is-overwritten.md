---
id: TASK-1383
title: >-
  Calling settings: a change sends the whole object as last loaded, so another
  device's change since then is overwritten
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-28T04:12:00Z'
updated_date: '2026-12-31T19:48:00Z'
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
- [x] #1 A change to forwarding, the call group, the ringtones, a delegate's permissions, the attendant or its booking page starts from the settings as the service has them at that moment, or sends only the changed fields where the service takes them; a test per kind has another device change a field in between, and it stays
- [x] #2 When that read fails nothing is written, and the error is shown as for a failed save
- [x] #3 Two changes made right after each other are both saved
- [x] #4 A change made before the settings are loaded never writes defaults over saved ones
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
An answer that leaves out the call group's part is still saved with an empty list in its place (api::call_forwarding::normalized), as Teams' Calls app fills it in. Nobody has seen such an answer. Refusing it could lock these settings for accounts that never had a call group, so it stays.

Built so far: criteria #1 to #4 (2026-12-31). Started from a draft made with Google Antigravity, read and rewritten with Claude.
- desktop/src/backend_settings_calling.rs: forwarding with the call group, the ringtones, voicemail, the attendant and its booking page are read again right before a change, which goes into what the service has then. Changes of one of them go one after the other, in the order of the clicks. A read that doesn't have what was saved here a moment ago yet is made again, and not believed when it still doesn't. A change ends with the sign-in it was made in.
- A read that fails, or that answers without the settings, writes nothing; the choice goes back and the error shows as for every setting that couldn't be saved.
- Settings > Calls and the Calls app's forwarding list offer a setting only once it was read, with "Loading…" or "Something went wrong. Try again later." until then.
- A delegate's permission is changed in what the service has then too (api::call_delegation::change_permission since 0.6.14: read right before, nothing written without a read, one change after the other). Settings keeps what it shows of it in the same place as the other five.
- The voicemail settings don't show where the calling policy has voicemail off, as in Teams.

Evidence (cloud runs with CI's Rust 1.93.1 and Qt 6.10.2; every drill's red tests were written down before the run):
- #1: a_change_keeps_what_another_device_changed makes eight changes (forwarding, call group, ringtone, voicemail, two of the attendant's, two of its booking page), each after another device changed the rest; all of that stays, with one write each. Red when a change starts from what Settings showed.
- #2: without_a_read_nothing_is_written, seven kinds of failed or incomplete answers for each of the eight changes. Red when a failed read goes on with what Settings showed, and when an answer without the settings counts as none saved yet.
- #3: changes_go_one_after_the_other saves three changes that run in the opposite order of their clicks. Red without the turns. a_read_behind_our_own_save_undoes_nothing: red when a read behind is believed.
- #4: a_change_before_the_load_writes_no_defaults, and the pages' test desktop/tests/tst_settings_calls_not_read.qml: 18 of its first 25 cases red with the pages as they were (on this laptop, Qt 6.11.2).
- A delegate's permissions (src/api/call_delegation_net_tests.rs, from 0.6.14): a_permission_taken_away_elsewhere_stays_away for #1, permissions_that_cant_be_read_arent_written and a_delegate_removed_elsewhere_isnt_written for #2, two_permissions_changed_at_once_are_both_saved for #3.
- Joined with 0.6.14's merge the app's 2155 tests, the engine's 57 of these settings and clippy are green; after the one change since then (reads behind two saves) the app's 62 tests of these settings and the engine's 57 again. All 5342 engine tests and all 367 QML files were green on the first commits, the 922 Node tests and the nine QML files that reach the change later too.

Open: #5. What Teams does is in docs/spec/settings.md, read in its web files: it reads when its page opens and saves the whole from there, with no read before a change. It hasn't been watched live yet.
<!-- SECTION:NOTES:END -->
