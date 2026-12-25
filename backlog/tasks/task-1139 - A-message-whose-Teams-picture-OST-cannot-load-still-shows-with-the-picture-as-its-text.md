---
id: TASK-1139
title: >-
  A message whose Teams picture OST cannot load still shows, with the picture as
  its text
status: To Do
assignee: []
created_date: '2026-12-25T07:20:00Z'
updated_date: '2026-12-25T08:40:00Z'
labels:
  - chat
  - parity
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A Teams inline picture (AMSImage) whose itemid OST cannot use is neither shown from the message pictures nor written as text: the chat drops its tag, and the picture list skips it for lacking a clean id. Seen with an AMSImage that has no itemid, and one whose itemid has characters outside letters, digits and "-".

- Alone in its message: the whole message is missing from the chat, without a sign (0.6.5 too).
- Inside a text: the text shows, the picture is missing without a sign: no picture, no alt text, no placeholder.

Fix: one shared predicate answers "will this exact tag be shown from the pictures or the GIFs and stickers"; the display drops a tag only when it is, and otherwise the tag falls through to the unknown-picture path (its alt text, escaped; "Image" when it has none). Nothing from a rejected tag's src or itemid is fetched or turned into a link. No second parser.

Every place that decides from the same content whether there is something to show gets a test: the chat list preview, notifications, search, Activity, the unread count and the scheduled list. Kept as its own commit so it can go onto release/0.6.x next to the edit guard.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A message that is only such a picture shows in the chat with the picture's alt text, or "Image" when it has none
- [ ] #2 Such a picture inside a text shows as its alt text where it stands; a message with one usable and one unusable picture shows the first as a picture and the second as text, never both ways and never neither
- [ ] #3 Nothing from the unusable tag's src or itemid is fetched or made a link
- [ ] #4 The chat list preview, notification, search, Activity, unread count and scheduled list each show such a message, each with a test
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Seen with #978 (not for this task's fix): an emoticon or custom emoji whose id fails the cleaner's check falls through to the unknown-picture path, so the edit box keeps it whole as a 120x90 frame, where it used to be its alt character as text. Nothing is lost, but the frame is big for an emoticon. Left as it is for now.
<!-- SECTION:NOTES:END -->
