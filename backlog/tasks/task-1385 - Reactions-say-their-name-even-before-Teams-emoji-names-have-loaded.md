---
id: TASK-1385
title: Reactions say their name even before Teams' emoji names have loaded
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-28T06:01:00Z'
updated_date: '2026-12-28T06:04:00Z'
labels:
  - bug
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A reaction's name comes from Teams' emoji catalogue, which OST fetches with the first reaction picture it draws. Until it is there the lookup (Backend::emoticon_name) returns the reaction's bare id, and nothing reads the name again when the catalogue arrives. A screen reader then says "yes emoji" instead of "Like emoji" on a message notification's quick reactions, for as long as that notification is open.

Seen on 2026-12-28 in the real app (harness build of 65e835412, no account, KWin's virtual screen, names read over the accessibility bus): "yes emoji | heart emoji | laugh emoji | surprised emoji"; with the catalogue loaded beforehand "Like emoji | Heart emoji | Laugh emoji | Surprised emoji".

The same lookup, without being read again, is used by the hover bar (tooltip and name), a message's menu, the reactions under a message, the list of who reacted, "Customize reactions", the emoji picker's recent emoji and the tooltip of a chat list section's emoji. Those were read in the code, not heard.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Names that arrive late are read again: the hover bar, a message's menu, the reactions under a message, Customize reactions and the notification then all say the name (Like), seen red before
- [ ] #2 The six standard reactions have their names without the catalogue, also with no network
- [ ] #3 Every text asks for a reaction's name in one place, and a test fails when a file asks for it another way
- [ ] #4 In the real app, right after its start, a notification's quick reactions are read as Like, Heart, Laugh and Surprised over the accessibility bus
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found while the look at TASK-1309's notifications was tried on linuxlt (2026-12-28).

Built so far (branch task-1385-emoji-names, not compiled yet):

- Backend::emoticon_name starts the catalogue's download itself when a name is asked for, so emoticonsVersion always changes when the names arrive; the download is one function now (load_emoticon_catalog), shared with the pictures.
- The six classic names need no catalogue (emoticons::classic_name, Teams' own ids), with or without a network.
- QML asks in one place, the singleton EmojiNames.nameOf, which reads emoticonsVersion; all 13 places use it. emoji_names_one_place.test.mjs fails for a file that asks the backend itself (tried with HoverBar.qml).
- #1: tst_emoji_names_late.qml, seven views: the hover bar with its tooltip, a message's menu, the reactions under a message, who reacted, the picker's recent emoji, Customize reactions and the notification. On the code before, all seven keep "yes" and "rocket" after the names are there; with the fix all say "Like" and "Rocket" (Qt 6.11.2).

Open: #4, to be read in the real app over the accessibility bus right after the start, without loading the names first.
<!-- SECTION:NOTES:END -->
