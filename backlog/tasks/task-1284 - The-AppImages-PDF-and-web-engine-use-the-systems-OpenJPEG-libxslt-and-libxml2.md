---
id: TASK-1284
title: >-
  The AppImage's PDF and web engine use the system's OpenJPEG, libxslt and
  libxml2
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T05:47:00Z'
updated_date: '2026-12-28T09:33:00Z'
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
- [x] #1 For each of the three OpenJPEG records the notes say whether the copy in Qt's and Chromium's own sources (at the QtWebEngine version we build) has the fix, with the commit or patch file.
- [x] #2 The AppImage ships, for each of the three, one of: Qt's or Chromium's own copy with the fix, a newer library with the fix, or Ubuntu's fixed package. Where none exists the notes say so, with the date checked.
- [x] #3 A PDF with a crafted JPEG 2000 picture can't take OST down: the preview is drawn in a process of its own with a time limit and a memory limit, and shows OST's "no preview" state when a limit is hit. A test uses a file we made ourselves.
- [x] #4 A PDF page is drawn with a limit on its size and on the memory it may use, whatever the library does. A test has a page over each limit.
- [ ] #5 The VEX says "fixed" for a record only when the shipped file is proven to have the fix (its version, or the fixed code found in the build), with that evidence in triage.json.
- [ ] #6 The VEX is made again in full after the change, and the libraries that left the bundle are gone from the SBOM.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: #3 and #4. A PDF preview's pages are drawn by a process of their own (ost-desktop --pdf-pages; pdf_child.rs, pdf_protocol.rs, pdf_pages.rs, pdfpages.cpp) with a memory limit of 1 GiB, 25 s of CPU time for a page, 30 s for an answer and 16 million pixels at most; it can open no file but the shared fonts and start nothing. OST checks every size in an answer, and shows "No preview available" for a page or a document that can't be drawn. Tests on PDFs they write themselves: a page of enormous size, a JPEG 2000 picture that says it is 60,000 pixels square, and documents that go over the memory and the time limit; each red without its limit. #1, #2, #5 and #6, the bundled libraries, are open.

tst_core_window_sections.qml (CoreAppWindow.qml, which reaches the file preview through OneDriveView.qml) ended with a crash in 1 of 20 runs of the first cloud run, and in 0 of 20 on main. Run again for 80 minutes on Qt 6.10.2, in turn: 0 of 623 with this change, 0 of 621 without. The cause isn't known.

#1 and #2, checked on 2026-12-27 and again on 2026-12-28. The AppImage's QtWebEngine is 6.140.1; its Chromium sources (qtwebengine-chromium 06cf2ce69114) carry PDFium's own copy of OpenJPEG, 2.5.3 (210a8a5690d0) with 22 patches. The AppImage bundles Ubuntu's 2.5.4.
- CVE-2019-6988: fixed in both. OpenJPEG's commit f3ee448815eb (in 2.4.0 and later) refuses such a picture while it reads the header. The check is in PDFium's copy (j2k.c:11055) and in 2.5.4: the record's own sample, run on the bundled 2.5.4, ends with that check's error. The commit doesn't name the record; the sample and upstream's issue 1178 connect them.
- CVE-2023-39328: no fix anywhere. Upstream's issue 1471 is open, its pull request 1470 was closed without a merge, the newest release is 2.5.4, and none of PDFium's patches is about it.
- CVE-2023-39329: no fix anywhere. Upstream's issue 1474 is open, and none of PDFium's patches is about it.
- OSV.dev lists no fixed Ubuntu 26.04 package for any of the three. Ubuntu's tracker has the two of 2023 as deferred.
So building QtWebEngine with its own OpenJPEG would gain nothing for the two open ones, and the bundle stays as it is. What helps against them is the preview's own process with its limits (#3, #4).
#5 and #6 are open: CVE-2019-6988 can go to "fixed" with the evidence above. The VEX is made again in full once main has the decisions on OpenSSL's records that the 0.6 releases carry; without them it would list those as undecided. No library left the bundle, so the SBOM keeps its list.
<!-- SECTION:NOTES:END -->
