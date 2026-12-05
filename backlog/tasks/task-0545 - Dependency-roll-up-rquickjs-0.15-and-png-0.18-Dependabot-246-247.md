---
id: TASK-0545
title: 'Dependency roll-up: rquickjs 0.15 and png 0.18 (Dependabot #246, #247)'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T06:11:00Z'
updated_date: '2026-12-05T06:53:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, and both fail to build: rquickjs 0.15 removed Ctx::execute_pending_job, and png 0.18's decoder needs a BufRead source and returns an Option buffer size. Redo them on our own branch with the API fixes and fresh notices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 rquickjs 0.15.0: the knowledge agent's sandbox runs queued jobs with Ctx::drain_jobs, still honours the plan time limit, and its tests pass
- [x] #2 png 0.18.1: the tray icons and the video test's decoder build and the tray tests pass
- [x] #3 Third-party notices and the Flatpak cargo-sources.json regenerated; CI passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Dependabot's PRs failed Clippy and Build on the API changes, and Dependency audit most likely on stale third-party notices; cargo deny bans and cargo audit passed.
- rquickjs 0.15: Ctx::execute_pending_job is gone (read from rquickjs-core 0.15.0's source). Ctx::drain_jobs runs queued jobs until none is left and stops at a job that throws (its exception is kept in the runtime's bounded queue, not left pending on the context as in 0.14), and the next call goes on with the rest. ka_sandbox's job loop now drains until it returns Ok, checking the plan deadline after each thrown job. A plan past its limit throws from the interrupt handler, so the timeout path is as before. The exact pin moves to =0.15.0.
- png 0.18: Decoder::new needs BufRead + Seek (video_item_test wraps its File in a BufReader; tray's Cursor is fine), and Reader::output_buffer_size returns Option (both decoders use ?). The encoders are unchanged (Compression::Fast still exists).
- Cargo.lock: only png 0.17.16 -> 0.18.1 and rquickjs, rquickjs-core, rquickjs-sys 0.14.0 -> 0.15.0. Notices regenerated with cargo-about 0.9.3 (--check passes) and the Flatpak cargo-sources.json with release.yml's pinned generator.
- linuxlt (--locked): cargo clippy -p ost-desktop --all-targets --features test-harness -D warnings passes; cargo test ... --bins ka_sandbox: 18 passed (including sandbox_process_times_out and a_silent_sandbox_is_killed_at_the_deadline); --bins tray: 2 passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
rquickjs 0.15.0 and png 0.18.1 (Dependabot #246, #247) with their API changes: the knowledge agent's sandbox drains queued jobs with Ctx::drain_jobs (the plan time limit works as before), and the PNG decoders take a buffered reader and the optional buffer size. Notices and the Flatpak crate sources regenerated. Clippy (-D warnings) and the ka_sandbox and tray tests pass; CI on the PR.
<!-- SECTION:FINAL_SUMMARY:END -->
