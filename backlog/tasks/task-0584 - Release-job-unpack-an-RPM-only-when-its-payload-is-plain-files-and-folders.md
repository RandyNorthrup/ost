---
id: TASK-0584
title: 'Release job: unpack an RPM only when its payload is plain files and folders'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-07T02:45:00Z'
updated_date: '2026-12-07T02:45:00Z'
labels:
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 release-candidate pass on 97cc5629 (M-3): #278's check in check-package-licenses.sh rpm_unpack compared member names with symbolic links as stored, so a link stored as dir and a member stored as ./dir/file weren't matched, and a link name with a space was cut. The release job holds the signing key, so the payload is now refused whole when any member isn't a regular file or a folder (symbolic link, hard link, device, pipe; OST's RPMs have none), or has an absolute or .. path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 rpm_unpack refuses an RPM with a symbolic link, a hard-linked file, a pipe or device, an absolute path or a .. part, before writing anything, judging type and link count from cpio's own listing
- [x] #2 A test with real cpio archives (./dir/file under a link stored as dir, a link name with spaces, a hard link, a pipe, an absolute and a .. path) fails on the previous check and passes now; a plain payload still unpacks
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
rpm_unpack reads cpio -itv: any line whose mode isn't '-' with link count 1 or 'd' is refused (symlink, hard link, device, pipe), then names from cpio -it are refused when absolute or with a .. part; cpio -idm --no-absolute-filenames only after both pass. desktop/tests/check_package_licenses.test.mjs builds real archives with a stand-in rpm2cpio; it fails on #278's check (through-link, spaced link, hard link unpacked) and passes now. Run locally (node test, no build).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The release job's licence check unpacks an RPM only when every payload member is a plain file or folder inside its own tree; a symbolic or hard link, a device, a pipe, an absolute or .. path refuses the package before anything is written. Tested with real cpio archives.
<!-- SECTION:FINAL_SUMMARY:END -->
