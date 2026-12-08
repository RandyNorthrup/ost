---
id: TASK-0595
title: >-
  QML calls backend.toast() and backend.copyToClipboard(), which Backend doesn't
  expose
status: To Do
assignee: []
created_date: '2026-12-08T18:25:00Z'
labels:
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
21 QML call sites call `backend.toast(text, intent)` (EditTeamDialog, CreateTeamDialog, DiscoverView, ManageChannel, ChannelModeration, ChatList, TeamSettingsView, PendingRequestsView, TeamAppsView, TeamMenu, MembersView, TeamPictureDialog, CreateTeamPage, TagsView, SettingsView) and MeetingRecapsView calls `backend.copyToClipboard(...)`, but neither is an invokable on the Backend QObject on main e6cb2c8d (`toast` is a Rust-only helper; there is no copy_to_clipboard). Each call throws a TypeError in QML, so those error/success toasts never show and Copy link in the meeting recap does nothing. Found by TASK-0589's check that every `backend.X` in QML resolves to a member.

Built so far: QML shows toasts elsewhere by setting `backend.toastJson`; clipboard copies elsewhere go through existing invokables (check which before choosing).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every QML toast call shows the toast Teams shows (through toastJson or an invokable)
- [ ] #2 Meeting recap file menu's Copy link copies the link
- [ ] #3 A CI test fails when QML calls a backend member that the QObjects don't expose
<!-- AC:END -->
