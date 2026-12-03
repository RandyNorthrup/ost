---
id: TASK-0479
title: 'Persistence: outbox and settings write races, owner-only state files'
status: Done
assignee:
  - '@claude-q2'
created_date: '2026-12-03T09:48:00Z'
updated_date: '2026-12-03T11:50:00Z'
labels:
  - security
  - persistence
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review fixes (Q2): overall batch 4 (H6.1a outbox tmp race, H6.1b settings read-modify-write race, H6.2 outbox lost wakeup, H6.3 expired entry wedged in Retrying, M9h/M9i accounts.json and hub-pins.json unlocked multi-process read-modify-write and flock EINTR fail-open), perf H-3 (outbox tmp race), security M-09 (outbox/ddv written 0644, OST_SCREENCAST_RESTORE read without dev_env, /tmp fallback when HOME is unset) and the #166 threat-model findings (downloads.json, chat-requests.json, topn-people.json, calling-endpoint-id default mode; ~/.local/state/ost made 0700 only lazily; temp-folder writes in event_form.rs and hid_telephony.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Concurrent outbox saves never leave a torn or stale outbox.json (persist mutex, unique temp file, fsync); a corrupt file is kept aside instead of being wiped
- [x] #2 Settings read-modify-write from the GUI thread and Tokio tasks is serialised (one mutex, plus a cross-process lock) on top of the desktop.json cache; no update is lost
- [x] #3 A message submitted while its conversation's queue is finishing is always sent (no lost wakeup)
- [x] #4 An expired or over-limit outbox entry ends in Error, so Retry works
- [x] #5 accounts.json and hub-pins.json read-modify-writes hold a cross-process lock; flock retries on EINTR
- [x] #6 Every state/config file OST writes is 0600 in a 0700 folder (outbox, ddv, downloads, chat-requests, topn-people, calling-endpoint-id, restore token); ~/.local/state/ost is 0700 at startup; no /tmp fallback without HOME
- [x] #7 OST_SCREENCAST_RESTORE is read through dev_env; event_form and HID control files live in a private runtime/state folder
- [x] #8 Unit tests cover concurrent outbox writes, two-thread settings writes, expired entry to Error, and 0600/0700 modes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add teams_cli::private_fs: state_dir/runtime_dir (no /tmp fallback), create_private_dir (0700), write_private (unique 0600 temp, fsync, rename, dir fsync), FileLock (flock with EINTR retry).
2. Outbox: persist mutex around snapshot+write via write_private; corrupt file kept aside; lost wakeup fixed by checking the queue and leaving `running` under one lock; expired/over-limit entries go to Error.
3. desktop.json: update_settings(f) holding a process mutex and a cross-process lock around read-modify-write on top of the #171 cache; convert all writers (incl. better_together, update check).
4. config: accounts.json/hub-pins.json RMW under a lock; ProfileLock retries flock on EINTR.
5. Owner-only writes: ddv, downloads, chat-requests, topn, calling-endpoint-id, drafts, screencast restore token, other state files found by audit; state dir 0700 at startup; event_form/hid control into private dirs; dev_env for OST_SCREENCAST_RESTORE.
6. Tests for each; fmt; build/test on a box; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main 521c9413: all items reproduce (outbox shared outbox.tmp + 0644; settings RMW unlocked across GUI/Tokio; lost wakeup window in run(); expired/over-limit entries stuck Retrying with queued=false; accounts.json/hub-pins.json RMW unlocked; flock EINTR returned unlocked; ddv/downloads/chat-requests/topn/calling-endpoint-id 0644; state dir 0700 lazily; /tmp fallbacks).
- M9h/M9i read as the config/mod.rs items in the verified row (accounts.json/hub-pins RMW, flock EINTR); the third config item (profile_dir unvalidated) fixed too.
- New src/private_fs.rs: state_dir/runtime_dir (no temp fallback), create_private_dir, write_private (unique create_new 0600 temp, fsync, rename, dir fsync), make_private, FileLock (flock, EINTR retried), passwd_home.
- Outbox: persist mutex around snapshot+write; unreadable file kept as outbox.json.bad; lost wakeup closed (empty check + leave running under the running lock); expired and >MAX entries -> Error.
- Settings: update_settings(f) on top of the #171 cache (process mutex + .desktop.json.lock flock, write-through kept); every writer converted (set_setting, regional, interpreter, premium marks, update check, Better Together).
- Audit: remaining default-mode writes are caches under ~/.cache/ost (now 0700 at start-up), user files in Downloads/autostart (intended), test-harness shots, and H-09 /tmp items (KWin script, call-test dumps) owned by the security batch 8 agent. EventsView branding crops moved from /tmp to the private capture cache.

- Tests on testpc1/testpc2: cargo test --lib -- private_fs outbox config:: (46 passed); cargo test -p ost-desktop -- settings_cache draft_tests (9 passed).
- H6.2 has no deterministic test (needs a network send); the fix is structural (one lock).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed the review Q2 persistence findings: overall batch 4 (H6.1a, H6.1b, H6.2, H6.3, M9h, M9i), perf H-3 and security M-09, plus the #166 default-mode files.

Changes:
- New `src/private_fs.rs`: owner-only atomic writes (a unique 0600 temp file, fsync, rename, then a directory fsync), 0700 folders, a flock that retries on EINTR, state and runtime folders with no temp-folder fallback, and a home folder from passwd.
- Outbox: saves are ordered under a persist mutex and written with `write_private`. A torn file is kept as `outbox.json.bad` instead of being wiped. The lost wakeup is closed. Expired and over-limit entries go to Error.
- desktop.json: `update_settings` serialises read-modify-write, in-process and across profiles, on top of the #171 cache. All writers use it.
- Config: accounts.json and hub-pins.json are changed under a lock; ProfileLock retries on EINTR; profile_dir refuses names that are not profile names.
- Written 0600: ddv, downloads, chat-requests, topn-people, calling-endpoint-id, the restore token and drafts.
- The state, config and cache folders are made 0700 at start-up. With no home folder at all, OST does not start.
- Event pictures, the HID control file and branding crops no longer go to /tmp.
- OST_SCREENCAST_RESTORE is read through dev_env.
- Docs updated: data-flows, threat model, hardening, desktop.md and the settings spec.

Tests: new unit tests for concurrent outbox saves, a torn file, an expired entry going to Error, the over-limit run ending, file modes, the lock, the temp-folder fallback, and settings changed from two threads. CI is green on PR #183.

Not changed here: the KWin script and the call-test /tmp dumps (H-09, security batch 8).
<!-- SECTION:FINAL_SUMMARY:END -->
