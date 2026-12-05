---
id: TASK-0566
title: 'Q25 audit: web page and QML hardening (low findings)'
status: Done
assignee:
  - '@claude-q25-web'
created_date: '2026-12-05T22:46:00Z'
updated_date: '2026-12-05T22:58:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low-severity findings from the Q25 pre-0.5.0 security re-audit in OST's web views, injected scripts and QML, fixed because each is cheap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Service Markdown (Copilot meeting notes, recap template previews) never shows a picture or raw HTML, whatever its code spans, fences or escapes (the safeMarkdown bypasses are covered by tests)
- [x] #2 media_gate.js decides with the built-ins it captured at start (a page replacing navigator.permissions.query can't open the gate) and reads a getUserMedia request's audio and video once
- [x] #3 The app host takes an app's drawn video frames and logs only from the app's own origin, and PowerPoint's Cameo stream takes frames only from its host page, with a size limit
- [x] #4 OneDrive Copilot's knowledge-agent tool addresses are parsed as URLs and kept only on Microsoft's CDN host
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. markdown_safe.mjs: drop the line-based code tracking; escape everywhere (every run of ! before [ becomes [, every < becomes &lt;), so no parser differential with md4c is possible; tests for each listed bypass plus an "output never contains ![ or <" property test.
2. media_gate.js: capture permissions.query (bound), Promise.all/resolve/then, Array includes etc. at install; build getUserMedia's constraints as a plain object from one read of audio and video; tests in media_gate.test.mjs (replaced permissions.query, getter constraints).
3. app_host.js: ostTexture out/log also need e.origin === cfg.video.appOrigin; ppt_cameo_stream.js: e.source === window.parent, arrayBuffer instanceof ArrayBuffer, 0 < w,h <= 4096; tests where a harness exists.
4. OdspCopilotPane.qml: knowledge-agent tool URL check moved to qml/ka_tools_url.mjs (URL parse: https, no credentials, default port, host ends in .public.onecdn.static.microsoft on a label boundary) with a node test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #1 markdown_safe.mjs: dropped code tracking. Every run of ! before [ becomes [ and every < becomes &lt;, code included (code then shows &lt; and [ for ![). The output never contains "![" or "<", so md4c can form no image or HTML whatever it decides is code. Links kept. Tests: each listed bypass, real code, and a 5000-input random property test.
- #2 media_gate.js: Reflect.apply, Object.defineProperty/getOwnPropertyDescriptor, Promise and Promise.prototype.then taken at script start; permissions query, its object and PermissionStatus's state getter taken at install (frames made by script ask their maker's). The decision is callback-based with the captured then, the state read through the captured getter (a fake answer fails its brand check). Originals are called through Reflect.apply, so a replaced Function.prototype.call/apply never sees them. getUserMedia (both forms) gets a plain { audio, video } from one read of each; video counts when Chromium would take it as asked (any object, document.all too, or a truthy value). Tests: the page's world is now built inside the vm, with replaced query/state/then/all/includes, call/apply capture, getter constraints.
- #3 app_host.js: ostTexture out/log need e.origin === cfg.video.appOrigin as well as the frame's window. ppt_cameo_stream.js: e.source === window.parent (not top-level), arrayBuffer instanceof ArrayBuffer, 0 < w,h <= 4096, metadata must be an object. Tests: app_host.test.mjs (log lines), new ppt_cameo_stream.test.mjs.
- #4 OdspCopilotPane.qml: tool URLs checked by new qml/ka_tools_url.mjs (URL parse: https, no credentials, default port, host ending in .public.onecdn.static.microsoft on a label boundary, labels [a-z0-9-]); m.urls must be an array of strings. Test: ka_tools_url.test.mjs.
- Ran on testpc2 (WSL has no node; Windows node.exe through interop): all 38 tests in the 5 touched files pass; each new test (11) fails on the old code. The full desktop/tests run there had one failure, the QML text-format lint test, which resolves the qml folder through Windows node's UNC path; the lint itself run with an explicit folder reports nothing. CI runs the full set on Linux.
- Not live-checked in OST (bench quiet window; behaviour is covered by the unit tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardening for four low findings from the Q25 security re-audit in OST's web views, injected scripts and QML.

Changes:
- Service Markdown (markdown_safe.mjs, Copilot notes and recap template previews): no more line-based code tracking, which could disagree with Qt's md4c. Image openers and "<" are escaped everywhere, so no picture or raw HTML can render whatever the input; code shows the escaped characters. Links are unchanged.
- media_gate.js: decides with built-ins captured before page scripts run (permissions query and state getter, Promise then, Reflect.apply), so a page replacing them can't open the device list or reach the original MediaDevices methods; getUserMedia gets a plain object built from one read of audio and video.
- app_host.js: a video app's drawn frames and log lines are taken only from its frame on the app's own origin. ppt_cameo_stream.js: Cameo frames only from the host page (parent), only as an ArrayBuffer, at most 4096 a side.
- OdspCopilotPane.qml: knowledge-agent tool URLs checked on the parsed URL (new ka_tools_url.mjs): https, no credentials, default port, host under .public.onecdn.static.microsoft on a label boundary.

Tests: markdown_safe, media_gate, app_host tests extended; new ppt_cameo_stream and ka_tools_url tests. All pass; each new test fails on the old code (run on testpc2).

Not live-checked in OST; Qt's QML URL object is already used by pinned_nav.mjs and app_auth_domain.mjs.
<!-- SECTION:FINAL_SUMMARY:END -->
