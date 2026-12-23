---
id: TASK-1035
title: >-
  A half-written reply in Activity or a channel's post view stays as its post's
  draft
status: To Do
assignee: []
created_date: '2026-12-23T16:58:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the views that keep one reply box for the next post (Activity, Followed threads, a channel's post view), everything typed, attached or recorded for a post is emptied when another post opens (0.6.4, TASK-1014: emptyReply); only a reply that couldn't be sent is kept, as its post's draft. Measure first what Teams desktop does with a half-written reply there: in Activity, in Followed threads and in a channel's post view, type a reply (with a quote, Important and a time if the box offers them), open another post, come back. If Teams keeps it as that post's draft, OST should too: the reply keys ({channel};messageid={post}) and takeKept already exist, so resetCompose would save the box under the last post's key before emptying it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop's behaviour recorded for Activity, Followed threads and a channel's post view (text, quote, Important, time, files, clip)
- [ ] #2 Where Teams keeps it, OST keeps the reply as its post's draft and gives it back on return, with its options
- [ ] #3 Where Teams doesn't, OST matches and the task says so
- [ ] #4 Tests and red drills for each view changed
<!-- AC:END -->
