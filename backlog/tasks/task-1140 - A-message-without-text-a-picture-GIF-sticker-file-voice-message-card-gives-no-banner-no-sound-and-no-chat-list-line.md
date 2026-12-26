---
id: TASK-1140
title: >-
  A message without text (a picture, GIF, sticker, file, voice message, card)
  gives no banner, no sound and no chat list line
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-25T07:30:00Z'
updated_date: '2026-12-26T05:37:00Z'
labels:
  - notifications
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by compose, read in the code of 0.6.5 and main (coordinator, 2026-12-25). A message that is only a picture gets no banner and no sound; the chat still goes bold and is counted.
- The push's text is `strip_html(content).trim()` (src/event_hub.rs:926 on main, :490 on 0.6.5). html_safe::text drops `<img>` together with its alt, and `<video>`/`<audio>` with their content. So `<p><img …></p>` gives "".
- maybe_notify passes `m.text.is_empty()` to should_notify (desktop/src/backend_chat.rs:6698 on main; should_notify at desktop/src/backend.rs:6724), which returns false for an empty message. maybe_chat_bubble exits the same way.
- By reading, every message with no text of its own is silent: a picture, a GIF, a sticker (an AMSImage), a video clip, a file, a voice message, a card. A Loop component (messagetype Collaborate) isn't handed on by the push parser at all.
- The chat list line has a neighbour of this: src/api/chat.rs:1016 says "Sent an image" only when the whole content is one bare `<img>`. A picture inside `<p>` gets no preview line.
- The chat view already has words for these (view_of in src/api/messages.rs: "Video Clip", "Image", "Sent a card").
- Shapes: real captures and OST's own sends in src/api/messages.rs (picture_between_text_keeps_teams_lines, inline_images_only_from_teams_media, the sticker and GIF sends, the captured video clips). Wire shapes are in docs/spec/message-types.md §6–§12.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A 1:1 or priority message that is only a picture, a GIF, a sticker, a video clip, a file, a voice message, a Loop component or a card shows a banner and plays the sound as Teams does, in Teams' words for its kind
- [ ] #2 The in-call chat bubble shows such a message in the same words
- [ ] #3 The chat list's last-message line shows Teams' list words for such a message (namespace messaging; the text first, the words only when it is empty: shared worker offsets 8156198, 544677, 838596), from the same kind detector as the banner, with its own word table: Teams' toast and list are two functions (toast: pre-warm-jobs offset 42386)
- [ ] #4 With previews off, text and content words (a bot card's summary, "📷 GIF", "Message has no preview") show "Message preview hidden", while the labels for a file, a picture, a voice message, a location and a video stay (pre-warm-jobs offset 42386); a message with no content at all gets "Message has no preview" (Teams' default fallback), only for the types Teams toasts, never for a deleted or edited message or your own
- [ ] #5 Teams 26334's words for each kind, and which contents give no banner, are read from its code and written down; a live check in a chat slot follows
- [ ] #6 Each kind has a behaviour test, red-drilled
- [ ] #7 A picture or a file sent with text: the banner shows what Teams shows, measured live first (Teams' toast puts the label before the text by its prod default); changed on main in its own commit only if Teams does
- [ ] #8 Which new messages give a banner follows Teams' long-poll type list (shared worker offset 10454330) on main, after a check of which real message types would go quiet; until then a RichText type outside the list keeps its banner when it has text
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ACs #3 and #4 corrected and #7, #8 added (coordinator, 2026-12-25), from Teams 26334's bundle: where it answers, Teams wins over the first ACs.
  - #3: Teams has two functions, the toast (namespace toastNotifications, react-web-client-on-pre-warm-jobs offset 42386, classifier in the shared worker at 10486050) and the chat list (namespace messaging, shared worker 8156198 / 544677 / 838596), with different order and words. One kind detector, two word tables.
  - #4: Teams toasts an empty message ("Message has no preview", toast_messaging_default_fallback); with previews off it hides only text and content, never the file/picture/voice/location/video labels.
  - Teams' string ids are computed: k + base36 of the 131-polynomial hash mod 2^40 of "namespace:readable_id" (async-entry module 709638). A map of the bundle's 18,858 ids: ~/.cache/ost-agents/teams26334/keymap.tsv (h.py there).
- Built so far (local, not pushed): one commit for release/0.6.x with the detector, the toast words for messages without text, the ids lines and tests.

- main (216282712): a message of only spaces (an &nbsp; paragraph) with nothing to name gets no chat-list preview, as Teams' list (""); it ended in the last arm with " ", which row_preview kept as a blank preview. The 0.6.x line keeps " " there, as 0.6.6 already does (a blank list line, no lost message); main fixes it.

- 2026-12-25, the s1140 live check's driver: before 16:36 UTC its do() counted OST's echo of each command as the command's marker (an echo alone passed as ok), so no s1140 run before the 16:50 one may be quoted as evidence for this task. Fixed (only a marker line counts, the echo never), tested against the log's own lines.

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): In Progress, not To Do: the code is on main (3e4befe9f, 9576ab04f, 18f984385, ddc24968a, 7aa3952a1). The live comparison with Teams 26334 (slot s1140b, 2026-12-26 04:20 UTC) is still to come; no criterion is ticked before it.

State check 2026-12-26 (shell, against origin/main babc5d5f7): In Progress stays, nothing ticked: every criterion waits on the live comparison with Teams 26334. s1140b (2026-12-26 04:20–04:36 UTC) read no rows: Teams on testpc1 raised no toast while its own window was in front; the proof run and the rows are booked for 14:50–15:40 UTC (s1140c). #6 (each kind red-drilled) can't be judged from the notes: they name the tests, not drills.
<!-- SECTION:NOTES:END -->
