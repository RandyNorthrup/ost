---
id: TASK-1385
title: Reactions say their name even before Teams' emoji names have loaded
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-28T06:01:00Z'
updated_date: '2026-12-28T07:23:00Z'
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
- [x] #1 Names that arrive late are read again: the hover bar, a message's menu, the reactions under a message, Customize reactions and the notification then all say the name (Like), seen red before
- [x] #2 The six standard reactions have their names without the catalogue, also with no network
- [x] #3 Every text asks for a reaction's name in one place, and a test fails when a file asks for it another way
- [x] #4 In the real app, right after its start, a notification's quick reactions are read as Like, Heart, Laugh and Surprised over the accessibility bus
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Asking for a name starts the catalogue's download, so its version changes when the names are there.
2. The six classic reactions get their names in the code (emoticons::classic_name).
3. One place in QML for a reaction's name, which reads the version, so every text that uses it is read again.
4. Tests: names that arrive late, in every view concerned; a check that no other file asks the backend itself.
5. Read the names in the real app over the accessibility bus, before and after they arrive, with the old code beside it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found while the look at TASK-1309's notifications was tried on linuxlt (2026-12-28).

Built:

- Backend::emoticon_name starts the catalogue's download itself when a name is asked for, so emoticonsVersion always changes when the names arrive; the download is one function now (load_emoticon_catalog), shared with the pictures.
- The six classic names need no catalogue (emoticons::classic_name, Teams' own ids), with or without a network.
- QML asks in one place, the singleton EmojiNames.nameOf, which reads emoticonsVersion; all 13 places use it. emoji_names_one_place.test.mjs fails for a file that asks the backend itself (tried with HoverBar.qml).
- #1: tst_emoji_names_late.qml, seven views: the hover bar with its tooltip, a message's menu, the reactions under a message, who reacted, the picker's recent emoji, Customize reactions and the notification. On the code before, all seven keep "yes" and "rocket" after the names are there; with the fix all say "Like" and "Rocket" (Qt 6.10.2 and 6.11.2).

Run of 2026-12-28 on Ubuntu 26.04 (Qt 6.10.2): compiles, no clippy finding, 7,078 Rust tests and all 318 QML test files pass, no QML lint finding. #2: the_classic_reactions_have_names_without_the_catalogue.

#4, the real app in the same run (harness build, no account, X11 on a virtual screen), the names read over the accessibility bus with the reactions of a message's notification open. Teams' names were held back first and let in with the reactions still open. A rocket stood in Laugh's place, so that one name had to come late. Two starts each, both the same:
- with the fix, before the names: "Like emoji | Heart emoji | 1f680_rocket emoji | Surprised emoji"; after: "Like emoji | Heart emoji | Rocket emoji | Surprised emoji"
- without it, before and after: "yes emoji | heart emoji | 1f680_rocket emoji | surprised emoji"
Laugh itself wasn't read there; it is one of the six names of the Rust test for #2.

Until Teams' names are there, a reaction outside the six still has its id ("1f680_rocket"). With no network at all it keeps that.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A reaction has its name right after OST's start, and a text that was made too early is read again when Teams' emoji names arrive. Before, an open notification said "yes emoji" to a screen reader for as long as it was open.

- The six standard reactions have their names without Teams' catalogue. Asking for any name starts its download, which the pictures share.
- QML asks in one place, EmojiNames.nameOf: hover bar, a message's menu, the reactions under a message, who reacted, Customize reactions, the picker's recent emoji, a chat list section's emoji and the notification.
- Tests: tst_emoji_names_late.qml (seven views, all red before), emoji_names_one_place.test.mjs, one Rust test. Read in the real app over the accessibility bus.

The names are English in every app language, as before.
<!-- SECTION:FINAL_SUMMARY:END -->
