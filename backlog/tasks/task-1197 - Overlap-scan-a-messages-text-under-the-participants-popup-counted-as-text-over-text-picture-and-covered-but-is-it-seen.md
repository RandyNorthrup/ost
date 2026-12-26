---
id: TASK-1197
title: >-
  Overlap scan: a message's text under the participants popup counted as text
  over text, picture and covered, but is it seen
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-26T07:00:00Z'
updated_date: '2026-12-26T13:32:00Z'
labels:
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the translucency sweep's chat-pop-participants scene (and hoverbar, msgmenu, reactions: text over picture 2 each), main's and the branch's scripts both report, on test3's one-on-one with ost-test2 (TASK-1136's ti1136full, 2026-12-26, light and dark):
- text over text: QQuickTextEdit '<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4…' in Conversation at 436,167.8 602.7x80, under QQuickText 'People (2)' at 1016.4,166.7 55.2x16 (the participants popup's header);
- text over picture: the same TextEdit under the popup's two avatars (QQuickImage at 1019.4,193.7 and 1019.4,241.7, 32x32);
- text covered: the same TextEdit under the popup's FluentSurface at 1000.7,149 251.3x150.4.
The TextEdit is a message body shown as rich text; the overlap is only in its item box's right end (x 1000 to 1038), so its ink may not reach the popup at all, or a clip may hide it. The sweep's per-scan JSON is kept in ~/.cache/ost-agents/testinfra/pt2/qmlc/sw/ti1136full/out/ (no PNGs). A finding nobody can see is a false alarm in every sweep that shows this chat.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Decided from a screenshot of that very scan (the scene run again with its PNG kept) whether a person sees message text under the participants popup there
- [x] #2 If not: what makes the scan count it (an item box wider than its ink, or clipping by an ancestor) is subtracted, with a red drill that brings the finding back
- [x] #3 If so: it goes to the scene's owner as a real finding, with the screenshot
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Run the chat-pop scenes once more on main's build with the window pictures kept (ti1197, linuxlt, test3, light).
2. Judge each picture by eye before opening the marked copy.
3. Fix what the scan gets wrong, with a fixture test that fails on main (red drill).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ti1197 (2026-12-26 13:10-13:22 UTC, linuxlt, ost-test3, main 9e1e921b4 built on the Mac mini, sha256 5944af2e5bfca23d): one light sweep, 180 scans; the four chat-pop scenes (participants, hoverbar, msgmenu, reactions) kept a window picture and a marked copy each (1268x758).
- #1, judged from the unmarked participants picture before opening the marked one: NO, a person does not see message text under the flyout. The message's lines do run on under it (the hoverbar picture, same scroll, shows them ending near x 1022-1030), but the flyout's FluentSurface (opaque, 1000.7,149 251.3x150.4) hides them; nothing shows through. Neither an item box wider than its ink nor a clip: the ink is really there, under an opaque fill.
- #2, the cause: the scan compared the message with what is drawn ON the flyout ("People (2)", the two avatars) without seeing the opaque fill painted between them. Same class in the hoverbar and msgmenu scenes (the 12/8 7:23 PM timestamp under the hover bar's pencil and ... icons, "text over picture" 2 each) and in reactions (the same pair, under the picker). Fixed: text over text, text over picture and picture over picture are no longer reported where an opaque fill painted between the two covers all of where they cross; the lower item stays reported as "text covered" / "picture covered" by that fill, which is what a person sees. Test "what an opaque fill hides isn't over what's drawn on that fill" (the flyout and hover bar at the sweep's coordinates; half see-through and partial cover still reported); red drill: the new test file against main's overlap_check.mjs fails 2 (the new test and the z 0 flyout one), passes on the branch; desktop/tests/*.test.mjs 817/817.
- #3: does not apply (not seen).
- Left as the scan reports it: the flyout's "text covered" over the message (true: covered, by the flyout, by design). Whether a raised flyout on a FluentSurface should be a layer of its own (raisedPanel) while the hover bar stays compared is a question for the scene owner, not this task.

- The coordinator (2026-12-26) on the flyout's remaining "text covered": a flyout meant to cover what's under it, on an opaque FluentSurface, is a layer of its own; the hover bar stays compared. Done: FLYOUT_LAYERS in overlap_check.mjs names flyouts by objectName (one: participantsFlyout, Conversation.qml's participants Item now carries it); a listed flyout whose FluentSurface fill is at 0.99 or more is a layer as raisedPanel's; checks inside it and against the window's edges stay. Test "a flyout named in FLYOUT_LAYERS ..." (listed and opaque: nothing; 0.9: reported; unnamed: text covered; hover bar: text covered; own texts crossed and past the window: reported). Red drill: without namedFlyout in the walk that test fails (51/52). desktop/tests 818/818.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The overlap scan no longer reports text or a picture as "over" something drawn on an opaque fill that hides it.

ti1197 re-ran the chat-pop scenes with their window pictures kept: a person does not see the message under the participants flyout (or the timestamp under the hover bar); the flyout's opaque FluentSurface hides it. The scan still counted the hidden message as text over the flyout's name and avatars, because it compared the two without seeing the fill painted between them.

Changes:
- desktop/qml/overlap_check.mjs: text over text, text over picture and picture over picture are skipped where an opaque fill painted between the two covers all of where they cross; the hidden item stays "text covered" / "picture covered" by that fill.
- desktop/tests/overlap_check.test.mjs: the flyout and the hover bar at the sweep's coordinates; a half see-through fill or a partial cover is still reported. The z 0 flyout test now expects only "text covered".
- tools/testinfra/README.md: one sentence on the rule.

Tests: node --test desktop/tests/*.test.mjs 817/817; red drill: the new tests against main's scan fail 2.
<!-- SECTION:FINAL_SUMMARY:END -->
