---
id: TASK-0648
title: >-
  Copyright and SPDX licence header in every source file, checked in CI (OpenSSF
  gold copyright_per_file, license_per_file)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T03:07:00Z'
updated_date: '2026-12-15T04:05:00Z'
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
- [x] #5 tools/ci/spdx_headers.py --fix regenerates the whole change on any main in one run: the headers and the living documents' line citations, with unit tests (tools/ci/test_spdx_headers.py) that fail when either goes wrong
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- tools/ci/spdx_headers.py --fix added the header to 1,145 files (one already had it).
- Line references to shifted files updated in threat-model.md, data-flows.md, hardening.md, spec/presence.md and untranslated.txt by a one-off script; snapshot docs (docs/parity, docs/research, docs/perf, docs/qa, audit-2026-12-05.md, backlog) keep the line numbers of the commit they describe; GitHub links pinned to a commit or tag are untouched.
- To land: rebase on main at a quiet moment and re-run --fix so files added since get the header.

- Rebased on 65cd09f5 (after #324 and #329); --fix added the header to tools/ci/check-dco.sh (new on main); badge map rows updated.

- agy review 1 (ad2c77d5), all four fixed: the check also sees untracked new files and accepts ./-prefixed paths; no git installed falls back to walking the tree; comma-separated line citations (path:a,b-c) and one bare range in the living docs now shift every segment; Rust references in untranslated.txt (backend.rs, i18n.rs) shifted like the QML ones.

- agy review 2: the five comma-and-space citations in docs/spec/presence.md (three on one line, two wrapped) shifted too.

- 2026-12-13: #325 went stale (it conflicts with ~40 open PRs and main moved). Redone as a regenerable change on a new branch: the tool, its tests, the CI step and the docs in one commit; the generated headers and citation moves in a second commit that is dropped and re-run on the main of the landing window. The citation shifting #325 did with a one-off script is now part of --fix (exact paths, path tails and bare names as in untranslated.txt; ranges, comma lists, wrapped lists; shebang files keep line 1); a name shared by files with different shifts is left and warned about.

- Generated on main 44028459 (2026-12-13): --fix added the header to 1,292 files and moved the citations in data-flows.md, hardening.md, threat-model.md, spec/presence.md and untranslated.txt. Checked by recording the text of every cited line before and after: 902 citations, 1,122 cited lines, none now cites other text (33 cited lines were already past the end of their file on main, and stay so). shellcheck over every .sh, ruff, cargo fmt --check and the tool's 14 tests pass on the result; the check passes and a second --fix changes nothing.
- Landing (coordinator picks a quiet window): drop the generated commit, rebase the other two on that main, run python3 tools/ci/spdx_headers.py --fix, commit, push; then add the landed commit to .git-blame-ignore-revs in a follow-up (its SHA is only known once it is on main).

- Regenerated in the quiet window (2026-12-14 08:0x UTC) on main 231a79f49: the two kept commits rebased (lint.sh and ci.yml took main's new cov part and steps beside spdx), --fix put the header on 1374 files and moved the same five documents' citations; 902 citations, 1,122 cited lines, none now cites other text. shellcheck, ruff, cargo fmt and the tool's tests pass.

- Merged as #529 on 2026-12-15 04:03 UTC (head a52e3bc1, generated on main 231a79f4 in the 2026-12-14 quiet window; CI green including CodeQL, Codex clean). #325 closed as replaced.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every source file of OST's own now starts with its copyright and licence (OpenSSF gold copyright_per_file, license_per_file):

    SPDX-FileCopyrightText: Copyright the OST contributors
    SPDX-License-Identifier: MIT

in the file's comment syntax, after any #! line. 1,374 files: Rust, QML, JavaScript, C++, Python, shell, shaders, workflows and packaging scripts. vendor/ and desktop/vendor/ keep their upstream notices.

- tools/ci/spdx_headers.py checks it as the last step of CI's Lint job (tools/lint/lint.sh spdx, just lint), names the two lines to add, and --fix adds them. --fix also moves the line citations of the files it changes in the living documents (threat model, data flows, hardening, specs, untranslated.txt), so the change regenerates on any main in one run; snapshot documents keep their lines.
- tools/ci/test_spdx_headers.py (14 tests) covers where the header goes and how citations move.
- Verified on the landing main: 902 citations (1,122 cited lines) cite the same text after the move; shellcheck, ruff, cargo fmt pass.
- Landed as #529 (replacing #325) in a merge pause on 2026-12-15. agent-rules.md and the brief say every new source file needs the header; open PRs adding source files were told.
<!-- SECTION:FINAL_SUMMARY:END -->
