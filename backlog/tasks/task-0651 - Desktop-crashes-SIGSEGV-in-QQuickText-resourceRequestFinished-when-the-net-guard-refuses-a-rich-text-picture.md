---
id: TASK-0651
title: >-
  Desktop crashes (SIGSEGV in QQuickText::resourceRequestFinished) when the net
  guard refuses a rich-text picture
status: Done
assignee:
  - '@task-0651-agent'
created_date: '2026-12-09T06:16:00Z'
updated_date: '2026-12-09T07:27:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CI's Build and test job crashed in the TASK-0583 net guard harness check on PR #324 (run 48231230137, attempt 1, job "Build and test", step "--net-guard-test", 2026-12-09 05:44 UTC; the same job passed on the PR's previous head and on main 321cf427, so it is intermittent). PR #324 changes only docs and CI shell scripts, so the crash is in main's code and can happen to users: a QML Text with rich text whose picture the net guard refuses (TASK-0583) can crash the app.

Harness output before the crash:
  ost.net: refused a rich-text file outside OST's folders in: /__w/_temp/net-guard-test
  ost.net: refused a request from QML to: 127.0.0.1
  ost.net: refused a rich-text file outside OST's folders in: /__w/_temp/net-guard-cache/ost/net-guard-test
  ost.net: refused a request from QML to: pictures.invalid
  qrc:/qt/qml/com/ost/desktop/qml/NetGuardTest.qml:17:9: QML Text: Not on OST's network allowlist
  OST crash: signal 11; native stack:
    libQt6Quick.so.6 QQuickPixmap::status() const +0xe
    libQt6Quick.so.6 QQuickPixmap::isError() const +0xd
    libQt6Quick.so.6 QQuickText::resourceRequestFinished() +0xa3
    ... QCoreApplicationPrivate::sendPostedEvents ... QEventDispatcherGlib ... QCoreApplication::exec ... ost-desktop main
Then "Segmentation fault (core dumped)", exit 139.

Looks like QQuickText handling the finished signal of an image request after its QQuickPixmap is gone (a refused request finishing synchronously or twice, or the Text's resource list changing while the reply is queued). The full job log is saved at ~/ost-badge-logs/ci-48231230137-attempt1-build-and-test.log on Randy's laptop (GitHub keeps attempt 1 of that run too).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The crash is reproduced (for example by running --net-guard-test in a loop, or under ASan) and its cause found
- [x] #2 A refused rich-text picture never crashes OST; the fix is in OST's code, or a Qt bug is worked around and reported upstream
- [x] #3 The net guard harness check passes repeatedly (for example 50 runs in a row) in CI's configuration
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce: loop --net-guard-test on testpc1 WSL (CI config: offscreen, software); standalone Qt program to isolate.
2. Root cause from Qt 6.10.2 sources (qquicktext.cpp, qquickpixmapcache.cpp).
3. Fix in desktop/src/netguard.cpp: the rich-text resource guard answers refused http(s) pictures itself (no QQuickPixmap download), same allow/refuse verdicts.
4. Regression: harness counts rich-text picture refusals apart from the network manager, plus a stress of 16 Texts x 60 rounds x 3 refused pictures; prove it fails without the fix and passes 50+ runs with it.
5. Scoreboard rows (chat open, image-heavy views): check unaffected.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause (Qt, not OST's reply): QQuickText::resourceRequestFinished() (Qt 6.10.2, unchanged on dev) lets loadResource() delete and erase a failed job; when that job is at index 0 with more jobs queued, QList's front erase only moves begin, so the loop's iterator still points at the deleted QQuickPixmap and status() reads freed memory. QQuickPixmapReader takes jobs LIFO, so it only hits when the reader thread wakes before the Text queued its other pictures: intermittent. QQuickTextEdit breaks after each erase and is safe; StyledText's path is safe.
- RefusedReply's lifecycle was already QNAM-like (finished at once, signals queued); not the cause.
- Standalone Qt-only repro (no OST code): two failing rich-text pictures, first fails first: 20/20 SIGSEGV with CI's exact stack (status+0xe, isError+0xd, resourceRequestFinished+0xa3); reversed order 10/10 survive.
- OST repro, testpc1 WSL, CI command (offscreen, software): main + the new stress test: 29/30 crash with CI's stack, 1 died without a result; with the fix: 60/60 pass (server-connections=0, refused-requests=1 (XHR), refused-pictures=2886, refused-files=5).
- Fix: RichTextResources answers refused http(s) resources itself (dot / empty sheet), counted as refused pictures; allowed hosts still go to the item. judge() verdicts unchanged.
- Perf: only rich-text resources with a non-file scheme pass one extra scheme check (once per URL per document, then cached); message pictures are data: URIs. Refused pictures now skip the pixmap reader. Chat open and image-heavy rows unaffected.
- Upstream: Qt bug report drafted for the coordinator (needs a Qt account).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A rich-text picture refused by the net guard (TASK-0583) can no longer crash OST.

Cause: a Qt bug. QQuickText::resourceRequestFinished() (Qt 6.10.2, unchanged on dev) reads a freed QQuickPixmap when the first of a document's several picture downloads fails before the others finish. The guard failed every refused picture as a download, so a Text naming several refused pictures crashed whenever the pixmap reader failed the first one first.

Fix: desktop/src/netguard.cpp. The rich-text resource guard answers refused http(s) pictures and style sheets itself, as it already did for files outside OST's folders, so no download is started. The allow/refuse verdicts are unchanged.

Tests: --net-guard-test counts rich-text picture refusals apart from the network manager's and stresses 16 Texts x 60 rounds x 3 refused pictures. Without the fix: 29/30 crash with CI's stack, and the check fails every run. With the fix: 60/60 pass in CI's configuration on testpc1.
<!-- SECTION:FINAL_SUMMARY:END -->
