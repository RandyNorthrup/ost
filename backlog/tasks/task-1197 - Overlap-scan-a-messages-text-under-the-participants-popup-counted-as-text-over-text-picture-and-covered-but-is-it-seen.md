---
id: TASK-1197
title: >-
  Overlap scan: a message's text under the participants popup counted as text
  over text, picture and covered, but is it seen
status: To Do
assignee:
  - '@test-infra-agent'
created_date: '2026-12-26T07:00:00Z'
labels:
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the translucency sweep's chat-pop-participants scene (and hoverbar, msgmenu, reactions: text over picture 2 each), main's and the branch's scripts both report, on test3's one-on-one with ost-test2 (TASK-1136's ti1136full, 2026-12-26, light and dark):
- text over text: QQuickTextEdit '<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4…' in Conversation at 436,167.8 602.7x80, under QQuickText 'People (2)' at 1016.4,166.7 55.2x16 (the participants popup's header);
- text over picture: the same TextEdit under the popup's two avatars (QQuickImage at 1019.4,193.7 and 1019.4,241.7, 32x32);
- text covered: the same TextEdit under the popup's FluentSurface at 1000.7,149 251.3x150.4.
The TextEdit is a message body shown as rich text; the overlap is only in its item box's right end (x 1000 to 1038), so its ink may not reach the popup at all, or a clip may hide it. The sweep's per-scan JSON is kept in ~/.cache/ost-agents/testinfra/pt2/qmlc/sw/ti1136full/out/ (no PNGs). A finding nobody can see is a false alarm in every sweep that shows this chat.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Decided from a screenshot of that very scan (the scene run again with its PNG kept) whether a person sees message text under the participants popup there
- [ ] #2 If not: what makes the scan count it (an item box wider than its ink, or clipping by an ancestor) is subtracted, with a red drill that brings the finding back
- [ ] #3 If so: it goes to the scene's owner as a real finding, with the screenshot
<!-- AC:END -->
