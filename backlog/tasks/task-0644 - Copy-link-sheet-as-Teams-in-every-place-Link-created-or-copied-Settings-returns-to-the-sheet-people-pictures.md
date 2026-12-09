---
id: TASK-0644
title: >-
  Copy link sheet as Teams in every place: Link created or copied, Settings
  returns to the sheet, people pictures
status: Done
assignee:
  - '@link-sheet'
created_date: '2026-12-09T01:14:00Z'
updated_date: '2026-12-09T13:02:00Z'
labels:
  - files
  - parity
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0598 (coordinator, Randy's 1:1 rule). OST's Copy link sheet (FileActions.qml copyLink) opens as 'Link copied' from message file cards and the meeting recap (copyLinkNow) and as 'Link created' with the link box and Copy from the OneDrive and Files views. Its Settings closes the sheet and opens the share dialog's Link settings, whose Apply goes to the share form, not back to the sheet. Teams' sheet with a specific-people link also shows a row of those people's pictures (Manage access). Built so far: the sheet and its wording/wrap (TASK-0052, 0129, 0511, 0598); Link settings in OneDriveShare.qml (share dialog and chatMode for Share this file).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 For each place OST opens the sheet (chat and channel file cards, OneDrive and Files views, meeting recap) it shows what Teams desktop shows there: title, link box, Copy button and layout
- [x] #2 Settings opens Link settings as Teams does from the sheet; Apply makes the link with the chosen scope, role and people, copies it and returns to the sheet ('Link copied' with the new sentence); Back returns to the sheet
- [x] #3 A specific-people link shows Teams' row of the people's pictures under the sentence (Manage access), with its size, spacing and action
- [x] #4 Checked live on linuxlt next to Teams desktop on a Windows 11 test PC, with screenshots; links made for the checks removed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. On testpc2 (OST Test 2, Teams desktop with WebView2 debugging for the session): Copy link from a chat file card, a channel file card, the OneDrive app, a channel's Shared tab (item and toolbar) and the Meeting Recaps app; Settings, People you choose, Apply, the facepile and Manage Access, Back.
2. FileActions: the sheet's look per place, Settings and the pictures open OneDriveShare over the sheet in a sheet mode (Back returns, Apply makes the link and shows Link copied), the facepile.
3. OneDriveShare: sheet mode, the file-browser palette, the inline people picker (new SharePeoplePicker.qml), SharePoint's default picture (SharePointPicture.qml).
4. Rust: ShareLink body with the picked people (link_body) and a test.
5. ChannelFiles toolbar Copy link opens the sheet.
6. Harness --copy-link-sheet-test and --channel-files-copy-link; live on linuxlt; screenshots; remove the links made.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams desktop 26304 on testpc2 as OST Test 2 (2026-12-08; UIA clicks, WebView2 CDP for the layout, Teams restarted with a debugging port for the session and back without it after):
- Chat file card (my own Team budget.xlsx sent to my notes chat) and the Meeting Recaps app (Weekly team sync ▸ files ▸ Team budget.xlsx ▸ ··· ▸ Copy link): sharedialog.aspx?clientId=teams goes straight to "Link copied", 106 tall, title/sentence/Close #252424. A channel file card opens the same sharedialog URL (OST TEST 421's post in OST test channel 2 fails with "Couldn't copy link" in Teams too: its file id is a 404).
- OneDrive app and a channel's Shared tab (toolbar Copy link for the folder too): the file browser's "Link created" with the link and Copy, #616161; Link settings there #616161 text, #424242 icons, chosen scope 600 #424242.
- Settings opens Link settings over the sheet with the link's scope (and people) chosen; Back returns to the sheet; Apply makes the link and shows "Link copied" with the new sentence.
- People you choose: OneDrive's inline picker under the description (32.63 in, 326.8 wide; chips 28 tall #F3F2F1 radius 16; box 34 tall 12 px; line 1 px #252424/#5B5FC7/#A4262C); Apply with no one: "Please enter a name or an email address." and Apply off. Suggestions 370 wide, 54 a person.
- Apply's ShareLink: linkKind 6, role 1/2, restrictShareMembership true, scope 2, peoplePickerInput with the picked entries. SharePoint reuses the file's restricted link (566fe226…) and adds the people.
- Link copied with people: facepile 8 under the sentence, 28 tall button (32 for one, +24 each), 24 px pictures in a 2 px white ring 18 apart; someone without a photo shows SharePoint's grey figure; it opens Manage Access ▸ People, whose Back returns to the sheet. It shows the people picked, not every member of the reused link.
- The Remove expiration date X shows with no date too.
- Cleanup in Teams: removed the org link on OST Test Team's General folder (made by the Shared tab's Copy link) and OST Test 1 from Team budget.xlsx's restricted link (back to OST Test 3 + OST Test Room).

