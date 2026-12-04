---
id: TASK-0532
title: 'Coverage: files, OneDrive, SharePoint and Loop API tests'
status: To Do
assignee: []
created_date: '2026-12-04T05:55:00Z'
labels:
  - testing
dependencies:
  - TASK-0529
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/api/drive.rs, files.rs, personal_files.rs, shared_files.rs, recent_files.rs, sharing.rs, loop_page.rs, item_details.rs, editor.rs, folders.rs, channel_upload.rs, cloud_attach.rs, copy_jobs.rs, zip_download.rs, downloads.rs, office_open.rs, quick_access.rs, rename_suggestions.rs, list_rows.rs, versions.rs, drive_speed.rs, disk_cache.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [ ] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->
