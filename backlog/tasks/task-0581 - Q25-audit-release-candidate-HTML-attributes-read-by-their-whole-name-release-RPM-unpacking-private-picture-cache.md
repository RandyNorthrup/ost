---
id: TASK-0581
title: >-
  Q25 audit release candidate: HTML attributes read by their whole name; release
  RPM unpacking; private picture cache
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-06T23:54:00Z'
updated_date: '2026-12-07T00:00:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 release-candidate pass (main 1a68a246). The meeting form read a file link's icon and address out of the sanitized invite body with patterns that match the last src= or href= in a tag, a data-src or data-href marker included (html_safe keeps data-* attributes as Outlook's and Teams' markers). The form then wrote that value into its rich-text editor as a picture, which Qt loads when the event opens. Other QML and Rust readers of HTML attributes had the same kind of pattern. Also from that pass: the release job unpacked RPMs with cpio without refusing paths outside its folder, and cached pictures were written with default modes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The meeting form's file links take their icon only from the image's own src, and only when it is a raster data: picture; their address only from the link's own href
- [x] #2 No QML, JavaScript or Rust reader of HTML attributes takes a data-src, data-href, data-id or similar marker for src, href or id (one attribute reader each side, tested)
- [x] #3 A test of the meeting form's body handling on the crafted invite (and a data-href) fails without the fix and passes with it
- [x] #4 The release job refuses an RPM with an absolute path, a .. part or a path under one of its own symbolic links, and cpio keeps absolute names inside its folder; Fedora 45's image is pinned by digest
- [x] #5 Cached pictures, GIFs and emoticons are written 0600 in 0700 folders (tested)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Release-candidate pass #2, verified: html_safe::sanitize (RICH) keeps an Outlook link entity whose icon carries src="data:..." and data-src="https://..." (temporary test on testpc2 at 1a68a246); MeetingForm.keepBodyParts/fileLinkShown on that output gave <img src="https://attacker.example/track.png"> in the TextEdit.RichText editor (the regex /<img\b[^>]*\bsrc="([^"]*)"/ takes the last src=, \b matching after the "-" of data-src).
- Fix: desktop/qml/html_attr.mjs reads a tag's attributes in order by their whole name (tagAttr); keepBodyParts and fileLinkShown live there (MeetingForm calls them); an icon is kept only when its src is a raster data: picture. The embedded Loop link's href (MeetingForm), the put-back picture regex (\ssrc), and the Shared tab's link list (Conversation.qml, linkHrefs) read attributes the same way.
- Rust: api::tag_attr replaces messages.rs and url_preview.rs attr(), which found "name=" anywhere (data-src included).
- Sweep: other QML regexes read Qt's own formatted text or OST's own mention links anchored at the tag start (ComposeBox, TitleBar, SettingsView chips, HarnessTimers), so a data- marker can't reach them.
- Tests: desktop/tests/html_attr.test.mjs (7); the old QML logic fails its data-src, data-href and message-link cases (checked with a temporary copy, removed). api::tag_attr_tests; a data-src sticker case in gifs_and_stickers_are_media; 119 Rust tests on testpc2 pass; qmllint: 0 above baseline.
- Release job (RC #1, low): rpm_unpack lists the payload first and refuses absolute paths, .. parts and paths under the package's own symlinks, then cpio -idm --no-absolute-filenames. Checked with crafted archives (absolute, .., through a symlink refused; a normal one unpacked). fedora:45 pinned by digest (sha256:a7d72ba2...); Tumbleweed stays on its tag (rolling, per the workflow's supply-chain note).
- Picture cache (RC #12): files were 0644 in 0755 folders, inside ~/.cache/ost which OST makes 0700 at start, so not reachable by others. Now written with private_fs::write_private (0600) after create_private_dir on the folder (0700); tested in card_pictures_from_teams_go_with_the_skype_token_and_are_kept.
- First release with the event body as rich text in the meeting form: v0.2.0 (desktop/qml/MeetingForm.qml: onDetailChanged/setBody into a TextEdit.RichText; src/api/calendar.rs:601 passed the raw body/content). v0.1.0 has no such form. In 0.2.0 to 0.4.2 there was no sanitizer, so any <img> in an invite body loaded.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
From the Q25 release-candidate pass (main 1a68a246). The meeting form read a file link's icon and address out of the sanitized invite body with patterns that match the last src= or href= in a tag, a data-src or data-href marker included (html_safe keeps data-* attributes as Outlook's and Teams' markers). The form then wrote that value into its rich-text editor as a picture, which Qt loads when the event opens. Other QML and Rust readers of HTML attributes had the same kind of pattern. Also from that pass: the release job unpacked RPMs with cpio without refusing paths outside its folder, and cached pictures were written with default modes.
<!-- SECTION:FINAL_SUMMARY:END -->
