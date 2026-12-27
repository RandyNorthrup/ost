---
id: TASK-1036
title: 'Reproducible build: find out why the AppImage step alone takes 47-54 minutes'
status: Done
assignee:
  - '@test-infra'
created_date: '2026-12-23T17:41:00Z'
updated_date: '2026-12-27T05:13:00Z'
labels:
  - technical
  - ci
  - packaging
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In reproducible.yml each build job now takes 100-108 minutes of its 120 (#899 and #900 on 2026-12-23; release/0.6.4 raised it to 150 for the release). The AppImage step alone took 47-54 minutes in the last three successful runs (10:50-11:25, 15:42-16:29, 16:38-17:30 UTC), against about 20 minutes for the .deb before it. A timeout there costs two hours of a release morning.

Find where the time goes (compile with no cache, linuxdeploy/plugin steps, FFmpeg, compression), and bring it down, or say why it has to be so and set the limit with room on main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The AppImage step's time in reproducible.yml is broken down by phase from a real run's log, and written in this task
- [x] #2 Either the step is made faster with the reason measured, or main's limit is set with at least 30 minutes of room over the slowest of five runs, with the reason in a comment
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Where the time went (run 51418734388, the .deb and the AppImage one after the other; first / second build):
- Build jobs: 113 / 105 min.
- .deb: 51 / 50 min (its cargo 42 / 41 min, 559 crates).
- AppImage: 51 / 51 min, of which:
  - plugin + Qt: 86 / 110 s;
  - FFmpeg: 184 / 183 s;
  - LayerShellQt: 22 s;
  - **its own cargo compile: 43 / 43 min (435 crates)**;
  - linuxdeploy: 68 s;
  - appimagetool: 85 / 82 s.
- So the step is a second cargo compile (other features, its own target), not packaging; FFmpeg, linuxdeploy and compression together are about 6 min.

The change (reproducible.yml, desktop/packaging): the AppImage's compile starts in the background beside the .deb's (appimage-beside.sh), its big crates after the .deb's, and its work folder back in the checkout.

Measured (run 51508921864, 2026-12-24, first / second):
- **Build jobs: 65 / 81 min**, 48 / 24 min less.
- **Whole run: 116 → 82 min**, 33 min less.
- The .deb path took 56 / 70 min with the compile beside it (51 / 50 alone).
- The AppImage's wait after it: 4.5 / 6.2 min.
- Peak anonymous memory: 10,444 / 11,370 MB, under the 14.1 GB the runner leaves; memory.peak with the page cache: 14,477 / 14,710 MB.
- All four packages have the same sha256 as the reference run (SOURCE_DATE_EPOCH 1798054004):
  - ost-desktop .deb: 14dfb878ec15…
  - teams-cli .deb: a632cd30b1ea…
  - AppImage: 2fc9dc11d200…
  - tarball: 40b99b8112fc…

The limit: 150 stays (the comment says why) until five runs beside it give the slowest, then that plus 30.
Built so far (#1112): all of it; the record was finished on this branch while the pull request's checks were green, and comes with the next backlog collection.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AppImage step in reproducible.yml took 47-54 minutes because it was a second cargo compile (other features, its own target, 43 min for 435 crates), not packaging: FFmpeg, linuxdeploy and compression together are about 6 min.

Changes (#1112):
- The AppImage's compile starts in the background beside the .deb's (desktop/packaging/appimage-beside.sh), its big crates after the .deb's, its work folder back in the checkout; a failed compile stops the .deb's build under dash too.

Measured (run 51508921864): build jobs 65 / 81 min (48 / 24 less), whole run 116 -> 82 min; peak anonymous memory 10.4 / 11.4 GB of the 14.1 GB the runner leaves; all four packages bit-for-bit the same as the reference run.

The 150-minute limit stays (its comment says why) until five runs beside it give the slowest; then that plus 30.
<!-- SECTION:FINAL_SUMMARY:END -->
