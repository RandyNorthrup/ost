---
id: TASK-0595
title: >-
  QML calls backend.toast() and backend.copyToClipboard(), which Backend doesn't
  expose
status: Done
assignee:
  - '@claude'
created_date: '2026-12-08T18:25:00Z'
updated_date: '2026-12-08T20:53:00Z'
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
- [x] #1 Every QML toast call shows the toast Teams shows (through toastJson or an invokable)
- [x] #2 Meeting recap file menu's Copy link copies the link
- [x] #3 A CI test fails when QML calls a backend member that the QObjects don't expose
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. List every QML backend.X / <domain>Backend.X that the cxx-qt bridges don't expose (node check over the bridges).
2. Add a Backend invokable that shows the in-app toast (toastJson path) and point the 21 calls at it.
3. Recap file menu Copy link: copy through copyHtml (no second toast) and show "Link copied", as Teams.
4. CI: desktop/tests/qml_backend_members.test.mjs fails on any unresolved member (red drill on main: 22 findings).
5. Live: --recaps-home Copy link step on linuxlt; showToast call sites.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The 21 toast calls are error/success toasts whose strings earlier tasks took from Teams (server failures; not reproducible on demand in Teams). They now call Backend.showToast(text, intent), which sets toastJson like the backend's own toasts.
- Teams web as OST Test 3 (Meeting Recaps ▸ OST TEST 240 recap meeting ▸ 1 attached file ▸ More options for note ▸ Copy link): Teams opens OneDrive's share dialog (sharedialog.aspx), which makes the default link and copies it ("Link created/copied", "People in your organization with the link can edit"). OST now resolves the file's SharePoint item (card_item) and opens FileActions' copy link sheet, as a chat file card's Copy link does.
- desktop/tests/qml_backend_members.test.mjs reads each cxx-qt bridge's qproperties (and xChanged), qinvokables and qsignals with cxx-qt's camelCase and fails on any backend.X / <domain>Backend.X (and the harness k* aliases) QML uses that isn't one. On main it lists exactly the 22 calls; CI runs it with node --test desktop/tests/*.test.mjs.
- linuxlt, test3: --toast-check 0 failures (ChatList's failed notify-on handler shows "Something went wrong on our end. Please try again." as an error toast; a success toast); --recaps-test --recaps-home: Copy link state {open, copied: true, url: the file's org link, "People in Secure Coast Network Solutions with the link can edit"}.
- Seen, not changed: FileActions' sheet wraps its sentence under Settings with a long tenant name; Teams says "your organization" there in Teams web.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cause: 21 QML calls to backend.toast(...) and one to backend.copyToClipboard(...) named members Backend never exposed (toast is a Rust-only helper), so each threw a TypeError: those toasts never showed and the recap's Copy link did nothing.

Fix:
- Backend.showToast(text, intent) (qinvokable) sets toastJson as the backend's toasts do; the 21 calls use it.
- Meeting Recaps Home ▸ file ▸ Copy link does what Teams does: makes the file's default sharing link and copies it, in OST's "Link copied" sheet (FileActions).
- desktop/tests/qml_backend_members.test.mjs fails CI when QML uses a backend member that no bridge exposes (22 findings on main).
- Harness: --toast-check; --recaps-home logs the Copy link sheet.

Live: linuxlt, OST Test 3: --toast-check 0 failures; --recaps-home Copy link copied the org link.
<!-- SECTION:FINAL_SUMMARY:END -->
