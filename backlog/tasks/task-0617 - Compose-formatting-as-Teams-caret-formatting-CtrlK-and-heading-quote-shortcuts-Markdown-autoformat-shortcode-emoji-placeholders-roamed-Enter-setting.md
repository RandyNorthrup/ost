---
id: TASK-0617
title: >-
  Compose formatting as Teams: caret formatting, Ctrl+K and heading/quote
  shortcuts, Markdown autoformat, :shortcode emoji, placeholders, roamed Enter
  setting
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T03:42:00Z'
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
- [ ] #1 Caret formatting and toggles behave as Teams with no selection
- [ ] #2 Ctrl+K, Ctrl+Alt+4 and Ctrl+Alt+1/2/3/P work as Teams
- [ ] #3 Typing Teams' Markdown patterns formats live as Teams does
- [ ] #4 Typing : with letters offers Teams' emoji suggestions
- [ ] #5 Placeholders match Teams in 1:1, group, bot and private chats (checked live)
- [ ] #6 Make this collaborative turns a code block into a Loop component
- [ ] #7 The Enter setting roams through Teams' compose user settings both ways
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the "(Ctrl+Shift+X)" suffix on Show/Hide Formatting options (ComposeBox.qml:2153)
- [ ] #9 The @ picker marks you "(You)" and external people "(External)" as Teams
<!-- AC:END -->
