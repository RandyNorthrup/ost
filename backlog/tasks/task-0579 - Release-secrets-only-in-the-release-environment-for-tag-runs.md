---
id: TASK-0579
title: Release secrets only in the release environment, for tag runs
status: To Do
assignee: []
created_date: '2026-12-06T16:02:00Z'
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
- [ ] #1 release.yml's release and aur jobs use the release environment on a v* tag and no environment on a branch
- [ ] #2 A branch run with that conditional environment runs (checked on GitHub with a one-job workflow: no deployment, no unnamed environment)
- [ ] #3 Dry runs never need either key (MLDSA_KEY is empty for a dry run; aur doesn't run in one)
- [ ] #4 release-signing.md says where the keys live
<!-- AC:END -->
