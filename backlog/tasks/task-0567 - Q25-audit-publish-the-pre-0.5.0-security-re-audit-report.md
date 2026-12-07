---
id: TASK-0567
title: 'Q25 audit: publish the pre-0.5.0 security re-audit report'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T22:46:00Z'
updated_date: '2026-12-07T02:43:00Z'
labels:
  - security
  - docs
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Q25 re-audit's report: docs/security/audit-2026-12-05.md (tool and model, commits, passes, every finding with its severity, verdict, place and fix or reason, the 2026-12-02 findings' status, and what it doesn't cover), linked from the assurance case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/security/audit-2026-12-05.md lists the tool, model, audited commits and passes, every finding with severity, verdict, file:line and fix PR or reason, and the 2026-12-02 findings' status
- [x] #2 The report says plainly what the audit does not cover and that it is an AI-assisted review checked by hand, not a third-party audit
- [x] #3 docs/security/assurance-case.md links the report
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Q25 pre-0.5.0 security re-audit report: docs/security/audit-2026-12-05.md, linked from the assurance case.

- Method: Google Antigravity CLI 1.5.25 (gemini-pro-orchestrator), read-only, plan mode and sandbox, on exports without .git. Every finding was checked by hand against the code; a few claims were checked with small Qt and sanitizer programs on a build box.
- Passes: round 1 (security and overall) on 42cf9547, a preview on the first fix branches, rounds 2 to 6, and three release-candidate passes (1a68a246, 629bce84, 97cc5629). Targeted sweeps were added as each class appeared: remote text as markup, remote URL sinks, parser differences, the GIF cache, and sanitized HTML read or edited as a string.
- Result: release gate met on main 97cc5629. Ten mediums were confirmed and fixed over the audit. Eight affect released versions (advisories pending); two are release tooling. No high or critical was confirmed.
- The 2026-12-02 findings were re-checked: none still open as rated.
- Also corrected: SECURITY.md, PRIVACY.md and hardening.md where they no longer matched the code.
- Lows left: TASK-0568. Correctness findings: TASK-0569. Tab and stage first origins: TASK-0574. The rich-text network backstop: TASK-0583 (after the release).
<!-- SECTION:FINAL_SUMMARY:END -->
