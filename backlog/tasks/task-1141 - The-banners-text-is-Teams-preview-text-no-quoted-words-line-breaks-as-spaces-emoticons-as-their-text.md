---
id: TASK-1141
title: >-
  The banner's text is Teams' preview text: no quoted words, line breaks as
  spaces, emoticons as their text
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-25T08:49:00Z'
updated_date: '2026-12-27T20:26:00Z'
labels:
  - notifications
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams makes a toast's text with its preview text function (module 754913, P(content, true)): it removes a quoted message (blockquote), turns a line break into a space, gives an emoticon its alt text and a custom emoji :name:, then collapses spaces and decodes entities. OST's banner uses strip_html, which keeps the blockquote's words, so a reply's banner puts the quoted person's words under the replier's name. Teams uses the same function for other previews too. OST should have one function that does what Teams' does, used by the banner and the places where Teams uses it, and leave the callers where Teams doesn't.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A reply that quotes a message shows only the reply's own words in the banner, as Teams' toast does
- [x] #2 A line break becomes a space, an emoticon its alt text and a custom emoji :name: in the banner, as in Teams' toast
- [x] #3 One shared function gives this text; every place where Teams uses its preview text (the banner, the in-call chat bubble and any other found in Teams' code) uses it, and every other strip_html caller (list preview, search, copy and the rest) is checked against Teams first and changed only where Teams does the same
- [x] #4 The quote is found with the quote-aware reader that already exists in src/api (from compose's quote work), not a second one
- [x] #5 Each rule has a behaviour test, red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Backlog collection 2026-12-25: priority set: medium (what every reply's banner says; TASK-1140's banners for messages without text come first).

Built on task-1141-preview-text (cacad6715, f1ae2e571, f617f0561); cloud run 1141 on f617f0561, 2026-12-27: 1197 desktop and 4747 engine tests passed, both clippy runs clean.

AC #1: a_reply_shows_only_its_own_words (one quote and three) and a_quote_inside_the_quote_goes_with_it (src/event_hub_preview_tests.rs); like Teams' P (module 754913) every other blockquote goes too: the_senders_own_quotation_goes_too, a_blockquote_in_any_letter_case_goes_and_the_words_after_it_stay, a_forward_shows_its_note_or_the_fallback.

AC #2: a_line_break_is_a_space, an_emoticon_is_its_text_and_a_custom_emoji_its_name, spaces_are_collapsed, a_giphy_picture_is_a_gif_beside_words; the desktop's a_hidden_name_is_masked_in_the_preview_text (a name split by a line break stays masked).

AC #3: api::preview_text::preview_text is the one function; the banner (event_hub::message_events_in), the in-call bubble and TASK-1140's no-text words read it. Teams uses P for the toast (pre-warm jobs) and the in-call chat (calling-app); its chat list runs P only with disableRendererSideSanitization off, which config-prod sets on, so the list takes the worker's preview and OST's list_preview stays. The other 38 strip_html callers are listed in the PR with their Teams counterpart; none changed.

AC #4: own_content and split_quote's quote_end share one reader of blockquotes (messages::blockquote_tags and blockquote_ends): one scan, any letter case; 104,400 bytes in 3,600 blockquotes took 2.7 ms (debug, run 1141).

AC #5: eight drills on run 1141, each red at its predicted tests: only a reply's quote going, no GIF, nesting off, a break as nothing, a custom emoji without colons, the whole content, no collapsing, no lower-casing.

Built so far (#1136): all five criteria. Two more commits after Codex's review: a blockquote counts as a tag only where html5ever's tokenizer finds one (the reader strip_html uses), so the word in an attribute, a comment or a script takes nothing away. Cloud run on 329453719, 2026-12-27: 4868 engine tests passed, both clippy runs clean; a ninth drill (the start of a tag searched for backwards again) red at the two tests for it only. 104,400 bytes in 3,600 blockquotes now take 62 ms (debug); the 2.7 ms above was the reader before that.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new message's banner and its in-call bubble show Teams' preview text: a reply's own words only (every blockquote goes), a line break as a space, emoticons as their text, custom emoji as :name:, a GIPHY picture as "📷 GIF", spaces collapsed. One shared function and one blockquote reader; the chat list keeps the worker's preview, as Teams' does in production.
<!-- SECTION:FINAL_SUMMARY:END -->
