---
id: TASK-0564
title: 'Q25 audit: Open in desktop app checks the downloaded file''s own type'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T22:46:00Z'
updated_date: '2026-12-05T23:43:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Hardening from the Q25 pre-0.5.0 security re-audit: Open in desktop app (Settings > Files and links) checked the type of the name the message gave, not of the file it then downloaded.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Open in desktop app hands a file to the desktop only when the downloaded item's own name is an Office file OST may open locally (link_gate::previewable_locally); otherwise it opens the file on the web or refuses
- [x] #2 A test fails without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. local_copy_if: check the saved name before download.
2. open_file uses it with an Office-only rule.
3. Tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Q25 audit finding #2 (Antigravity security pass on 42cf9547, verified by hand; the reviewer said high, confirmed as medium):
- open_file (Settings > Files and links > Open in desktop app) checked is_office_file on the name the message showed. It then resolved the link to the drive item, saved the item under its own name (api::drive::local_copy) and handed that to xdg-open with no further check. So a link titled as an Office file could hand the desktop a different kind of file.
- Preconditions: the non-default "desktop" choice, an Office app on the desktop, one click.

Changes:
- api::drive::local_copy_if(client, item, kind_ok): checks the exact file name the copy gets (Path::file_name of item.name) before anything is downloaded. local_copy is local_copy_if with no restriction.
- backend open_file uses it with desktop_office_file (an Office extension and link_gate::previewable_locally). A refused file shows the existing "didn't open" toast.

Tests: drive_net_tests open_in_app_decides_on_the_name_the_copy_gets (refused before any download, a path in the name, an Office file still copied); backend_helper_tests open_in_desktop_app_takes_office_files_only.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Open in desktop app decides on the file it really downloads.

- api::drive::local_copy_if(client, item, kind_ok) checks the exact file name the copy gets before anything is downloaded; local_copy is it with no restriction.
- open_file uses it with desktop_office_file (an Office extension on link_gate::previewable_locally's allowlist); any other file shows the existing "didn't open" toast.

Tests: drive_net_tests::open_in_app_decides_on_the_name_the_copy_gets (no download for a refused name, a path in the name, an Office file still copied); backend_helper_tests::open_in_desktop_app_takes_office_files_only.
<!-- SECTION:FINAL_SUMMARY:END -->
