---
id: TASK-0509
title: 'Memory safety: unsafe/FFI audit, sanitizer and Miri runs (review Q23)'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T14:36:00Z'
updated_date: '2026-12-03T18:47:00Z'
labels:
  - security
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit every unsafe block and FFI boundary (Rust in src/, desktop/src/, vfx/; C++ glue in desktop/src/*.cpp and src/calling/native/apm.cpp). SAFETY comments, unsafe_op_in_unsafe_fn and clippy::undocumented_unsafe_blocks, panics across FFI, QObject thread affinity. Run ASan/UBSan and Miri, fix findings, add a weekly sanitizers.yml workflow. Built so far: ~100 existing SAFETY comments; TASK-0472 (Q9) fixed the review's native/C++ items (M-05, H-11, C4b, H14a).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every unsafe block/fn in src/, desktop/src/ and vfx/ has a SAFETY comment; unsound ones fixed
- [x] #2 deny(unsafe_op_in_unsafe_fn) and clippy::undocumented_unsafe_blocks enabled crate-wide where feasible
- [x] #3 FFI boundaries reviewed: ownership, nulls, panics across FFI, QObject thread affinity
- [x] #4 docs/security/unsafe-audit.md lists every unsafe site, why, invariant and test
- [x] #5 Test suite run under ASan/UBSan (C++ glue and Rust) and Miri on pure-Rust modules on linuxlt; findings fixed with regression tests
- [x] #6 .github/workflows/sanitizers.yml runs the sanitizer and Miri subsets weekly and on workflow_dispatch
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inventory every unsafe site (Rust) and extern "C" entry point (C++); review ownership, nulls, sizes, panics/exceptions across FFI, thread affinity.
2. Fix unsound and hardening findings with regression tests; SAFETY comments everywhere; crate-wide deny(unsafe_op_in_unsafe_fn) and clippy::undocumented_unsafe_blocks.
3. contrib/sanitizers.sh (asan: -Zsanitizer=address with clang -fsanitize=address,undefined over all C/C++; miri: pure-Rust modules); run on linuxlt; fix findings.
4. .github/workflows/sanitizers.yml weekly and workflow_dispatch (ci.yml untouched: PR #185).
5. docs/security/unsafe-audit.md; PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Audit (docs/security/unsafe-audit.md). The C++ glue was reviewed with a second, independent read. Findings, all fixed with tests where one runs headless:
1. device_health and ka_sandbox tests called std::env::set_var while other test threads read the environment, a data race (UB). The tests now take the environment as a lookup function, and the canary variable is gone.
2. camera_controls::ioctl<T> was a safe generic that took any T for any request. It now requires T: Plain and checks _IOC_SIZE against size_of::<T>().
3. clip_frames: only QML released a recording, so an item destroyed without that release could still get its queued callbacks, through a freed pointer. Drop now releases it.
4. No C++ entry point was noexcept, so an exception (bad_alloc) could unwind into Rust (UB). All are now noexcept. The Rust callbacks are unsafe extern "C" fns wrapped in ffi::guard (catch_unwind).
5. clipedit did not check frames against its encoders (a possible over-read). Mismatched frames are now refused.
6. The apm frame length was implicit. It now crosses the FFI and any other length is refused.
7. hid get_feature/set_feature: a length of 0 panicked, and a length over 14 bits overflowed the ioctl number. Both are now refused.
8. rich_text take() was a safe fn that freed any raw pointer. It now takes RichOwned, which only the FFI can produce.
9. C++ hardening:
   - camerafeed computes its stride in qsizetype (int overflow before);
   - out-parameters are null-checked;
   - ost_type_keys guards its window with a QPointer;
   - clipmask connects destroyed once per item;
   - native.cpp refuses GUI calls made off the GUI thread.
10. ffi::item_ptr checks in debug builds that the QObject's C++ base is at offset 0. Headless FFI tests now cover language_display and picture_blur_hash.

Sanitizers on linuxlt (nightly-2026-11-20, clang 21), contrib/sanitizers.sh:
- ASan+UBSan engine (--features audio,video --lib): 1517 passed, 0 sanitizer reports.
  - An earlier run failed apm's new test only because that build had compiled the old apm.cpp.
  - Under load, svg's 2-second time bound fails at ASan speed, so the script skips that one test.
- ASan+UBSan desktop (--bins): 132 passed, 0 sanitizer reports. The new FFI tests ran: native_helper_tests, ffi, clip_edit's mismatched graphs, rich_text exported_code_blocks.
  - The script skips the 6 ka_sandbox tests under ASan. The sandbox child's RLIMIT_DATA and seccomp filter keep ASan's runtime from starting, so the child aborts. This is not a bug.
- Miri (-Zmiri-strict-provenance):
  - teams-cli srtp, sdp_compress, twcc, rtp, rtcp, datapacket and text: 56 passed, 1 ignored, 0 UB (94 min).
  - desktop link_gate: 12 passed, 0 UB.
  - Ignored under Miri because they take hours there (all unsafe-free): an_oversized_blob_is_refused (megabytes of deflate), twcc's 20,000-arrival bound and link_gate's QML source scan.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Memory-safety audit of OST's unsafe Rust and its C++ FFI glue (review Q23), PR #196.

Changes:
- docs/security/unsafe-audit.md records every unsafe site with its reason, invariant and test, plus every C++ entry point's contract, the findings and the sanitizer setup.
- Crate roots set deny(unsafe_op_in_unsafe_fn) and warn(clippy::undocumented_unsafe_blocks), which CI's -D warnings makes an error.
  - Every unsafe block now has a SAFETY comment, and every unsafe fn has a # Safety section.
  - video_item.rs is exempt until TASK-0506 lands; the coordinator is tracking this.
- desktop/src/ffi.rs:
  - item_ptr hands QObjects to C++ and checks in debug builds that the base is at offset 0;
  - guard wraps the C++-to-Rust callbacks with catch_unwind.
- Fixes, with regression tests where they can run headless:
  - removed set_var races in two tests;
  - camera_controls' ioctl is now type- and size-checked;
  - clip_frames releases its recording in Drop, so queued callbacks can't reach a freed item;
  - every C++ entry point is noexcept;
  - clipedit refuses frames that don't fit its encoder;
  - apm takes the frame length;
  - hid feature-report lengths are bounded;
  - rich_text's take() only accepts RichOwned;
  - C++ hardening: qsizetype stride, null-checked out-parameters, a QPointer window, a single destroyed connection per item, and GUI-thread guards.
- contrib/sanitizers.sh runs ASan with UBSan (asan) and Miri (miri). .github/workflows/sanitizers.yml runs both weekly and on workflow_dispatch; ci.yml is untouched because of #185.

Results on linuxlt:
- ASan+UBSan: engine 1517 passed, desktop 132 passed, 0 sanitizer reports.
- Miri: 68 tests, 0 UB.

Follow-up: none needed. Once sanitizers.yml is on main, a dispatch confirms it on GitHub's runners.
<!-- SECTION:FINAL_SUMMARY:END -->
