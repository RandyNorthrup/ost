---
id: TASK-0579
title: Release secrets only in the release environment, for tag runs
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-06T16:02:00Z'
updated_date: '2026-12-06T16:49:00Z'
labels:
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 audit (security #9, round 5 #4; TASK-0568 #2): OST_RELEASE_MLDSA87_KEY and AUR_SSH_KEY were repository secrets any workflow run could name. The maintainer created a 'release' environment limited to v* tags (no reviewers) and moves both secrets there; release.yml's release and aur jobs use it on tag runs only, so dry runs from main keep working.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 release.yml's release and aur jobs use the release environment on a v* tag and no environment on a branch
- [x] #2 A branch run with that conditional environment runs (checked on GitHub with a one-job workflow: no deployment, no unnamed environment)
- [x] #3 Dry runs never need either key (MLDSA_KEY is empty for a dry run; aur doesn't run in one)
- [x] #4 release-signing.md says where the keys live
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- environment: an expression giving release on refs/tags/v*, else empty.
- Checked on GitHub 2026-12-06 with a temporary one-job workflow on wip/q25-env-test (run 47670514788): an empty environment runs the job with no environment, creates no deployment and no unnamed environment; the branch is deleted.
- Dry runs: the version job sets dry_run=true on any branch; MLDSA_KEY is empty unless dry_run is false (since #262); aur runs only when dry_run is false and not a prerelease. A tag re-run with dry_run=true uses the environment but still gets no key.
- backfill-attach (main, dry_run off) uses only the workflow's own token: no environment needed.
- PR #274, draft until the maintainer has re-entered both secrets in the environment.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Release secrets come only from the protected release environment, on tag runs.

- release.yml's release and aur jobs: the release environment on refs/tags/v*, none on a branch (checked on GitHub: an empty value runs with no environment).
- Dry runs never need the signing key. There is no AUR key today; a future one goes in the same environment.
- release-signing.md says where the keys live.
<!-- SECTION:FINAL_SUMMARY:END -->
