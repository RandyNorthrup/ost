---
id: TASK-1279
title: 'Identity masking: the last ways a hidden name still shows in text'
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-27T05:00:00Z'
updated_date: '2026-12-27T20:36:00Z'
labels:
  - security
  - desktop
dependencies:
  - TASK-0657.11
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A review of the identity masking (desktop/src/backend_identity_mask.rs, TASK-1203's) found a few more ways a hidden attendee's name can still be shown. The cases and their tests go public with the fix, not before it. v0.6.9 has no such masking, so nothing released is affected.

MUST BE IN before the next feature release from main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each case found is masked, on the strict side (rather too much masked than a hidden name shown), with a test per case that is red without the fix
- [x] #2 A hidden name taken out of text leaves no blank beside the label that replaces it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1177): all of it.

- #1: each case found is masked on the strict side, with a test for each in desktop/src/backend_identity_mask_tests.rs. With the masking file as before, exactly the six tests of the first cases are red, and each of nine single drills is red at its own case's tests and nowhere else; the last case's two drills at the tests that hold it. A link's address in any case of its scheme (Codex on #1177) has its own test, red alone without that fix.
- #2: `a_hidden_name_with_two_spaces_leaves_no_blank`; the tests that pinned the blank say what is right now.
- All of the desktop's unit tests at 425918f1b: 1519 passed, 0 failed, 2 ignored. Coverage run 52161355469: 90.78 % of lines, 81.79 % of branches.
- The shared lists that branches add entries to are slices now, so two branches that each add one can't merge into something that does not compile.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Identity masking on main hides a hidden attendee's name in every further case the review found, on the strict side, and leaves no blank beside the label. Links keep their addresses. One test per case, each red without its fix (#1177). No release had the masking, so none is affected.
<!-- SECTION:FINAL_SUMMARY:END -->
