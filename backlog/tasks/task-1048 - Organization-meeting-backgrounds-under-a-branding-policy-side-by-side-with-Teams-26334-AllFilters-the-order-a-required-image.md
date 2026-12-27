---
id: TASK-1048
title: >-
  Organization meeting backgrounds under a branding policy, side by side with
  Teams 26334: AllFilters, the order, a required image
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-24T02:32:00Z'
updated_date: '2026-12-27T14:42:00Z'
due_date: '2027-01-11'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split off from TASK-0778 AC #3 (2026-12-24, coordinator). Teams Premium's organization meeting backgrounds, from the user's meeting branding (customization) policy, checked side by side with Teams 26334 as ost-test2 in the cases not yet seen: the default video filters policy (AllFilters), the policy's image order, and a required image. Teams settings in the test tenant may be changed for tests at any time (2026-12-23); here only per-user policies for test2, never Global unless Teams doesn't take a custom one (then ask the coordinator first).

Built so far:
- TASK-0641: the policy read as Teams reads it (src/api/meeting_branding.rs from_policy: enableMeetingBackgroundImages, meetingBackgroundImages sorted by order, isRequired, AMS images; the Premium licence check), the tiles' order per policy (desktop/qml/video_backgrounds.mjs tiles), only the required images offered (offeredTenant), the selection forced (resolved), the pane's banner (banner: blur or custom), ECS enableTenantMeetingBackgroundImages, enableMandatoryTenantBackground and enableRequiredTenantBackground (desktop/src/video_effects.rs).
- TASK-0721 s52 and s56 (2026-12-21): under NoFilters and BlurOnly test policies, with the 2 organization images, OST matched Teams side by side in the pre-join picker, Camera, the pane and its banner ("Some settings are managed by your organization.").

Set-up: "OST test branding" (made 2026-12-15, assigned directly to ost-test1, 2 and 3) has organization backgrounds on with 2 drawn images (plain slate and teal, 1920x1080), none required. The order and the required image each need a test2-only copy of it with that one change (as test-infra's testinfra/tenant/bp0934.sh and bp-create.ps1 did for test1 in TASK-0934): the old assignment recorded, the revert armed as a systemd timer first, one change at a time, read back after, then reverted and read back. Drawn images only, never third-party pictures or logos. If an image has to be uploaded and the admin centre's AMS upload answers 403 again (2026-12-13: "AMS tenant operation requires an allowlisted HTTPS endpoint and the exact document resource."), try again once; if it still refuses, record the exact answer, its correlation id and whether a role is missing, grant nothing, and take it to the coordinator. Nothing that costs money, no sign-in security, no licences. To read first: whether New-CsTeamsMeetingBackgroundImage or Set-CsTeamsMeetingBrandingPolicy takes a required flag, or only the admin centre sets one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Under AllFilters the organization's images show where Teams 26334 shows them (pre-join picker, Camera, the pane), in the policy's order, checked side by side as a test account on the policy
- [ ] #2 With the two images' order swapped in a test2-only copy of the policy, OST and Teams both follow the new order
- [x] #3 With one image required in a test2-only copy of the policy, OST offers what Teams offers, with Teams' banner and selection, checked side by side
- [x] #4 Every tenant change is per-user (test2), recorded with its old value, its revert armed as a systemd timer first, then reverted and read back
- [ ] #5 With an image required, the pane's 'Some settings are managed by your organization.' banner has Teams' dismiss X at its right, and dismissing it hides it as Teams does (checked side by side)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. #1: OST's pre-join picker takes Teams' width rule: one row of D columns, D from the picker's own width and the window's 720 px breakpoint (one column per 63 px plus the 8 px gap, 78 px from 720), Teams' old rule (6 from 500 px, else 4) when the prejoin visual refresh flag is off; None, blur and Decorate first, then D minus 2 (3 with Decorate) images; Filters with the same D. Tests at several widths, then #1 ticked.
2. #2: a second order-swapped test2 copy once Teams re-reads its policies (or after a longer wait), side by side.
3. #5: the banner's dismiss X, checked here once TASK-0939 builds it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Prepared 2026-12-24 (meetx):
- What Teams should show, as OST reads Teams 26334 (desktop/qml/video_backgrounds.mjs):
  - AllFilters: None, Standard blur, Add new; then the selected background, if one is; then the organization's images in the policy's order (stable sort by order, a missing order counts as 0; src/api/meeting_branding.rs from_policy); then Microsoft's; then yours. No banner (banner(): custom only when an image is required, or under a restricted policy).
  - One image required (isRequired in effectivePolicies, and ECS enableRequiredTenantBackground): only the required images are offered (offeredTenant), the selection is forced to one (resolved), and the pane shows 'Some settings are managed by your organization.'
- Tenant tools: Set-CsTeamsMeetingBrandingPolicy can't add or remove background images (admin centre only, per Microsoft's reference, updated 2026-10-28); -MeetingBackgroundImages takes the list read from Get-CsTeamsMeetingBrandingPolicy, as bp-create.ps1 copied it for TASK-0934. So the order swap is likely the copy's image objects with their Order changed. Whether a required flag can be set that way needs a read-only Get-Member of those objects first; if not, the admin centre sets it on the test2-only copy.
- Images: the policy's existing drawn slate and teal; nothing new to upload unless a third image is needed.

