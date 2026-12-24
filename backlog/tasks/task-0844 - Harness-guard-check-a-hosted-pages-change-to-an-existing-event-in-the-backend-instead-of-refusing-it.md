---
id: TASK-0844
title: >-
  Harness guard: check a hosted page's change to an existing event in the
  backend instead of refusing it
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-15T21:49:00Z'
updated_date: '2026-12-24T17:07:00Z'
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
- [x] #2 The relay can't be used by a page to bypass the rule (the answer only lets the guarded request through; nothing else)
- [x] #3 Tests cover the relay's request and answer shapes and the guard's waiting fetch and XMLHttpRequest paths
- [x] #4 A hosted page's XHR timeout keeps one deadline, the page's send() + the page's value, whenever the page sets it (before send, while OST is asked, after the native send), with 0 meaning none; one sweep test covers set-before / set-while-waiting / set-after, value 0 and a value shorter than the approval wait (Codex P2 on #926, harness_web_guard.js:492)
- [x] #5 A request that can't be a calendar change, decided from its method, address and action header alone, reaches native fetch or XMLHttpRequest untouched, with the page's own argument objects; relative addresses are resolved against the document's base URL as native does; a fetch aborted before or while OST is asked ends at once with the signal's reason and nothing is sent (Codex on #926, harness_web_guard.js:362 and :373)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 (calendar agent), bb80d76fc: the guard asks rather than refuses. harness_web_guard.js posts {ostHarnessCheck:{id, method, url, action, postData, body}} to the top page. app_host.js relays it only from a frame of the app, with a 32-hex id, to the backend's new harnessCheck kind. That kind runs harness_guard::check_page (the same check_from as the backend's own requests, with the page's body) and answers {id, ok, sig}. sig is HMAC-SHA-256 of 'ost-harness-check|<id>|<ok|no>' under a per-run key baked into the guard script. The guard accepts an answer only from window.top, only for an id it is waiting on (once), and only with a valid sig, so a page can't forge a yes; it gives up after 15 s. A yes lets through only the request it was asked about. fetch and async XMLHttpRequest wait for the answer; sync XMLHttpRequest and sendBeacon still refuse. Tests: harness_web_guard.test.mjs 14/14, app_host.test.mjs 29/29, harness_guard_tests.rs 3 new (HMAC vectors), GitHub harness-tests harness_guard 28 passed (run 51523100504), clippy clean (51523110002). Red drills: no source check 13/1, no sig check 13/1, old refusal 12/2, no in-app check in app_host 28/1. #1 still needs a live harness run against an existing event.

2026-12-24 (calendar agent), Codex's three findings on b9c82a533, in one commit: (1) relative addresses resolve against the document's base URL (Node.prototype.baseURI's getter kept before the page's scripts run), as native fetch and XHR do, not location.href; (2) a fetch aborted before or while OST is asked rejects at once with signal.reason (EventTarget's add/removeEventListener kept; the listener removed once the answer is in; nothing sent after an abort); (3) the XHR timeout's one deadline: set after a yes sent it, the native timeout is the page's send() + value - the native send's time, at least 1 ms (native's own timeout at once when that is past). And the decision first: fetch and XHR decide from the method, the address and the action header alone whether a request can be a calendar change; one that can't goes to native with the page's own arguments, no copy and no Request of the guard's (GraphQL reads by GET included; a GraphQL post is still read, since a query and a mutation differ only in the body). Tests (desktop/tests/harness_web_guard.test.mjs, 27): a <base href> with a relative calendar and non-calendar request; native gets the page's own argument objects (fetch with a URL and init, a Request, a GraphQL GET, XHR's body); abort before, while and after the approval with the reason; the deadline sweep over 8 cases. Red drills, one per fix: base -> location.href, no abort listener, the old setter after send, graphql addresses through the snapshot again: each failed its test.
<!-- SECTION:NOTES:END -->
