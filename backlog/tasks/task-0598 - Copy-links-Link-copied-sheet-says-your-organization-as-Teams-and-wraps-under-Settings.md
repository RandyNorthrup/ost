---
id: TASK-0598
title: >-
  Copy link's Link copied sheet says your organization, as Teams, and wraps
  under Settings
status: Done
assignee:
  - '@link-copied'
created_date: '2026-12-08T22:58:00Z'
updated_date: '2026-12-08T23:51:00Z'
labels:
  - files
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Copy link's 'Link created' / 'Link copied' sheet (desktop/qml/FileActions.qml, copyLink; used by chat file cards, the Files app and the meeting recap's Copy link from #316 / TASK-0595) puts the tenant's name into its sentence ('People in <tenant> with the link can view'). The sentence is one unwrapped line, so a long tenant name runs under the sheet's Settings link. Teams desktop says 'your organization' there. Built so far: the sheet itself (TASK-0052, TASK-0129, TASK-0511) and the share dialog's linkSentence(), which already uses 'your organization' for its short form (OneDriveShare.qml).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each link scope's sentence on the sheet matches Teams desktop's wording (organization, specific people, people with existing access, and anyone where the tenant allows it)
- [x] #2 Long sentences wrap as Teams wraps them and never run under or overlap Settings
- [x] #3 Checked live on linuxlt next to Teams desktop on a Windows 11 test PC, with screenshots
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read FileActions.qml's copyLink sheet and its users (chat file card, Files app, recap Copy link).
2. On testpc2 (OST Test 2) Teams desktop, Copy link on files whose default link is each scope; record wording and layout (WebView2 CDP/UIA).
3. Change the sentence and its layout to match; Settings keeps its own column.
4. Harness check of the sheet's state; live on linuxlt with screenshots next to Teams.
5. PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams desktop (testpc2, OST Test 2, OneDrive app > Team budget.xlsx > Copy link, then Settings for each scope; read with UI Automation, layout with WebView2 CDP):
- Anyone: "Anyone with the link can edit" / "can view".
- Organization: "People in your organization with the link can edit" / "can view" (the tenant, Secure Coast Network Solutions, is never named).
- Specific people: "People you specify can edit" / "can view", plus a row of the people's pictures (Manage access) under it.
- Existing access: "People with existing access can use the link".
- Layout (CSS): .od-CopyLinkNotification-content is a flex row (align-items center, padding-top 8); the sentence (.od-ShareHint, flex 1 1 0) is 342.25 wide, 14/16, white-space normal; Settings is an 89.75 x 18 button (padding 0 4, gear 14 with margin 0 4, label margin 0 4, nowrap). A long sentence (injected) wraps to two 16 px lines in its column, Settings stays centered on it, the sheet grows 138 -> 152.
- The links made on Team budget.xlsx for the check were removed again (UnshareLink, by share id); its sharing is as before.
- OST: FileActions.qml copyLink uses those sentences ("your organization" through the same qsTr as OneDriveShare.qml's short form; "People you specify can edit/view" keyed to OneDrive's x.odsp.fb.o:6671.Cj/.Ij in ids.json), the sentence wraps in its own column (432 less Settings' width), Settings is centered on it, and the sheet's height follows (96/64 + row + 24).

Live check (linuxlt, harness build of this branch, --filecard-test as ost-test1/spatest on ost-share-test.txt, offscreen 1200x760; scope forced in scratch QML copies through OST_QML_DIR for the scopes the tenant default doesn't give): org 'People in your organization with the link can edit' 302 px wide, specific 'People you specify can edit' 168 px, anyone 179 px; sheet 106 tall, Settings at x 366, as Teams (UIA: 303, 168, Settings at 366, 106 tall). The long sentence wraps after 'Solutions' on both, sheet 120 tall (Teams 152 in its Link created state, less the 32 box), Settings centered (y 71). main's sheet with the tenant name: 'can edit' runs under Settings (reproduced). Not checked: a tenant whose default link is specific people (Teams' picture row).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Copy link's Link created / Link copied sheet (FileActions.qml copyLink: chat and channel file cards, OneDrive and Files, the meeting recap's Copy link) now says what Teams desktop says: 'People in your organization with the link can edit/view' (no tenant name) and 'People you specify can edit/view' (was 'Only the people you specified …'). The sentence wraps in its own column left of Settings, Settings stays centered on it, and the sheet's height follows its lines (106/138 with one line, as Teams), so Settings never overlaps the text. New strings keyed to OneDrive's own ids (x.odsp.fb.o:6671.Cj/.Ij) for app languages. Spec: docs/spec/file-actions.md.
<!-- SECTION:FINAL_SUMMARY:END -->
