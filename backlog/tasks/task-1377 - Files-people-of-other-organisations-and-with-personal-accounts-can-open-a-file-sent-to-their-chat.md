---
id: TASK-1377
title: >-
  Files: people of other organisations and with personal accounts can open a
  file sent to their chat
status: To Do
assignee: []
created_date: '2026-12-28T03:17:00Z'
labels:
  - bug
  - files
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A file you send into a chat is shared with the people OST finds. It looks them up through Graph's /users in your own directory, by the ids of the work accounts in the chat. People of another organisation (federated) aren't in it, and people with a personal account are left out before the look-up. So they get no access to the file: in a group they see its card and can't open it, and nobody is told. This goes for a file from this device and for one from the cloud.

What happens to somebody OST can't find: they are skipped without a word. In v0.1.0 to 0.6.11 the message then goes out even if nobody at all was found. With TASK-1373 a chat in which nobody was found sends nothing, and OST says why; in a group in which some were found, the others are still skipped without a word, as in Teams.

Teams (read in the code of 26334, 2026-12-28, not seen live) has three look-ups at Send (getUsersForShareLink): the ordinary one; for a chat with people of another organisation getPeopleProfilesIncludeFederatedByMris in its place; and for people with a personal account getTflConsumerProfilesByMris as well. The invite then names people outside the organisation by e-mail address.

Read in the code only, OST's and Teams' alike: no file was sent to such a chat for this.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured first with test accounts, one chat each: which of Teams' look-ups answers for a person of another organisation and for one with a personal account, and what the invite then names them by; the requests are in the notes
- [ ] #2 A file from this device and one from the cloud, sent to a chat with such a person, are shared with them as Teams does; seen live, the other side opens it
- [ ] #3 A look-up that fails stops the send, as for people of the own organisation; a file is never shared with somebody who isn't in the chat (test)
- [ ] #4 OST's own rule that a chat with nobody to invite sends nothing is looked at again: kept or given up, with the reason in the spec
- [ ] #5 Tests for a chat with only such a person, and for a group with some of each, red before
<!-- AC:END -->
