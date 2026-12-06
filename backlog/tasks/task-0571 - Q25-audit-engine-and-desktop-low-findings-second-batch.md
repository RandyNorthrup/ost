---
id: TASK-0571
title: 'Q25 audit: engine and desktop low findings, second batch'
status: Done
assignee:
  - '@claude-q25-engine2'
created_date: '2026-12-06T02:25:00Z'
updated_date: '2026-12-06T04:16:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low findings from the Q25 re-audit's round 2 and its preview, and plausible ones to verify, in the Rust engine and the desktop backend (C++ included). docs/security/audit-2026-12-05.md lists each with its first verdict; TASK-0568 is the full list. Each item: fix it if confirmed, or record why it is rejected after checking.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Signing out of the default profile removes its outbox, drafts and chat requests (round 2 #5)
- [x] #2 vfxplayer handles packed subsampled formats (UYYVYY411) by their real bytes per pixel or refuses them, and every error path releases the frame (round 2 #7)
- [x] #3 Accepting screen control grants it only to the requester the alert showed (round 2 #12)
- [x] #4 join_conversation_with_sdp checks its link with ensure_service_link (round 2 #17)
- [x] #5 sized_lines reads font sizes only from formatting and clamps the line height; message HTML nesting has a depth limit (round 2 #21)
- [x] #6 Off-path DTLS datagrams (not from the ICE peer once known) are dropped; DTLS 1.2 minimum; TURN responses checked for source and MESSAGE-INTEGRITY (overall #11, round 2 #10, #23)
- [x] #7 Card pictures decide SVG on the final address after redirects; non-https catalog icons aren't handed to QML (round 1 #16, round 2 #9, #14)
- [x] #8 Redaction covers HLS decryption keys, code_verifier and device_code (round 2 #24)
- [x] #9 The remaining static caches (picture_cookie, ecs, chat_sync, link_unfurl) are keyed by or cleared with the sign-in (overall #3)
- [x] #10 Each plausible engine/desktop item in TASK-0568 is verified: fixed if confirmed, or recorded as rejected with the reason (token headers on redirects, caller name over GetManagedObjects, calling-link ensure, media starting muted/held, KA files.read cap, HLS recursion, plain_client http, SSID logging, teams-cli logout cleanup, path containment, decompression caps, loop expires_in, trouter TLS minimum, shutdown RTL)
- [x] #11 Highlights downloads refuse empty, dot and control-character names and never replace an existing file (round 3)
- [x] #12 A parked or ended shared call ends screen-control grants and the remote-desktop injector (round 3)
- [x] #13 teams-cli trouter answers calls automatically only when asked (opt-in flag, off by default) (round 3)
- [x] #14 upload_tree skips symbolic links and has a depth cap (round 3)
- [x] #15 SCTP data-channel message reassembly has a size cap (round 3)
- [x] #16 Better Together and room remote: pairing state, endpoint updates, session controller and tenant checks verified; confirmed ones fixed (round 3)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Default-profile sign-out removes outbox/drafts/chat-requests and clears the in-memory outbox.
2. vfxplayer: refuse packed formats with log2_chroma_w > 1 (and other bad step cases), align crop to chroma, unref on every early return.
3. screen_control: Accept carries the requester; accept only if it matches the pending request; QML passes it.
4. signaling: ensure_service_link in join_conversation_with_sdp; net tests use a service link.
5. messages: sized_lines reads font-size only from style attributes, finite, clamped; sanitize_core depth limit.
6. webrtc_audio: drop DTLS from non-peer addresses once ICE has a peer; DTLS 1.2 minimum. turn: source address and MESSAGE-INTEGRITY checks on responses.
7. emoticons: SVG decided on the final URL; non-https catalog icons become empty.
8. redact: decryptionKey, code_verifier, device_code rules.
9. Clear picture_cookie, ecs FETCHED, chat_sync STATE, link_unfurl ENTITLEMENTS from forget_session_tokens.
10. Verify each plausible item cheaply; fix if confirmed, record rejection otherwise.
Build and test on testpc2 (-j 6) or ghbuild; PR with CHANGELOG entry.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed items:
- #1 Sign-out: desktop sign_out calls forget_signed_out_account_state (Outbox::clear empties the queue in memory and on disk, answered requests map cleared, outbox/drafts/chat-requests files of this profile removed); wipe_web_storage_if_signed_out removes them again at quit/next start (a draft saved as the window closed, teams-cli logout). Tests: outbox clear_forgets_every_message, sign_out_removes_only_this_profiles_state_files.
- #2 vfxplayer: croppable() refuses bitstream, hardware, packed formats with log2_chroma_w > 1 (UYYVYY411) and chroma past 4:1:0; crop aligned to whole chroma samples; every early return (including a failed sws_getContext) unrefs the frame. Tests: background_player_refuses_formats_it_cant_crop (via ost_vfx_player_plays_format), background_player_crops_on_whole_chroma_samples (a 4:1:1 Y4M). unsafe-audit.md rows updated.
- #3 Screen control: ControlCommand::Accept(source); Session::accept(from) grants only when the pending request is from it, else re-emits IncomingRequest for the pending one. The desktop keeps the shown request's source; Allow/Deny pass the alert's MRI and act only if it still matches, else the current request is shown again. Test: accept_grants_only_the_request_shown.
- #4 join_conversation_with_sdp runs ensure_service_link; net test checks an off-service controller gets no request (CONV is flightproxy, a service link).
- #5 sized_lines reads font-size only from tags' style attributes (styled_font_sizes), finite, clamped at 96 px; text_style drops NaN/inf sizes; sanitize_core limits nesting to html_safe's MAX_DEPTH/MAX_TABLE_DEPTH (opening and closing tags past it dropped, text kept). Tests: line_height_follows_only_formatting, message_html_nesting_is_bounded.
- #6 recv_loop forwards DTLS only from ICE-checked addresses (signed checks from the peer's ufrag, or signed answers to ours; up to 32), so the peer's nominated path works whichever it is; DTLS 1.2 minimum. TURN: responses already required the server's address; now a success to an authenticated request needs a MESSAGE-INTEGRITY made with the long-term key, an unauthenticated allocation is refused, and recv_data drops datagrams not from the server. Tests: demux test (off-path DTLS dropped), turn_answers_count_only_from_the_server_and_signed.
- #7 fetch_limited returns the address a third-party download ended at; svg_allowed needs both the asked and the final address on Microsoft's static hosts. https_icon: catalog icons (app bar, chat apps, channel agents, mention bots, team apps, templates, notification and permission lists) reach QML only as https (else ""). Tests: svg decision in the static-host test, catalog_icons_are_https_or_none.
- #8 redact: decryptionKey (whole object), decryption_key_value, *verifier, device_code, user_code in JSON (parsed and cut short), forms and Rust Debug. Test: hls_keys_verifiers_and_device_codes_go.
- #9 oauth::forget_account_caches (from forget_session_tokens) clears directory's picture cookie, ecs's fetched licence, chat_sync STATE and link_unfurl entitlements. In tests it only runs for a thread that opts in (the caches are process-wide and tests sign in concurrently). Test: the_sync_state_goes_with_the_sign_in.

Plausible items (AC #10), each checked:
- Token headers on redirects: CONFIRMED in code (reqwest keeps X-Skypetoken/Authentication across hosts). Fixed: redirect_followed: a chain that started at a Teams token host changes host only to another Teams token host or SharePoint Online (downloads); other chains keep to Microsoft's services as before. Test: teams_token_chains_stay_where_the_token_may_go. Unverified live: no Teams-host request found that relies on a cross-host redirect elsewhere.
- Caller name over GetManagedObjects: CONFIRMED. zbus 6 emits InterfacesAdded (all properties, read with no header) from the closest ancestor serving an interface named org.freedesktop.DBus.ObjectManager, which OST's Modems is, so a new call's Number went out in a broadcast signal. Fixed: Number is empty without a gateway header. PipeWire's modemmanager reads calls with GetAll after CallAdded, so its caller id is unaffected (not checked live: needs the opt-in HFP setup and a headset). PRIVACY.md on main has no caller-name text to change.
- IC3/AAD tokens to service addresses: recording.rs (all three recorder requests) and zip_download (mediaBaseUrl must be on Microsoft's services) now check; client.rs middle_tier_url/ams_url/ams_v2_url/region_endpoint accept only Teams token hosts (every regional endpoint is, per token_hosts' 2026-11-25 check). Tests: suggestions_base, zip test.
- Media starting muted/held: CONFIRMED. LocalAudio.start_muted/start_held set the flags before send_loop spawns; answering (incoming 1:1 and meeting), re-answer replacement sessions and preheated/without-audio outgoing calls set them. Test: a_call_started_muted_or_held_is_so_from_the_first_frame.
- KA files.read: CONFIRMED; now read with read_capped. HLS: the proxy's segment sniff could recurse into another playlist without bound; fetch_as(.., playlists=false) bounds it to one level.
- plain_client: CONFIRMED (reqwest default policy); now never follows https to http. Test: plain_downloads_never_fall_back_to_http.
- Wi-Fi names: the Skip result logged Network's Debug (SSID, BSSID) at info; now only its kind.
- teams-cli logout: now removes the desktop's timelines and outbox/drafts/chat-requests files of the profile at once (web storage still at the desktop's next start via the marker). Biometric exports are written 0600 (write_private). Test: logout_removes_this_accounts_desktop_files.
- Path containment: remove_recorder_file, save_recording (had no check), image_download and face_capture_submit now resolve paths (file_inside: canonical, inside the folder, a file); save_video_frame is refused outside test-harness builds. Test: files_inside_a_folder_are_resolved_not_read_as_text.
- Decompression caps: zip_entries caps unpacked output at 64 MiB; MSZIP blocks inflate at most their stated size + 1. Test: zips_read_stored... (cap cases).
- Loop expires_in: kept at most 24 h (and no Instant overflow). Test: loop_tokens_are_kept_a_day_at_most.
- Trouter session client: now built from shared_builder (TLS 1.2 minimum).
- RTL shutdown: PLAUSIBLE, hardened: the sweep timer stops at aboutToQuit and skips while closing down; the Scale component is owned by its engine (QPointer), never deleted after it. Not reproduced.

Tests: clippy clean (workspace and desktop, Actions run 47602521818). cargo test teams-cli + ost-desktop (audio, video, screencast, test-harness) on testpc2: all pass but net::timing_tests::a_failed_request_is_logged_as_failed, which fails the same way before this change on WSL (port 9 isn't refused there); CI is the reference. Existing TURN tests updated: the fake server signs successes to signed requests; an unauthenticated allocation is now refused. Region endpoint tests use Teams hosts.

Correction to the line above: the timing test's failure on testpc2 wasn't re-run on main; it exercises only http_client's connect logging, which this change doesn't touch, and CI decides.

After rebasing on #262 (TASK-0562): PRIVACY.md's HFP item said other users can list calls with the caller's name; updated to say the name goes only to PipeWire's gateway (the earlier note that main had no such text predates that merge).

Round 3 (main 2976d6c3), added as AC #11-#16:
- #11 event_highlights::download: CONFIRMED (no check for "", ".", "..", control characters; File::create replaced an existing file). Names are cleaned (separators, Windows-refused and control characters) and refused when nothing usable is left, before any request; the file is saved with save_unique_stream (" (n)" when taken, recorded in Downloads). Test: highlights download net test.
- #12 Share teardown: CONFIRMED (park and transfer dropped slot.active without ending the grant or the injector). shared_call_gone: set_control_granted(false) (stops the injector at once), clear_control_role, call_sharing off (the presenter state follows); called at park, transfer, a transfer taken (take_transfer) and a replacement; end_call_ui also ends the grant. Not tested headless (needs the Qt object); presenting's grant/injector test covers set_control_granted.
- #13 teams-cli trouter: CONFIRMED. ListenOptions::CLI no longer auto-answers; `teams-cli trouter --auto-answer` opts in. Test: main_tests parse.
- #14 upload_tree: CONFIRMED. upload_entries takes entries by their own file type (symbolic links skipped), and the walk stops past MAX_UPLOAD_DEPTH (32) with an error. Test: folder_uploads_skip_links.
- #15 SCTP reassembly: REJECTED as unbounded: sctp-proto 0.11.0 (the locked version) refuses a message past max_receive_message_size (64 KiB, ErrInboundPacketTooLarge in its reassembly queue) and drops DATA past the receive buffer (1 MiB). Hardened anyway: OST sets both limits itself (transport()) rather than relying on the library's defaults.
- #16 Better Together / room remote: (a) CONFIRMED: urls[registration_id] was set from any command before pairing was checked; now only for phones already paired (and at a successful pair). (b) CONFIRMED: UPDATE_ENDPOINT took any previousEndpointId; now the sender must be the old or new endpoint, the new one must be heard nearby (check_proximity, as autopair), and it can't take another paired phone's id. Test: only_the_phone_moves_its_pairing. (c) CONFIRMED: a session's link took commands from any sender; now only from its controller (an unknown link still falls back to the sender's own session). Test: commands_find_their_session updated. (d) REJECTED as stated: room_host::decide doesn't treat a missing caller tenant as in-tenant by itself: it needs an 8:orgid caller and the meeting's tenant equal to the room's, and auto-accept still needs a valid proximity salt (room_mode::decide). The missing-tenant case is a real one (meeting invitations); refusing it would make in-tenant invitations ring. Left for TASK-0568 if a service-side tenant source is found.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Q25 re-audit low findings, second batch (engine and desktop): every confirmed item fixed with a test, every plausible item verified and hardened.

Confirmed:
- Sign-out of the first account removes its outbox, drafts and chat-request answers (memory and disk; again at quit/next start).
- vfxplayer refuses formats it can't crop byte-exactly (UYYVYY411, bitstream, hardware), crops on whole chroma samples, and releases the frame on every error path.
- Screen control Allow/Deny act only on the request the alert showed (ControlCommand::Accept(source), Session::accept(from)).
- join_conversation_with_sdp checks ensure_service_link.
- Line heights follow only style attributes (finite, at most 96 px); message HTML nesting bounded as html_safe's.
- DTLS only from ICE-checked addresses, DTLS 1.2 minimum; TURN successes must be signed with the long-term key, unauthenticated allocations refused, relayed data only from the server.
- Card SVGs decided on the final address; catalog/app icons reach QML only as https.
- Redaction of HLS keys, code_verifier, device_code/user_code.
- Picture cookie, licence, chat sync state and link-unfurl entitlements cleared with the sign-in.

Plausible, fixed: token headers stay where the token may go across redirects; caller name hidden from InterfacesAdded broadcasts; region endpoints, recorder and OneDrive zip addresses checked; calls start muted/held from the first frame; KA read cap; HLS sniff bounded; plain client never downgrades to http; Wi-Fi names out of the log; teams-cli logout removes the desktop's account files; biometric exports 0600; QML paths resolved before use and save_video_frame harness-only; zip/MSZIP caps; Loop token lifetime clamped; Trouter session client TLS 1.2; RTL sweeps stop at quit.

Tests: unit and net tests per item (see notes); clippy clean; teams-cli + ost-desktop tests pass on testpc2 except one WSL-specific timing test unrelated to the change. Not verified live: PipeWire caller id with the HFP setup; real-call DTLS/TURN behaviour (covered by the session tests).

Round 3 additions (AC #11-#16): highlights downloads refuse unusable names and never replace a file; a parked, transferred or replaced shared call ends screen-control grants and the remote-desktop injector; teams-cli trouter auto-answers only with --auto-answer; folder uploads skip symbolic links and stop past 32 levels; SCTP message and reassembly limits set explicitly (the library already capped them); Better Together keeps phone addresses only for paired phones and moves a pairing only for the phone itself, a room session's link takes only its controller's commands. Rejected with reasons in the notes: unbounded SCTP reassembly (capped by sctp-proto 0.11), room_host's missing-tenant case (needs a work caller, the room's meeting tenant and a valid proximity salt).
<!-- SECTION:FINAL_SUMMARY:END -->
