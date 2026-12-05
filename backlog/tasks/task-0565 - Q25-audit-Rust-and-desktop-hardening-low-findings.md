---
id: TASK-0565
title: 'Q25 audit: Rust and desktop hardening (low findings)'
status: In Progress
assignee:
  - '@claude-q25-rust'
created_date: '2026-12-05T22:46:00Z'
updated_date: '2026-12-05T23:04:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low-severity findings from the Q25 pre-0.5.0 security re-audit in the Rust engine and the desktop backend, fixed because each is cheap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cached_image refuses an image id that isn't a plain file name ([A-Za-z0-9_-], not empty), so no id from a service reaches a path outside the image cache
- [ ] #2 Log redaction removes SDES keys (a=crypto inline:) and ICE passwords (a=ice-pwd:) and the Trouter socket.io session id is never logged, at any level
- [ ] #3 A pending unmute (asked while the meeting muted you) is dropped when recording consent becomes required, and the meeting lifting its mute never unmutes you while consent is required
- [ ] #4 Third-party card pictures are fetched with TLS 1.2 or later and never from loopback, private or link-local addresses
- [ ] #5 The Loop host's token scopes are parsed as URLs: a host with anything but letters, digits, dots and hyphens gets no token
- [ ] #6 Event template descriptions are sanitized (html_safe) like every other event description
- [ ] #7 videonode.cpp releases the frame and draws nothing when the image or the texture can't be made, instead of dereferencing a null texture
- [ ] #8 OneDrive and SharePoint copies and previews OST caches are written owner-only (0600), and support logs go into an owner-only folder
- [ ] #9 The single-instance socket is used only when its folder is the user's own and not group- or world-writable
- [ ] #10 Room remote pairing stops taking salts for a meeting after repeated wrong ones across sessions, and never uses or accepts salt 0
- [ ] #11 Compose Copilot's streamed partial answers are sanitized like the final one, so no raw service HTML reaches the popover
- [ ] #12 Middle-tier, CSA and app-suggestion tokens come from the sign-in's own token cache, which sign-out clears (no static caches outlive a sign-out)
- [ ] #13 Every link signaling.rs sends the IC3 token to passes ensure_service_link (the meeting-code leave link included)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. cached_image id check + autosuggest skip
2. remove trouter session log; redact SDES inline keys and ice-pwd
3. recording consent: clear unmute_pending, guard roster lift (pure fn)
4. share PublicDns into src/net.rs, use in emoticons anonymous_client with TLS 1.2 min
5. loop_page token_resource via url::Url
6. sanitize event template descriptions
7. videonode.cpp null image/texture handling, qint64 size check
8. drive local copies 0600, support logs dir 0700, no-follow copies
9. instance socket dir ownership/permission check
10. room remote per-meeting bad-salt budget, session cap, nonzero salt
Tests per item; build/test on testpc2 (-j 6) or ghbuild.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Items 1-10 from the Q25 audit, 11-13 added by the coordinator (Compose Copilot partials, static token caches, IC3 token links).
- 4: PublicDns/public_ip moved to src/net.rs with public_https_url; IP literals bypass a resolver, so fetch_anonymous and the redirect policy also check the URL.
- 5: scope_host compares the host as written to the parsed host, since url::Url drops tabs/newlines, decodes % and converts IDN.
- 9: users_own_dir in private_files (geteuid, recorded in unsafe-audit.md).
- 10: per-meeting budget 10 wrong salts (kept only for the current meeting), 8 sessions max, salt 0 never made or accepted.
- 12: no new test; the tokens now come from oauth::access_token_for (MINTED, cleared by forget_session_tokens).
- 13: the leave link was already filtered with is_service_link where it was read; the check is now at every IC3-token send site in signaling.rs too.
- 7: not unit tested (scene graph); reviewed by reading.
<!-- SECTION:NOTES:END -->
