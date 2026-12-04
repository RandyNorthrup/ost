---
id: TASK-0540
title: >-
  Dependency roll-up: linters, GitHub Actions and the Loop loader's npm group
  (Dependabot #205, #206, #229, #230)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T22:09:00Z'
updated_date: '2026-12-04T23:49:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, so they can't pass the merge gate. Redo the lint, npm and actions updates on our own branch and fix any breakage; leave out what can't land, with the reason.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ruff 0.17.6 and ESLint 10.16.0 pinned in tools/lint, and CI's Lint job passes with them
- [x] #2 Every workflow uses actions/checkout v7.0.1, cache v6.1.0, upload-artifact v7.0.2 and download-artifact v8.0.2, pinned by SHA, and CI passes
- [x] #3 The Fluid Framework 3.x update (#205) is left out with its reason, and Dependabot no longer proposes Fluid major updates
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Take Ruff 0.17.6 and ESLint 10.16.0 (lock and hashes) from #229/#230.
2. Move every workflow's checkout, cache, upload-artifact and download-artifact to the versions #206 proposes (SHAs checked against the tags), not only the six files Dependabot touched.
3. Leave out Fluid 3.x and esbuild 0.28 (#205); ignore Fluid majors in dependabot.yml.
4. CI.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #206 only touched six workflows; the rest already had checkout v7.0.1. All 30 checkouts, 4 caches, 15 uploads and 7 downloads now use the new SHAs (each checked against its tag with the API).
- Breaking notes read: checkout v5-v7, cache v5-v6, upload-artifact v5-v7 and download-artifact v5-v7 move to Node 24 (hosted runners have it; the container jobs already run checkout v7). download-artifact v8 fails on a digest mismatch, which is what we want. Every download here is by name, so v5's artifact-id path change doesn't apply. No workflow uses checkout's stored credentials.
- #205 left out: Fluid Framework 2.118.1 -> 3.14.0 is a new major line. The loader must pair with Loop's container runtime, which Microsoft's CDN serves for Teams' own 2.118.1 loader (docs/spec/loop-host.md). dependabot.yml now ignores @fluidframework/* majors.
- esbuild 0.25 -> 0.28 (also in #205) only rebuilds the vendored fluid-loader.js, which is embedded in the binary. A rebuild needs a live Loop check, and there is no advisory against 0.25.0. Left for the next Fluid minor update.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Dependabot's linter and GitHub Actions updates, redone on our own branch because Codex doesn't review bot PRs.

- tools/lint: Ruff 0.17.6 (hashes) and ESLint 10.16.0 (lock).
- Every workflow: actions/checkout v7.0.1, cache v6.1.0, upload-artifact v7.0.2, download-artifact v8.0.2, pinned by SHA (each checked against its tag). These are the Node 24 versions; download-artifact v8 fails on a digest mismatch; every download is by name.
- Left out: Fluid Framework 3.x (#205 closed). The Loop loader stays on the 2.118.1 Teams ships, and dependabot.yml ignores Fluid majors. esbuild 0.28 waits for the next Fluid minor update (it rebuilds the embedded bundle, which needs a live Loop check).

Checks: CI passed on the PR, including Lint with the new linters, the Reproducible build workflow and every job using the new actions. release.yml and the weekly fuzz, coverage and Scorecard workflows first run with them on their next run.
<!-- SECTION:FINAL_SUMMARY:END -->
