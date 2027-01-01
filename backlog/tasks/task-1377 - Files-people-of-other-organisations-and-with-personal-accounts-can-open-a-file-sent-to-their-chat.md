---
id: TASK-1377
title: >-
  Files: people of other organisations and with personal accounts can open a
  file sent to their chat
status: To Do
assignee: []
created_date: '2026-12-28T03:17:00Z'
updated_date: '2026-12-28T06:01:00Z'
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
- [ ] #1 At Send, people of other organisations and people with a personal account are looked up as Teams does (the notes say how) and invited by their address, for a file from this device and for one from the cloud (tests against the mock server)
- [ ] #2 Nobody who isn't in the chat gets access, and a look-up that fails does what the notes say: either the send stops with the box kept, or the person is left out as in Teams (tests)
- [ ] #3 OST's own rule that a chat with nobody to invite sends nothing is looked at again: kept or given up, with the reason in the spec
- [ ] #4 Tests for a chat with only such a person and for a group with some of each, red before
- [ ] #5 Seen live, a file from this device and one from the cloud: the other side opens it. This needs an account in another organisation and a personal one, which the tests don't have
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in the code of Teams 26334 (2026-12-28, nothing run, not seen live):
- Which look-ups run depends on whether the chat has people of another organisation or with a personal account, and on two settings of the service (enableFilesShareLinksFetchFederatedUsersAPI, enableFilesShareLinksFetchTflConsumerUsersAPI). Their values for a tenant of ours weren't read.
- The ordinary one is beta/users/fetchShortProfile, for everybody but the personal accounts.
- With people of another organisation it is asked first too. Whoever is missing from its answer is asked for with beta/users/fetchFederated. If that second request fails, those people are left out and the send goes on.
- Personal accounts: beta/users/fetchTflConsumers, or beta/users/fetchTflProfiles with the ids as mris, by another setting; the answer's resolvedUsers. OST has the second already (tfl_profiles in src/api/directory.rs).
- Any other look-up that fails stops the send.
- The invite takes everybody with an address and leaves out Teams' placeholder addresses. With somebody from another organisation in the chat, all are named by address unless a setting allows their ids; whoever has no address of their own in the profile is left out. A personal account that keeps its address private may have none there.
- Nobody left to invite: nothing is shared, and the message goes all the same.
- If the service takes some and refuses others, the file counts as shared.

In OST: member_emails in src/api/files.rs is the one place both kinds of files ask; it knows only the own directory.

Whether SharePoint takes an outside address also depends on the tenant's setting for sharing with people outside. A refusal must be said, as for any other invite.
<!-- SECTION:NOTES:END -->
