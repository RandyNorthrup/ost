# Input validation

Every kind of input OST takes from outside, what validates it, and what
tests it. It is the evidence for the OpenSSF Best Practices criterion
`input_validation` ("check all inputs from potentially untrusted sources
… using an allowlist") and part of the [assurance case](assurance-case.md).
The trust boundaries (TB1–TB8) are the [threat model](threat-model.md)'s;
its [residual risk register](threat-model.md#residual-risk-register) lists
what isn't fully covered.

Checked against the code on `65c74e6f` (2026-12-03, TASK-0528). Code is
named by file and function, which don't drift the way line numbers do.

## Principles

- **Typed parsing, not string probing.** JSON from Microsoft's services,
  Trouter, call signalling and cards is parsed with serde into plain data
  (no object deserialization with behaviour, CWE-502). Fields OST doesn't
  know are ignored; a field of the wrong type fails that item, not the app.
- **Allowlists at the edge.** Hosts that may receive a token, URL schemes a
  link may open, HTML tags and attributes, picture formats, file types the
  desktop may open, launch arguments, `msteams:` link forms, TeamsJS
  origins and functions. Anything not listed is refused.
- **Bounds on everything unbounded.** Sizes, nesting depth, counts and
  time are capped where input can grow without end (the tables give the
  limits).
- **Output escaping where data meets a language.** HTML for Qt's rich text
  is written out from the sanitizers' allowlists, values put into script are
  serialized with `script_json`, desktop-entry `Exec=` lines and
  notification bodies are escaped, ids put into API paths are
  percent-encoded (`api::path_segment`).
- **Checked in CI.** Unit tests next to each validator, a QML lint that
  keeps untrusted text out of rich text, and weekly fuzzing of every parser
  of network and peer input ([fuzzing.md](../fuzzing.md)).

## Inputs from the network

| Input | Source (boundary) | Validation | Where | Tests |
|---|---|---|---|---|
| Chat service, Graph and middle-tier JSON | Microsoft's services over TLS (TB1); the content inside is other users' (TB2) | Parsed into typed structs; tokens go only to hosts on per-audience allowlists (https, no user info, no IP literals, whole-label host match); redirects only within Microsoft's domains; connect and read timeouts; ids put into request paths percent-encoded or checked; a Graph `@odata.nextLink` is followed only under the same Graph base; SharePoint addresses parsed and checked | `src/auth/token_hosts.rs` `allowed`, `ensure`, `redirect_policy`, `http_client`, `sharepoint_origin`; `src/api/mod.rs` `path_segment`; `src/api/drive.rs` `all_pages`, `check_id`; `src/api/client.rs` `graph_get` | `token_hosts` unit tests; `api::path_segment` tests; fuzz `chat_message`, `calendar` |
| Message HTML (chat and channel messages) | Other Teams users (TB2) | Rebuilt from an allowlist of 24 tags; `script` and `style` dropped with their content; only `href`, only http, https and mailto; pictures only as OST's own markers; plain-text views get decoded plain text and show it as plain text | `src/api/messages.rs` `sanitize_core`, `sanitize_html`; `src/api/chat.rs` `strip_html` (parser-based); `desktop/qml/MessageText.qml` | `messages` and `chat` unit tests; `desktop/tests/qml_text_format.test.mjs` (every Text/Label with a non-literal binding sets `textFormat`; rich-text views are on a reviewed allowlist, `qml_rich_text_allow.mjs`); fuzz `html_sanitizer`, `chat_message` |
| Other remote HTML: calendar and event bodies, event descriptions and email templates, meeting details, status notes, Copilot's text, app link and connector cards | Other users and apps (TB2, TB3) | html5ever's tokenizer, written out from an allowlist: tags per policy (`RICH`, `CARD`), attributes checked by value, links only http(s), mailto and tel (as the link gate opens), pictures only raster `data:` images, styles without `url()`, nesting at most 64 deep (tables 8), output escaped and balanced | `src/html_safe.rs` `sanitize`, `sanitize_card`, `text`, `link_ok`; `desktop/src/backend.rs` `safe_card_html` | `html_safe` unit tests per bypass (comment split, `on*` handlers, `javascript:` spellings, remote, `file:`, `cid:` and SVG pictures, style tricks, caps); fuzz `html_sanitizer` |
| Card JSON (Adaptive Cards, hero, list, connector and other cards; bot invoke replies) | Bots and other users (TB2) | Parsed into typed cards; card text escaped before markdown formatting; links only through the link gate; actions that reach a bot (`invoke`, `messageBack`, `Action.Execute`) only when the sender is a bot (`28:`); card HTML through `html_safe`'s `CARD` policy | `src/api/messages.rs` `swift_cards`, `property_cards`; `src/api/bot_invoke.rs`; `desktop/qml/AdaptiveCard.qml` `esc`, `markdown`; `desktop/qml/Conversation.qml` (the `28:` checks before `backend.cardInvoke`) | `messages` card tests; fuzz `adaptive_card` |
| Card, emoticon and app pictures | URLs in cards and app definitions (TB2, TB3) | https only; Microsoft hosts get a token, others the anonymous client with no cookies; 10 MB and 30 s; kept only when the magic bytes are PNG, JPEG, GIF, WebP or BMP; SVG only from the app catalog or Microsoft's static content, parsed by a capped converter; `data:` pictures only base64 raster images within the same size; link-preview thumbnails only from Teams' URL proxy | `src/api/emoticons.rs` `remote_image_file`, `raster_kind`, `raster_data_url`, `REMOTE_IMAGE_MAX_BYTES`, `REMOTE_IMAGE_TIMEOUT`; `src/svg.rs` `for_qt`; `src/api/url_preview.rs` `thumbnail_allowed`; `src/net.rs` `read_capped` | `emoticons`, `svg`, `url_preview` and `net` unit tests (a local mock server for caps and timeouts) |
| Trouter frames (push notifications) | Microsoft's Trouter over TLS (TB1) | The socket opens only as `wss://` at a Microsoft host; the session and registrar requests pass the token host check; each `3:::` frame decoded once into a typed `DataFrame`; gzip payloads capped at 16 MiB; `chat_event_json` unwraps at most two levels; frames that name OST's internal `ost/` event paths are dropped; a 90 s read-liveness deadline | `src/trouter/websocket.rs` `secure_ws_url`, `Frame::new`, `connect_with_timeout`; `src/trouter/session.rs` `get_session_id`; `src/trouter/mod.rs` `DataFrame::parse`, `MAX_GUNZIPPED`, `MAX_WRAPPING`, `is_internal_call_event` | `trouter` and `websocket` unit tests (wss-only, internal paths dropped, caps); fuzz `trouter_frame` |
| Call signalling (invitations, callbacks, roster, recorder) | Microsoft's call controller and other participants (TB1, TB4) | Parsed into typed data; signalling, hang-up and end links get tokens only when they are Teams service addresses; the recorder's command URL only from a `28:` bot endpoint at a Teams service address; only `28:` bots can be hidden from the roster | `src/calling/incoming.rs` `is_service_link`; `src/calling/recorder.rs` `command_url`, `send`; `src/calling/roster.rs` | `recorder`, `incoming` and `roster` unit tests; fuzz `call_signaling` |
| SDP offers and answers | The other side of a call (TB4) | Compressed SDP inflated with a progress check and a 256 KiB cap; parsed line by line into typed offer data; only `AES_CM_128_HMAC_SHA1_80` crypto lines; the DTLS peer certificate's SHA-256 must match `a=fingerprint` | `src/calling/sdp_compress.rs` `decompress_sdp`, `raw_inflate`, `MAX_INFLATED`; `src/calling/sdp.rs` `parse_sdp_offer`; `src/calling/webrtc_audio.rs` `dtls_handshake` | `sdp_compress`, `sdp`, `srtp` unit tests; fuzz `sdp_compress`, `sdp_parse` |
| Media packets (RTP, RTCP, SRTP, STUN, TURN, H.264) | The other side of a call (TB4) | SRTP and SRTCP authenticated (constant-time tag check) before use, with a 64-entry replay window; STUN Binding responses accepted only for OST's own transactions and with a valid MESSAGE-INTEGRITY; TWCC recorded only after authentication, from the selected peer, bounded; abs-send-time read only from the selected peer's authenticated packets and REMB only from authenticated RTCP, both bounded (an estimate is clamped); H.264 reassembly bounded | `src/calling/srtp.rs` `ReplayWindow`; `src/calling/ice.rs`; `src/calling/twcc.rs`, `abs_send_time.rs`, `recv_bwe.rs`, `remb.rs`; `src/calling/webrtc_video.rs`, `src/calling/video.rs` | unit tests per fix (TASK-0454); fuzz `srtp`, `stun`, `rtp`, `rtcp`, `twcc_recorder`, `remb`, `abs_send_time`, `h264_fua`, `h264_depacketizer` |
| Meeting data channel (remote control, screen control) | Meeting participants (TB4) | Control protocol messages only from the sharer being viewed; input injected only while control is granted, and stopped (keys and buttons released) on take-back; key bytes never logged | `src/calling/screen_control.rs`; `src/calling/meeting_media.rs`; `desktop/src/presenting.rs` | `screen_control` and `presenting` unit tests (TASK-0460) |
| 1:1 data channel's P2P video subscription (TASK-0949) | The other side of a 1:1 call (TB4) | Messages over 1024 bytes not read; sizes and rates only in range, a missing or zero size refused; only a newer sequence number taken; at most four changes of our camera a second, the last always applied; released when the channel closes or the call moves to a media processor; logged by its numbers only, at info at most once a second | `src/calling/p2p_video_sub.rs`; `src/calling/meeting_media.rs`; `src/calling/webrtc_video.rs` (`SendControl::set_subscribed`) | `p2p_video_sub` and `meeting_media` flow tests; fuzz target `p2p_video_sub` |
| Live-event (HLS) streams | Microsoft's streaming hosts (TB4) | Upstream addresses only https at public IP addresses (a literal check, a filtering resolver, a redirect policy); each body at most 32 MiB; the local proxy on `127.0.0.1:0` behind a random path | `src/calling/live_stream.rs` `MAX_UPSTREAM_BYTES` | `live_stream` unit tests (private-IP refusal, caps) |
| Web app messages (TeamsJS `postMessage`, NAA, print) | Pages in an app's frame (TB3) | Only from the app's frame or a frame nested under OST's page, over https; direct frames must be on the app's origin or declared valid domains, nested frames may only call NAA (and only from a trusted origin); replies go only to the sender's origin; `getAuthToken` resources must match the origin; device permissions only for allowed origins with the user's consent; `ostPrint` only from the app's own pages, size- and rate-limited; task-module, tab and config URLs must be on the valid domains | `desktop/src/app_host.js` (the `message` listener, `appOrigin`, `isAppOrigin`, `NESTED_FUNCS`, `PRINT_MAX_CHARS`); `src/api/app_host.rs` `origin_valid_for_app`, `resource_matches_origin`, `sso_origin_allowed`, `device_origin_allowed`, `nested_naa_tokens_allowed`, `script_json`; `src/api/tab_add.rs` `ensure_app_content_url`; `src/auth/broker.rs` `execute` | `desktop/tests/app_host.test.mjs`, `media_gate.test.mjs`, `app_auth_domain.test.mjs`, `pinned_nav.test.mjs`; `app_host`, `broker`, `tab_add` unit tests |

## Links, URLs and launches

| Input | Source | Validation | Where | Tests |
|---|---|---|---|---|
| Links clicked in messages, cards, profiles and apps | Other users and apps (TB2, TB3) | Only https, http (with a host), mailto and tel; control characters refused; every QML link goes through the gate, and Qt's own URL opener is routed through it; `href`s written by OST are attribute-safe | `desktop/src/link_gate.rs` `classify`, `link_href`, `refusal_note`; `desktop/src/backend.rs` `open_external`, `open_web_link`; `desktop/src/native.cpp` (the URL handler) | `link_gate` unit tests, including one that fails if QML calls `Qt.openUrlExternally`; fuzz `teams_link` |
| `msteams:` and `https://teams.microsoft.com` deep links | Other apps, the browser, the command line (TB5) | Parsed into a closed set of link kinds; at most 8 KiB; at most 250 people for a new chat; `msteams:` without `//` must be empty or start with `/` or `?`; chat refuses `msteams:` links | `desktop/src/teams_link.rs` `parse`, `MAX_LEN`, `MAX_NEW_CHAT_USERS` | `teams_link` unit tests; fuzz `teams_link`, `percent_decode` |
| Command-line arguments | Whoever launches OST (TB5) | Release builds take only `--help`, `--version`, `--room`, Qt's options and one Teams link; anything else exits with code 2 (CI checks it); a test-harness build is a separate build | `desktop/src/main.rs` `release_argument_error`, `link_argument`, `single_instance` | `main` unit tests; CI's "Release build refuses test-harness flags" |
| Second launch's message on the single-instance socket | Same-user processes (TB5) | The socket sits in the 0700 runtime folder; one line, at most 16 KiB, within 2 s; only `activate` or one Teams link, which is parsed again | `desktop/src/main.rs` `instance_socket`, `read_instance_line`, `INSTANCE_LINE_MAX`, `hand_over_to_running_instance` | `main` unit tests |
| Sign-in return URL | Microsoft's sign-in page (TB1) | PKCE S256 and a random `state`, checked before anything else in the reply; only main-frame navigations answer the sign-in | `src/auth/spa.rs` `code_from`; `desktop/qml/sign_in_nav.mjs` | `spa` unit tests; `desktop/tests/sign_in_nav.test.mjs` |
| Environment variables | Whoever starts OST (TB8) | Test hooks only through `dev_env`, which returns nothing in release builds; release builds drop `QTWEBENGINE_REMOTE_DEBUGGING` and all but a few GPU switches of `QTWEBENGINE_CHROMIUM_FLAGS` | `src/lib.rs` `dev_env`; `desktop/src/main.rs` `webengine_env` | `main` unit tests; [hardening.md](hardening.md#environment-variables) lists the variables that remain |
| Admin policy file | The machine's administrator | Versioned schema; unknown and wrongly typed keys ignored with a warning | `src/policy.rs` | `policy` unit tests |

## Files, clipboard and drag and drop

| Input | Source | Validation | Where | Tests |
|---|---|---|---|---|
| Downloaded files (chat, channel, OneDrive, meeting attachments) | Other users (TB2) | The remote name keeps only its last path component (`.`, `..` and empty become `download`); files are created new, never overwritten; streamed to disk, not held in memory; not marked executable or opened automatically | `src/api/files.rs` `create_unique`, `save_unique`, `save_unique_stream`; `src/api/disk_cache.rs` | `files` unit tests |
| Opening a fetched file in the desktop's app | Other users' files (TB2) | Only paths that resolve, after symlinks, under OST's cache or Downloads; a file someone else put in Teams is handed to `xdg-open` only when its type is on an allowlist of documents and viewers' kinds (never programs, scripts, `.desktop` entries, HTML or SVG): meeting attachment Preview and OneDrive/SharePoint Open in app; chat files open locally only as Office files | `desktop/src/link_gate.rs` `local_path`, `previewable_locally`; `desktop/src/backend.rs` `open_local_path`, `is_office_file`, the `attachmentFile` and `open_app` actions | `link_gate` unit tests (`previews_open_only_documents_and_viewers_kinds`) |
| Files the user picks or drops (attachments, backgrounds, avatars, branding, breakout CSV) | The local user | File URLs decoded as URLs (`file_url_to_path`); uploads at most 250 MiB; pictures decoded by Qt's image readers and frame sizes checked (`yuv420_len`, 8192 per side), 1-bit formats refused by the background player; event theme pictures at most 5 MB; a breakout-rooms CSV at most 2 MiB, 100 rooms, 1000 people, fields at most 256 characters | `desktop/src/link_gate.rs` `file_url_to_path`; `src/api/files.rs` `MAX_FILE_BYTES`; `vfx/src/lib.rs` `yuv420_len`; `desktop/src/vfxplayer.cpp`; `src/api/events.rs` `MAX_THEME_IMAGE`; `src/api/breakout_rooms.rs` `parse_csv` | `link_gate`, `vfx`, `breakout_rooms` unit tests; vfxplayer PGM/PBM tests through FFI; ASan/UBSan weekly |
| Clipboard: a pasted picture | The local user's clipboard | Taken only when the clipboard holds a picture and no text; decoded by Qt and saved again as a new PNG in OST's cache, so only pixels reach the message | `desktop/src/native.cpp` `ost_save_clipboard_picture`; `desktop/src/backend.rs` `paste_compose_picture` | — (Qt's decoder) |
| Clipboard: pasted text and HTML | The local user's clipboard | Goes into the compose box as Qt rich text; what is sent is OST's own export of the box (escaped text, a fixed set of tags, code-block languages allow-listed) | `desktop/src/richtext.cpp` (`fragmentHtml`, `codeLanguage`); `src/api/compose_blocks.rs` | `rich_text` tests through `ost_rich_blocks_to_html`; `compose_blocks` tests. Images in pasted HTML are shown, as a browser shows them (accepted in the register) |
| Clipboard: Loop components | Loop's pages (TB3) | Clipboard access only for Loop's own sites and OST's host page | `src/auth/token_hosts.rs` `loop_clipboard_allowed` | `token_hosts` unit tests |

## OST's own files

Settings, drafts, the outbox, caches and the token store are OST's own,
written 0600 in 0700 folders with atomic renames (`src/private_fs.rs`
`write_private`); reading them back uses serde with defaults, so a damaged
file loses its contents, not the app. The sealed Flatpak token file is
authenticated (HMAC-SHA-256) before it is decrypted
(`src/config/portal_secret.rs`). See the threat model's
[TB6](threat-model.md#tb6-the-local-file-system).

## Known limits

From the [register](threat-model.md#residual-risk-register):

- None left for QML rich text: remote HTML only reaches it through
  `html_safe` or `sanitize_core`, the `textFormat` lint keeps every other
  view plain, and behind both the QML engine itself reads only `file:`,
  `qrc:` and `data:` addresses (`desktop/src/netguard.cpp`). Pictures from
  the network come through the engine's checked fetch.
- Bodies from Microsoft's own services aren't size-capped in general; they
  are trusted for size as Teams trusts them (TLS, TB1). Content inside them
  that comes from other people (messages, cards, pictures) is bounded as
  above.
