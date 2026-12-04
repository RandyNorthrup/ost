---
id: TASK-0532
title: 'Coverage: files, OneDrive, SharePoint and Loop API tests'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T16:30:00Z'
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
- [x] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [x] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Per source file, add a `#[cfg(test)] #[path = "<name>_net_tests.rs"] mod net_tests;` hook and a new test file driving the real request code through test_support::MockServer.
2. Assert URLs, query, auth headers and bodies sent; parsing of answers incl. empty/missing fields; paging (@odata.nextLink); 4xx/5xx/404/429 handling; downloads into unique temp dirs that are removed.
3. Work split in four parts (drive/folders/zip/disk_cache/downloads/drive_speed/versions; files/personal/shared/recent/quick_access; loop_page/editor/list_rows/office_open; item_details/sharing/cloud_attach/channel_upload/rename_suggestions/copy_jobs), merged onto task-0532-coverage-files.
4. Build/test on the build boxes, measure with covcheck.sh, clippy -D warnings, fmt.
5. PR against main stacked on the TASK-0529 harness PR; CI and Codex clean; DRY merge check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-04: stopped on the coordinator's order (build boxes overloaded) before any build ran. All test files are written and committed but NEVER COMPILED OR RUN; no coverage measured. Branch task-0532-coverage-files (pushed, no PR). To be continued by TASK-0534's agent on one combined API PR.
- New test modules (src/api/<name>_net_tests.rs, hooked by a 3-line #[cfg(test)] mod at the end of each source): drive, folders, zip_download, disk_cache, downloads, drive_speed, versions, files, personal_files, shared_files, recent_files, quick_access, loop_page, editor, list_rows, office_open, item_details, sharing, cloud_attach, channel_upload, rename_suggestions, copy_jobs.
- Test-only seams in production files: downloads::history_path (cfg(test) history file in temp, never the user's), editor::augloop_url + test_url (local websocket AugLoop), rename_suggestions::suggest (local ws AugLoop via net_tests::local_augloop). Release behaviour unchanged.
- Next: build + run `cargo test -j 6 -p teams-cli --features audio,video,screencast --lib api::` on a box, fix compile errors/assertions, clippy -D warnings (tests), covcheck the 22 files.
- Known unreachable: disk_cache::spawn_sweeper (2 min sleep, real cache), copy_jobs::run 180 s timeout, editor 30 s ping / 25 min renewal / 20 s connect timeout, channel_upload "SharePoint host unknown" (process-wide cache), message-search 429 retries in files (2 s real sleeps).
- Possible bug found (not fixed, not tested): list_rows::activity "comment" case for you + others uses "You + {0} commented" with {0} = "you", giving "You + you commented"; probably should be the count of others.

- 2026-12-04: folded into the combined Group B branch task-0534-coverage-people (TASK-0532+0533+0534, one PR). First compile: all 0532 tests built; 2 assertions corrected to what the code does (Loop messaging settings merge; Editor flush word count 5).

- 2026-12-04: combined Group B (TASK-0532/0533/0534): 1393 api tests pass; covcheck: all 72 files of the three areas >= 80% lines (lowest biometric.rs 87.8%); missed 15,542 -> 928. CI clippy (-D warnings) fixed; no exclusions proposed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Network tests for this area's src/api files on the local HTTPS test server (one combined PR for TASK-0532, 0533 and 0534): URLs, headers, bodies, parsing, paging, error/throttle answers and requests that must not be sent. All 72 files of the three areas are at or above 80% line coverage (missed 15,542 -> 928). Test-only seams keep test state out of the user's profile and caches per test; release behaviour unchanged. Not covered: biometric's direct wss:// voice signature, real-time waits (sweeper, long timeouts, retry sleeps), process-wide caches tests can't reset. Possible product bug noted, not changed: list_rows::activity 'You + {0} commented' filled with 'you'.
<!-- SECTION:FINAL_SUMMARY:END -->
