---
id: TASK-0424
title: >-
  Channels: scheduled replies shown in the post view, thread windows and channel
  window, and the posts list draws Loop components and clips
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T17:27:00Z'
updated_date: '2026-12-01T22:29:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0420 (2026-12-01, Teams desktop 26304 on winpc). Teams shows your scheduled reply at the end of its thread ("Sending on {day} at {time}", #FAFAFA, Edit and Delete) wherever the thread shows, and draws a reply's Loop component and video clip card in the posts list. Built so far (TASK-0420): replies carry Loop, schedule, importance and clips from the posts list's reply box, the post view and a Threads thread pane; the main window's posts list and a Threads thread pane show scheduled replies (with Edit and Delete), and the posts list shows Important replies. Left: scheduled replies in the post view (PostThread), thread windows and the channel pop-out (ChannelWindow, which also has no recorder); the posts list draws a reply's Loop component (FluidEmbedCard) and clip card (it shows their text only); after OST's End meeting (HTTP 204) for a reply's Meet Now, Teams' thread showed "Meeting started" but no "Meeting ended" row (Teams' own End meeting posts one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The posts list draws a reply's Loop component and video clip card as Teams
- [x] #2 Ending a reply's Meet Now from OST leaves Teams' Meeting ended row in the thread, as Teams' End meeting does
- [x] #3 A scheduled reply shows in its thread in the post view, a thread window and the channel window as Teams shows it, with Edit and Delete
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Posts list: PostBody draws a reply's (and post's) video clip (flow video, VideoClipCard 400 wide, 2 px around) and Loop component (fluidEmbedCard, LoopCard embed, 8 under the text), as measured in Teams on winpc.
2. Meet Now from a reply: Teams' createCallConfiguration only asks for meetup generation for an ad hoc channel meeting with no messageId; OST asked for it with the post as messageId, so the service keyed a new meeting by its own "Meeting started" reply and never posted "Meeting ended". Send enableGroupCallMeetupGeneration false for a reply's Meet Now.
3. Scheduled replies in windows: backend windowScheduledJson (your scheduled drafts in channels shown by thread windows and channel pop-outs), loaded when a window opens and with every scheduled-list refresh; editScheduled finds a draft there and keeps its thread. PostThread (post view, thread windows) appends them with "Sending on", #FAFAFA, Edit (editScheduled) and Delete; ChannelWindow passes them to its posts list.
4. Harness --reply-extras-test=cards|windows; live checks on linuxlt (OST Test 3, virtual mic) and Teams on winpc; meetnow run to confirm the Meeting ended row.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (Teams 26304 on winpc, ost-test1, over CDP; OST on linuxlt as OST Test 3, harness build, own XDG_CONFIG_HOME, BROWSER=/bin/true, virtual mic ost_t424_mic, mic watcher running: nothing reached alsa_input):
- Clip in the posts list: Teams' video-placeholder 400 x 225, 2 px in and 2 above/below, in the reply's 80 px see-more box (no image-aware cut for a video); the clip message's leading empty line shows. Loop component: FluidEmbedCard across the text width, 372 tall, 8 under the text, Pin + the three message buttons.
- Meeting ended: the call service (s2spartnername concore_gvc) posts callStarted/callEnded. For OST's reply Meet Now it attached a ScheduledMeetingCreated to OST's in-thread "Meeting started" (meetup generation), and no callEnded ever came. Teams' createCallConfiguration: enableGroupCallMeetupGeneration = isChannelMeeting && isAdhoc && !messageId. OST sent true with the post as messageId. Fixed: false for a reply's Meet Now.
- Post view scheduled row (Teams, scheduled from its post view, then deleted): padding 8 18 (a reply 4 18 + 4 margin), #FAFAFA across the card, "Sending on Wednesday, Dec 2 at 8:00 AM" 12 #616161 after the name, Edit and ··· Delete; row 57.3 tall (content 0.7 lower than a reply's).
Live in OST:
- cards: posts list, post view and thread window draw the post's Loop components (Teams' and OST's) and the three clip replies (VideoClipCard with play and length; see more at 80 in the list).
- windows: a reply scheduled from the posts list shows in the post view, a thread window and the channel window ("Sending on ..."); with the main window moved to another channel, the thread window still shows it; edited from there (the draft kept its thread, SC edited text updated); cancelled (SC after []).
- meetnow: OST's reply Meet Now (joined muted, camera off) ended with End meeting; the post's thread got callEnded (31 s) and Teams' post view shows "Meeting ended: 31s"; OST's post view shows it too.
Cleanup: OST's scheduled replies cancelled by the harness (SC after []), Teams' scheduled reply deleted (··· Delete), the meeting ended.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
TASK-0424, follow-ups to TASK-0420 (#140). The posts list now draws a reply's Loop component and video clip. Ending a reply's Meet Now from OST now leaves Teams' "Meeting ended" row in the thread. A scheduled reply now waits at the end of its thread, with Edit and Delete, in the post view, thread windows and the channel pop-out. All three match Teams desktop 26304.

## Cause
- **Loop and clip cards:** the posts list and the post view draw replies with `PostBody`. It drew text, pictures, Loop links, quotes and code, but not a clip in the message (`flow` video) or a Loop component (a `fluidEmbedCard` card). So only the reply's text showed.
- **Meeting ended:** the call service posts both "Meeting started" and "Meeting ended" (`s2spartnername` `concore_gvc`). For a reply's Meet Now, OST asked it to generate a meeting post (`enableGroupCallMeetupGeneration: true`) while also naming the post as `groupChat.messageId`. The service then keyed a new meeting by OST's own in-thread "Meeting started" message (it carried a `ScheduledMeetingCreated`), and no `callEnded` was ever posted. Teams' `createCallConfiguration` asks for meetup generation only for an ad hoc channel meeting that has no messageId.
- **Scheduled replies in windows:** `scheduledJson` only holds the open chat's scheduled messages. The post view didn't read it, and thread windows and channel pop-outs (often for a channel that isn't the open one) had no list. `editScheduled` only kept a draft's own conversation when it was in the open chat.

## Fix
- **PostBody:** a clip in the message is drawn with the chat's `VideoClipCard` (400 wide at most, 2 px around it), where it was written. A Loop component is drawn with `LoopCard` (embed: Pin for everyone plus the three message buttons) across the text's width, 372 tall and 8 under the text. A Loop component on its own shows only its card. Cards aren't cut by "see more" (existing rule). A clip is cut at the reply's 80 px with "see more", as in Teams.
- **Reply Meet Now:** `channel_meeting_options` sets `enableGroupCallMeetupGeneration` false when the meeting is keyed by a post. A unit test covers it.
- **Backend:** a new `windowScheduledJson` holds your scheduled drafts in the channels that thread windows and channel pop-outs show. It loads when such a window opens and with every scheduled-list refresh (schedule, edit, cancel). `load_scheduled` still fetches while windows are open, even with no chat shown. `editScheduled` finds the draft in either list and keeps its own conversation (`in_conversation`, with a unit test).
- **PostThread** (post view and thread windows): your scheduled replies are added at the end of the replies. Each shows "Sending on {day} at {time}" on #FAFAFA across the card. The row is 0.7 lower and 1.3 taller than a reply, as Teams pads it 8 18 instead of 4 18 plus a 4 margin. The card's last row keeps the rounded bottom. There's no day divider and no grouping. Edit keeps the time and saves with `editScheduled`, and ··· Delete cancels the draft.
- **ChannelWindow:** passes its channel's scheduled replies to its posts list. That list already draws them, with Edit and Delete.
- **Harness:** `--reply-extras-test=cards|windows`.
- **Docs:** the help page notes where scheduled replies show, "Meeting ended", and that Loop and clip cards show in the channel.

## Live checks
Teams side: Teams desktop 26304 on winpc as ost-test1, read over CDP. OST side: linuxlt as OST Test 3, this branch's harness build, its own XDG_CONFIG_HOME, `BROWSER=/bin/true` and the virtual mic `ost_t424_mic`. A mic watcher ran throughout, and `pactl list source-outputs` showed OST recording only from `ost_t424_mic`, never `alsa_input.*`. No clip was recorded: the clip cards are TASK-0420's existing clips (test camera pattern).

| Item | Teams | OST |
|---|---|---|
| Clip reply, posts list | `video-placeholder` 400 × 225, 2 in and 22 down (after the message's empty first line), cut at 80 with "see more" | the same: empty line, card, cut at 80, "see more" (`replyx-cards-list`) |
| Clip reply, post view or thread window | full card with play and length | full `VideoClipCard` with play and length |
| Loop component | FluidEmbedCard across the text width, 372 tall, 8 under the text, Pin + 3 buttons | the same (Teams' and OST's Loop replies, `replyx-cards-postview-1`) |
| Reply Meet Now, ended with End meeting | callStarted in the thread, then callEnded "Meeting ended: 2m 22s" | before: no callEnded. Now: callStarted, then callEnded (31 s) in the post's thread, and Teams' post view shows "2:20 PM Meeting ended: 31s" |
| Scheduled reply, post view | row padded 8 18, #FAFAFA, 57.3 tall, name, then "Sending on Wednesday, Dec 2 at 8:00 AM" (12, #616161), Edit and ··· Delete | the same row (`replyx-win-postview`) |
| Scheduled reply, thread window and channel window | (as in the posts list) | shown at the end of the thread in both (`WIN` log, `replyx-win-thread`, `replyx-win-channel`) |
| Edit from a thread window while the main window shows another channel | — | the draft kept its thread (`SC edited`, conversation `…;messageid=1796141107275`), and the new text shows in the window |
| Delete | DELETE drafts/{id} | cancelled (`SC after []`), gone from the window |

Cleanup: both of OST's scheduled replies were cancelled by the harness (`SC after []`). Teams' scheduled reply, made to measure the post view, was deleted with ··· Delete. The OST meeting was ended with End meeting. Teams on winpc was left on OST test channel.

## Not verified
- The thread-window (narrow, 588 wide) scheduled row wasn't measured in Teams. It uses the post view's padding.
- Scheduled delivery at the scheduled time wasn't seen, as every test schedule was cancelled.
- The post view still folds a reply meeting's "Meeting started" rows into the post, as before. Teams lists them in the thread. That's outside this task.
<!-- SECTION:FINAL_SUMMARY:END -->
