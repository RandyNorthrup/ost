---
id: TASK-0568
title: 'Q25 audit: low findings left for later'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T22:47:00Z'
updated_date: '2026-12-08T03:12:00Z'
labels:
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low-severity findings from the Q25 pre-0.5.0 security re-audit that weren't fixed in the audit's PRs (defence in depth, design reviews or repository settings). Each was checked by hand; see docs/security/audit-2026-12-05.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Token clients never carry Teams' own auth headers (X-Skypetoken, Authentication) across a redirect to another host (security #5)
- [x] #2 The release and AUR secrets live in a protected GitHub environment limited to v* tags (security #9; a repository setting for Randy)
- [x] #3 Other local users can't read a headset call's caller name through ModemManager's GetManagedObjects (security #10)
- [x] #4 media_gate.js gates frames reached through window[n]/frames[n], and the Media permission opens the gate only in frames on the app's valid domains (security #13)
- [x] #5 Card pictures decide SVG on the final address after redirects, and app and activity icons load through remote_image_file (security #16)
- [x] #6 Calling, recording, middle-tier, AMS and zip-download token requests pass token_hosts::ensure as defence in depth (security #17)
- [x] #7 OdspCopilotPane's subframes navigate only to https, about: and blob: (security #19)
- [x] #8 The AUR ost package's source archive is checked against a release-attested sum (security #26)
- [x] #9 The Flatpak's login1, NetworkManager, BlueZ, Downloads and PipeWire grants are reviewed and their manifest comments say what each allows (security #27)
- [x] #10 VideoFilterHost keeps its socket address out of the page's globals and the loopback servers check Origin (security #29)
- [x] #11 Custom emoji ids are validated before they reach a URL or HTML (security #30)
- [x] #12 Launchpad .dsc fallbacks are signature-checked and the signer container's base image is pinned by digest (security #31)
- [x] #13 Off-path DTLS datagrams from addresses other than the ICE peer are dropped (overall #11.1)
- [x] #14 Trouter's session client uses the shared TLS 1.2 minimum (overall #35) and the ODSP console nonce comes from a CSPRNG (overall #17.2)
- [x] #15 The remaining static caches (picture_cookie, ecs, chat_sync, link_unfurl entitlements) are keyed by or cleared with the sign-in (overall #3)
- [x] #16 Tab, task-module and stage-view addresses outside an app's valid domains get no TeamsJS answers or NAA tokens beyond what Teams gives them (round-2 preview #1)
- [x] #17 A call's media starts muted or held when asked, instead of being muted just after its send loop starts (preview #4)
- [x] #18 The knowledge agent's files.read and the HLS proxy's playlists are read with a byte cap and a depth limit (preview #17, overall #10)
- [x] #19 Pre-authorized downloads (plain_client) refuse a redirect to http (preview #20)
- [x] #20 Wi-Fi names and BSSIDs aren't written to the log file at the default level (preview #23)
- [x] #21 teams-cli logout removes the timelines and web storage the desktop's sign-out removes, and biometric exports are written owner-only (preview #24)
- [x] #22 A page's own window.print() in a hosted app goes through the same gate as ostPrint (preview #19)
- [x] #23 OST's local-path checks resolve paths before comparing them, and save_video_frame is test-harness only (preview #27)
- [x] #24 Message HTML and Adaptive Card nesting and zip/gzip/MSZIP inflation have limits (preview #29)
- [x] #25 The aur job's attestation check names the source ref and signer workflow, and fluid-loader.js has a recorded provenance (preview #30)
- [x] #26 loop_page clamps a service's expires_in (preview #13)
- [x] #27 Signing out of the default profile removes its outbox, drafts and chat requests as an added profile's removal does (round 2 #5)
- [x] #28 vfxplayer refuses or crops packed subsampled formats (UYYVYY411) by their real bytes per pixel (round 2 #7)
- [x] #29 Accepting screen control grants it only to the requester the alert showed (round 2 #12)
- [x] #30 join_conversation_with_sdp checks its link with ensure_service_link (round 2 #17)
- [x] #31 sized_lines reads font sizes only from formatting and clamps the line height (round 2 #21)
- [x] #32 App catalog icons that aren't https aren't handed to QML (round 2 #9)
- [x] #33 Redaction covers HLS decryption keys, code_verifier and device_code; DTLS 1.2 minimum; TURN responses checked for MESSAGE-INTEGRITY and source (round 2 #23, #24)
- [x] #34 HTML pasted into OST's rich editors goes through the message sanitizer (no remote pictures), and Copy join info puts sanitized HTML on the clipboard (round 5 #9, round 6 M-03)
- [x] #35 Message marker rewriting (ost-emoticon:, ost-custom-emoji:) matches only inside the img tags OST wrote (round 6 M-04)
- [x] #36 resource_matches_origin and origin_valid_for_app refuse user info in what they compare (round 6 M-02)
- [x] #37 The release job refuses any symbolic link in an RPM, so no member can be written through one (release candidate 3 M-3; #278's prefix check misses ./ and spaces)
- [x] #38 The message cleaner keeps a tag stack, so unmatched closing tags can't lower its nesting depth, and ost-custom-emoji/ost-emoticon markers are read only from <img> src (release candidate 3 M-5)
- [x] #39 without_giphy restores GIFs with swap_img_src and qt_picture_url (release candidate 3 M-13)
- [x] #40 data: pictures are checked by their decoded bytes, not only the declared type, before Qt loads them (release candidate 1 #4, release candidate 3 H-5)
- [x] #41 The GIF cache doesn't evict another download's temporary file, and a profile's fun-media folder goes with its sign-out (release candidate 2 M-2/M-3)
- [x] #42 The remaining QML string edits of HTML (PersonalEventPage details, Theme.messageHtml and markTerms, visitor badges) work on text or parsed tags (release candidate 3 L-5)
- [x] #43 In a call's People picker, a typed name's person (not the number its letters spell) is highlighted first, unless Teams' own picker shows otherwise (diff pass #2)
- [x] #44 A dialed number rings only a work account (8:orgid) the lookup returns, never yourself or the 1:1 peer, and the picker or chat shows who it resolved to as Teams does (diff pass #3)
- [x] #45 A 4: id is a number's characters only (+, digits, * and #, an optional ;ext=digits, a length cap) wherever one is built or accepted (diff pass #4)
- [x] #46 A bot's Settings is offered only for bots installed in the team or chat, as Teams (diff pass #5)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the notes, the audit and what #267/#269/#274/#276/#281 already fixed; verify those on main.
2. Engine and QML hardening (this PR): #14 nonce, #24 card nesting, #34 paste and Copy join info, #35/#38 tag stack and img-only markers, #36 user info, #39 GIF restore, #40 data: bytes, #41 GIF cache, #42 QML HTML edits; a regression test each.
3. Dial row and bot Settings (#43-#46): Teams checked on testpc1/bundles first, separate PR.
4. #2 and #16: record where they stand.
5. Remote tests (testpc2/linuxlt), live paste check on linuxlt, CI/Codex clean, merge_pr DRY.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Fixed by TASK-0571 (PR #267, merged): ACs #1, #3, #5, #6, #13, #15, #17-#21, #23, #26-#33. Partly: #14 (Trouter TLS minimum done; the ODSP console nonce isnt, #24 (message HTML nesting and zip/MSZIP caps done; Adaptive Card nesting not yet).\n- Being fixed by TASK-0572 (PR #269): #4, #7-#12, #22, #25, and #16 for task modules (the tab and stage-view remainder is TASK-0574).\n- #2 is a repository setting for the maintainer (a protected environment for the release and AUR secrets).')

- AC #37 (release candidate 3 M-3): done by #281 (TASK-0584), which refuses any member that isn't a plain file or folder.

- AC #8: done by #269 (TASK-0572); the release makes, lists and attests ost-<version>-source.tar.gz, which the AUR ost PKGBUILD builds from (SECURITY.md updated with the report, Codex on #280).

- #2 done by #274 (TASK-0579): the release environment (deployment policy: tag v*) holds OST_RELEASE_MLDSA87_KEY; no repository secrets remain (checked with the API 2026-12-07); there is no AUR key; release.yml's release and aur jobs use the environment on tag runs.
- #4, #7, #9, #10, #11, #12, #22, #25 done by #269 (TASK-0572, merged 2026-12-06; its notes list each); spot-checked on main: VideoFilterHost has no window.ostSocket, signer image pinned by digest, snapshot.ubuntu.com fallback, aur job --signer-workflow, WebApp print gate, fluid-loader provenance test.
- #16: the task-module part is done by #269; the tab and stage-view remainder (a first address outside the app's valid domains still answered as the app) is TASK-0574, which another agent is working on now. Left unchecked here until TASK-0574 lands.

- Hardening batch (this PR, task-0568-q25-lows):
  - #14 ODSP console nonce: Backend.randomToken() (v4 UUID bits from the OS source) instead of Math.random; desktop/tests/qml_nonces.test.mjs fails on any nonce/secret made with Math.random (PerfTest.qml's test-message marker excepted). The Trouter TLS part was #267.
  - #24 Adaptive Card nesting: messages::bounded_card empties JSON nested past 48 levels (about 24 containers), applied to message (swift), bot invoke and link unfurl cards; test card_nesting_is_bounded. Zip/MSZIP and message HTML caps were #267.
  - #34 Copy join info: meeting_info::copy_join_info sanitizes (html_safe::sanitize) the block it copies, fallback join address included. Pasted HTML: src/netguard.cpp's application filter catches a paste (QKeySequence::Paste, Shift+Insert), a middle-click paste and a drop with HTML into an editable rich TextEdit (compose, meeting details, status note, share note, clip prompt) and inserts it through the engine's sanitizer (ost_sanitize_pasted_html in main.rs); OST's own copies and drags (ownsClipboard/ownsSelection, a drop with a source) still paste as Qt does, mentions and emoji kept. The compose box's ostBeforePaste() keeps its picture paste and paste auto-link. Tests: paste_tests (FFI), copies_the_invitation_block.
  - #35/#38: the message cleaner keeps a stack of open kept elements: a closing tag closes the innermost open element of its name (and those inside it); one with none open is dropped and lowers nothing; li/p/tr/td/th close an open sibling. custom_emoji_docs and emoticon_ids read markers only from an <img>'s own src (api::tag_attr) with id characters checked. Tests: message_html_nesting_is_bounded (stray </b></i>, open list items, closing an outer list), the emoji test (marker text in words, href and data-src ignored).
  - #36: origin_valid_for_app refuses an origin with user info; resource_matches_origin refuses user info (or a backslash) in the resource or the origin; tests with allowed hosts on both sides of the @.
  - #39: without_giphy -> gif_stand_ins: masking and restoring both through swap_img_src (an <img>'s own src, value escaped), a restored GIF only from messages::gif_picture_url (Giphy media hosts as Qt reads it, qt_picture_url); with_img_src removed. Test draft_gif_stand_ins_touch_only_image_sources (data-src, link, words untouched; backslash/@/port/other host refused; a quote can't leave the attribute).
  - #40: html_safe data_image and emoticons::raster_data_url also require the decoded bytes to start with a PNG/JPEG/GIF/WebP/BMP signature (emoticons::base64_raster decodes the first 24 characters); an SVG or cut-off header declared as PNG is refused. Fixtures with fake headers updated.
  - #41: make_room skips dot temp files (write_private's .name.pid.uuid.tmp) younger than 10 minutes, removes stale ones; emoticons::forget_fun_media removes this profile's GIF folder with the profile's state files (sign-out, teams-cli logout leftovers at start, added profile removal). Tests in emoticons.
  - #42: desktop/qml/html_text.mjs (rewriteTags, replaceInText, indexInText, afterNames): Theme.messageHtml rewrites only whole tags (with a fast path when none applies), markTerms marks text runs only (never inside an entity), PersonalEventPage cuts at the separator in text, visitor badges go after names found in the unescaped text. desktop/tests/html_text.test.mjs.

- Tag stack detail: an element closed by an outer closing tag, or a list item/paragraph/row/cell closed by its next sibling, gets its closing tag written, and elements still open at the end are closed, so the cleaner's output is balanced (the first run showed a dropped nested table leaving two </table> unwritten). The nesting test measures the output's real depth.
- Tests: teams-cli lib (app_host, messages, emoticons, html_safe, meeting_info, link_unfurl, bot_invoke: 252 passed) and ost-desktop bins (gif, paste_tests, net_guard, sign_out: 5 passed) on linuxlt via wslbuild; node --test desktop/tests (all pass, incl. new html_text and qml_nonces); qmllint of the changed QML; cargo fmt.
- Live (linuxlt, OST harness build of this branch, profile test3, --paste-html-test): wl-copy put HTML from another app on the clipboard (a tracker picture, an SVG declared as PNG, a javascript: link, an onclick); Ctrl+V into the compose box gave `<p>OST paste check <b>bold</b> <a href="https://example.com/">link</a>logosvgjs</p>`: text, bold and the https link kept, both pictures their alt text, the script link its text. Nothing sent; the box was cleared.

- #16: the tab and stage-view remainder is done by #297 (TASK-0574, merged 2026-12-07: Teams desktop measured, a first address outside the app's valid domains gets no account answers or NAA tokens beyond Teams'); the task-module part was #269.
- CI on #299: Lint needed clang-format's include order and one fewer unqualified QML access (the ODSP pane's two source requests share askSource); Clippy wanted the SAFETY comment on its statement. Build and test (full suite) passed.

- Built so far: every AC but #43-#46 is met (#299 for the engine and QML batch; earlier PRs as noted above). #43-#46 (call People picker dial row, 4: ids, bot Settings) are in their own PR on branch task-0568-dial-row, which finishes the task.

- #43 (#296): Teams on the web (ost-test1 in a 1:1 call with OST Test 2, 2026-12-07; testpc1's Teams was in another agent's CDP session): typing "OST Test 3" in "Invite someone or dial a number" puts the number row (+167883783) first as the active option (aria-activedescendant), so Enter picks it, but it is drawn with no fill or ring; ArrowDown makes OST Test 3 active and only then draws it. OST matches: Enter still picks the first option, the fill and outline show only after Up/Down (people_picker.mjs). Enter was never pressed on a number.
- #44 (#296): Teams 26304 (869978 pstnLookupHelper, 149526 people picker) asks whose a typed number is while you type and shows that user in its place, picked and rung as a person (so they join the chat like any invitee); an unknown number keeps the number row; you and those in the call are left out. OST does the same (directory::phone_person, pickerNumberPerson, numberRow waits for the lookup); only work accounts count (teams_identity_mri); a number resolved at invite time never rings you or the 1:1 peer (dialed_number_invitee); a 1:1 call keeps its other person as callPeerId and the picker leaves them out. Not dialed end to end: no test account has its own number (TASK-0354).
- #45 (#296): identity::is_phone_mri: +, digits, * and #, an optional ;ext= and digits, at most 64 characters; enforced in is_phone_invitee, call_phone, call_me_back_op and group_chat_body. The picker still shows Teams' row for any text ("john.doe" is 4:5646.363), but such a row rings nobody.
- #46 (#296): rejected as stated: Teams offers Settings for a bot whatever its installation state (930187 `In` has no state check; ECS enableBotConfiguration, the scope and the bot's configuration decide). Live: SurveyMonkey, not installed in OST Test Team, opened its command menu there. OST matches; bot_menu.test.mjs records it.
- Live OST check for #296 (linuxlt, spatest = ost-test1, OST Test 2 answering in a headless Chrome): the picker showed "+1 6788378" first and not highlighted, then OST Test 3 and OST Test Room, OST Test 2 left out; nothing picked, nobody rung.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Q25 audit low findings left for later: each fixed with a regression test or rejected with a reason.

Earlier PRs: #267 (TASK-0571), #269 (TASK-0572), #274 (TASK-0579, the release environment), #276 (TASK-0578), #281 (TASK-0584), #297 (TASK-0574, tab and stage-view first addresses).

#299 (engine and QML hardening):
- Origin and token resource checks refuse user info.
- The message cleaner keeps a tag stack (no stray closing tag lowers its nesting; balanced output); emoji and emoticon markers come only from an <img>'s own src.
- Draft GIF stand-ins go and come back only as an <img>'s src, from Giphy addresses as Qt reads them.
- data: pictures are judged by their decoded bytes.
- GIF cache: another download's temporary file is never evicted; a profile's GIF folder goes with its sign-out.
- Card JSON nesting bounded (messages, bot invoke, link unfurl).
- Copy join info copies sanitized HTML; HTML pasted, middle-click pasted or dropped into a rich editor goes through the engine's sanitizer (OST's own copies unchanged). Checked live on linuxlt.
- The OneDrive Copilot pane's console prefix comes from the OS random source.
- QML edits of sanitized HTML work on whole tags or text (html_text.mjs).

#296 (call People picker and bots):
- The number row comes first but is drawn only after the arrow keys, as Teams; a typed number that is a work user's shows that user, rung as a person; never yourself or the 1:1 peer.
- 4: ids are a number's characters only, wherever built or accepted.
- Bot Settings for a bot not installed: kept, as Teams offers it.

Tests: Rust unit tests for each item (teams-cli lib and ost-desktop bins), Node tests (html_text, qml_nonces, people_picker, bot_menu), full CI on both PRs.

Not verified end to end: dialing a number that belongs to a Teams user (no test account has its own number, TASK-0354); middle-click paste and drag-and-drop of HTML (same code path as the paste keys).
<!-- SECTION:FINAL_SUMMARY:END -->
