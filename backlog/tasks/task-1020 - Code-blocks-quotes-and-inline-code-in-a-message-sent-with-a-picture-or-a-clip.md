---
id: TASK-1020
title: Code blocks, quotes and inline code in a message sent with a picture or a clip
status: To Do
assignee: []
created_date: '2026-12-23T04:55:00Z'
labels:
  - compose
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A message with picked or pasted pictures, or with a recorded clip, is sent from Qt's own HTML of the box (ComposeBox.editorHtml, input.getFormattedText; ComposeSend.plan's rich-with-media and clip paths), not RichText's export, which is what carries Teams' code block (CodeBlockEditor marker and <pre class=language-…>), quotes and inline code. They may be lost or changed on the wire. If so, the message is altered in every version: rate it high.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured: what goes over the wire and what Teams shows for a message with a code block, a quote and inline code sent together with a picture, and together with a clip
- [ ] #2 If anything is lost or changed, such a message goes as the box had it (as a message without pictures does), with a test on the sent HTML
<!-- AC:END -->
