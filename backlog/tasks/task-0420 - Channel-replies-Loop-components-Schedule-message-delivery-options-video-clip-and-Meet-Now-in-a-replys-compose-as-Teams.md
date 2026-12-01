---
id: TASK-0420
title: >-
  Channel replies: Loop components, Schedule message, delivery options, video
  clip and Meet Now in a reply's compose as Teams
status: Done
assignee:
  - '@t420'
created_date: '2026-12-01T13:04:00Z'
updated_date: '2026-12-01T17:52:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0417 (2026-12-01, Teams desktop 26304 on winpc). Teams' reply compose in a posts channel (Reply in thread under a post) has a Loop components button, and its Actions and apps (+) menu starts with Schedule message, Set delivery options, Record video clip and Meet Now before the apps. OST's reply boxes (the posts list's, the post view's and a thread pane's) offer none of these: backend.sendThreadReply carries no Loop component, schedule or importance, so ChannelPosts sets loopHost false and deliveryOptions false (the post view's box shows Loop but drops it on send). Built so far: the reply compose itself (TASK-0417, ChannelPosts replyBoxComponent); Loop, schedule, delivery and clips in a chat's or channel's own compose (Conversation.sendCompose).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A channel reply's compose shows Teams' Loop components button and its + menu lists Schedule message, Set delivery options, Record video clip and Meet Now, checked side by side with Teams desktop
- [x] #2 Each of them works from a reply as in Teams (the Loop component, the scheduled time, the importance and the clip go with the reply in its thread)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26304 on winpc over CDP (channel pop-outs, OST TEST 420 post in OST test channel): reply + menu, delivery popup, schedule, Loop, clip recorder, Meet Now; capture each request.
2. Backend: thread replies carry importance, Loop component, schedule (drafts with innerThreadId channel;messageid=root) and a recorded clip; replies sent with Teams' reply body (channel conversationid, replyChainId); reply Meet Now keyed by the post (groupChat messageId).
3. ComposeBox.sendAsReply shared by the posts list's reply box, the post view and a Threads thread pane; + menu Meet Now; Standard/Important only; Loop greyed while scheduled.
4. Scheduled replies shown in their threads in the posts list (Sending on …, Edit, Delete).
5. --reply-extras-test harness; live checks on linuxlt as OST Test 3 against Teams on winpc; cancel schedules, end meetings.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 on winpc (ost-test1), read over CDP from channel pop-outs (OST Test Team > OST test channel, post "OST TEST 420 post for reply compose tests"):
- Reply + menu: Schedule message, Set delivery options, Record video clip, Meet Now, then apps. Delivery: Standard and Important only (317.3 x 113.3). + menu, delivery and schedule open with their left edge 220.7 left of the + button's centre, bottom on its top. Loop greyed while scheduled. Post view: same menu. Threads thread pane: Schedule, delivery, clip (no Meet Now).
- Important reply: POST {thread};messageid=<post}/messages, properties.importance "high", conversationid the channel, replyChainId, subject/title "", policyViolation null, crossPostChannels [].
- Scheduled reply: POST drafts, ScheduledDraft, innerThreadId "<channel>;messageid=<post>", the reply body inside; box stays open; thread shows it ("Sending on Wednesday, Dec 2 at 8:00 AM", row #FAFAFA, padding 8 18); Edit and ··· Delete (DELETE drafts/{id}).
- Loop: paragraph made in the channel's folder, FluidEmbedCard in the reply, file renamed "<channel> Loop paragraph".
- Clip: Stream recorder with referrerScenario Channel-Reply (OST's recorder is native).
- Meet Now: pre-join "Meeting in \"OST test channel\"", meeting keyed 0#<channel>#<post> (intentFromMeetupParameters: messageId and rootMessageId = the post); "Meeting started"/"Meeting ended" in the thread. Ended with End meeting.
- Cause of Loop missing in OST channels: loopAllowed read messaging.fluid; Teams reads Channels.fluid for a ChannelMessage (composeInChannelEnabled is only there).
Live in OST (linuxlt, OST Test 3, --reply-extras-test): menu, Important (Teams shows IMPORTANT), schedule (draft innerThreadId thread, shown in thread, cancelled), Loop (Teams shows the card, "OST test channel Loop paragraph 1"), clip (Teams shows the clip), Meet Now (pre-join, organizer, Teams shows "Meeting started" in the thread; End meeting HTTP 204; no "Meeting ended" row yet, left as a follow-up), post view Important.
Incident: clip runs opened linuxlt's built-in mic, muted, during recording (follow-up task); one early run may have had the real camera on: its frames and recording were deleted unviewed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
TASK-0420: a channel reply's compose offers Loop components and the + menu's Schedule message, Set delivery options, Record video clip and Meet Now, and each of them goes with the reply in its thread, as in Teams desktop 26304.

## Cause
- **The send path:** `backend.sendThreadReply` couldn't carry a Loop component, a scheduled time, an importance or a clip. So the posts list's reply box (TASK-0417) turned Loop and delivery options off. The post view's box showed Loop but dropped it when sending, and a Threads thread pane dropped them all.
- **Loop in channels:** Loop components never showed in any channel compose, because `loopAllowed` read `messaging.fluid`. For a channel message Teams reads the Channels settings' `fluid` instead (its `W(e)`), and `composeInChannelEnabled` is only set there.
- **Missing menu items:** Meet Now wasn't in the + menu, and replies had no Standard-and-Important-only delivery list.

## Fix
- **Backend:**
  - A thread reply takes the box's importance, Loop component and scheduled time, as the channel's own box does (`setNextImportance`, `setNextLoop`, `setNextSchedule`).
  - A scheduled reply goes to Teams' drafts. The draft's `innerThreadId` is `<channel>;messageid=<post>`.
  - `sendThreadClip` sends a recorded clip's card in the thread.
  - `channelMeetNowInThread` starts the meeting keyed by the post (the groupChat `messageId`). This matches Teams' `intentFromMeetupParameters`, whose coordinates have the post as both `messageId` and `rootMessageId`.
  - The files path keeps the importance while its pictures upload.
- **Reply body:** every channel reply now goes with the body Teams sends: the channel as `conversationid`, `replyChainId`, empty subject and title, a null `policyViolation`, and an empty `crossPostChannels`.
- **Scheduled messages:**
  - The channel's scheduled list includes replies waiting in their threads.
  - `editScheduled` keeps a draft's own conversation, so editing a scheduled reply doesn't turn it into a post.
- **ComposeBox:**
  - `sendAsReply()` is shared by the posts list's reply box, the post view (PostThread, also in thread windows) and a Threads channel's thread pane.
  - The + menu gets **Meet Now** (video icon), which replaces Schedule meeting in a reply.
  - Delivery options in a reply are Standard and Important only (`urgentOffered`).
  - Loop components is greyed while the message is scheduled.
  - In the posts list's reply box (`replyPopups`), the + menu, delivery options and Schedule message open where Teams opens them: left edge 220.7 left of the + button's centre, bottom on the button's top.
- **Posts list:**
  - Your scheduled replies wait at the end of their threads, as in Teams. Each shows "Sending on {day} at {time}" on #FAFAFA, with its row padded 8 18. Edit keeps the time, and ··· Delete cancels it.
  - An Important reply shows "IMPORTANT" (12 bold, #DA3B01) under its header and the red 24 px "!" at the card's end, as measured.
  - After a scheduled send the box stays open, as Teams leaves it.
  - A box whose Loop component was just sent lives on, hidden, until the file is named "<channel> Loop paragraph".
- **Meet Now:** opens Teams' pre-join, titled `Meeting in "<channel>"`, from the posts list, the channel window and the post view.
- **Clips:** recorded from a reply box through the conversation's recorder (posts list and post view). A Threads thread pane's clip is stored for its channel.
- **Harness:** `--reply-extras-test=<menu|important|schedule|loop|clip|meetnow|postview|threadlog>`. The clip mode refuses to record unless the test camera and a listed virtual microphone are picked.
- **Docs:** the help page explains the extras.

## Live checks
Teams side: Teams desktop 26304 on winpc (ost-test1), read over CDP from channel pop-outs (OST Test Team > OST test channel, post "OST TEST 420 post for reply compose tests"). Every request was captured with the network log. OST side: linuxlt, OST Test 3, this branch's harness build, its own XDG_CONFIG_HOME, `BROWSER=/bin/true` and a virtual mic.

| Item | Teams | OST |
|---|---|---|
| Reply tools | Format, Emoji, Attach, Copilot, Loop, +, Send | Format, Emoji, Attach, Loop, +, Send (OST Test 3 has no Copilot licence) |
| + menu | Schedule message, Set delivery options, Record video clip, Meet Now, apps | the same four, then apps |
| + menu / delivery position | left = + centre − 220.7, bottom = + top | flyout 889.9 = 1110.6 − 220.7, bottom 662.4 = + top |
| Delivery options | Standard, Important; 317.3 × 113.3 | Standard, Important; 317.3 × 113.3 |
| Important | `properties.importance: "high"` | the reply came back with `importance: "high"`; Teams shows it IMPORTANT with the red "!" |
| Schedule | ScheduledDraft, innerThreadId `…;messageid=<post>`; box stays open; "Sending on …" row | the same draft body (`SC pending` innerThreadId `19:7826…@thread.tacv2;messageid=1796141107275`); box open and empty; Loop greyed; row in the thread; cancelled (`SC after []`) |
| Loop | paragraph in the channel's folder, FluidEmbedCard, renamed "OST test channel Loop paragraph" | made in the channel's folder; Teams shows OST's reply with the card "OST test channel Loop paragraph 1" (the plain name was taken by Teams' own) |
| Video clip | Stream recorder (Channel-Reply) | 8 s clip on the test camera, stored and sent; Teams shows it in the thread |
| Meet Now | pre-join `Meeting in "OST test channel"`; meeting keyed by the post; "Meeting started" in its thread | pre-join with the same title and the post as root; joined as organizer (no audio, camera off); Teams shows "Meeting started" in the post's thread; End meeting HTTP 204 |
| Post view | same + menu | same + menu; an Important reply sent from it came back Important |

Cleanup on the Teams side: both scheduled messages made in Teams were deleted (`DELETE drafts/{id}`), and the Meet Now started in Teams was ended (End meeting). The drafts list for ost-test1 shows no waiting OST TEST 420 draft. OST's scheduled reply was cancelled by the harness, and both OST meetings were ended (End meeting).

## Not verified / not matched
- **Meeting ended:** after OST's End meeting (HTTP 204), Teams' thread shows "Meeting started" but no "Meeting ended" row, even 25 minutes later. Teams' own End meeting posted one. Teams shows no live meeting on the post. Left as a follow-up.
- **Scheduled replies elsewhere:** they show in the main window's posts list and a Threads thread pane. They don't show in the post view, thread windows or the channel window (follow-up). The channel window also has no clip recorder.
- **Loop and clip cards in the posts list:** OST shows only the reply's text, for Teams' replies as well as its own (follow-up, as with the posts list's file cards).
- **Threads thread pane:** its compose changes (schedule, delivery options, Loop, clip, its scheduled replies) were compiled but not run live.
- **Scheduled delivery:** the scheduled replies were cancelled, as asked, so delivery at the scheduled time wasn't seen. Teams on winpc doesn't show drafts made by another client until it syncs, so OST's pending draft wasn't seen there.
- **Incident (microphone):** the clip runs opened linuxlt's built-in microphone, muted, for each recording (about 83 s, then 8, 7 and 7 s). ClipFrames' QAudioInput ignored the virtual microphone it was given, and the watcher couldn't move the stream. This is pre-existing recorder behaviour, left as a follow-up task.
- **Incident (camera):** the first clip run may have recorded from the real camera, because the test camera wasn't confirmed before recording. Its recording and frame files were deleted unviewed. The harness now refuses to record unless the test camera is picked.

## Codex review fixes
- With a clip, the reply's files go after it as their own reply, so they aren't dropped.
- A thread pane's Loop component is made in the channel's folder. The LoopCard gets the conversation without `;messageid=`.
- Editing a scheduled reply keeps its importance.
- A Threads thread pane lists its own scheduled replies, with Edit and Delete.
- A clip reply honours Thread and channel (`isSharedInMain`).
- These fixes were compiled but not run live.
<!-- SECTION:FINAL_SUMMARY:END -->
