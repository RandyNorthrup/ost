---
id: TASK-1284
title: >-
  The AppImage's PDF and web engine use the system's OpenJPEG, libxslt and
  libxml2
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T05:47:00Z'
labels:
  - security
  - packaging
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The AppImage's libQt6Pdf.so.6 loads libopenjp2.so.7, and its libQt6WebEngineCore.so.6 loads libopenjp2.so.7, libxslt.so.1 and libxml2.so.16 (readelf -d on release dry run 51918311773's AppImage; 0.6.9 bundles the same package versions). The files are Ubuntu 26.04's: libopenjp2-7 2.5.4-1ubuntu0.2, libxslt1.1 1.1.45-0.1, libxml2-16 2.15.2+dfsg-0.1ubuntu0.3.
Three records affect OST: CVE-2019-6988, CVE-2023-39328 and CVE-2023-39329 (OpenJPEG). A crafted JPEG 2000 picture uses up memory or time, and PDFs that other people send reach it. OSV.dev listed no fixed Ubuntu 26.04 package on 2026-12-27. Found by TASK-0987.
The records on libxslt and libxml2 don't affect OST (triage.json says why): CVE-2025-7425 is fixed in the bundled libxml2, and OST never runs the code of CVE-2026-137067, CVE-2026-137075 and CVE-2026-137082.
A PDF preview is drawn inside OST's own process: desktop/qml/PreviewBody.qml, PdfDocument and PdfPageImage. A picture that uses up the memory therefore hits all of OST, not only the preview. This is read from the code, not tried.
desktop/packaging/qtwebengine/qtwebengine-build.yml sets webengine_system_ffmpeg=OFF and says nothing about the other libraries, so configure's own choice applies.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For each of the three OpenJPEG records the notes say whether the copy in Qt's and Chromium's own sources (at the QtWebEngine version we build) has the fix, with the commit or patch file.
- [ ] #2 The AppImage ships, for each of the three, one of: Qt's or Chromium's own copy with the fix, a newer library with the fix, or Ubuntu's fixed package. Where none exists the notes say so, with the date checked.
- [ ] #3 A PDF with a crafted JPEG 2000 picture can't take OST down: the preview is drawn in a process of its own with a time limit and a memory limit, and shows OST's "no preview" state when a limit is hit. A test uses a file we made ourselves.
- [ ] #4 A PDF page is drawn with a limit on its size and on the memory it may use, whatever the library does. A test has a page over each limit.
- [ ] #5 The VEX says "fixed" for a record only when the shipped file is proven to have the fix (its version, or the fixed code found in the build), with that evidence in triage.json.
- [ ] #6 The VEX is made again in full after the change, and the libraries that left the bundle are gone from the SBOM.
<!-- AC:END -->
