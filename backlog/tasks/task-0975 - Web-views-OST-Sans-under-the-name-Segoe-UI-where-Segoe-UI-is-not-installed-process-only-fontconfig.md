---
id: TASK-0975
title: >-
  Web views: OST Sans under the name Segoe UI where Segoe UI is not installed
  (process-only fontconfig)
status: To Do
assignee: []
created_date: '2026-12-22T07:10:00Z'
labels:
  - desktop
  - fonts
  - webengine
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0936. Web pages ask for "Segoe UI" first: Loop's tokens, OneDrive's chat configuration (desktop/src/odsp_chat_configure.json) and Microsoft's other pages. Where Segoe UI isn't installed, Qt WebEngine falls back to the system's sans font. cal46 (2026-12-21, testpc1) measured Loop's text in OST's invitation card at about 1.2x the width of the same text in Teams. OST's own UI already avoids this: it ships OST Sans, which has Segoe UI's widths (TASK-0727; Theme.qml uses Segoe UI where installed, TASK-0197). Its web views don't get it.

Built so far: nothing for web views. Main.qml loads OST Sans with FontLoader from the app's resources. Qt registers those faces in fontconfig with a resource path, which Chromium can't open, and no fontconfig rule maps "Segoe UI" to OST Sans.

What the code shows (Chromium ui/gfx/linux/fontconfig_util.cc, main): Chromium's GlobalFontConfig uses fontconfig's *current* config (FcConfigGetCurrent plus a reference). It doesn't load its own, and it checks later that the current config is still that one. In Qt WebEngine the browser side runs in OST's process, and renderers ask it for fonts. So fonts and rules added to the current config in OST's process before the first web view should reach every web view. Nothing is written to the user's fontconfig files, and no FONTCONFIG_FILE is exported to child processes (xdg-open, browsers, players).

Two routes, to be compared:
(a) In-process fontconfig (preferred). At start-up, only on Linux and only when Segoe UI isn't installed:
  - write OST Sans's faces from the resources to OST's cache folder (only when missing or changed);
  - add them with FcConfigAppFontAddFile;
  - load an alias rule with FcConfigParseAndLoadFromMemory: family "Segoe UI" (and "Segoe UI Web (West European)", where Microsoft's pages name it), binding "same", prefer OST Sans.
  All of this runs before the first web view. The config is never replaced with FcConfigSetCurrent (Chromium checks it).
(b) An @font-face in the page: a user script in every frame, src local('OST Sans') or a data: URL. It reaches only pages we script, and page CSPs (font-src, style-src; Loop is cross-origin in an iframe) can block it. local() still needs (a)'s file registration. Kept only as a fallback if (a) fails.

First check: whether Loop loads its own web font. If Loop's CSS has an @font-face for "Segoe UI Web (West European)" (Fabric's CDN font), Chromium would already download the real Segoe UI for those pages, and the alias must not take precedence over a page's own web font. Fontconfig aliases only affect system font lookup, so an @font-face still wins. The TASK-0936 harness dump (document.fonts, @font-face rules, computed font-family) answers this in OST and Teams.

macOS (Core Text) and Windows (Segoe UI installed) are out of scope; note what macOS would need.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Checked and noted first: whether Loop (and OneDrive) load their own Segoe UI web font, from document.fonts and @font-face in OST and in Teams
- [ ] #2 On Linux without Segoe UI, a web view rendering font-family "Segoe UI" uses OST Sans: the computed font and the measured width of a fixed string match OST Sans in a page and in Loop, live on a test box
- [ ] #3 A page with its own @font-face keeps it; with Segoe UI installed nothing changes
- [ ] #4 Nothing outside OST changes: no file under ~/.config/fontconfig or /etc/fonts, no FONTCONFIG_FILE or FONTCONFIG_PATH in child processes, fc-match "Segoe UI" in a shell unchanged before and after an OST run
- [ ] #5 Start-up cost measured before and after (the font files written once, the cache folder reused)
<!-- AC:END -->
