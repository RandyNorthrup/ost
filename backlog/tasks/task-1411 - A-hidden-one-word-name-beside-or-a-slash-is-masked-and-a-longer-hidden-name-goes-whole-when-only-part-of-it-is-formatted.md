---
id: TASK-1411
title: >-
  A hidden one-word name beside @ or a slash is masked, and a longer hidden name
  goes whole when only part of it is formatted
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-28T13:35:00Z'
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
- [ ] #1 A hidden name of one word right after "@" or "/", or right before "/", is masked in plain text and in HTML; mail addresses, links and paths stay as they are, with tests for both
- [ ] #2 When one hidden name begins another, the longer one is masked whole wherever it is found: across tags, with a no-break space, with more than one space, with tests
- [ ] #3 False hits counted on the sample of messages from TASK-0928, and the time per message measured beside main as there; the numbers are written here
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Looked at with the same run and left alone. A name hidden by the look of its letters (white on white, display, visibility): the masking takes colours off, and the cleaner a chat message goes through first writes styles in one spelling, drops display and visibility and keeps no letter under 8 px, so no other spelling reaches it. A mention's name: that cleaner writes a mention only as <span class="mention"> or "mention-me", the two forms the masking knows.
<!-- SECTION:NOTES:END -->
