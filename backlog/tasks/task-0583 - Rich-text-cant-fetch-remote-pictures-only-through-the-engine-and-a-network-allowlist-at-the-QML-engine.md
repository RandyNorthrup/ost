---
id: TASK-0583
title: >-
  Rich text can't fetch: remote pictures only through the engine, and a network
  allowlist at the QML engine
status: To Do
assignee: []
created_date: '2026-12-07T01:16:00Z'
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
