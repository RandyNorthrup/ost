---
id: TASK-0796
title: fontTools 4.60.2 for the OST Sans build (GHSA-768j-98cg-p3fv)
status: To Do
assignee: []
created_date: '2026-12-14T00:29:00Z'
labels:
  - security
  - dependencies
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot alert 1: fontTools 4.33.0 to 4.60.1 can write arbitrary files and inject XML through fontTools.varLib (designspace processing), fixed in 4.60.2. tools/fonts/requirements.txt pins 4.60.1 for build_ost_sans.py. The build script does not use varLib and reads only the repository's own fonts, so it was not exploitable here; the pin moves anyway so the alert closes and a later use of varLib is safe.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tools/fonts/requirements.txt pins fonttools 4.60.2 with the hashes of its sdist and the cp313 manylinux wheel from PyPI
- [ ] #2 build_ost_sans.py with 4.60.2 rebuilds OST Sans byte-identical to tools/fonts/ost-sans.sha256 and test_ost_sans.py passes
- [ ] #3 Dependabot alert 1 is closed
<!-- AC:END -->
