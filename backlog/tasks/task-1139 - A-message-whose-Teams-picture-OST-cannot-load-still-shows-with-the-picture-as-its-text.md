---
id: TASK-1139
title: >-
  A message whose Teams picture OST cannot load still shows, with the picture as
  its text
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-25T07:20:00Z'
updated_date: '2026-12-27T00:04:00Z'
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
- [x] #1 A message that is only such a picture shows in the chat with the picture's alt text, or "Image" when it has none
- [x] #2 Such a picture inside a text shows as its alt text where it stands; a message with one usable and one unusable picture shows the first as a picture and the second as text, never both ways and never neither
- [x] #3 Nothing from the unusable tag's src or itemid is fetched or made a link
- [ ] #4 The chat list preview, notification, search, Activity, unread count and scheduled list each show such a message, each with a test
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Seen with #978 (not for this task's fix): an emoticon or custom emoji whose id fails the cleaner's check falls through to the unknown-picture path, so the edit box keeps it whole as a 120x90 frame, where it used to be its alt character as text. Nothing is lost, but the frame is big for an emoticon. Left as it is for now.

State check 2026-12-26 (main c4a7fb884): the fix is on main and shipped in 0.6.7 (2fa43b11e for the view; 730cae129 and f41def5fc for the edit guard). The view and the edit guard are both done; what is still open is #4 only: four of its six places have no test.

- #1, #2, #3: done. One predicate, `shown_as_picture` (src/api/messages.rs), decides both the view (`view_of`) and the text (`sanitize_core`). Tests in src/api/messages_unshown_pic_tests.rs: `a_picture_the_client_cant_show_is_its_text` (alone: its alt text, escaped, or "Image"; next to a good picture: text, then the picture, each where it stands), `shown_as_a_picture_is_what_images_and_media_take` (never both, never neither) and `nothing_fetched` on every drawn result (#3).
- #4 has tests for 2 of the 6 places:
  - search: `one_read_by_id_and_a_search_hit_have_it`;
  - scheduled list: `a_scheduled_message_and_a_roamed_draft_keep_it`.
  The chat page and a pushed batch are covered too (`a_page_keeps_it`, `a_pushed_batch_keeps_a_message_with_a_picture_it_cant_show`).
- #4 has no test for the other 4. Each already shows such a message in code, but nothing tests it with one of these pictures:
  - chat list preview: `list_preview` in src/api/chat.rs gives "Sent an image" for a message of only such a picture, and the text for one with text;
  - notification: event_hub.rs gives the same words through `no_text::toast_words_for`;
  - Activity: shows the service's own `messagePreview`, so OST reads no content there;
  - unread count: `is_unread` reads only the last message's id, type, sender and the horizon, never its content.
  Still to do: one test per place, using the rejected tags from messages_unshown_pic_tests.rs. For Activity and unread, the test only pins that the content has no say.
<!-- SECTION:NOTES:END -->
