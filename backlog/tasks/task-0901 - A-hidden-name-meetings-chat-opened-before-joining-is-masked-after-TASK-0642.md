---
id: TASK-0901
title: A hidden-name meeting's chat opened before joining is masked (after TASK-0642)
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-19T05:54:00Z'
updated_date: '2026-12-27T15:23:00Z'
labels:
  - meetings
  - chat
  - privacy
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gap left by #425 (TASK-0642), from Codex security review thread PRRT_kwDOVjHDr87EOsHa (2026-12-15): OST learns a meeting's masking (maskIdentitiesForRole and the roster's isIdentityMasked) only from a joined call (identity_mask::set runs from the call's remasking), so an attendee who opens a hidden-name meeting's chat before ever joining it gets no mask: for_chat() is empty and the chat's messages, members, typing, reactions and search show as the service gives them. Not a regression (before #425 OST masked nothing). Failing closed on every meeting chat would make OST worse than Teams for everyone, so the meeting's masking has to be learned at chat open.

Teams' bundle (read-only pass, 2026-12-19, the Teams web chunks extracted 2026-12-15 in ~/.cache/ost-agents/passkey/twjs; not the 26334 desktop build itself): Teams knows a meeting hides names only from the call: isMeetingAnonymized(call) = !!call.meetingDetails.meetingCapability.maskIdentitiesForRole (chunk 793351, used by handleAnonymizedAttendees to raise the attendee alert), and each participant's isIdentityMasked / nonMaskedId / nonMaskedDisplayName / maskedIdSeqNumber from the roster (calling-roster, calling-electron, 648378). No chat or thread property is read for it: no chat chunk references maskIdentitiesForRole, isIdentityMasked or an anonymized flag, and nothing reads a mask flag from the conversation's properties or meetingInfo. So Teams itself does no client-side masking of a meeting chat before joining; whatever an attendee sees there is what the chat service gives. Next step: check live (once a tenant offers Hide attendee names) whether the chat service masks members and messages for an attendee before join; if it does, OST already matches Teams and this closes with that evidence; if not, learn maskIdentitiesForRole at chat open from the meeting's details (the call's meetingDetails as the pre-join reads it) and mask by it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 If the service doesn't mask it: OST learns the meeting's maskIdentitiesForRole before any join, from the pre-join on (Teams learns it only from the call), and masks the chat by it, without masking chats of meetings that don't hide names
- [x] #2 A test covers a hidden-name meeting chat opened before joining
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-20, partial PR):
- Code side (part of AC #2, AC #3): when the pre-join preheats a meeting whose capability hides names (maskIdentitiesForRole), OST builds that meeting's masking from the preheat's people and your role there. Only if the preheat names you an attendee, it keeps it for the meeting's chat as a joined call's masking is kept (identity_mask::keep_prejoin, on disk too), so the chat opened before joining is masked from then on. Never over the call's own masking, never from no people, and never for chats of meetings that don't hide names. Test: a_hidden_name_meetings_chat_is_masked_before_joining. Teams itself leaves that chat as the service gives it (its bundles read no chat-side mask flag): OST masks it as the meeting will. A chat opened before ever opening the pre-join still has no source (Teams learns the masking only from the call).
- Live check (AC #1) blocked by licensing/rollout: "Hide attendee names" isn't offered to ost-test3 in this tenant. Checked 2026-12-20 17:15-17:27 UTC: a plain meeting's options in earlier checks (10 optchecks to 12-18), a classic webinar draft's 8 option sections, and the new Events flow's options. test3 has a Teams Premium trial seat (assigned 2026-12-13, review-fix-queue.md) and AttendeeIdentityMasking=Enabled applied, read back 2026-12-20 17:29 UTC ("OST-TEST attendee masking", Direct). Microsoft Learn: events-licensing (updated 2026-12-15) lists Hide attendee names as a Foundational event feature included with Business Basic, Standard and Premium; meetings-events-feature-comparison marks it for meetings and events up to 1,000; settings-policies-reference gives AttendeeIdentityMasking (default DisabledUserOverride). The April 1, 2026 licensing note says some features moving to Teams Enterprise 'might not be available in your organization yet'. One re-check is booked for 2026-12-21 14:45 UTC (plain meeting, webinar, the new Events flow's 'Who can attend?'); if it's still missing, the live AC stays blocked on Microsoft's rollout.

The former AC #1 split off (2026-12-24, coordinator's decision) as its own low task, "A hidden-name meeting's chat before joining: what the service gives an attendee, live against Teams desktop", blocked until the tenant offers Hide attendee names (see the live-check note above). Now #1 (was #2): OST learns the masking from the pre-join's preheat, the first place it is given before a join (Teams learns it only from the call), not at chat open; a chat opened before any pre-join still has no source, so #1 stays open as worded. #2 (was #3): a_hidden_name_meetings_chat_is_masked_before_joining covers it; the_answered_call_keeps_what_the_join_said_about_hiding_names (added with the merge of main, 2026-12-24) covers the join answer's masking_named, which main's Placed::answered now reads.

AC #1 reworded (2026-12-24, coordinator's decision). It read: "OST learns the meeting's maskIdentitiesForRole at chat open and masks the chat by it before any join". Changed because a chat opened before any pre-join has no source for the masking, in Teams or in OST: nothing a chat or its thread carries names it. Evidence that Teams learns it only from the call:
- Teams web chunks (extracted 2026-12-15, read 2026-12-19): isMeetingAnonymized(call) = !!call.meetingDetails.meetingCapability.maskIdentitiesForRole (chunk 793351, handleAnonymizedAttendees); each participant's isIdentityMasked, nonMaskedId, nonMaskedDisplayName and maskedIdSeqNumber come from the roster (calling-roster, calling-electron, 648378).
- Teams desktop 26334.1703.5459.7547 (testpc1's install, all 10160 hashed assets, re-checked 2026-12-24): every chunk that names maskIdentitiesForRole or isMeetingAnonymized is one of the following, and no chat chunk reads it from a chat, thread or meetingInfo:
  - the call's model (552128 and async-entry: meetingDetails.meetingCapability among the call's fields; async-entry's display name reads F.call.meetingDetails.meetingCapability.maskIdentitiesForRole);
  - the calling chunks (793351, 648378, calling, calling-roster, calling-devices-panel, meet-app, broadcast-producer-screen);
  - the organizer's meeting options (329226: MeetingOptions.maskIdentitiesForRole);
  - the alert strings (600612);
  - the workers' type maps;
  - a fake test object (632426).
The open half, what the service itself gives an attendee before joining and that OST shows no more than Teams then, is the split-off live task.

Codex's two open findings on #803 (2026-12-21), fixed 2026-12-24:
- Channel meetings share their channel's thread, and masks were kept by thread alone. So in a channel, meeting B's word that it doesn't hide names took away what hidden-name meeting A had left. Masks are now kept under the thread and the meeting's post (message id) when it has one, and only that meeting's own word removes its entry. A meeting whose post isn't known removes nothing, unless its chat is its own (19:meeting_). A chat shows every kept meeting's masking at once, as strict as either. Entries kept before posts (the thread alone, also on disk) keep masking the whole thread. A channel keeps at most 32 meetings apart; the oldest are folded into the thread's entry, so they stay masked, and the newest stay apart. Signing out clears them all (identity_mask::forget). Clearing a chat's history never touched the masks and still doesn't: removing a mask would unmask.
  The same hole was in the joined call's path on main, since ca3218826 (TASK-0642, #425): the capability shown for a joined meeting that doesn't hide names removed the channel thread's kept mask. 0.6.x (v0.6.3, release/0.6.4) has none of this code.
- The pre-join decided the masking once, from the join answer. A capability or role that only a later update brought left the chat unmasked until the join. The preheat's watcher now re-evaluates on each update that names the masking or changes the roster (PrejoinMasking).
Tests: a_channel_meeting_that_shows_names_leaves_another_meetings_masking_alone, a_mask_kept_before_posts_keeps_masking_its_channel, a_channels_kept_masks_stay_bounded_and_go_at_sign_out, two_meetings_masks_for_one_chat_hide_what_either_hides, a_preheat_whose_capability_comes_in_the_second_update_masks_its_chat.

Channel meetings, the other direction (2026-12-24, coordinator's question). OST masks a hidden-name meeting's chat, and in a channel that chat is the whole channel thread, so every post there is masked until sign-out. That is the safe side, but it over-masks; it is also what main has done since TASK-0642. Microsoft's pages don't say whether Hide attendee names applies to channel meetings at all:
- the support article "Hide attendee names in Microsoft Teams meetings and webinars" (updated 2026-11-23) never mentions channels; it scopes the masking to the stage, roster and chat, with breakout rooms, meeting details and apps excepted;
- "Meeting options in Microsoft Teams" (updated 2026-09-24) has a channel limitation only for recording and transcript access;
- Set-CsTeamsMeetingPolicy (updated 2026-12-11) says nothing about channels;
- Teams 26334's options code lists MaskIdentitiesForRole for webinars and the general meeting options, with no channel rule found.
Filed as its own medium task: check it in a tenant, then mask only what Teams does (probably the meeting post and its replies, by the post OST now keeps). #803 doesn't wait for it.
A joined channel meeting's first masking can be written before the call slot names its post: the roster is seeded on the Qt thread first, which can happen at any join. That masking now moves under the post once the slot names it (note_call_post), and the channel's own entry is put back as it was. Test: a_channel_calls_masking_written_before_its_post_moves_under_it.

Gap, named (coordinator's question, 2026-12-26): while a channel call's post isn't known yet, the call's masking is keyed to the channel alone, so a name only a kept meeting of that channel hides (not in the call's roster) isn't taken out of the call's own captions, toasts or transcript, though the channel's chat already hides it. The post comes with the join itself (the link's or the join answer's messageId, outgoing.rs group_message_id), noted when the connected call goes into the call slot (backend.rs CallSlotGuard::drop); captions and the transcript only exist after that, so the window is the connect step, with no text in it. A join whose answer has no messageId never gets a post, but then the pre-join kept its masking under the same channel-only key (PrejoinMasking::of reads the same message_id), so the call learns it in set().

Drills, one hunk each (box winpc at d444ca92f; tests strengthened in 1a54d0f02): the preheat note's named, union's stricter rule, bound_thread, the join's masking_named (teams-cli), the preheat's event json, meeting_key's post, shown_quote, forget()'s call post (its test alone in its own process too), keep_prejoin's merge, its roster-of-only-you guard and its call's-own-masking guard each turn their own tests red. The preheat passing the event's json to note is held by a source-text check only, because preheat_for_prejoin's loop has no unit seam.

Codex on 5222e2353, three findings, one kind (the pre-join lacked steps the joined call takes), fixed in eb77baa3b: the joined call's demotion rule on the preheat's roster; every tagged update from while the preheat is placed kept in order and noted through the same note() as a live one (PrejoinMaskFeed), lost updates (hub lag, push loss, over 256 kept) strict while the masking isn't named, the participant list asked for once placed and again after a loss; union() takes the real name of anyone it hides out of the text, both ways (a property test over 1,800 cases). Box winpc at eb77baa3b: both clippies clean, identity_mask 137 passed; drills e1-e11 each red at their own test (e4 one assert earlier than written, the same property), g6 red alone (its test shares the kept-mask writer with others in the process).

Round 13 (#803, Codex, 2026-12-26): a participant list's names are learned for the masking whatever its filter drops, before the real ones go, in the pre-join and the joined call alike (1e2417220); a channel call whose post isn't known yet keeps the union of the channel's earlier masking and its own in what's kept for the channel, so a call that ends before its post, or a file written meanwhile, no longer weakens the channel's masking (166f082dc).
Round 14 (#803, Codex, 2026-12-27): a masking a presenter's pre-join lifted is written to the kept file with the others, marked as lifted, so after a restart a demotion starts from it and not from the roster alone (1278ad6c7). #803 is on main since 2026-12-27 03:43 UTC.

State check 2026-12-27 (main aa1caf8cd, with the coverage agent; the tests read, not run again): #1 is built and tested, all in desktop/src/backend_identity_mask_tests.rs.
- Learned from the pre-join, the chat masked by it, other chats and meetings that don't hide names left alone: a_hidden_name_meetings_chat_is_masked_before_joining.
- Learned from a later update while the pre-join is open: a_preheat_whose_capability_comes_in_the_second_update_masks_its_chat.
- In a channel, a meeting that shows names doesn't take away another meeting's masking: a_channel_meeting_that_shows_names_leaves_another_meetings_masking_alone.
#1 begins with "If the service doesn't mask it". Whether it does is unknown: the tenant doesn't offer Hide attendee names, so the live check is a blocked task of its own. OST masks either way.
Updates lost while the pre-join is open have a task of their own, not on main yet.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A meeting that hides its attendees' names has its chat masked before you join: OST learns it from the pre-join on (#803). The live half and updates lost while the pre-join is open have tasks of their own.
<!-- SECTION:FINAL_SUMMARY:END -->
