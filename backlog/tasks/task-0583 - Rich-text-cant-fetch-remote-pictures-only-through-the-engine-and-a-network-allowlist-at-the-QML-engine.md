---
id: TASK-0583
title: >-
  Rich text can't fetch: remote pictures only through the engine, and a network
  allowlist at the QML engine
status: Done
assignee:
  - '@claude'
created_date: '2026-12-07T01:16:00Z'
updated_date: '2026-12-07T19:07:00Z'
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
- [x] #1 No QML Image, AnimatedImage or BorderImage loads a remote address directly; each goes through the engine's checked fetch or an image provider (a lint enforces it)
- [x] #2 The QML engine's network access manager refuses any http(s) request outside the allowlist, so markup in rich text can't fetch from elsewhere (tested with a Text showing an <img> and a background-image)
- [x] #3 Rich text's file: pictures are limited to OST's own cache and assets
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

Part 2 (branch task-0583-rich-text-backstop, stacked on part 1):
- desktop/src/netguard.cpp: QQmlNetworkAccessManagerFactory whose manager allows only https to six Microsoft static hosts by exact name; refuses plain http, other ports, credentials, every address literal (loopback/private/link-local and the rest), localhost and redirects off the list; refused requests get a ContentAccessDenied reply, logged once per host (ost.net).
- Rich text file: pictures: an application event filter catches each Text/TextEdit QTextDocument as Qt creates it and gives it a QTextDocument parent whose loadResource reads files only from OST cache and runtime folders (canonical paths) and answers a transparent dot otherwise. Qt StyledText <img> (QQuickPixmap) is covered by the network allowlist only.
- Meeting form inline pictures shown from OST copy; GIF picked into the compose box shown from the cached preview.
- --net-guard-test (CI, offscreen): <img>, CSS background-image, table background, Markdown and XHR against a local server, a host off the list and files outside the cache: PASS (0 connections, 7 requests and 5 files refused).
- Live (linuxlt, OST Test 2): Store, devices, Manage apps, Events, Recaps, Activity, GIF picker all render, no refusal logged; Store home and Headsets match Teams desktop on testpc1.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Defense-in-depth backstop for markup in Qt rich text (hardening, TASK-0583), in two PRs.

Part 1 (#290): every QML Image/AnimatedImage/BorderImage that loaded an http(s) address itself now shows the engine checked fetch result (backend.picture / backend.appPicture through the card picture path, FunAnimation through backend.funImage), cached on disk, with a synchronous hit for kept files and coalesced landing bumps. desktop/tests/qml_remote_image.mjs (JavaScript tests job) fails on any new direct remote source.

Part 2 (#291, after #290): the QML engine network access manager allows only https to a short list of Microsoft static hosts and refuses address literals, localhost, plain http and off-list redirects; rich text reads file: pictures only from OST cache and runtime folders. --net-guard-test in CI checks both with <img>, background-image, table background, Markdown and XHR.

Tests: node lint tests, Rust unit tests (allowlist, picture sources, kept pictures), --net-guard-test, live checks on linuxlt against Teams desktop on testpc1.
<!-- SECTION:FINAL_SUMMARY:END -->
