---
id: TASK-0583
title: >-
  Rich text can't fetch: remote pictures only through the engine, and a network
  allowlist at the QML engine
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-07T01:16:00Z'
updated_date: '2026-12-07T18:33:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 audit (GHSA-j48f, GHSA-j6mx and the Meeting info body all let markup in Qt rich text load a picture from anywhere). A backstop at the QML engine would stop the whole class. Qt Text and TextEdit load a document's images through QQuickPixmap, the same path as Image, so a QQmlNetworkAccessManagerFactory can't tell them apart, and file: pictures don't go through the network manager at all. About 100 QML Image, AnimatedImage and BorderImage sources still load remote addresses directly: Teams CDN artwork, app catalog and bot icons, device pictures, banners, avatars and Copilot pictures (counted 2026-12-06). First move those to the engine's checked fetch (cardImage, funImage or an image provider), then give the engine a network access manager that refuses http(s) requests outside a short allowlist of Microsoft's static hosts, and refuses all private and loopback addresses. Estimated size: 3 to 5 days (one pass over every remote image source, then the factory and its tests).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No QML Image, AnimatedImage or BorderImage loads a remote address directly; each goes through the engine's checked fetch or an image provider (a lint enforces it)
- [ ] #2 The QML engine's network access manager refuses any http(s) request outside the allowlist, so markup in rich text can't fetch from elsewhere (tested with a Text showing an <img> and a background-image)
- [ ] #3 Rich text's file: pictures are limited to OST's own cache and assets
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inventory every Image/AnimatedImage/BorderImage source and trace what it shows today (local cache file, bundled asset, or remote http(s) with host).
2. PR (b): route every remote source through the engine's checked fetch (cardImage/funImage, plus a passthrough helper for wrappers that also take local assets and a catalog variant that keeps app-icon SVGs); keep caching as the card path does, add a synchronous disk hit and coalesced version bumps so nothing blocks or churns; add the qml_remote_image lint (node test in CI) with a reviewed allowlist for local-only dynamic sources.
3. PR (a), landing after (b): QQmlNetworkAccessManagerFactory on the QML engine whose manager refuses http(s) outside a short Microsoft static-host allowlist and any loopback/private/link-local/IP-literal host; a QTextDocument default resource provider that limits rich text's file: pictures to OST's cache and bundled assets. Offscreen test: a Text with an <img> and a CSS background-image.
4. Live checks on a test PC against Teams desktop: chat, activity, apps/store, calendar, call window, Copilot, devices.
5. PR hygiene: Codex findings fixed and resolved, DRY merge gate.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (part 1, branch task-0583-picture-fetch):
- Traced every Image/AnimatedImage/BorderImage source (about 275; 81 loaded remote addresses: Teams/OneCDN artwork, app catalog and bot icons, device pictures, Hubble stock pictures, Stream effect art, GIFs, Copilot and Plans art).
- backend.picture / backend.appPicture route https through the existing card picture fetch (public addresses, caps, raster or Microsoft-static SVG; app icons may be SVG) and keep it in the disk cache; a kept copy is found synchronously and landings are coalesced into one emoticonsVersion bump. GIFs and stickers go through FunAnimation (backend.funImage, pinned while shown).
- desktop/tests/qml_remote_image.mjs lint (JavaScript tests job) with a reviewed allowlist of local-only sources (qml_remote_image_allow.mjs).
- Part 2 (engine network allowlist, rich-text file guard) is stacked on this branch.
<!-- SECTION:NOTES:END -->
