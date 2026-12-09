---
id: TASK-0648
title: >-
  Copyright and SPDX licence header in every source file, checked in CI (OpenSSF
  gold copyright_per_file, license_per_file)
status: Done
assignee:
  - '@openssf-badge'
created_date: '2026-12-09T03:07:00Z'
updated_date: '2026-12-09T12:48:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold requires a copyright statement and a licence statement in each source file. None of OST's ~1,150 source files had them. Built so far: LICENSE (MIT) at the root; vendor/ and desktop/vendor/ hold third-party code with its own notices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every source file of OST's own (Rust, QML, JavaScript, C++, Python, shell, shaders, workflows, packaging scripts) starts with 'SPDX-FileCopyrightText: Copyright the OST contributors' and 'SPDX-License-Identifier: MIT', after any shebang
- [x] #2 Third-party code under vendor/ and desktop/vendor/ is left unchanged
- [x] #3 CI's Lint job fails on a source file without the header and says exactly which two lines to add, and a --fix option adds them
- [x] #4 Line-number references to the changed files in living docs (threat model, data flows, hardening, specs) and desktop/i18n/untranslated.txt still point at the same lines
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- tools/ci/spdx_headers.py --fix added the header to 1,145 files (one already had it).
- Line references to shifted files updated in threat-model.md, data-flows.md, hardening.md, spec/presence.md and untranslated.txt by a one-off script; snapshot docs (docs/parity, docs/research, docs/perf, docs/qa, audit-2026-12-05.md, backlog) keep the line numbers of the commit they describe; GitHub links pinned to a commit or tag are untouched.
- To land: rebase on main at a quiet moment and re-run --fix so files added since get the header.

- Rebased on 65cd09f5 (after #324 and #329); --fix added the header to tools/ci/check-dco.sh (new on main); badge map rows updated.

- agy review 1 (ad2c77d5), all four fixed: the check also sees untracked new files and accepts ./-prefixed paths; no git installed falls back to walking the tree; comma-separated line citations (path:a,b-c) and one bare range in the living docs now shift every segment; Rust references in untranslated.txt (backend.rs, i18n.rs) shifted like the QML ones.

- agy review 2: the five comma-and-space citations in docs/spec/presence.md (three on one line, two wrapped) shifted too.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every source file of OST's own (1,146 files: Rust, QML, JavaScript, C++, Python, shell, shaders, workflows, packaging scripts) starts with SPDX-FileCopyrightText: Copyright the OST contributors / SPDX-License-Identifier: MIT, after any shebang (OpenSSF gold copyright_per_file and license_per_file). vendor/ and desktop/vendor/ keep their own notices.

- tools/ci/spdx_headers.py checks it in CI's Lint job (and tools/lint/lint.sh spdx, just lint), names the two lines to add, and --fix adds them; it sees untracked files and works without git.
- Line citations of the shifted files in the threat model, data flows, hardening guide, presence spec and untranslated.txt moved with them; snapshot docs and pinned links unchanged.

Checks: CI green on 92bc2892; agy clean after two rounds of fixes; cargo fmt, ruff and shellcheck clean.
<!-- SECTION:FINAL_SUMMARY:END -->
