---
id: TASK-0617
title: >-
  Compose formatting as Teams: caret formatting, Ctrl+K and heading/quote
  shortcuts, Markdown autoformat, :shortcode emoji, placeholders, roamed Enter
  setting
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T14:44:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §15-§20; docs/parity/chat.md §10-§13):
- Ctrl+B/I/U with no selection set the style for the next typed text; pressing again removes it.
- Shortcuts: Ctrl+K insert link, Ctrl+Alt+4 quote, Ctrl+Alt+1/2/3 headings, Ctrl+Alt+P paragraph.
- Live Markdown autoformat: *bold*, _italic_, `code`, ``` code block, # heading, > quote, 1. and - lists.
- :shortcode emoji autocomplete.
- Placeholders, first match wins: Copilot chat; Reply in thread; "Type a message" (bot); "Type a message to this group." / "Type a message to {{name}}." (private chats); else "Type a message" (check the live client first).
- "Make this collaborative" on a code block (a Loop component).
- The Enter setting roams as composeUserSettings.enterKeyBehavior.

Gap items: docs/parity/gaps-chat-messages.md §E1 (2), §E2 (3), §E3 (1), §E5 (1).

Built so far: the full formatting bar and overflow (FormatBar.qml), Ctrl+Shift+X/C/B and the Slack set (ComposeBox.qml:2012-2025), structured rich text (desktop/src/richtext.cpp, formats apply to the selection or the word at the cursor), AutoLink, the Enter setting (local enterKey), Loop paragraph (TASK-0085).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Caret formatting and toggles behave as Teams with no selection
- [x] #2 Ctrl+K, Ctrl+Alt+4 and Ctrl+Alt+1/2/3/P work as Teams
- [x] #3 Typing Teams' Markdown patterns formats live as Teams does
- [x] #4 Typing : with letters offers Teams' emoji suggestions
- [x] #5 Placeholders match Teams in 1:1, group, bot and private chats (checked live)
- [x] #6 Make this collaborative turns a code block into a Loop component
- [x] #7 The Enter setting roams through Teams' compose user settings both ways
- [x] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the "(Ctrl+Shift+X)" suffix on Show/Hide Formatting options (ComposeBox.qml:2153)
- [x] #9 The @ picker marks you "(You)" and external people "(External)" as Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Caret/word formatting and shortcuts in RichText + ComposeBox.
2. Markdown autoformat (richtext.cpp autoformat, one undo step).
3. : emoji suggestions with Teams' search ranking (Catalog::shortcode_search).
4. Make this collaborative via Teams' collaborativeCode blueprint and ComponentEditable.appendContent.
5. Enter setting roamed via composeUserSettings.
6. Recheck ACs: format button suffix, @ picker (You)/(External).
7. Harness tests and live checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured on Teams web 26110100726 as OST Test 3 (CDP), checked against Teams desktop on testpc2 (OST Test 2) side by side: the `:smi` list order, the "/" list, the details pane.
- Caret formatting (word rule), Ctrl+K placement, Ctrl+Alt+1/2/3/4/P, Markdown autoformat (every pattern, one-step undo) in richtext.cpp `autoformat`; unit test `rich_text::markdown_autoformat`.
- `:` emoji: Teams' emoji search worker (module 127739) ported to `Catalog::shortcode_search`; recent = this device's inserted emoticons (Teams' getStoredRecentItems), not recentReactions. Live OST list matches Teams' order.
- Text emoticons convert as typed words; closing colon converts an exact name.
- Make this collaborative: Teams' `collaborativeCode` blueprint, code appended with ComponentEditable.createComponentRange/appendContent (module 902724); the code block leaves the box only once Loop has it. Live: LOOPHOST codeInserted appendContent, file discarded after.
- Enter setting roams as composeUserSettings.enterKeyBehavior (Teams' PUT captured).
- Placeholders: "Type a message" in self/1:1/group (the "…to this group." strings are SMS-only).
- An emptied box resets to a plain paragraph (rich op "reset"), as CKEditor does: a heading or quote no longer carries into the next message.
- Harness: --compose-format-test (all COMPOSE-FMT cases pass live on testpc1 WSL), --collab-code-test.

- AC5 bot: Teams web with the Polls bot (notification-only) shows the disabled box "You cannot send messages to this bot"; OST reads isNotificationOnly from the app catalog and shows the same box (ComposeBox.blockedText). Bots that take messages keep "Type a message".
- AC8: "Show/Hide Formatting options (Ctrl+Shift+X)"; Send reads "Send (Ctrl+Enter)" as Teams web.
- AC9: Teams' people-picker postfix rules (shouldAddExternalTag) for " (External)", and " (You)"; Teams web never lists you in a group chat's or channel's @ (checked).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Compose formatting as Teams desktop (measured on Teams web 26110100726, checked side by side with Teams desktop on testpc2).

Changes:
- Caret/word formatting, Ctrl+K (placed as Teams), Ctrl+Alt+1/2/3/4/P; Markdown autoformat in richtext.cpp with one-step undo; an emptied box resets to a plain paragraph.
- `:` emoji suggestions ranked by Teams' emoji search worker (Catalog::shortcode_search; device-local recents), text emoticons.
- Make this collaborative: Teams' collaborativeCode blueprint, code appended via ComponentEditable; the block leaves only once Loop has it.
- Enter setting roams as composeUserSettings.enterKeyBehavior.
- Recheck: format button and Send carry their keys; @ picker postfixes (You)/(External); a notification-only bot's chat shows Teams' disabled box.

Tests: rich_text markdown_autoformat, emoticons ranking/text emoticons, preferences, chat external label; desktop JS tests; harness --compose-format-test and --collab-code-test live on testpc1 WSL (PR #354).
<!-- SECTION:FINAL_SUMMARY:END -->
