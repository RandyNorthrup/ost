---
id: TASK-0417
title: >-
  Channel posts list: Reply in thread opens Teams' reply compose (@ picker,
  formatting, attach) as Teams
status: Done
assignee:
  - '@t417'
created_date: '2026-12-01T10:19:00Z'
updated_date: '2026-12-01T14:20:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0413 (2026-12-01, Teams desktop 26304 on winpc). In a posts channel's list (L1), Teams' "Reply in thread" under a post opens its simplified compose in place: the editor with Format, Emoji, Attach, Loop, Copilot, + and Send, "Shift+Enter starts a new line." under it, and the @ picker (people, team, channels, tags, Add agent, Share contact). OST's ChannelPosts shows a plain TextArea with a send button there (replyInput), so @ opens no picker and there is no formatting or attaching in L1. Built so far: a plain reply box that sends text and a bot's suggested-action mention (ChannelPosts replyInput, onPendingSuggestionChanged); the channel's people for @ (TASK-0413, ComposeBox.mentionChannel).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Reply in thread in a posts channel's list opens a compose matching Teams desktop's (toolbar, hint line, size and position), checked side by side
- [x] #2 Typing @ in it suggests what Teams' does (the channel's people, team, channels, tags)
- [x] #3 Sending from it posts the reply in that post's thread, with formatting and attachments
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26304 L1 Reply in thread on winpc over CDP in a channel pop-out (geometry, toolbar, @ picker, formatting, Esc, Discard, click beside, send).
2. ChannelPosts: replace the plain TextArea with ComposeBox per post (several open at once, kept outside the list delegates so drafts survive message updates), channel @ props as PostThread, Attach (CloudAttach + upload), emoji, settings link, Esc/Discard/click-beside/send rules, bot suggestion and harness hooks.
3. Backend: send_thread_files_html so files go with the formatted text and mentions.
4. Harness --reply-compose-test; live side by side with Teams; send a formatted reply with mention + file (OST TEST 417).
5. Follow-up task for the + menu items and Loop components Teams also offers in a reply.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams 26304 on winpc, ost-test1, CDP on a channel pop-out of OST Test Team > OST test channel 2 at 1200x680, 2026-12-01): Reply in thread (quick-reply-placeholder-reply) opens the simplified compose in place, focused: the row padding 6 18 0 under a 0.67 line; the box 48 in, 844 wide (card 910; 850 with the formatting bar), 45.3 tall single-line, radius 6, a 0.67 #E0E0E0 border and the 2 px brand line when focused; editor padding 10 16 8 12, 14/20; the side tools Format, Emoji GIFs and Stickers, Attach files, Write with Copilot, Loop components, Actions and apps, then Send; an 18 px hint row under it (Shift+Enter starts a new line. once typed in, 17 from the box's end); your 20 px picture 18 in, centred on the box (the row ends with the card: 70 for a one-line box).
- @: OST Test 2, OST Test 3 (mails), Add agent to the channel, Share someone's contact info; @OST adds the team, its channels and OST test tag (as the channel compose).
- Format opens the bar in place (box 850 wide, editor 104 tall, the tools at the bottom, Discard at the bar's end; hint Enter starts a new line.). Discard asks (Discard draft) and closes the box.
- Esc: closes the @ picker first; then an empty box closes (focus to the post); a box with a draft stays open and the post gets the focus. A click beside the posts (nothing focusable) closes the focused empty box; a click on a post or into another reply box doesn't. Several boxes can be open at once, each keeping its draft.
- Send (Enter): the reply posts in the thread and the box closes, the post's Reply in thread focused (OST TEST 417 Teams reference reply).
- + (Actions and apps) in a reply: Schedule message, Set delivery options, Record video clip, Meet Now, then apps — OST's reply boxes (L1 here, the post view) don't send those or a Loop component yet: follow-up.

- Cause: ChannelPosts drew its own plain TextArea (replyInput) for Reply in thread: no @ picker, formatting, attach or emoji, one box at a time, and its text was lost whenever the messages changed (the list makes its cards again).
- Fix: each open post gets a ComposeBox (replyBoxComponent) made in ChannelPosts and kept in replyBoxes while open; the card shows it in place (48 in, 18 from the end, 12 with the formatting bar; the picture centred on the box) so drafts, files and focus outlast card rebuilds. Channel @ props as the post view (people of the roster, team, channel, tags, Add agent), Attach (CloudAttach + Upload from this device), emoji, the hint's settings link, a bot suggestion's mention. Esc empty closes / with a draft leaves it open and focuses the post; Discard closes; a click beside the posts closes the focused empty one; send closes it. The focused box scrolls into view as it opens or grows. backend.sendThreadFilesHtml sends files with the formatted text and mentions.
- Live (testpc2 WSL, OST as OST Test 3, --reply-compose-test, OST Test Team > OST test channel 2, side by side with Teams on winpc): row 69.97 (Teams 70), box x 48 / width card-66 (card-60 with formatting; Teams 844/850 of 910), box 45.3 tall, picture centred on the box (both); tools Format, Emoji, Attach, +, Send; @ OST Test 1, OST Test 2, Add agent, Share; @OST adds OST Test Team, the channel, OST test tag; two boxes open at once with a draft kept; Esc, Discard, click beside as Teams. Sent "OST TEST 417 L1 reply from OST to @OST Test 2" (bold, italic, mention) with OST-TEST-417.txt: Teams on winpc shows it in the thread with the formatting, the mention and the file card.
- Differences left: no Loop components button (OST's thread replies can't send one yet) and the + menu's Schedule message, Set delivery options, Record video clip, Meet Now: a follow-up task. Write with Copilot shows only for an account with Copilot (OST Test 3 has none). The formatting state is 191.7 tall (Teams 193.3), ComposeBox's own measure. @ lists only the current channel of the team (the team's other channels: TASK-0416). Files from this device go to your OneDrive, and the posts list draws no file card: a follow-up task.

- Codex review (PR #135): the reply box now sends its link preview or app card, its pasted pictures and captioned stickers (uploaded to the media store first: upload_compose_pictures, shared with send_rich_media) and keeps inline pictures beside files (sendThreadFilesHtml takes the media); the fun picker's GIFs and stickers go into it (MessageHost acceptsMedia); its Actions and apps run through the conversation's app panel and the app's card returns to that box (Conversation.appBox); Get more apps and app details from the channel window too; the channel window passes its channel name. Live: a reply with a pasted picture, and one with a picture and a file, show both in Teams on winpc.

- Codex review, second pass: a reply keeps the link preview and app card it was sent with while its pictures upload (ThreadReply snapshot); an app card alone can be sent and counts as a draft for Esc and the click beside the posts; a quoted message goes with files too (FilesText quote). Compiled on testpc2; not run live.

- Codex review, third pass: the reply box's link previews follow Optional connected experiences and the messaging policy, as the channel's own box.

- Codex review, fourth pass: the focused reply box scrolls itself into view (its bottom, else its top), not its whole post, which can be taller than the list. Live: the formatting bar on a 507 px post keeps the box and Send in view.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Reply in thread in a posts channel's list opens Teams' reply compose in place, as Teams desktop 26304 does.

Changes:
- ChannelPosts: the plain reply TextArea is replaced by ComposeBox, one per open post (several at once). The boxes live in ChannelPosts (replyBoxes) and are shown in their card, so a draft, its files and the focus survive the list rebuilding its cards on every message change, and a switch of channel. Geometry as measured on winpc (row padding 6 18 0, box 48 in and 18 from the end, 12 with the formatting bar, picture centred on the box).
- The box: Format and the formatting bar, Emoji, Attach (Teams' popover: suggestions from the thread, cloud files, Browse Teams and Channels, Upload from this device), Write with Copilot (with a licence), Actions and apps, Send, the Shift+Enter hint; @ with the channel's people, the team, the channel, tags, Add agent to the channel (opens the agent store in the main window and the channel window), Share contact info.
- Behaviour as Teams: Esc in an empty box closes it, with a draft it keeps it and focuses the post; Discard asks and closes; a click beside the posts closes the focused empty box; sending closes it; the focused box scrolls into view as it opens or grows. A bot's suggested action still opens the post's reply with its mention.
- Backend: sendThreadFilesHtml sends files with the formatted text and mentions to a post's thread.
- Harness --reply-compose-test [--reply-send --reply-file=]; help page updated.

Tests: live on testpc2 (OST Test 3) side by side with Teams on winpc (ost-test1, CDP on a channel pop-out); a formatted reply with a mention and a file (OST TEST 417) shows in Teams with all three.
Not matched here (follow-up tasks): the Loop components button and the + menu's Schedule message, Set delivery options, Record video clip and Meet Now in a reply; channel files going to the channel's folder and file cards in the posts list.
<!-- SECTION:FINAL_SUMMARY:END -->
