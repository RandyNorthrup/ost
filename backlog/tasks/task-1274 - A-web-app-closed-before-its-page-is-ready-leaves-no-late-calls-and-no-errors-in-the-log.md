---
id: TASK-1274
title: >-
  A web app closed before its page is ready leaves no late calls and no errors
  in the log
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T04:24:00Z'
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
- [ ] #1 A page closed before its view's files are compiled, or in the moment they are, gets no call and logs no error; the compile objects go with it
- [ ] #2 A Teams app's page closed before the web channel script arrives drops the request
- [ ] #3 A QML test closes pages at both moments: red on the code before the fix, green after, on Qt 6.10.2 and 6.11.2
- [ ] #4 A web app that stays open still gets its page
<!-- AC:END -->