Side by side, 2026-12-24 18:20–18:38 UTC (meetx; Teams desktop 26334 on testpc2 as ost-test2, camera the OBS test pattern; OST pinned harness build in linuxlt:~/b/meetx-0778 (sha256 62a07ecb…), camera the drawn PipeWire pattern meetx-s1800cam):
- #1 where: pre-join picker, Teams: None, Standard blur, Decorate, ost-test-bg-slate, ost-test-bg-teal, Animated feeling dreamy 2 (then Filters). OST: None, Standard blur, Decorate, teal, slate, Animated feeling dreamy 2. Pane, Teams: None, Standard blur, Decorate, Add new, slate, teal, Microsoft's…; OST: the same places (Add new, teal, slate, Microsoft's). Screens ~/.cache/ost-agents/meetx/s1800/o/t1048-prejoin2.png, t1048-pane.png; Teams' lists t1048-teams-prejoin-list.txt, t1048-teams-pane-list.txt. The in-call Camera ▾ flyout not checked yet.
- #1/#2 order: the two differ only in order, and it's Teams' data: Teams' local policy cache (localStorage tmp.react-web-client.policy-cache, calling.teamsMeetingBrandingPolicy) holds slate (no order) then teal (order 1), the source policy's, 10.5 h after test2 got the order-swapped copy (teal 0, slate 1) at 08:01 UTC. OST reads /beta/users/effectivePolicies fresh and gets the copy. Teams didn't re-read policies on three restarts (no request carried the branding policy; checked by name only), and with that cache key removed it put the same old list back. So each follows the order it has; the swapped order can't be compared side by side until Teams' copy refreshes. #1 and #2 stay open.
- #3, OST side only (Teams on testpc2 is test2; test3 has the required copy): OST as ost-test3 offers only the teal image, selected, in the picker and the pane, with "Some settings are managed by your organization." (t1048-required.png). Teams' side for test3 still to do.

Side by side, 2026-12-25 05:51–06:09 UTC (meetx, s0550; Teams desktop 26334 on testpc2, camera the OBS test pattern; OST the pinned harness build in linuxlt:~/b/meetx-0778, sha256 62a07ecb…, camera the drawn PipeWire camera meetx-s0550cam):
- Step 1, test2: Teams' policy cache (localStorage tmp.react-web-client.policy-cache, read for image names, order and isRequired only) still holds the source policy's list: slate (no order), then teal (order 1). That is 21.8 h after test2 got the order-swapped copy (12-24 08:01). OST reads the copy fresh. #2 still can't be compared until Teams' copy refreshes.
- Step 2, #1 (the in-call Camera ▾ / "Open video options" flyout):
  - Teams as test2: Backgrounds row None, Standard blur, Decorate, ost-test-bg-slate (4 tiles).
  - OST as test2 (Meet now): None, Standard blur, Decorate, ost-test-bg-teal; the camera radio is on the drawn camera.
  - Same places in both. The 4th tile differs only by order: each app follows the list it has.
  - Evidence: ~/.cache/ost-agents/meetx/s0550/o/t1048-teams-camflyout.png/.txt and t1048-ost-call.png.
- Step 3, #3, test3 (required teal):
  - Teams in-call flyout: only teal, selected (check), the preview with the teal background, no None/blur/Decorate. OST: the same (t1048-teams-test3-camflyout.png, t1048-ost-test3-camflyout.png).
  - Pane: both show "Some settings are managed by your organization." above Backgrounds, only teal selected, Green screen settings, Filters None.
  - One difference: Teams' banner has a dismiss X at its right; OST's banner has none (t1048-teams-test3-pane.png, t1048-ost-test3-pane.png).
  - Teams' policy cache in test3's window showed the same unordered list without isRequired. So the cache key isn't what Teams' picker reads for the required image.
  - #3 stays open for the banner's X.
- Teams back to test2 only (read back by the runner: signed in as OST Test 2). Adding test2 again with `ost-signin --add` replaced test3 (same tenant).
- Stray: a Video call from what turned out to be the 1:1 'OST Test 3' chat rang test3 (went to voicemail) for ~15 s before Leave.

