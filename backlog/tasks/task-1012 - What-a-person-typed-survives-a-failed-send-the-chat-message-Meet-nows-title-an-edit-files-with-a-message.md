---
id: TASK-1012
title: >-
  What a person typed survives a failed send: the /chat message, Meet now's
  title, an edit, files with a message
status: In Progress
assignee:
  - '@claude-coverage'
created_date: '2026-12-22T23:24:00Z'
labels:
  - messaging
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A few things a person types were dropped when the request carrying them failed: a throttled chat service (its gate holds every call for up to the service's Retry-After), no network, any error. Found by the closed-gate audit on 2026-12-22, present in 0.6.2.

- The title bar's "/chat <person>" message: the box was cleared and closed, and a failed send was only logged; nothing told the person and the text was gone.
- Meet now's title: set once the meeting connects; a failure was only logged, so the meeting ran untitled without a word.
- Editing a message: the edit box closed at once and the edited text was gone if the edit failed; only a generic error line said anything.
- Files with a message: the compose box and the file list were cleared at once; a failed send left no failed message and no retry, only a generic error line.

Fixed for 0.6.3, each in its own commit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A /chat message that fails is kept as an unsent message the person is told about and can retry, through the same path as the profile card's quick message, the size refusal included; /chat still doesn't open the chat
- [ ] #2 When Meet now's title isn't saved the person is told the meeting started without it, with the title they typed in the notice
- [ ] #3 A failed edit brings the edited text back: the edit box reopens with it in an open chat, or it's kept as that message's edit draft until the person returns; never dropped, never in another chat
- [ ] #4 Files with a message that fail to send go back with their text and quote into that chat's compose box or draft, next to anything typed since
- [ ] #5 Each fix has a test that fails without it, with the service answering 429 and with no network
<!-- AC:END -->
