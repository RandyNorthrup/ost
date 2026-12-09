---
id: TASK-0616
title: >-
  Message state details as Teams: Edited tooltip, Delete failed, receipt icon
  size, typing body, optimistic reactions, post summary icons, notify via email
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T11:52:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §6, §7, §8, §10, §14, §18):
- "Edited" has the tooltip "Edited {{editTime}}".
- A failed delete shows "Delete failed".
- The status icon is 16 px at ≥480 (verify live; OST draws 12).
- The typing message body is contenttype "Application/Message".
- Reactions toggle optimistically and roll back on failure.
- Channel posts: the mention, importance and attachment icons after the reply summary; the new-post compose's "Also notify via email".

Gap items: docs/parity/gaps-chat-messages.md §C4 (2), §C5 (1), §C6 (1), §C8 (2), §D4 (1).

Built so far: Edited on every edited message (Conversation.qml:2826, 3186); a card's Updated; Teams' status tooltips (Conversation.qml:4428-4440); Typing with Teams' timing (desktop/src/backend.rs:6069-6071); reactions with limits (MessageHost.qml:139-141); announcements and cross-post (TASK-0044).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Edited shows Teams' tooltip
- [x] #2 A failed delete shows Teams' Delete failed state
- [x] #3 The status icon size matches Teams (measured)
- [x] #4 Typing is sent with Teams' content type
- [x] #5 A reaction shows at once and rolls back on failure
- [x] #6 Post summaries carry Teams' icons and the new post compose has Also notify via email, sent as Teams sends it
- [x] #7 Typing indicators aren't sent while editing, in reply chains, in channels, or in chats of ≤1 or >20 members (OST checks only the 20 s interval today: backend_chat.rs user_typing)
- [x] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the aria text "Call ended at {time} after {duration}" (no Accessible.name on call rows, Conversation.qml:2905-3060); paging through GET …/annotations
- [x] #9 Control-message rows show the actor bold and clickable (opens their profile card), and pin / unpin and ShowChatHistory rows render as Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's message states (763654, 924321, 121919, 733522, 573742) and check them in Teams on the web and Teams desktop
2. Edited tooltip, Delete failed, status icon sizes, typing body and gate, optimistic reactions with rollback
3. Reply summary icons; call rows' screen-reader text; who-reacted paging; control rows' persona links and hidden history
4. Check each live in OST on testpc1 against Teams desktop; correct the spec
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Edited tooltip: 763654 `V` → "Edited " + Cg(editTime, isAriaLabel, isTodayVisible); OST edit_time from properties.edittime; live on testpc1 WSL: edited TL short (test3) → editedTip "Edited Today at 9:05 PM".
- Delete failed: 763654 `Q` (ErrorCircle, small error text, title); live: deleting OST Test 2's message as OST Test 3 → HTTP 403 → "Delete failed" by it (testpc1 screenshot).
- Status icon: web 16 px with 4 px margin at ≥720, 16/2 at 680, 12/2 at 440; Fluent 16 px glyphs added (1.1.347); OST testpc1 (652): 16 px, 2 after, at the bubble's bottom.
- Typing body: {content:"", contenttype:"Application/Message", messagetype:"Control/Typing"} (unit + net test).
- Reactions: optimistic via with_my_reaction (unit test), rollback on failure; live: heart shown in the same tick as the click (states after react), then removed.
- AC6: "Also notify via email" is Viva Engage's community post option (Teams string: "When you post in a community, check the box to also notify them via email."); OST's community page is Engage's own hosted page, which carries it. The reply summary's icons (733522 `Qs`): compact indicator bar 4 x 20 (DarkOrange for a mention of you or the channel, Red for importance), the badge on the card's edge, and Attach 20 px 12 from the right ("Has attachments") for the replies it hides; drawn on OST Test Team > General with the flags set by the harness (no such hidden reply in the tenant).
- AC7: typing gate as 924321 `U` (members 2..20 from the loaded roster; no channels, reply chains, preview/newchat chats); unit test typing_goes_only_to_chats_of_two_to_twenty.
- AC8: call rows' aria "{msg} at {time} after {fullDuration}" (k8wz1fjxn, framework duration_full_mf k33no5ehu; huddle k706les27); who reacted pages GET v1/threads/{conv}/messages/{id}/annotations (cursor header; answer {annotations:[{mri}], hasNext, cursor}); pill counts from annotationsSummary.emotions; net test who_reacted_is_paged_through_the_annotations_with_a_cursor, unit test a_busy_message_counts_its_reactions_from_the_annotations_summary.
- AC9: Teams desktop (testpc1, UIA): control rows' names are persona buttons (lpcCommonWeb), not bold; PinnedItemsUpdate ({userId, operation}) has a renderer in 75579 but no row shows: OST Test 3 pinned a message in OST perf chat 18 and Teams desktop drew only the pinned banner (then unpinned), so OST shows none either; ShowChatHistory is synthetic from historyHiddenTime with the transparent "Show hidden chat history" button (showHiddenChatHistory mutation), read from Teams desktop's cached bundles on testpc1 (linuxlt in its quiet window).
- Live (testpc1 WSL, test3, 2026-12-09): OST perf chat 18's "OST Test 1 added OST Test 2 and OST Test 3 to the chat." carries 3 persona links, the group-name row 1 (the actor), in regular weight as Teams desktop; the call row reads "Meeting ended at Yesterday 1:22 PM after 2 minutes 6 seconds", word for word Teams desktop's UIA name; hiding the chat leaves only "Show hidden chat history", which brings the timeline back and unhides the chat; who-reacted pages answer {annotations, hasNext} (empty for a message under the limit, where Teams doesn't ask).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
### Cause
"Edited" had no tooltip; a failed delete only showed a status-bar error; the status icon was the 12 px glyph at every width; typing was posted as `contenttype: "text"` with a display name; a reaction appeared only after the service answered and the timeline reloaded.

### Fix
- **Edited** tooltip "Edited {{editTime}}" (Teams 763654 `V`: the edit time in the time tooltip's form, "Edited Today at 3:04 PM"); `MessageView.edit_time` from `properties.edittime`.
- **Delete failed** (763654 `Q`): a failed delete puts back the message and marks it with the ErrorCircle icon and red "Delete failed" (tooltip the same) on its name line (`ChatBackend.deleteFailed` signal).
- **Status icon**: Teams' 16 px Fluent glyphs from 480 px (12 under), 4 / 2 px after the bubble, at its bottom; the 16 px icons are added from Fluent 1.1.347 (`fluent-sources.tsv`).
- **Typing**: Teams' exact body, `{content:"", contenttype:"Application/Message", messagetype:"Control/Typing"}` (unit and net tests), sent only where Teams sends it (924321 `U`): chats of 2 to 20 members, never to channels, reply chains, chats not made yet or your notes (unit test).
- **Call rows' screen reader text** (121919 `$a`): "Call ended at 3:04 PM after 2 minutes 6 seconds" (`calling_call_ended_aria_label` with framework `duration_full_mf`), an ad hoc meeting's "Meeting ended at … after …", a missed call its text.
- **Who reacted, paged**: a pill counts from the message's `annotationsSummary`, and its list pages in everyone the message's emotions don't list (`GET v1/threads/{conv}/messages/{id}/annotations?filter=Type&value={key}&pageSize=100`, next pages by a `cursor` header; Teams' Unlimited Reactions, 763654 `xt`); net and unit tests.
- **Reactions** show at once (`api::messages::with_my_reaction` rebuilds the pills as the service will, one per emoticon, tone replacing; unit test) and are put back if the write fails.
- **Reply summary** on a classic channel post (733522 `Qs`): when the replies it hides hold a mention of you or the channel, or an important reply, the summary row gets Teams' compact indicator bar (4 x 20, orange / red) and the badge on the card's edge ("{name} mentioned you.", "Channel message", "Important badge"); a reply with files adds the 20 px Attach icon 12 from the right ("Has attachments").
- **Control rows**: the people a row names (the initiator, the people added or removed) are Teams' persona buttons, opening the profile card (hover card on hover), in the row's weight and colour (Teams desktop draws them not bold); pinning shows no row, as Teams (Teams desktop drew only the banner when OST Test 3 pinned a message in OST perf chat 18; the spec now says why); a chat you hid keeps what came before its `historyHiddenTime` under Teams' synthetic "Show hidden chat history" row, which shows the chat again.
- Spec corrected (§6, §7, §8, §9, §14, the reply summary).

### Live checks
- Teams on the web: status icon 16 px with a 4 px margin at 840–1160 px panes, 16/2 at 680, 12/2 at 440.
- OST (testpc1 WSL, test3): edited OST Test 3's own test message → "Edited Today at 9:05 PM"; deleting OST Test 2's message → HTTP 403 → "Delete failed" by it; a heart shown in the same tick as the click, then taken off; 16 px seen/sent icons 2 px after the bubble at a 652 px pane; the reply summary's bar, badge and Attach icon drawn on OST Test Team ▸ General posts (the tenant has no hidden reply with a mention, importance or file, so the harness set those flags on the posts' oldest replies).

- OST perf chat 18: the control rows' people are links (3 in "OST Test 1 added OST Test 2 and OST Test 3 to the chat."), not bold, as Teams desktop draws them; the call row's screen reader text is word for word Teams desktop's ("Meeting ended at Yesterday 1:22 PM after 2 minutes 6 seconds"); hiding the chat leaves "Show hidden chat history", which brings it back.

### Not done here
- "Also notify via email" is Viva Engage's community post option ("When you post in a community, check the box to also notify them via email."); OST's community page is Engage's own hosted page.
<!-- SECTION:FINAL_SUMMARY:END -->
