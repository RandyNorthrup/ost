---
id: TASK-0500
title: >-
  Q12: HTTP and token hygiene outside calling (SharePoint URLs, card images, HLS
  proxy, log redaction)
status: Done
assignee:
  - '@claude-q12'
created_date: '2026-12-03T12:15:00Z'
updated_date: '2026-12-03T14:44:00Z'
labels:
  - security
  - review-fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review-fix batch Q12 (security batch 4: H-12, M-01.1/.3, M-08.1/.3, M-07.1/.3/.4/.5, L-02; overall H13.1; perf H-1; Trouter leftovers from #176; in-session log cap from #166).

Tokens and server-supplied URLs outside the calling stack: SharePoint addresses are checked by string prefix/suffix, some token-bearing requests use bare clients, card and emoticon pictures are fetched with no size cap or timeout, the HLS proxy fetches any playlist-named URL, and the log redaction has gaps (quoted header values, lock held while redacting, no in-session cap with Extended diagnostics).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SharePoint token requests go only to https *.sharepoint.com hosts checked by one URL-parsing helper (label match, no user info), with the shared https-only client
- [x] #2 Card and emoticon pictures are fetched with a byte cap and a timeout; only raster data: URLs pass; remote SVG is refused; url_preview thumbnails go through thumbnail_allowed; svg::for_qt is linear
- [x] #3 The HLS proxy fetches only https addresses on public IPs, with a byte cap; ids of . or .. are refused where still used in paths
- [x] #4 Trouter's session id is not logged, redaction covers quoted header values and token-like parameter names, the support bundle is masked, the biometric token has no Debug output and its endpoint is checked
- [x] #5 knowledge_agent's SharePoint reads stop at the size cap while streaming
- [x] #6 Log lines are redacted outside the log lock; the feedback link reads only the log's tail; the Extended-diagnostics log rotates at its cap during the session
- [x] #7 Trouter uses the shared client; the select loop no longer drops a frame while a reply is sent
- [x] #8 Tests cover the URL helper, caps and timeouts against a local server, quoted-header redaction, redaction outside the lock, log rotation and the HLS proxy refusing private IPs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. token_hosts::sharepoint_origin/ensure_sharepoint (parse, https, no userinfo, label match) at every SharePoint token site; shared https-only client at the remaining token-bearing bare clients (cloud_attach substrate, Trouter), https-only + timeouts on Trouter's no-redirect client; work registrar host in TEAMS_HOSTS.
2. net::read_capped (streamed byte cap); card/emoticon/app-icon pictures capped + timed, raster-only by magic bytes, data: raster-only, SVG only for catalog icons; url_preview from_message calls thumbnail_allowed; svg::for_qt linear with input/output caps.
3. live_stream proxy: https only, public IPs only (literal check, resolver filter, redirect policy), byte cap; `.`/`..` names refused in fetch_music/emoticon cache names.
4. Logging: header regex quoted/unquoted alternatives + Authentication header; PARAMS compound names; ScrubWriter redacts before taking the writer (lock); RotatingLog rotates at the cap in-session; feedback reads the log tail; support bundle masked (copy_masked) off the GUI thread; biometric token Debug redacted, endpoint host checked.
5. knowledge_agent sp_text streamed cap.
6. Trouter recv cancel-safe (ready frame + outbox).
7. Tests for each; build/test on linuxlt; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main (590d927e): most bare clients were already replaced by #165 (sharing, event_highlights, recaps, zip_download, drive use token_hosts clients). Left: cloud_attach substrate POST, Trouter's two session clients (now http_client), Trouter's no-redirect session-id client (now https-only with timeouts). backend.rs strings fetch (no token, its own runtime) and emoticons' anonymous client (no token) stay.
- M-07.1 already done by #176 (session id no longer logged, WS URL logs host only). M-07.2 (meeting_media keystroke logging) is calling code: not touched (calling batch).
- M-08.3: drive check_id done by #181; remaining `.`/`..` names: fetch_music track name and emoticon cache names now refuse dot-only names; custom emoji ids refuse empty. video_effects::local_path (background catalog file names from Microsoft's manifest) not touched (outside this batch).
- UrlPreviewCard.qml's regex left as is (QML plain-text batch owns that file); the Rust side now clears thumbnails thumbnail_allowed refuses, so the QML regex no longer matters.
- SharePoint helper accepts only *.sharepoint.com (as the rest of OST already assumes); sovereign clouds (sharepoint.us/.de/.cn) were never supported.

- Live (linuxlt, OST Test 2, harness build): OneDrive Home/For you/Recent/Quick access load through the checked SharePoint calls; Trouter connects on the shared client; --feedback-test reads the masked log tail. First run showed Microsoft's own cards carry SVG icons from its CDNs (refused by raster-only): SVG now kept from Microsoft static content (static.microsoft, office.net, microsoft.com except teams.microsoft.com and its URL proxy) and the app catalog only; rerun had no refusals.
- Tests: full lib 1494 passed; clippy clean (Actions agent builds). PR #193.

- Codex finding (svg::for_qt slicing inside a multibyte character) fixed in de36cf8f with regression tests; thread resolved. Codex clean at de36cf8f; CI Build and test, Clippy, Format, JS tests green.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Q12 review-fix batch: HTTP and token hygiene outside the calling stack (security batch 4: H-12, M-01.1/.3, M-08.1/.3, M-07.1/.3/.4/.5, L-02; overall H13.1; perf H-1; #176 Trouter leftovers; #166 in-session log cap). PR #193.

Changes:
- token_hosts::sharepoint_origin / ensure_sharepoint: one parse-based SharePoint check (https, no user info, *.sharepoint.com on a label boundary) for every SharePoint token audience and request (sharing, event highlights, recaps, drive, meeting notes, knowledge agent, channel upload, live-stream site auth).
- Shared https-only client for cloud_attach substrate and Trouter sessions; https-only + timeouts on the session-id client; communications.svc.cloud.microsoft in TEAMS_HOSTS.
- net::read_capped (streamed cap). Card/emoticon/app-icon pictures: 10 MB, 30 s, kept by magic bytes; SVG only from the app catalog or Microsoft static content; raster-only data: URLs; link preview thumbnails through thumbnail_allowed; svg::for_qt linear with caps.
- HLS proxy: https only, public IPs only (literal check, filtering resolver, redirect policy), 32 MB cap. Dot-only names refused for music/emoticon cache files.
- Redaction: quoted/unquoted header values whole, Authentication header, compound token/secret/verifier parameters; redaction before the file lock; RotatingLog (0600) rotates at 64 MB in session; feedback reads the last 256 KiB; support bundle masked via mask_line off the GUI thread; CognitionToken Debug redacted and endpoint checked.
- knowledge_agent sp_text streams to its cap.
- Trouter recv cancel safe (ready frame + outbox).

Tests: unit tests for each (local mock HTTP server for caps/timeouts, private-IP refusal, quoted headers, redaction outside the lock, rotation, Trouter cancellation); full lib 1494 passed; clippy clean.
Live (linuxlt, OST Test 2): OneDrive views load through the checked SharePoint calls, Trouter connects, feedback reads the masked tail, Microsoft card SVG icons kept.

Not changed: M-07.2 (calling batch), UrlPreviewCard.qml regex (QML batch; Rust clears refused thumbnails), video_effects::local_path (outside batch). Not verified live: 64 MB rotation, support bundle, real town hall HLS, biometric endpoint host.
<!-- SECTION:FINAL_SUMMARY:END -->
