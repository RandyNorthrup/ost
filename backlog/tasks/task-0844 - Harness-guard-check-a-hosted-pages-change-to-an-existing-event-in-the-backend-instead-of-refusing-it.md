---
id: TASK-0844
title: >-
  Harness guard: check a hosted page's change to an existing event in the
  backend instead of refusing it
status: To Do
assignee: []
created_date: '2026-12-15T21:49:00Z'
labels:
  - calendar
  - harness
  - safety
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0841's page guard (desktop/src/harness_web_guard.js) holds a hosted page's calendar changes to the Rust guard's people rule, but a change to an existing event (an Outlook ItemId, a Graph or middle-tier event id) is refused outright in a harness run: the people already on the event can't be read from inside the page. The page's host channel lives in the isolated ApplicationWorld, not the page's MainWorld, so asking the backend needs a postMessage relay from the guard to app_host.js and an asynchronous check (src/api/harness_guard.rs's people resolution) answered back. With that, a hosted edit, cancellation or response on an event whose people are all OST test accounts would go through in a harness run, as OST's own form's do.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a harness run, a hosted page's change to an existing event goes through when the event's organizer and attendees (as the backend reads them) and everyone its body names are OST test accounts, and is refused otherwise or when they can't be read
- [ ] #2 The relay can't be used by a page to bypass the rule (the answer only lets the guarded request through; nothing else)
- [ ] #3 Tests cover the relay's request and answer shapes and the guard's waiting fetch and XMLHttpRequest paths
<!-- AC:END -->
