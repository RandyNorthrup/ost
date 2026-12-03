---
id: TASK-0508
title: >-
  Security: one Rust HTML sanitizer for every remote HTML field; ids
  percent-encoded in API paths (review Q11)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T14:25:00Z'
updated_date: '2026-12-03T17:16:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Security review batch 2 (C-03 Rust side, H-04, M-01.2, M-06 lang) and the #187 leftover. Remote HTML (calendar bodies, event descriptions and email templates, meeting info, presence notes, Copilot output, app link and connector cards) reached Qt rich text through ad-hoc or QML regex cleaners with known bypasses (ConnectorCard's single-pass regex, body_for_display's comment split, attributes never stripped), so a remote sender could make OST load remote or file:// images on view. strip_html kept style/script bodies. Ids went into chat-service URL paths unencoded outside messages.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One html5ever-based allowlist sanitizer in Rust renders every remote HTML field: no remote images, no file:, no javascript:/data: except raster data images, no event handlers, no style url()/hiding tricks
- [x] #2 The QML and denylist cleaners it replaces are gone (ConnectorCard cleanHtml, PersonalEventPage head strip, body_for_display's string strippers) and the 11 PENDING rich-text allowlist entries are cleared
- [x] #3 strip_html is parser-based and drops style/script bodies; compose_blocks filters a code block's lang
- [x] #4 url_preview keeps only Teams' proxy thumbnails (thumbnail_allowed is used) and the QML regex is gone
- [x] #5 Every id put into an API URL path is percent-encoded with one shared helper
- [x] #6 Unit tests for each bypass (comment split, on* handlers, javascript:, remote images, file:, SVG); fuzz target updated and run 10 minutes
- [x] #7 Live check on linuxlt: an event with a crafted description renders formatted with no network fetch
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. html5ever tokenizer-based allowlist sanitizer src/html_safe.rs (sanitize, text, policies)
2. Route calendar/events/meeting_info/presence/copilot/cards through it; strip_html parser-based
3. QML: backend.safeHtml for AppLinkCard/ConnectorCard; drop QML cleaners; update allowlist
4. url_preview thumbnail_allowed; compose_blocks lang filter
5. Percent-encode ids (shared api::path_segment)
6. Tests, fuzz 10 min, live check on linuxlt, PR
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- New src/html_safe.rs: html5ever 0.40 tokenizer (MIT/Apache; no new licence; ammonia skipped because it pulls cssparser, MPL-2.0) + allowlist writer. Policies RICH (bodies) and CARD (card text). text()/text_content() for plain text.
- Routed through it: calendar body_html (personal and Graph detail), events description (overview + event) and email templates (body/footer), meeting_info::body_for_display and text_content, presence note text (strip_html), Copilot Done html and streaming_text, AppLinkCard/ConnectorCard via backend.safeCardHtml.
- Deleted: ConnectorCard cleanHtml regex, PersonalEventPage head/meta strip, body_for_display strip_elements/comment/img loops, strip_html/streaming_text/text_content char loops, UrlPreviewCard thumbnail regex.
- Not folded: messages.rs sanitize_core (rebuilds mentions, emoji, code blocks, pictures; output already only its own tags). Its attr() values now decode through the parser-based strip_html.
- H-09 branding JPGs: already fixed on main (backend.capturePath, OST private cache). richtext.cpp codeLanguage and dup() null check: already on main (TASK-0472).
- Ids in API paths: api::path_segment, replaces messages encode_component, msgactions enc, outbox encode_uri_component; tabs::encode_uri_component now calls it.

- M-01.2 Rust side landed with TASK-0500 (Q12) while this was in flight; rebase kept theirs, this branch only removes the QML regex.
- Live (linuxlt, OST Test 3): crafted Graph event opened in the event form. main build: 3 GETs to the 127.0.0.1:9617 listener (td-style, td-attr, img); this branch: 0, formatting (bold/italic/underline/#C4314B/16pt/link/list/table) as Teams. Event deleted.
- Build note: a wslbuild rsync preserved mtimes older than an earlier artifact, so one binary carried stale lib code; touched sources and rebuilt.

- Fuzz (linuxlt, 600 s each, new checker): html_sanitizer 20,468 runs, chat_message 1,047,877, adaptive_card 2,116,375; 0 findings.
- PR #195.

- Codex P2 (UrlPreviewCard): compose and app-card previews skipped thumbnail_allowed once the QML regex went; the card now asks backend.previewPictureAllowed (thumbnail_allowed) for every preview.
- CI: notices regenerated for html5ever crates; link_gate test updated to the new ConnectorCard path, plus a test that html_safe::link_ok matches link_gate::classify.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Remote HTML now reaches Qt rich text only through one Rust allowlist sanitizer (src/html_safe.rs, html5ever 0.40 tokenizer), and ids in API URL paths are percent-encoded with one helper. PR #195.

Changes:
- html_safe::sanitize (RICH) and sanitize_card (CARD), plus text()/text_content(). Tags from an allowlist; attributes checked by value; links only http(s)/mailto/tel; pictures only raster data:; styles without url()/image/expression/escapes/negative or huge sizes; output escaped, balanced, depth-capped.
- Used for calendar bodies (event page, meeting form), event descriptions and email templates, meeting_info::body_for_display/text_content, Copilot answers, status-note text (strip_html), and app link and connector cards (backend.safeCardHtml).
- strip_html is parser-based and drops style/script bodies (C-03).
- Deleted ConnectorCard cleanHtml, PersonalEventPage head strip, body_for_display string strippers, the char-loop strippers, and UrlPreviewCard regex (now backend.previewPictureAllowed). 11 PENDING allowlist entries resolved.
- compose_blocks filters code-block lang. EventsView email preview escapes names.
- api::path_segment replaces three private encodeURIComponent copies; ~100 unencoded id sites in 20 api files now encoded.
- Not folded: messages.rs sanitize_core (behaviour would change). H-09 branding and richtext.cpp lang/dup were already fixed on main.

Tests:
- html_safe unit tests per bypass (comment split, on*, javascript: spellings, remote/file:/cid:/SVG pictures, svg/math/iframe/object, style tricks, caps, idempotence); field tests in chat, meeting_info, calendar, events, presence, compose_blocks, link_gate, api::path_segment.
- Fuzz checker over html_safe output; 10 min each html_sanitizer/chat_message/adaptive_card on linuxlt, 0 findings.
- Live (linuxlt, OST Test 3): crafted Graph event, main fetched 3 URLs, this branch 0 with Teams formatting intact.

Not live-verified: connector cards (no test webhook), Teams Events pages (no licence), Copilot.
<!-- SECTION:FINAL_SUMMARY:END -->
