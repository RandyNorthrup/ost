---
id: TASK-0543
title: >-
  esbuild 0.28.2 for the Loop loader bundle (Dependabot #243): rebuild
  fluid-loader.js and check Loop live
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T02:53:00Z'
updated_date: '2026-12-05T03:34:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot proposes esbuild 0.25.0 -> 0.28.2 for desktop/vendor/fluid-loader. esbuild only builds the bundle that's embedded in the binary, so the bundle must be rebuilt with the pinned toolchain, shown to be reproducible, and a Loop component checked live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 fluid-loader.js rebuilt with esbuild 0.28.2 in Ubuntu 26.04 (CI's Node), and two builds in different folders are identical
- [x] #2 The licence list (THIRD-PARTY-LICENSES.md) is current
- [x] #3 A Loop component made, typed into and discarded live with a test account, with the new bundle
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Toolchain: Ubuntu 26.04's nodejs (22.22.1, the Node CI's Lint and JavaScript-test jobs install) in an ubuntu:26.04 container on linuxlt; npm ci, npm run build, python3 third_party_licenses.py, as entry.js says.
- Check of the toolchain: main's package files (esbuild 0.25.0) rebuilt fluid-loader.js byte for byte (sha256 bdd8d667...), so the committed bundle is what this toolchain makes.
- esbuild 0.28.2: two builds in different folders (fl-new and elsewhere/a-longer/fl-new2) gave the same bundle (sha256 97fc266e...). 251,348 -> 236,519 bytes: the code is the same modules minified a little differently, and 0.27+ groups identical legal comments under one header listing the files (every MIT notice is still in the bundle). THIRD-PARTY-LICENSES.md is unchanged (esbuild is a build tool, not bundled).
- No repository check rebuilds the bundle: reproducible.yml rebuilds the release packages, which embed the committed fluid-loader.js (include_str!), so it covers the bundle as a file, not its rebuild. The rebuild check above was done by hand.
- Live (linuxlt, ost-test1 as spatest: test2 has no browser sign-in and test3 isn't in OST group test): --loop-compose-test --loop-compose-discard with the new bundle. Loop's paragraph was made in the compose box (framed, code @fluidx/loop-page-container 20261201125, rendered, created, connected), the typed title and line show in it (screenshot), and Discard removed it. The same run with main's bundle prints the same lines.
- Both builds log "LoopPage.qml:250: TypeError: Property 'start' ... is not a function" (an XHR callback reaching a LoopPage that is being destroyed) and an empty "typed" line from the harness' text read; both are on main too, not from this change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
esbuild 0.25.0 -> 0.28.2 for the Loop loader bundle (Dependabot #243), with desktop/vendor/fluid-loader/fluid-loader.js rebuilt.

- Built in Ubuntu 26.04 with its Node 22.22.1 (CI's): the old esbuild reproduces the committed bundle byte for byte, and two builds with 0.28.2 in different folders are identical.
- The bundle shrinks by 15 KB: identical legal comments are now grouped (all notices kept); THIRD-PARTY-LICENSES.md is unchanged.
- Live: a Loop paragraph made in a chat's compose box, typed into and discarded with the new bundle, the same as with main's.
<!-- SECTION:FINAL_SUMMARY:END -->
