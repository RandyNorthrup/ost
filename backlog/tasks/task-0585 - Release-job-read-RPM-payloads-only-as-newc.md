---
id: TASK-0585
title: 'Release job: read RPM payloads only as newc'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-07T08:13:00Z'
updated_date: '2026-12-07T08:13:00Z'
labels:
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 diff-scoped pass on 97cc5629..99db9941 (#1): GNU cpio also reads tar archives, and lists a tar hard link as a plain file with one link, so a tar payload inside an RPM got past rpm_unpack's member check and could create, inside the unpack folder, hard links to files elsewhere on the same filesystem (checked: no write through them; cpio replaces a name rather than writing into it). RPM payloads are newc, so cpio now reads only newc and refuses anything else.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 rpm_unpack lists and unpacks with cpio -H newc, so a payload in another format (tar, with its hard links) is refused before anything is written
- [x] #2 The test adds a tar payload with a hard link; it fails on the previous script and passes now
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Checked locally with GNU cpio: a ustar payload's LNKTYPE entry lists as '-rw... 1 ... name' (plain, one link), passes the old check, and extraction makes a hard link inside the folder to an absolute outside path (same inode); a later regular member with the same name replaces the name, not the outside file. cpio -itv -H newc refuses the tar payload (premature end of file, exit 2), so rpm_unpack refuses it. Test: a tar payload with a hard link; fails on #281's script, passes now.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The release job's licence check reads RPM payloads only as newc (cpio -H newc), so a tar payload, whose hard links GNU cpio lists as plain files, is refused before anything is written. Tested.
<!-- SECTION:FINAL_SUMMARY:END -->
