---
id: TASK-1097
title: Tab into the sign-in page or any web view comes out again and goes on in OST
status: To Do
assignee: []
created_date: '2026-12-24T12:13:00Z'
updated_date: '2026-12-24T12:25:00Z'
labels:
  - accessibility
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tab into the sign-in page, or any web view, must come out again after the page's last field and go on in OST. Seen on 2026-12-24 (GitHub run 51577411587; the whole window, offscreen, no account): from the title bar, Tab went to Collapse app bar, Back, Settings and more and Your profile, then four times onto the same QtWebEngine RenderWidgetHostViewQtDelegateItem. With no account that view is the sign-in page (Main.qml's sign-in LazyView, z 5, over everything below the status bar), so it was on screen. Four Tabs on one Qt item may only be the focus moving between the page's own fields, and on the runner Microsoft's page may not have loaded, so whether Tab is stuck there is not measured yet.

Tab follows the item tree, not what is on top: with a page lying over the window the title bar should still be reachable, and what is under the page should not be.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured without an account: about 30 Tabs from the title bar, logging the Qt item and the page document.activeElement, with whether Microsoft page loaded; and signed in on a box, the main window with no web view on top
- [ ] #2 Every WebEngineView in desktop/qml is listed with whether it is on screen and whether Tab gets into it and out again
- [ ] #3 A web view on screen (sign-in, an app tab) lets Tab out after the page last field and on into OST, and Shift+Tab out before its first, as Teams does
- [ ] #4 With a page lying over the window, the title bar stays reachable by Tab and what is under the page is not
- [ ] #5 The change that brought it is named if it was not like this in 0.6.0
- [ ] #6 A whole-window test (offscreen) presses Tab round the window and fails when the focus stays on the same Qt item and page element twice in a row; a red drill for it
<!-- AC:END -->
