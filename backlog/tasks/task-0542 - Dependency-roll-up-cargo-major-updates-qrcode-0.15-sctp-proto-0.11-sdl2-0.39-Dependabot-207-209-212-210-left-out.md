---
id: TASK-0542
title: >-
  Dependency roll-up: cargo major updates qrcode 0.15, sctp-proto 0.11, sdl2
  0.39 (Dependabot #207, #209, #212; #210 left out)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T22:24:00Z'
updated_date: '2026-12-05T00:06:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, so they can't pass the merge gate. Redo the cargo major updates on our own branch, fix any API breakage, and leave out what can't land, with the reason (foreign-types 0.5: openssl 0.10 implements foreign-types 0.3's traits).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 qrcode 0.15, sctp-proto 0.11 and sdl2 0.39 build, with third-party notices regenerated
- [x] #2 The room QR code tests and the data channel code still pass; CI passes
- [x] #3 foreign-types stays on 0.3 (openssl's), the reason is recorded, and Dependabot no longer proposes its major updates
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- qrcode 0.15: the API OST uses is unchanged (QrCode::with_error_correction_level, EcLevel, Color).
- sctp-proto 0.11 (upstream changelog): Endpoint::connect takes the current time (#83, breaking), set_fill / optional rand (#84; rand stays a default feature, checked on crates.io), DATA chunk headers counted against the MTU (#85). The data channel passes Instant::now() to connect.
- sdl2 0.39: only the video-capture viewer; teams-cli --features video-capture checks.
- foreign-types 0.5 (#210) closed: openssl 0.10.82 depends on foreign-types 0.3 and implements its ForeignTypeRef, which src/tls.rs calls on SslRef. Cargo.toml comment and a dependabot.yml ignore.
- Notices regenerated (cargo-about 0.9.3); Flatpak cargo-sources.json regenerated with release.yml's pinned generator.
- Box runs (with #236's test fix, now on main): teams-cli video-capture check, the 4 datachannel tests pass, ost-desktop with test-harness builds. The room_host tests waited 50 min for a box and timed out; CI's Build and test (ost-desktop --bins) ran them and passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Dependabot's cargo major updates, redone on our own branch because Codex doesn't review bot PRs.

- qrcode 0.15 (#207): no API change for OST.
- sctp-proto 0.11 (#209): Endpoint::connect now takes the current time; the data channel passes Instant::now(). The SCTP data channel tests pass.
- sdl2 0.39 (#212): the video-capture viewer builds.
- foreign-types 0.5 (#210, closed): it can't land while openssl 0.10 implements foreign-types 0.3's trait, which src/tls.rs uses. Recorded in Cargo.toml, and dependabot.yml ignores its updates.
- Third-party notices and the Flatpak cargo-sources.json regenerated.

Checks: box builds and data channel tests; CI passed on the PR.
<!-- SECTION:FINAL_SUMMARY:END -->
