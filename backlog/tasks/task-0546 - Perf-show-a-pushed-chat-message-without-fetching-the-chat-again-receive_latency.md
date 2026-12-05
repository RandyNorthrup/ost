---
id: TASK-0546
title: >-
  Perf: show a pushed chat message without fetching the chat again
  (receive_latency)
status: In Progress
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:25:00Z'
updated_date: '2026-12-05T07:11:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
receive_latency (docs/perf/benchmarks.md) is the time from a test account sending a message to it appearing in the other client. OST had one loaded sample (median 4.48 s at load 13.9): the push arrived 1.2 s after the send, then OST fetched the open chat's newest page again and rebuilt the timeline (about 3.4 s) instead of applying the pushed message.

Apply a pushed new message to the open chat straight from the push, as Teams does, keeping ordering, dedupe with any later fetch, edits and deletes, and a fetch when the push doesn't carry the whole message.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new text or rich-text message pushed for the open chat is shown from the push, without a fetch of the chat's page
- [ ] #2 Messages stay in arrival order, and a message is never shown twice (pushed copy, a fetched page and your own outbox copy)
- [ ] #3 A fetch that started before the push and returns without the message doesn't drop it from the open chat
- [ ] #4 Edits, deletes, reactions, read receipts, channel posts and any push without the whole message still fetch the chat as before
- [ ] #5 Unit tests cover which pushes are applied directly and the merge with later pages
- [ ] #6 OST receive_latency measured (5+ pings, load recorded) before and after the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture real pushes (new, edit, delete, reaction) with OST_TROUTER_DUMP_DIR on linuxlt.
2. event_hub: ChatPush::direct_messages(): per conversation, the new Text/RichText messages carried whole, and whether that is all the push says about it.
3. backend: views from the pushed resources (view_of + localize), merged into the open chat's server timeline and published; kept as pending so a stale page can't drop them; on_chat_push skips the reload for conversations applied whole.
4. Unit tests; build on a test PC; live check on linuxlt (new, edit, delete, own message from another device).
5. Measure receive_latency before/after (5+ pings, load).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Pushes captured on linuxlt (OST_TROUTER_DUMP_DIR, 2026-12-05): a new message is `NewMessage` whose `resource` is the message as a page lists it (id, clientmessageid, content, from, imdisplayname, messagetype RichText/Html, originalarrivaltime, composetime, properties). An edit is `MessageUpdate` with properties.edittime; a delete is `MessageUpdate` with properties.deletetime and empty content. Each new message is followed by a `MemberConsumptionHorizonUpdate` and a `ConversationUpdate` (read positions), which still fetch.
- Built: event_hub `ChatPush::whole_messages()` (new Text/RichText/RichText/Html messages in chats with id, sender, time and content; `complete` when nothing else in the push is about that chat). Desktop: the views are made as a page's are (`message_view` + localize), added to the open chat's kept timeline and drawn (`show_pushed_messages`), and the chat is marked read; on_chat_push skips the fetch for chats shown whole. Pushed messages are kept 120 s so a page fetched before the push can't drop them (`with_pushed` in load_messages).
- Live check (linuxlt, release harness build): a ping from OST Test 2 was shown 25 ms after its push arrived (the push came 389 ms after the service stored the message); ost-test1's own message sent from Teams desktop on testpc1 was shown from the push; its edit and delete (MessageUpdate) fetched the chat as before.
- event_hub tests pass (agent build on Actions, 18 tests).
<!-- SECTION:NOTES:END -->
