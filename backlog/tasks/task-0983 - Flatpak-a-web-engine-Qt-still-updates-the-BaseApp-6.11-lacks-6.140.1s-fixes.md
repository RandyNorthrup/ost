---
id: TASK-0983
title: >-
  Flatpak: a web engine Qt still updates (the BaseApp 6.11 lacks 6.140.1's
  fixes)
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-22T11:21:00Z'
updated_date: '2026-12-26T01:20:00Z'
labels:
  - security
  - flatpak
  - packaging
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Flatpak takes QtWebEngine from Flathub's io.qt.qtwebengine.BaseApp 6.11 (6.11.3 plus Flathub's backports, build d4b6bbbea856 of 2026-12-02). Qt no longer updates 6.11, so the Flatpak lacks QtWebEngine 6.140.1's 26 critical and about 90 high-severity fixes (2026-12-22). It also lacks the fix for CVE-2026-125350, which Google reports as exploited in the wild, until flathub/io.qt.qtwebengine.BaseApp#413 is merged. The Flatpak is OST's most downloaded package (70 downloads, against 26 for the AppImage, at 0.6.0).

Compare three ways to give the Flatpak an engine that keeps getting Chromium's security fixes:
(a) wait for the BaseApp maintainer's plan to take src/3rdparty from the 140-based branch;
(b) a newer BaseApp branch, with the matching KDE runtime, if Flathub has or plans one;
(c) OST's own QtWebEngine 6.140.x (the AppImage's, RandyNorthrup/ost-deps) built inside the Flatpak's runtime.
For each: the effort, the build time (on Flathub's or our builders), who maintains it, and how fast a Chromium fix reaches Flatpak users. test-infra can help with (c) once the 6.140.1 engine PR is in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A written comparison of (a) the BaseApp maintainer's 140-based plan, (b) a newer BaseApp branch and (c) OST's own engine in the Flatpak's runtime: effort, build time, who maintains it, and the delay from a Chromium fix to Flatpak users
- [ ] #2 A recommendation the maintainer has agreed to, with its follow-up tasks filed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Collection 2026-12-25: this file was only on branch ci-main-followups (parked) and comes to main as it was there. Owner: ci.

On main (this PR, ci, 2026-12-26), a step toward the comparison, no criterion met yet: release.yml's flatpak job writes the BaseApp build it used (flatpak info's Commit, Subject and Date) into the run's summary, with a warning instead of a failure when flatpak info gives no Commit; tools/ci/upstream-releases.sh fails when the BaseApp branch has a commit less than 12 h before OST's latest release was started (its release.yml run's start, the older of created_at and run_started_at; the flatpak job builds right after it; without a run, the older of the release's created_at and published_at, said so) or after it, so a BaseApp update (option (a)) is seen at the next release. Drills: a real run passed; jqlang/jq and octocat/Hello-World failed as they should; a stand-in curl with a commit 13 h before the release passed, 11 h before and 1 h after failed. Codex on #1009: compared with the publication, a BaseApp build between the flatpak build and the publishing (1.5 h for 0.6.8, longer for a draft) was missed; red drill: a commit 12.1 h before the publishing, and one between the start and a draft published the next day, passed the old rule and fail the new one. Codex again: a release's created_at is its commit's date (the tag's for 0.6.8's annotated tag), so a release of an older commit raised a false alarm (drill: commit 2 days old, BaseApp 13 h before the run: failed, now passes). #1 and #2 stay open.
<!-- SECTION:NOTES:END -->
