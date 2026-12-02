---
id: TASK-0433
title: 'Channels: file cards in posts show Teams'' preview area'
status: Done
assignee:
  - '@claude-channel-leftovers'
created_date: '2026-12-01T23:35:00Z'
updated_date: '2026-12-02T00:35:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0423 (2026-12-01): the post window's file cards showed without the preview area Teams draws under the card's head. TASK-0421's test files had been deleted from the channel's folder by then, so a deleted file may simply have no thumbnail. Check that first with a fresh file; fix OST if it really lacks the preview.

Built so far: TASK-0421 drew Teams' file cards (PostFiles.qml, FileCard) in the posts list and post view with previews from the c960x540 thumbnails; the card for a file that has gone (no thumbnail) is drawn without one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 It is established, with a fresh test file uploaded from OST in OST Test Team's test channel, whether the missing preview came only from the deleted test files
- [x] #2 Posts list, post view and post window file cards match Teams desktop's for that file, preview area included, checked side by side
- [x] #3 Teams' card for a deleted file is compared with OST's, and OST draws it as Teams does
- [x] #4 The test file and its post are deleted afterwards
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Post a fresh file from OST in OST Test Team > OST test channel (harness --post-view-test --post-view-send=) and look at it in OST and in Teams (own pop-outs on winpc, CDP).
2. Delete the file and compare Teams' card for a file with no thumbnail with OST's.
3. Fix what differs; delete the test files and posts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Fresh file (2026-12-01, OST Test 3 on testpc2, "OST TEST 433 post with a file from OST" + OST-TEST-433-preview.txt in OST test channel, post 1796169866715):
- OST drew the preview for the fresh file (post view 320 x 229.3, post window 266 x 198.9 at 588). So TASK-0423's missing preview came from the deleted files, not from a lack in OST.
- Teams' post window (my own pop-out, 588 x 493) drew the card 242 x 185.38 (preview 240.67 x 135.38), not 266. Teams' CSS: richFilePreviewSingleFile (width 320) or richFilePreviewSingleFileCompact (width 242) under the max-widths 190/266/190/266/100% at 480/640/720/947. Measured in my pop-outs (post window and channel window's posts list): 242 at 588, 900, 946-1023; 190 at 700; 320 from 1024 (1024, 1050, 1080, 1100, 1280). So the compact width follows the window's 1024 breakpoint (Teams' isMinWidthBreakpointAtLeast1024).
Deleted file:
- Teams keeps thumbnails it has fetched (a deleted file it had shown keeps its old picture, also after reopening the pop-out; no request is made). For a file it never showed (a second post in OST test channel 2, 1796170856438, whose file was deleted before Teams looked), Teams keeps the preview area (card 320 x 229.25; 242 x 185.38 in the post window): #F5F5F5, the 32 px type icon (item-types/32_1.5x/txt.svg, "Default Thumbnail Preview") centred.
- OST drew such a card as the head alone (50 tall).
Changes:
- PostFiles: a single file's card is 242 wide in a window under 1024, 320 from 1024 (then the max-widths as before).
- FileCard (channel posts, `post`): the preview area stays when there is no picture, with the file type icon (32) centred on #F5F5F5; accessible name "Default Thumbnail Preview". Chat cards keep the head alone (OST TEST 121 measurements).
Live after the change (testpc2): post window 242 x 185.4 (Teams 242 x 185.38), post view 320 x 229.3 (Teams 320 x 229.25); the deleted file's card has the area and the centred icon in the post view and window (r9); TASK-0421's evidence post in OST test channel 2 in the channel window's posts list at 588 x 493 and 1280 x 680: post card 242 / 320, reply cards 240 stacked / two across, all with the preview area, as Teams' channel pop-out at the same sizes (Teams shows its cached old pictures there).
Cleanup: both OST-TEST-433-preview.txt copies were deleted from the channels' folders by the harness ("after delete []"); both OST TEST 433 posts deleted (--delete-test-messages); Teams pop-outs closed.
Left over: OST's thumbnail cache doesn't outlive a session, while Teams keeps fetched thumbnails (so a since-deleted file keeps its picture in Teams on a machine that showed it).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A channel post's file card now keeps Teams' preview area when the file has no picture, and a single card is 242 wide in a window under 1024, as Teams desktop 26304 draws them. The missing preview reported in TASK-0423 was only the deleted test files: a fresh file shows its preview in OST.

## Cause
- FileCard drew the preview only when a thumbnail loaded; a deleted file (or one with no thumbnail) got the head alone. Teams keeps the 16:9 area with the file type icon centred ("Default Thumbnail Preview").
- PostFiles took a single card as 320 wide (then the max-widths). Teams uses a compact 242 width below its 1024 window breakpoint (richFilePreviewSingleFileCompact), so OST's post window at 588 drew 266 where Teams draws 242.

## Fix
- PostFiles: single card 242 under a 1024 wide window, 320 from 1024, then the 190/266/190/266 max-widths as before.
- FileCard (`post` cards: posts list, post view, channel and post windows): the preview area always shows; without a picture it is #F5F5F5 with the 32 px type icon centred.
- Harness `--post-view-test` (`--post-view-send=`, `--post-view-delete-files`, `--post-view-list`) logs the cards' sizes and preview state.

## Checked
Side by side with Teams' own pop-outs on winpc: fresh file 320 x 229.3 / 242 x 185.4 (Teams 320 x 229.25 / 242 x 185.38); Teams' widths measured at 588-1280; a never-shown deleted file's card matches (area and centred icon); TASK-0421's evidence post in the channel window's posts list at 588 and 1280. Test files and posts deleted.

## Not verified
File types other than .txt with no thumbnail (OST shows the area for every type; Teams may draw some types without one).
<!-- SECTION:FINAL_SUMMARY:END -->
