---
id: TASK-1274
title: >-
  A web app closed before its page is ready leaves no late calls and no errors
  in the log
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T04:24:00Z'
updated_date: '2026-12-27T05:04:00Z'
labels:
  - bug
  - qml
dependencies: []
references:
  - desktop/qml/WebApp.qml
  - desktop/tests/tst_web_app_closed_early.qml
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On a slow computer, or for the first web page after a start, a web app's view waits until its two QML files (WebProfile.qml, WebAppWeb.qml) are compiled in the background. If the app's page is closed before that, WebApp.qml still gets the answer: the log says "WebApp.qml:745: TypeError: Cannot read property 'ready' of null", once for each file. Seen in a mocked run of main 4976b6cbc on 2026-12-27.

Read and tried in a QML test on Qt 6.11.2 (2026-12-27):
- Closed earlier than the compile ends: only the log lines. No view is made and the web profile isn't opened, but the two compile objects outlive the page.
- Closed in the very moment the compile ends, in a Loader (a view, a pane, a dialog): "Property 'makeView' ... is not a function", no view.
- A Teams app's page in a Loader, closed before Qt's web channel script arrives: line 752, "Property 'startHost' ... is not a function".
- Closed with destroy() in that very moment: a view is made for the page and goes with it in the same turn.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A page closed before its view's files are compiled, or in the moment they are, gets no call and logs no error; the compile objects go with it
- [x] #2 A Teams app's page closed before the web channel script arrives drops the request
- [x] #3 A QML test closes pages at both moments: red on the code before the fix, green after, on Qt 6.10.2 and 6.11.2
- [x] #4 A web app that stays open still gets its page
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce: close the page before and in the moment its files are ready. 2. The compile objects belong to the page; from its end it hears neither them nor the request. 3. A QML test for both moments, red before. 4. The app itself: an open page still gets its content.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What happened (QML tests on Qt 6.11.2, 2026-12-27): a page closed before WebProfile.qml and WebAppWeb.qml were compiled was still called when they were ready. Closed earlier: "Cannot read property 'ready' of null" (WebApp.qml:745), once a file; no view, no web profile opened, but the two compile objects outlived the page. Closed by a Loader in the moment the compile ended: "Property 'makeView' ... is not a function". A Teams app's page in a Loader had the same with Qt's web channel script (line 752, 'startHost').

Fix: the compile objects are the page's own (Qt.createComponent's third argument) and go with it; from Component.onDestruction on the page hears neither them nor the request, which is dropped, as LoopPage.qml does it.

Left as it is, the one exception to AC 1: a page closed with destroy() in the moment the compile ends still makes a view (the page can't see that destroy() was called on it); the view belongs to the page's Loader and so goes with the page (by reading, not shown by a test). Qt.callLater doesn't help: it only moves the moment, and for a page in a Loader its call comes after the page's context is gone, where Loader.setSource crashes in Qt 6.11.2 (QQuickLoader::setSourceUrlHelper).

AC 1-3: desktop/tests/tst_web_app_closed_early.qml, one page closed while the files are compiled, one in the moment they are ready, one with destroy(), and a Teams app's page with its request. Red on main's WebApp.qml, green with the fix, on Qt 6.11.2 and 6.10.2 (tools/ci/qml-tests.sh; bin/qml-tests-610); red too with only the owner changed.
AC 4: in the app itself (cloud run 1274, 838fc2498 on 619f626e5, Qt 6.10.2 with its web engine, no account, no network; one build, main's WebApp.qml and the fix's in turn, three starts each): pages left open got their view, content and an answer to JavaScript in all six; the pages closed early gave two errors a start on main, none with the fix. The first page waited for the compile; the Teams page may have got its view at once, so its waiting is shown by the QML test's code path only. A planted fault (the waiting page never makes its view) failed four of the checks. The run's exit statuses say nothing: outside --harness-modes-check main drops a harness run's QML status (main.rs), so the log's "WEBOPEN END fails" line is the result. The same run: 182 QML test files and QML lint pass, the new test is red on main's file. Afterwards rebased on aa9513c17 (#1109 changed WebApp.qml elsewhere; same diff), the test repeated on both Qt versions.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A web app closed before its page is ready is no longer called afterwards: its compile objects go with it and its request is dropped. Tests on Qt 6.10.2 and 6.11.2, and starts of the app with a web engine.
<!-- SECTION:FINAL_SUMMARY:END -->
