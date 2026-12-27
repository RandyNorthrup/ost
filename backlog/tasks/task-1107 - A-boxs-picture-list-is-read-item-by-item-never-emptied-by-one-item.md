---
id: TASK-1107
title: A box's picture list is read item by item, never emptied by one item
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T15:48:00Z'
updated_date: '2026-12-27T07:22:00Z'
labels:
  - compose
  - pictures
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking 0.6.5's picture net (2026-12-24). Every place the backend reads a compose box's pictures parses the whole JSON list as Vec<ComposeMedia> with unwrap_or_default(): one item it can't read (a null field such as a sticker's title, a size that isn't a whole number) empties the whole list, unsaid, while the box still shows its pictures. Before 0.6.5 such a message went without its pictures; since 0.6.5's net it is refused ("A picture in this message can't be sent"), which the person can't get past by adding the picture again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each picture item is read on its own: one item that can't be read never empties the others
- [x] #2 An item with a null text field or a fractional size is read (null as empty, the size rounded) and its picture goes
- [x] #3 Tests: lists with one unreadable item among readable ones, on the rich, files, clip and reply paths; red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One reader for a box's picture list, item by item, used at every place that parsed the whole list.
2. Tests of the reader, and of each way a message goes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: compose_pictures (desktop/src/compose_pictures.rs) reads each item alone. A null text is empty, a size that is not whole is rounded. An item it cannot read, or that would go as nothing (a GIF without its address, an emoticon without its id), is left out, so Send refuses the message in its own words while the box shows that picture; once it is taken out, the others go. Fourteen places in backend_chat.rs and the roamed draft in backend.rs use it.

The log says how many items could not be read, never which.

Tests: compose_pictures_tests.rs (the reader), backend_chat_picture_list_tests.rs (rich, files, clip, channel reply and roamed draft with one unreadable item among readable ones; every place uses the reader).

Red without it: the list read whole again (D0) turns ten of these tests red, a null text taken as unreadable (D1) seven.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
One picture OST cannot read no longer takes the message's other pictures with it: Send asks to remove that one, and the others go. A sticker without a title and a picture with a fractional size go like any other. Not tried in the running app.
<!-- SECTION:FINAL_SUMMARY:END -->
