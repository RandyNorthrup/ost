---
id: TASK-1292
title: 'Publishing an event: Show event in Events app shows what the service answered'
status: In Progress
assignee:
  - '@lander2-agent'
created_date: '2026-12-27T06:47:00Z'
updated_date: '2026-12-27T23:16:00Z'
labels:
  - calendar
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
publish() in src/api/events.rs takes isDiscoverable only from the top of the service's answer and says false when it isn't there. The same request for the dialog's own switch (set_discoverable) looks in access first, where the event's card and the overview have it too. If the answer to publishing has it in access as well, "Show event in Events app" is off after publishing although the event is listed. No captured publish reply: found by reading while the review of #1135 was answered, not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 publish() reads isDiscoverable in access first, then at the top, as set_discoverable does; what neither place says stays off
- [x] #2 A test against the mock service with the flag in either place, on and off, and without it, seen red on the code before
- [ ] #3 The reply of a published test event is captured (its keys only, no ids) and named in docs/spec/town-halls-and-webinars.md, and the dialog's switch agrees with it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #1 and #2, 2026-12-27 (cloud machine, main of 2026-12-27 with TASK-0893, 1087 and 1259): publishing_says_whether_the_events_app_shows_the_event asks the mock service with the flag in access, at the top, on, off and nowhere; all 4862 engine tests pass. With publish() as it was, that test is red at the answer with the flag in access; with the top not read, it is red at the answer with the flag there, and so are publishing_patches_the_state_and_gives_a_town_halls_embed_code and discoverability_is_patched_with_the_events_etag.
- #3 is open: no publish reply of the live service has been captured. It needs a published test event.

Built so far (#1195): after publishing an event, Show event in Events app takes the service's answer from access first, then from the top, with tests for either place, on, off and without it. Open: #3, a captured publish reply.
<!-- SECTION:NOTES:END -->
