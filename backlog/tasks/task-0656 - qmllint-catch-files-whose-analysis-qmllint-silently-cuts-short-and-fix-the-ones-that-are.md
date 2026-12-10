---
id: TASK-0656
title: >-
  qmllint: catch files whose analysis qmllint silently cuts short, and fix the
  ones that are
status: Done
assignee:
  - '@claude'
created_date: '2026-12-10T00:22:00Z'
updated_date: '2026-12-10T10:22:00Z'
labels:
  - lint
  - qml
  - ci
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt 6.10/6.11's qmllint stops analysing a QML file part-way, yet exits 0 with "success": true and no message, when its lint-only code generator rejects the file: a let, const or catch (e) in a function nested inside a QML function or binding (an arrow callback, a function expression) is visited twice and taken for a second declaration ("Identifier x has already been declared"). The error is dropped (QQmlJSLinter::lintFile ignores qCompileQmlFile's result), and the type analysis of that object and every object after it is skipped. So some desktop/qml files were effectively unlinted: PeoplePane.qml reported 0 findings, and new findings in such files never failed CI. Found by another agent (PeoplePane's nested(), a LobbyToast reproduction).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/lint/qmllint.py fails CI for a file whose analysis was cut short (a canary finding is missing), unless the file is on a documented allow-list that only shrinks
- [x] #2 A test covers the detection with the real qmllint (a cut-short file and a whole one)
- [x] #3 Every desktop/qml file that hit it is inventoried, and its triggering constructs rewritten to an equivalent form qmllint analyses, with no behaviour change
- [x] #4 The findings this uncovers are recorded in the baseline with --update in CI's container and called out in the PR as pre-existing hidden debt, not fixed here
- [x] #5 An upstream Qt bug report draft is written (not filed)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reduce the trigger to a minimal QML file; find whether qmllint signals it (exit code, JSON, stderr, categories) and why (Qt sources, gdb).
2. Wrapper: lint every file with a canary finding appended to its root object, in a hard-linked scratch copy of its directory; a missing canary = cut short = CI failure unless on CUT_SHORT_ALLOWED (only shrinks). Unit tests with the real qmllint, run from lint.sh.
3. Inventory with qmllint 6.10.2 on linuxlt; locate every trigger with gdb on Codegen::throwSyntaxError.
4. Rewrite each nested let/const as var (or an equivalent form where block scoping matters), checked site by site.
5. --update the baseline for the affected files only, with 6.10.2 (CI's Qt); CI confirms no file above or below.
6. Upstream report draft; PR; agy; DRY line.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Root cause: QQmlJSAOTIRBuilder registers nested JS functions as compiled functions too; codegen declares their let/const twice ("Identifier x has already been declared", seen with gdb on Codegen::throwSyntaxError); qCompileQmlFile returns false before type-checking that object and every later one; QQmlJSLinter::lintFile ignores it (6.10.2 and 6.11.2). No exit code, JSON, stderr or category signal. catch (e), class, var and grouped/attached-property bindings do not trigger it.
- Detection: canary QtObject property appended to the root object, [unqualified] re-enabled first (HarnessTests/HarnessTimers disable it file-wide); linted in a hard-linked scratch copy of the directory under target/ (symlinks lose sibling types). Counts for every other file unchanged (whole tree, 6.10.2).
- Inventory: 58 of 372 files cut short; 540 declarations in 57 files rewritten as var (gdb loop per file; HarnessTests needed none). ESLint scope rules over every rewritten function; 3 hand fixes (two loop closures get the value as an argument, one definition order).
- Baseline: --update of those 58 files with 6.10.2 on linuxlt (same Qt as CI): 16,193 -> 32,468; whole-tree --strict: 0 cut short, 0 above.
- Upstream report draft: ~/.local/share/ost-remaining/qtbug-qmllint-abort-report.md (not filed).

- Rebased on main 2026-12-10 06:40 UTC (conflict in ChatList.qml sections: took main's, re-found its 12 sites with gdb); main's new ChatKeysTest.qml, ChatSharedTab.qml and HarnessTimers steps added 3 more. Totals now: 60 of 377 files cut short, 549 declarations in 59 files, baseline 16,193 -> 32,804; whole-tree --strict with 6.10.2: 0 cut short, 0 above.
- agy on 826f2860: 3 low findings (trailing-comment brace in with_canary, errored allow-listed file called stale, QMLLINT on PATH in the test), fixed; rerun on 3c166f29: 0 findings.

- Rebased again 08:25 UTC (HarnessTimers conflict: main's hunks kept, the one site in them re-found with gdb). Baseline 16,193 -> 32,837; whole-tree --strict with 6.10.2: 0 cut short, 0 above.

- Rebased 10:20 UTC: main's Main.qml change added 5 [unqualified] that Main.qml's cut-short lint had hidden on main; baseline 32,842; whole-tree --strict with 6.10.2: 0 cut short, 0 above.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
TASK-0656. CI's qmllint check didn't see some QML files at all: qmllint stopped analysing them part-way and still reported success. This PR makes the check catch that, rewrites the constructs that cause it, and records the findings this uncovers as baseline debt.

## Cause

Qt 6.10.2 (CI's version) and 6.11.2 qmllint stop analysing a QML file at a `let` or `const` declared in a function nested inside a QML function or binding, such as an arrow callback passed to `map`/`forEach`/`filter`, or a function expression. qmllint still exits 0, writes `"success": true` and prints nothing.

- **Minimal reproduction:** `function f(list) { return list.map(p => { const n = p.name; return n }) }`. Every finding in that object and in every object after it disappears, including findings in functions written before it.
- **`var` doesn't trigger it.** Neither does `catch (e)`, or a `let`/`const` directly in the QML function's own body.
- **Why:** for linting, `QQmlJSAOTIRBuilder` also registers each nested JS function as a compiled function of its own. The code generator then declares the nested function's `let`/`const` a second time and fails with "Identifier n has already been declared". gdb on `QV4::Compiler::Codegen::throwSyntaxError` shows that message. `qCompileQmlFile()` returns false before it type-checks that object and every object after it, and `QQmlJSLinter::lintFile()` ignores that return value.
- **Not affected:** nested functions in a grouped or attached property's binding (`Keys.onPressed`, …), because the lint IR builder doesn't register those.
- **No signal anywhere:** not the exit code, the JSON, stderr, or any category (`--compiler` included). So the check needs its own detection.
- **Scope:** 60 of 379 desktop/qml files were cut short, many reporting 0 findings: ChatList, Conversation, PeoplePane, CallWindow, CalendarView, Main, SettingsView, EventsView and others.

An upstream Qt bug report draft is ready (not filed; it needs Randy's account).

## Fix

**The check** (`tools/lint/qmllint.py`)
- Each file is linted with a canary before its root object's closing brace: a `QtObject` property whose function reads an undefined name. Being the last object, it is analysed last. `// qmllint enable unqualified` comes first, because HarnessTests.qml and HarnessTimers.qml turn `[unqualified]` off for the whole file.
- If the canary's `[unqualified]` finding is missing, the file was cut short. That fails the check, and `--update` refuses to record it, unless the file is on `CUT_SHORT_ALLOWED`.
  - `CUT_SHORT_ALLOWED` is documented in the module comment and is empty. It only ever shrinks: a listed file that is analysed fully fails until it is taken off.
- The canary copy is linted in a hard-linked scratch copy of its directory under `target/`. Sibling types resolve exactly as in the tree, and the source tree is never written to. (qmllint doesn't import a directory's types through symlinks, so hard links are needed.)
- The canary's own finding is left out of the counts.
- Every file that isn't cut short gets the same per-file, per-category counts as before. This was checked over the whole tree with 6.10.2.

**Tests:** `tools/lint/test_qmllint.py` runs against the real qmllint and covers:
- nested `const` and `for (const … of …)`, both cut short;
- a cut short in a later object, where the earlier object's findings are kept;
- a whole file, reported without the canary;
- a file that disables `[unqualified]`;
- sibling types resolving, with the source left untouched;
- the allow-list logic.

`lint.sh qml` runs these tests first, so CI runs them in its container. Locally they pass with 6.11.2 here and with 6.10.2 on linuxlt. CONTRIBUTING.md now states the rule.

**The files:** every triggering `let`/`const` in a nested function is now `var`: 549 declarations in 59 files. That changes only those declarations, nothing else in the files. (HarnessTests.qml needed no rewrite; it only looked cut short because it turns `[unqualified]` off for the whole file, which the canary now handles.)
- **How the sites were found:** with qmllint itself. A gdb breakpoint on the swallowed error gives its exact location; that one was rewritten and qmllint run again, until the file analysed fully. A static pass gave exactly the same set on HarnessTimers.qml (178 sites). It was used for 3 sites main gained in ChannelCalendarTab.qml and HarnessTimers.qml while this was in progress, and the check confirms those files now analyse fully. Every other site, including those in files that changed on main since (ChatList.qml, ChatKeysTest.qml, ChatSharedTab.qml, CalendarView.qml), was found with gdb.
- **No behaviour change:** every rewritten function was checked with ESLint's scope rules: `block-scoped-var`, `no-loop-func`, `no-redeclare`, `no-use-before-define`, plus a check for clashes with parameter names. That flags every place where function-scoped `var` behaves differently from block-scoped `let`/`const`. The few hits were reviewed by hand:
  - AdaptiveCard.qml `widths` and ChatList.qml `sections` (`v`, `pg`): the same name is declared in exclusive branches, each assigned before use. Same behaviour.
  - PerfTest.qml receive step, and HarnessTimers.qml mention-edit backspaces: a loop's callbacks captured the per-iteration value. That value now goes in as an argument to a small arrow, so each callback still keeps its own.
  - PerfTest.qml convscroll: `loadAll` is now defined after `scroll`, which it calls. It is still invoked after both exist, so behaviour is the same, and qmllint has no `var-used-before-declaration` to report.
- **Allow-list ids:** two RichText bindings whose text changed have new ids in `desktop/tests/qml_rich_text_allow.mjs`: AdaptiveCard.qml's inline runs and VideoClipRecorder.qml's teleprompter. The JavaScript tests pass (336/336).

## Baseline

The findings this uncovers are **existing debt that was hidden, not new code**: +16,649 findings (16,193 → 32,842) in 56 baseline entries. They are 15,386 `[unqualified]`, 1,140 `[missing-property]`, 74 `[incompatible-type]`, 28 `[import]`, 14 `[use-proper-function]` and 7 `[unresolved-type]`.
- **Examples:** Conversation.qml goes from 0 to 1,676, CalendarView.qml from 4 to 1,072, ChatList.qml from 0 to 698, PeoplePane.qml from 0 to 211.
- **Code merged meanwhile:** that includes code merged into these files while they were unlinted, up to this PR's base.
- **How they were recorded:** with `tools/lint/qmllint.py --update <the 60 files>` and qmllint 6.10.2 (Qt 6.10.2), the same Ubuntu 26.04 Qt as CI's container. Only those files' entries changed, the version string is unchanged, and nothing else was lowered.
- **Not fixed here:** this PR doesn't fix them. That would be a huge rewrite, and many open PRs touch these files.

**Note for open PRs:** a PR that adds a nested `let`/`const` to any QML file now fails the lint, with a message saying what to do. A PR that adds findings to these files after this merges fails as usual.
<!-- SECTION:FINAL_SUMMARY:END -->