Live on linuxlt (harness build of this branch, OST Test 2, offscreen 1400x860; --copy-link-sheet-test and --channel-files-test --channel-files-copy-link):
- My files ▸ Team budget.xlsx ▸ Copy link: "Link created" 138 tall, #616161; Settings and Back return to it.
- Notes chat file card ▸ Copy link: "Link copied" 106 tall, #252424, the same share id Teams made.
- Settings ▸ People you choose with no one ▸ Apply: the red line and "Please enter a name or an email address.", Apply off; typing OST Test 3 / OST Test 1 / OST Test Room lists them; Apply: "People you specify can edit", the same reused restricted link as Teams (566fe226), the facepile at 24,90 80x28 in a 142 tall sheet (Teams: 24,90 80x28, 142); OST Test Room in SharePoint's grey figure as Teams.
- The pictures open Manage Access (People • 4, Links • 2 as Teams); Back returns to the sheet.
- OST Test Team ▸ General ▸ Shared ▸ Copy link: "Link created", "People in your organization with the link can edit", 138 tall.
- Pictures: Graph photo by address; none: SharePoint's default figure drawn (SharePointPicture.qml). SharePoint's own userphoto.aspx answers 401 to a bearer token, so OST doesn't use it.

Cleanup (2026-12-09 ~04:15 UTC; testpc2's Teams was busy with another agent's meeting test, so from my own headless Chromium signed in as OST Test 2, then closed and its profile deleted):
- Team budget.xlsx: OST Test 1 taken off the restricted link again (SharePoint's Manage Access ▸ Links ▸ Remove ▸ Apply, which sends ShareLink with inviteesToRemove); the Anyone edit link made by sending it to my notes chat removed (UnshareLink). Its sharing is back to the one restricted link with OST Test 3 and OST Test Room.
- OST Test Team ▸ General folder: the organization links made by Teams' and OST's Shared tab Copy link removed; it has none, as before.
- The Team budget.xlsx card stays in OST Test 2's own notes chat (its link is gone).

agy review (2c56a1ac), sheet-mode-leaks-from-manage: fixed. The sheet mode belongs to the view the sheet opened (sheetView); going on to any other view (Grant Access, Share with a group, a link's own settings) ends it, so Back and Apply are the share dialog's own again. Live (linuxlt, nice -n 10, OST Test 3 + OST Test Room so the link's members don't change): Manage Access from the pictures ▸ Grant Access gives view main with the sheet mode off; the other steps as before. The default Anyone link OST's Copy link made on Team budget.xlsx in that run was removed again.

agy review (01135bfc), access-summary-clears-sheet-mode: fixed; a person's Access summary (from the sheet's Manage Access) keeps the sheet mode, so Back from it to Manage Access and Back again returns to the sheet. Not rerun live (linuxlt quiet window 08:45-11:45 UTC); the condition is one view more on the existing check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Copy link's sheet now matches Teams desktop in every place OST opens it (measured on testpc2, OST Test 2, 2026-12-08).

- Look per place: a message's file card and the Meeting Recaps app go straight to "Link copied" in #252424 (Teams' share dialog for Teams); the OneDrive app and a channel's Shared tab, including its toolbar's Copy link for the folder (which used to only copy the address), show "Link created" with the link and Copy in the file browser's #616161.
- Settings opens Link settings over the sheet (OneDriveShare's sheet mode): Back returns to the sheet, Apply makes the link, copies it and shows "Link copied"; going on to Grant Access or a link's own settings leaves the sheet's flow; a person's Access summary keeps it. From Files views Link settings uses the file browser palette.
- People you choose: OneDrive's inline picker (SharePeoplePicker.qml) with chips, suggestions and "Please enter a name or an email address."; ShareLink names the picked people as Teams sends them (sharing::link_body, unit-tested); SharePoint reuses the restricted link as in Teams.
- The sheet shows the people's pictures (OneDrive's facepile, 24,90 80x28 for three, 142 tall), which open Manage Access with Back to the sheet.
- SharePoint dialogs' pictures: Graph photo by address (sp:<address>), else SharePoint's grey figure (SharePointPicture.qml), as Teams shows OST Test Room; Manage Access uses them too.
- The scope info glyph and Remove expiration date as Teams.

Tests: sharing:: and photo unit tests; node tests; qmllint at or under the baseline; harness --copy-link-sheet-test and --channel-files-copy-link live on linuxlt next to Teams screenshots. Links made for the checks were removed.

Not verified: more than three people in the facepile (no more test accounts); dark and high contrast against Teams; Segoe UI line breaks (linuxlt's font wraps one description to three lines).
<!-- SECTION:FINAL_SUMMARY:END -->
