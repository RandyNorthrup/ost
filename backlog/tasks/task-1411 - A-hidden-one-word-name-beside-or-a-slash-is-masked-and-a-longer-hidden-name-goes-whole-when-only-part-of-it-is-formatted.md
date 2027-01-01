---
id: TASK-1411
title: >-
  A hidden one-word name beside @ or a slash is masked, and a longer hidden name
  goes whole when only part of it is formatted
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-28T13:35:00Z'
updated_date: '2026-12-31T21:35:00Z'
labels:
  - bug
  - chat
dependencies:
  - TASK-0928
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting that hides its attendees' names, OST looks for each hidden name in text and puts "Attendee" there. Two cases stay on main, both seen in a test run on 2026-12-28 (main 47aacbaec3):

1. A hidden name of one word right beside "@" or "/": "@Ann", "Ann/Bob" and "/Ann" stay as they are, in plain text and in HTML. A name with a space in it is masked there ("@Ann Lee" becomes "@Attendee"): it can't be part of an address, one word can ("ann@contoso.com", "https://x.example/Ann").

2. When both "Nick" and "Nick Moss" are hidden and the longer one is written with a tag inside it, a no-break space or two spaces, the shorter one is taken first and the rest stays: "<b>Nick</b> Moss" becomes "Attendee Moss".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A hidden name of one word right after "@" or "/", or right before "/", is masked in plain text and in HTML; mail addresses, links and paths stay as they are, with tests for both
- [x] #2 When one hidden name begins another, the longer one is masked whole wherever it is found: across tags, with a no-break space, with more than one space, with tests
- [x] #3 False hits counted on the sample of messages from TASK-0928, and the time per message measured beside main as there; the numbers are written here
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Looked at with the same run and left alone. A name hidden by the look of its letters (white on white, display, visibility): the masking takes colours off, and the cleaner a chat message goes through first writes styles in one spelling, drops display and visibility and keeps no letter under 8 px, so no other spelling reaches it. A mention's name: that cleaner writes a mention only as <span class="mention"> or "mention-me", the two forms the masking knows.

Built in #1287, with TASK-0928.

#1: "@" and "/" are an edge of a name of one word where they are in no address; backend_identity_mask_edge_tests.rs has both.

#2: nothing is taken out of a text before both passes have looked. The plain pass hands what it finds to the full pass, which takes the longest name first, in any spelling: "Fíona" doesn't go before "Fiona Groß" where that is written "Fiona Gross", nor "Níck" before a "Nick Moss" that is hidden with a Greek capital "Ν". A name of one word that tags split has the edges the text shows, so it stays in a link or a longer word.

#3. Measured 2026-12-31 together with TASK-0928 beside main (a cloud machine, 4 cores, release build, eight runs each in turn, medians; the numbers are in TASK-0928): faster than main but for plain text in Cyrillic, 111 and 122 µs a message. 200 messages where 60 hidden names each begin another hidden name: 136 ms on main, 7.5 ms now, in HTML 344 and 30 ms.

524 words written in addresses (links, mail addresses, paths): none is taken for a name. A relative path like "docs/ann" is masked where "Ann" is hidden: the safe side.

The sample of messages from TASK-0928 has as many false hits as before: 44 of its 529 words.

An event's letters are at least 8 px high too, the same rule as in chat messages.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A hidden name of one word right beside an "@" or a "/" is masked where that is no address, and a longer hidden name goes whole before a shorter one inside it, in any spelling and across tags (#1287). As many false hits on the sample as before, and faster than main but for plain text in Cyrillic (numbers in TASK-0928).
<!-- SECTION:FINAL_SUMMARY:END -->
