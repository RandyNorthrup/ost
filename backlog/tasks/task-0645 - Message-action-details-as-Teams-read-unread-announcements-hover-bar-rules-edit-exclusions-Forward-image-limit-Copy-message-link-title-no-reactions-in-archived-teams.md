---
id: TASK-0645
title: >-
  Message action details as Teams: read/unread announcements, hover bar rules,
  edit exclusions, Forward image limit, Copy message link title, no reactions in
  archived teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T02:54:00Z'
updated_date: '2026-12-10T00:45:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §11, §13, §14; docs/spec/message-actions.md; docs/spec/chat-list-and-header.md §5.4):
- Mark as read / Mark as unread on a chat announce "Chat marked as read" / "Chat marked as unread"; Mark as unread on a message announces "Message marked as unread".
- The hover bar shows only for a member, on a Delivered message, not pending or mid-move, with no other popover open; it closes on scroll and has a 1500 ms safe zone.
- Edit is offered on your own messages only, and not on Urgent, audio, Loop or deeplink messages (not just ignored on click).
- Forward is disabled for a message with more than maxForwardMessageImageCount (5) images.
- Copy link has the title/tooltip "Copy message link".
- canReact is false in archived teams: no reacting there.

Gap items: docs/parity/gaps-chat-messages.md §A9 Mark as read / Mark as unread, §D1 Visibility rules, §D3 Edit rules, Forward, Copy link, Mark as unread, §D4 Limits (all partial after the 2026-12-08 recheck).

Built so far: the hover bar, ··· and right-click menus (TASK-0043, desktop/qml/MessageHost.qml, HoverBar.qml); hover bar shown unless row/deleted/pending/failed/editing/selecting (Conversation.qml:4390-4391); Edit on own messages, Urgent ignored on click (MessageHost.qml:93, 248, 295); Forward (TASK-0373); Copy link (MessageHost.qml:254); Mark read/unread on chats and messages (TASK-0045, TASK-0485, src/api/msgactions.rs:519); the 20-reaction limit and 413 message (MessageHost.qml:139-141).

Priority from the gap list: P1. Created by the 2026-12-08 recheck of the parity audit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Mark as read / unread on chats and Mark as unread on messages make Teams' screen-reader announcements
- [x] #2 The hover bar follows Teams' visibility rules, including membership and the 1500 ms safe zone
- [x] #3 Edit isn't offered on Urgent, audio, Loop or deeplink messages
- [x] #4 Forward is disabled above 5 images with Teams' reason
- [x] #5 Copy link carries Teams' Copy message link title
- [x] #6 Messages in an archived team can't be reacted to
- [x] #7 Checked side by side with Teams desktop
- [x] #8 More actions ▸ lists the installed apps' message actions, as Teams
- [x] #9 Translation ▸ has Turn on auto-translation, Never translate {language} and Settings, each working as Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' message actions code (633231, 827430, 318259, the forward item, simpleCollab labels) from Teams desktop's cached bundles
2. Announcements, hover bar safe zone and membership, Edit exclusions, Forward limit, Copy message link, archived teams
3. More actions' app actions and the Translation submenu
4. Check OST live on testpc1 against Teams desktop (UIA); correct the spec
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research: Teams 26304/26334 bundles (Teams desktop's cache on testpc1, linuxlt in its quiet window): 633231 `T` (Edit), 090ad616 forward item (maxImageCountReached, forward_message_action_disabled_tooltip), 827430 `L` (Translation submenu and handlers), 318259 (hover bar safe zone), simpleCollab ChatMarkedAs(Un)readLabel.
- Teams desktop on testpc1 (UIA, ost-test1, OST perf chat 18): the message menu's names (Copy message link, Delete this message, Read by 2 of 2, Translation, More actions); More actions: Immersive Reader, Create a Polly, Create Planner task, Create workflows; Translation: Translate, Settings, Give feedback (English message).
- Give feedback: not applicable. Teams sends submitTranslationFeedback, resolved in its feedback chunk (66) beside submitSurvey, uploadLogsForSessionToOds and sendSmartRepliesOCVFeedback: Microsoft's OCV feedback service.
- Membership: OST lists only chats you're in; the hover bar now also hides when the loaded roster doesn't hold you.
- OST live (testpc1 WSL, test3, OST perf chat 18 and the 1:1 with OST Test 2): the right-click menu of your own message lists Reply with quote, Edit, Forward, Copy link (named "Copy message link"), Save this message, Remind me, Delete (named "Delete this message"), Pin for everyone | Mark as unread, Share to Outlook, Translation | More actions; More actions ▸ Immersive Reader, Create Planner task (Planner), Create new action (Power Automate Actions), test3's apps; Translation ▸ Translate | Settings for an English message, as Teams desktop (less Give feedback); Edit offered on your own message, not on someone else's; you're on the roster of both chats, so the hover bar shows.
- Fixed on the way: apps send their command type as "Action"; the filter now ignores case.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
### Cause
OST announced nothing for Mark as read / unread, offered Edit on every own message (Urgent only ignored on click), never limited Forward by pictures, named Copy link "Copy link", let you react in archived teams, had no hover-bar safe zone or membership check, listed no app actions under More actions, and its Translation submenu held only Translate / See original.

### Fix (Teams 26304 / desktop 26334, read from its bundles and checked on Teams desktop)
- **Announcements**: "Chat marked as read" / "Chat marked as unread" (chat list, header), "Channel marked as read" / "… unread", "Message marked as unread" (simpleCollab labels, messaging k2g4wb4oj).
- **Hover bar**: Fluent's 1500 ms safe zone (leaving a message towards its bar keeps it, the message above's bar down); no bar in a chat whose roster doesn't hold you (isUserMember).
- **Edit** only where Teams offers it (633231 `T`): your own message, not Urgent, deleted, a voice message, a Loop component or one with app deep links (`no_edit`, unit test), nor a send going or failed; hover bar, menus and E alike.
- **Forward** disabled above 5 pictures (maxForwardMessageImageCount) with Teams' reason as its title; a menu row's title shows on a disabled row too.
- **Copy link** is named "Copy message link" (and Delete "Delete this message"), as Teams desktop's menu items are; the title also shows as the tooltip.
- **Archived teams**: Teams' canReact is false: no quick reactions, no More reactions, the pills don't toggle.
- **More actions ▸**: after Teams' own items, your installed apps' message actions (message-extension action commands with context "message"), with the app's icon; picking one sends fetchTask / submitAction with commandContext "message" and the message as messagePayload (unit test).
- **Translation ▸** (827430 `L`): Translate / See original; Turn on auto-translation (sets Auto-translate all messages, translates it); a divider; Never translate {language} (back to the original, the language joins those you never translate); Settings (General ▸ Translation). The message's language comes from its languageStamp (unit test).
- Spec: the Translation submenu's live items and handlers, More actions' app actions.

### Checked against Teams desktop (testpc1, UIA, ost-test1)
- The message menu's items and names ("Copy message link", "Delete this message", Read by 2 of 2, Translation, More actions); More actions ▸ Immersive Reader, Create a Polly, Create Planner task, Create workflows; Translation ▸ Translate, Settings, Give feedback.

### Not applicable
- Translation ▸ Give feedback: Teams' dialog sends `submitTranslationFeedback` (surveyId, rating, feedbackType, languages, extendedManifestData), resolved in Teams' resolver chunk 66 beside `submitSurvey`, `uploadLogsForSessionToOds` and `sendSmartRepliesOCVFeedback`: Microsoft's own feedback service (OCV), which OST can't honestly send to. Not shown.
<!-- SECTION:FINAL_SUMMARY:END -->