State check 2026-12-26 (meetx, main babc5d5f7): In Progress, not To Do: src/api/meeting_branding.rs reads the policy's images, order and isRequired (tests at :308-317) and the readings above were taken. #3 ticked: with teal required (per-user copy on ost-test3), Teams and OST both offered only teal, selected, in the in-call flyout and the pane, under "Some settings are managed by your organization." (12-25 05:51 UTC, s0550/o/t1048-teams-test3-*.png and t1048-ost-test3-*.png); the one difference, the banner's dismiss X, is #5's own criterion. #4 ticked: both copies were per-user (test2 and test3 only), recorded with their old values, the revert armed first as the systemd timer ost-bp1048-revert, then reverted on 12-25 08:06 UTC and read back (both back on "OST test branding", both copies gone; tenant-log.md). Not ticked: #1, the places match (pre-join picker, pane, in-call Camera flyout), but the order was never compared on the same list: Teams' policy cache held the source order while OST read the swapped copy. Since 12-25 08:06 test2 is back on the source policy, so one side-by-side as ost-test2 now compares the same order. #2: Teams' cache still held the old list 21.8 h after the swap; needs a way to make Teams re-read its policies (or a longer wait) before a second swapped copy. #5: OST's banner has no dismiss X; that is TASK-0939's work (its #1 and #2), checked here once it's built. This task also covers TASK-0778 #3.

State check addendum 2026-12-26: #3 was read as ost-test3 (its per-user required copy), not test2. #4's revert ran from a second timer, archive/units-1225/ost-bp1048-revert-1225.timer, written 12-24 18:42 UTC (before the first one's 20:00) with OnCalendar 2026-12-25 08:00:00 UTC; the journal shows its service finishing at 08:06:22 UTC (tenant-log.md). #1 is now worded for any test account on the policy: its side by side is booked 2026-12-26 17:35-17:55 UTC on testpc1 as OST Test 1 (per-user "OST test branding"), and it is INVALID, not a difference, unless Teams' cached policy list and OST's hold the same two images first.

Side by side, 2026-12-27 06:33-06:40 UTC (meetx, s1048; testpc1, Teams desktop 26334.1708 as OST Test 1 on "OST test branding" (AllFilters), camera the OBS test pattern; OST the vetted harness build of main 9e762f3ab as Test 1, camera the drawn PipeWire pattern):
- Both apps cached the same two images in the same order: ost-test-bg-slate, then ost-test-bg-teal, neither required (Teams' policy cache and OST's videoTenantBackgrounds, by name, order and isRequired only).
- The pane: Teams (More video effects): None, Standard blur, slate, teal, then Microsoft's (Animated feeling dreamy 2, 4, 5, 7, ...). OST's tiles: the operations (None, blur, Add new, Decorate), slate, teal, then Microsoft's. The same order.
- The in-call Camera flyout (Teams: Meet now joined alone, mic None, left with Leave): None, Standard blur, Decorate, slate. OST's flyout list (quickImages(1) with Decorate): slate. The same.
- The pre-join picker differs: Teams' Meet now pre-join (Effects and avatars, Video effects, Backgrounds) showed None, Standard blur, Decorate, slate (no teal); its video flyout has only the camera and More video settings. OST's pre-join list is quickImages(3) with Decorate: slate, teal, Animated feeling dreamy 2. On 12-24 as test2 Teams showed 3 images there in a wider window.
- Why (Teams 26334 read 12-27): the pre-join quick picker is one row whose column count follows the picker's width (one column per 63 px plus 8 px gap, 78 px from a 720 px window; without the prejoin visual refresh flag 6 columns from 500 px, else 4); None, blur and Decorate take the first columns, the images the rest. The in-call flyout always has 4 columns. OST always takes 6 columns at pre-join. #1 stays open for that: the pre-join picker follows Teams' width rule, with a test, then #1 is ticked.
- OST in a meeting was not joined this time (its in-call list read from OST itself); its pre-join and pane read from its own lists.

Built so far (#1142): #1's pre-join picker. It shows as many backgrounds as Teams at its width: one row of 6 columns from a 500 px picker, else 4; None, blur and Decorate take theirs first, the images the rest, and Filters has the same columns. Teams' other rule (columns counted from the width) is kept behind its flag, which is off live. Tests: desktop/tests/video_backgrounds.test.mjs and tst_prejoin_quick_columns.qml (Qt 6.10.2 and 6.11), two red drills, red only where predicted.
#1 stays unticked: OST's picker width against Teams' at the same window size isn't measured yet, so whether OST crosses 500 px where Teams does is still to be seen (a side by side of about 10 min at three window widths). #2 and #5 are open too.
<!-- SECTION:NOTES:END -->
