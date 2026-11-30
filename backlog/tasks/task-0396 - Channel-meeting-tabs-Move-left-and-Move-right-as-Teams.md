---
id: TASK-0396
title: 'Channel meeting tabs: Move left and Move right as Teams'
status: To Do
assignee: []
created_date: '2026-11-30T01:29:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-0395. On a channel meeting's page, Teams' chevron menu on the open added (app) tab has Move left and Move right (off when last), placing the tab among the meeting's own tabs (on "Design review", Move left put the SharePoint tab "Home" before Meeting Whiteboard; Move right put it back). OST's added tabs live on the meeting's channel post (api::tab_add::meeting_post) and its menus leave Move out (chat_tabs filters moveLeft/moveRight for a post home). Built so far: the chevron menu (Reload tab, Open in browser, Rename, Settings, About this tab, Remove) and the overflow submenu as Teams (TASK-0395). Research first how Teams stores the order (the post's tab property kept order 110000 after Move left then Move right) and how it orders the built-in meeting tabs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Move left and Move right show on the open added tab's chevron menu as Teams (Move right off when last) and move it among the meeting's tabs as Teams does, stored as Teams stores it
<!-- AC:END -->
