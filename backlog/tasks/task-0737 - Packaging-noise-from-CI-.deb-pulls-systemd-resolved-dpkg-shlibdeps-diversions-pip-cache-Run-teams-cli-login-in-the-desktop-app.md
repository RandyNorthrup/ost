---
id: TASK-0737
title: >-
  Packaging noise from CI: .deb pulls systemd-resolved, dpkg-shlibdeps
  diversions, pip cache, 'Run teams-cli login' in the desktop app
status: To Do
assignee: []
created_date: '2026-12-12T06:46:00Z'
labels:
  - packaging
  - ci
dependencies: []
references:
  - .github/workflows/ci.yml
  - desktop/packaging/build-deb.sh
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Main's CI run 48933917559 (d0ba4608) is green but its logs show four packaging problems: installing OST's .debs on Ubuntu 26.10 set up systemd-resolved (which tried to make /etc/resolv.conf a symlink); dpkg-shlibdeps warned 'diversions involved - output may be incorrect' four times while building the .debs; the lint job's pip couldn't use its cache (/github/home/.cache/pip not owned); and the packaged app's headless start, with no token at all, logged 'contacts: Token expired and no refresh token. Run teams-cli login.'
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Installing OST's .deb doesn't pull in systemd-resolved (or anything else that changes the machine's DNS setup); the dependency chain that did is found and OST's Depends/Recommends name only what OST uses
- [ ] #2 dpkg-shlibdeps' 'diversions involved' warning is explained (which library lookup) and either gone or the computed Depends shown correct
- [ ] #3 The lint job's pip uses its cache (HOME/PIP_CACHE_DIR owned by the job), with the same checks run
- [ ] #4 The desktop app with no token says it isn't signed in (no 'expired', no 'Run teams-cli login'); with an expired one it says so without naming teams-cli; the TUI's and teams-cli's wording is unchanged
<!-- AC:END -->
