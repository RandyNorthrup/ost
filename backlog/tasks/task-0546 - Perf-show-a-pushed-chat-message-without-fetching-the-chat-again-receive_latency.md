---
id: TASK-0546
title: >-
  Perf: show a pushed chat message without fetching the chat again
  (receive_latency)
status: Done
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:25:00Z'
updated_date: '2026-12-05T09:29:00Z'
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
- [x] #1 A new text or rich-text message pushed for the open chat is shown from the push, without a fetch of the chat's page
- [x] #2 Messages stay in arrival order, and a message is never shown twice (pushed copy, a fetched page and your own outbox copy)
- [x] #3 A fetch that started before the push and returns without the message doesn't drop it from the open chat
- [x] #4 Edits, deletes, reactions, read receipts, channel posts and any push without the whole message still fetch the chat as before
- [x] #5 Unit tests cover which pushes are applied directly and the merge with later pages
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

- Codex review (dfaf53b2), fixed in e99fb63a:
  - A load kept its timeline after awaiting pictures, so a message shown meanwhile could be lost. Now the pushed messages are merged again as the load keeps its timeline, under the lock show_pushed takes, and the load's result draws the kept timeline again if one was shown after.
  - A deleted pushed message could come back. Now a message is only added back to a page asked for before its push arrived.
  - Background chats' unread state waited on picture downloads. Now on_chat_push runs at once, and only the open chat's messages are parsed and localized.
  - The timeline is now kept on disk after messages are shown from a push.
- Workspace and desktop clippy (all targets, -D warnings) clean on Actions.

- Codex round 2 (f46a55eb), fixed in 16a8007d: a page asked for after a push wins over that push while its pictures still load (`kept_pages`); the read target comes from the kept timeline after the merge; pushed messages get the page's names (`name_events`, now public). Codex clean on 16a8007d.
- Measured with the harness (TASK-0547, #253): receive_latency 1.96 s before, 1.51 s after; Teams desktop 1.56 s on the same 12 pings, and OST was faster on 10 of them.

- Codex round 3 (38564786), fixed in 5e55fe90: the "Last read" line is recounted on the kept timeline with the read position at open, as a load does; refresh_receipts applies the peer horizon to the kept timeline too, so a redraw for a pushed message keeps the Seen marks.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now shows a pushed chat message straight from the push, as Teams does, instead of fetching the open chat's page again and rebuilding it (the 3.4 s the scoreboard's receive_latency analysis found).

Changes:
- `event_hub::ChatPush::whole_messages()`: per chat, the new messages a push carries whole (NewMessage, Text / RichText / RichText/Html, with a numeric id, sender, time and content; not an edit or delete), and whether that is all the push says about the chat. Typing indicators don't count either way; channels, posts, replies and `48:` streams are never listed as whole.
- Desktop push loop: those messages are parsed as a page's are (`message_view`), their pictures fetched into the cache (off the push loop), then added to the open chat's kept timeline (`show_pushed`), drawn (`publish_open_timeline`, shared with `refresh_lies`) and marked read. `on_chat_push` skips the fetch for chats shown whole; any other event (edit or delete `MessageUpdate`, read receipts, conversation updates, members, cards, calls) still fetches.
- A message shown from a push is kept for 120 s; a page fetched before it arrived (a load already running) gets it added back if it is newer than the page's newest message (`with_pushed` in `load_messages`). A page that has it wins (its copy is the service's latest). Sign-out clears them.

Tests:
- event_hub: which pushes are whole, typing, edits/deletes/MessageUpdate/ThreadUpdate/read receipts/cards/calls, missing fields, channels and streams, a whole message read as a page message.
- desktop `pushed_messages_tests`: order and dedupe (resends by client message id), a stale page keeps the pushed message, a newer page that lacks it wins, expiry, not shown before the chat's first load.
- Live (linuxlt, release harness build): OST Test 2's ping was shown 25 ms after its push arrived; ost-test1's message from Teams desktop shown from the push; its edit and delete fetched as before.

The before/after receive_latency numbers are measured in TASK-0547 (harness PR).
<!-- SECTION:FINAL_SUMMARY:END -->
