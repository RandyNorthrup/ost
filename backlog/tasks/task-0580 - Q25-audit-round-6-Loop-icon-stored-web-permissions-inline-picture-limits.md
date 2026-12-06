---
id: TASK-0580
title: 'Q25 audit round 6: Loop icon, stored web permissions, inline picture limits'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-06T17:22:00Z'
updated_date: '2026-12-06T17:28:00Z'
labels:
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From round 6 of the Q25 re-audit (main 7456bb8d). None of these is a confirmed medium; each closes a gap the round found:
- H-01: a Loop component's icon address went straight to a QML Image (any scheme or host); who can set it isn't shown, so it goes through the engine's picture fetch anyway.
- H-05: Qt keeps a site's location and notification grants on disk and stops asking, so turning an app's permission off in OST didn't withdraw a grant already given (camera and microphone are asked every time).
- H-04: inline message pictures were read without a size cap and handed to QML whatever their format.
- M-01: stage_frame_allowed checked an address Qt reads differently when it holds a backslash or whitespace.
- M-14: the KWin script built from a window title escaped only quotes and backslashes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Loop component's icon is fetched by the engine (https, public hosts, capped, SVG only from Microsoft's static content), never loaded from its address by QML
- [x] #2 Every web permission request reaches OST's check (the profile asks every time), so an app permission turned off takes effect
- [x] #3 An inline message picture is read up to a size cap and shown only if it is a raster picture
- [x] #4 A stage frame address with a backslash, whitespace or control character is refused
- [x] #5 The KWin capture-exclusion script gets the window title as a JSON string
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- H-01: LoopChromeBar's icon Image now uses backend.cardImage (engine fetch: https, public hosts, size and time capped, SVG only from Microsoft static content). Who sets ComponentProperties.iconUrl (Loop/Fluid code or an app manifest) isn't shown in code, so this is hardening.
- H-05: Qt's docs (QWebEnginePermission) say camera and microphone are transient (asked every time); geolocation and notifications are persistent and, once stored, aren't asked again. The profile prototype now sets persistentPermissionsPolicy AskEveryTime (in Qt's QtWebEngine plugins.qmltypes on testpc2 as a property of QQuickWebEngineProfilePrototype).
- H-04: fetch_image reads with ams_get_capped (64 MB) and needs raster bytes (emoticons::is_raster); test images_come_only_from_teams_media_store covers an SVG object.
- M-01: stage_frame_allowed refuses a backslash, whitespace or control characters; test cases added. app_host.js appAddress already refused the user info Qt reads there, so no frame loaded.
- M-14: exclude_from_capture_once puts the title in as script_json.
- Tests on testpc2: 14 passed (stage frames, inline images, emoticons).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
From round 6 of the Q25 re-audit (main 7456bb8d). None of these is a confirmed medium; each closes a gap the round found:
- H-01: a Loop component's icon address went straight to a QML Image (any scheme or host); who can set it isn't shown, so it goes through the engine's picture fetch anyway.
- H-05: Qt keeps a site's location and notification grants on disk and stops asking, so turning an app's permission off in OST didn't withdraw a grant already given (camera and microphone are asked every time).
- H-04: inline message pictures were read without a size cap and handed to QML whatever their format.
- M-01: stage_frame_allowed checked an address Qt reads differently when it holds a backslash or whitespace.
- M-14: the KWin script built from a window title escaped only quotes and backslashes.
<!-- SECTION:FINAL_SUMMARY:END -->
