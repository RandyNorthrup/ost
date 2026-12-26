---
id: TASK-1141
title: >-
  The banner's text is Teams' preview text: no quoted words, line breaks as
  spaces, emoticons as their text
status: To Do
assignee: []
created_date: '2026-12-25T08:49:00Z'
updated_date: '2026-12-25T19:38:00Z'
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
- [ ] #1 A reply that quotes a message shows only the reply's own words in the banner, as Teams' toast does
- [ ] #2 A line break becomes a space, an emoticon its alt text and a custom emoji :name: in the banner, as in Teams' toast
- [ ] #3 One shared function gives this text; every place where Teams uses its preview text (the banner, the in-call chat bubble and any other found in Teams' code) uses it, and every other strip_html caller (list preview, search, copy and the rest) is checked against Teams first and changed only where Teams does the same
- [ ] #4 The quote is found with the quote-aware reader that already exists in src/api (from compose's quote work), not a second one
- [ ] #5 Each rule has a behaviour test, red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Backlog collection 2026-12-25: priority set: medium (what every reply's banner says; TASK-1140's banners for messages without text come first).
<!-- SECTION:NOTES:END -->
