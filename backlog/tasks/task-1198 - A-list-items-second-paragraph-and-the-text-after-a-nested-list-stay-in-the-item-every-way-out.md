---
id: TASK-1198
title: >-
  A list item's second paragraph and the text after a nested list stay in the
  item every way out
status: To Do
assignee: []
created_date: '2026-12-26T07:17:00Z'
labels:
  - compose
  - parity
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1171 makes nested lists leave the compose box as Teams writes them. Two shapes still come out as Qt splits them, on main as with TASK-1171 (probe at b1bcb50f9 and on main 11a397d62, rich_text's edit/send/draft and a second edit):
- A list item with two paragraphs, as Teams' editor can send it: in <ul><li><p>a</p><p>b</p></li><li>c</li></ul>; out (edit, send, draft) <ul><li>a</li></ul><p style="margin-left:40px">b</p><ul><li>c</li></ul>; a second edit drops the margin: <ul><li>a</li></ul><p>b</p><ul><li>c</li></ul>.
- Text after a nested list in the same item: in <ul><li>a<ul><li>b</li></ul>tail</li><li>c</li></ul>; out <ul><li>a<ul><li>b</li></ul></li></ul><p style="margin-left:40px">tail</p><ul><li>c</li></ul> (main also flattens the nested list: <ul><li>a</li></ul><ul><li>b</li></ul>...); a second edit drops the margin. The same with <ol>.
First find out what Teams itself does with both (its editor and its sent HTML), then make OST's box keep them as Teams does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' own result for both shapes is read and written in this task's notes (its editor, its sent HTML) before anything is built
- [ ] #2 Red cases first: both shapes, <ul> and <ol>, through the edit, the send, the draft and a second edit, each as Teams has it; red on main
- [ ] #3 A list item with two paragraphs leaves the box as one item holding both, every way out
- [ ] #4 Text after a nested list stays in its item after the nested list, every way out, the list not split
- [ ] #5 A second edit gives the same HTML as the first
<!-- AC:END -->
