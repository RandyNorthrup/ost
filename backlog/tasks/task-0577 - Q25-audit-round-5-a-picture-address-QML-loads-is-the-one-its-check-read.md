---
id: TASK-0577
title: 'Q25 audit round 5: a picture address QML loads is the one its check read'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-06T06:52:00Z'
updated_date: '2026-12-06T06:57:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 re-audit round 5 (main 1154481b). The engine checks a message's GIF or sticker address (and a store app's icon) with WHATWG URL parsing, then hands QML the address as it came. QML loads pictures through Qt's QUrl, which reads some addresses differently: in https://allowed\@other/x.gif the check sees the allowed host and Qt fetches the other one. So anyone who can post in a chat could make OST fetch any host, internal ones included, with no click.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A GIF, sticker or store icon address with a backslash, user info, a port, whitespace or a control character isn't loaded; an accepted one reaches QML as parsed
- [x] #2 One shared helper (api::qt_picture_url) makes that check, with tests that fail without it
- [x] #3 Every other place a remote address reaches a Qt picture loader was checked: either fetched by the engine, which parses as the check does, or has no host rule to bypass
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Verified on Qt 6 (testpc2, a five-line QUrl program): https://teams.public.onecdn.static.microsoft\@attacker.example/x.gif gives host attacker.example; with \@127.0.0.1:8443 host 127.0.0.1 port 8443. The url crate (WHATWG) reads the first host.
- Sinks: message_media (Conversation.qml and PostBody.qml AnimatedImage), the edit path (compose rich editor img src), store::safe_icon (StoreView Image). Present since v0.1.0.
- api::qt_picture_url: refuses backslash, whitespace, control characters, user info and ports, checks the host, returns the address as parsed.
- Checked and unaffected: url preview pictures and card images (fetched by the engine through cardImage, same parser); presenter backgrounds (#271, canonical, no backslash or @); https_only icons (no host rule to bypass); FunPicker previews (Giphy search results); QML deep-link regexes (need / after the host).
- Tests on testpc2: gifs_and_stickers_are_media, icons_come_only_from_microsoft_over_https and four neighbours pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A picture address QML loads is the one its check read (round 5 of the Q25 audit).

- api::qt_picture_url checks the host and refuses addresses Qt reads differently from WHATWG (backslash, user info, port, whitespace, control characters), returning the parsed address.
- Message GIFs and stickers (timeline and edit) and store app icons use it.
- Tests: gifs_and_stickers_are_media, icons_come_only_from_microsoft_over_https.
<!-- SECTION:FINAL_SUMMARY:END -->
