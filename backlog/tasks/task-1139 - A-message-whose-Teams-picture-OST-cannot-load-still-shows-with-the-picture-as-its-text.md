---
id: TASK-1139
title: >-
  A message whose Teams picture OST cannot load still shows, with the picture as
  its text
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-25T07:20:00Z'
updated_date: '2026-12-28T14:12:00Z'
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
- [x] #4 The chat list preview, notification, search, Activity, unread count and scheduled list each show such a message, each with a test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One predicate decides whether the pictures show a tag; every other tag falls through to its alt text (on main).
2. A test for each place that reads such a message: chat list preview, notification, search, Activity, unread, scheduled list.
<!-- SECTION:PLAN:END -->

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

Tests of #4 (compose, 2026-12-27), each with every rejected tag of messages_unshown_pic_tests.rs:
- chat list preview: src/api/chat.rs a_picture_the_client_cant_show_still_previews ("Sent an image"; with text, its text)
- notification, and the chat turning unread by the push: src/event_hub_no_text_tests.rs a_picture_the_client_cant_show_still_notifies_and_turns_the_chat_unread
- unread from the chat list: src/api/messages.rs a_picture_the_client_cant_show_still_makes_its_chat_unread
- Activity: src/api/activity.rs a_picture_the_client_cant_show_keeps_the_services_preview (the service's own preview, as it came)
- search and the scheduled list had theirs: one_read_by_id_and_a_search_hit_have_it, a_scheduled_message_and_a_roamed_draft_keep_it
Cloud run t1139 (tested commit 5ccdb13ad, the same tests on an earlier main): clippy clean, 4722 teams-cli tests, 0 failed. Five faults put in one at a time (no preview, no toast words, no unread by a push, no unread in the list, Activity's preview dropped) were each red in the place's own test at the predicted line; the first also in a_message_without_text_previews_in_teams_list_words, as predicted.

After that run main began to name a picture in a notification also when it has text ("Sent an image"). The notification's test, a_picture_the_client_cant_show_still_notifies_and_turns_the_chat_unread, now expects that, and the text kept beside it for the call's bubble and a mention's banner (2026-12-28); this form runs first in the checks of its pull request.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A message with a Teams picture OST can't use shows the picture's alt text (or "Image") where it stands, alone or in a text; nothing of its address is fetched or linked. The chat list, notifications, search, Activity, the unread state and the scheduled list treat it as the message it is, each held by a test.
<!-- SECTION:FINAL_SUMMARY:END -->
