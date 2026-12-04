# OST threat model

This is a STRIDE threat model of OST, built from the code. It covers eight
trust boundaries. For each one it lists what an attacker would want, the
threats, the mitigations that exist today (cited as `path:line`), and the
risk that remains.

- **Version:** OST 0.4.2, commit `6a611f67`. Line numbers are as of that
  commit and drift as the code changes; search for the named function if a
  line has moved.
- **Inputs:** the code itself, and an independent security, performance and
  code-quality review of snapshot `7b54ab60` (the parent of the 0.4.2
  version bump, so the same code). The review's findings were verified by
  hand; their IDs (H-05, M-06.2…) are used below.
- **Status words:**
  - **Being fixed (TASK-xxxx):** a fix task exists and is in progress.
  - **Open:** confirmed, with no fix task yet.
  - **Accepted:** a known limit that OST keeps on purpose, with the reason.
- **No certifications.** OST is an independent open-source client, not a
  Microsoft product. It has no security certification (no SOC 2, ISO 27001,
  Common Criteria or FIPS validation) and has had no paid third-party
  audit. Microsoft's certifications for Teams and Microsoft 365 cover
  Microsoft's services, not OST.

Related documents: [data-flows.md](data-flows.md) (what personal data OST
keeps and sends), [hardening.md](hardening.md) (settings for organizations),
[SECURITY.md](../../SECURITY.md) (reporting and release verification) and
[PRIVACY.md](../../PRIVACY.md).

## System overview

```mermaid
flowchart LR
  subgraph Device["User's Linux session (same Unix user)"]
    UI["Qt/QML UI<br/>desktop/qml"]
    BE["Desktop backend<br/>desktop/src (Rust, C++)"]
    ENG["Engine: teams-cli crate<br/>src/ (API, auth, calling, Trouter)"]
    WE["QtWebEngine views<br/>web apps, tabs, sign-in, Loop"]
    FS[("Config, state, cache, log<br/>keyring / Secret portal")]
    UI <--> BE <--> ENG
    BE <--> WE
    BE --- FS
    ENG --- FS
  end
  MS["Microsoft services<br/>Teams, Graph, Trouter, call controller, media relays"]
  PEERS["Other Teams users, bots, webhooks,<br/>federated and personal accounts"]
  APPS["App publishers' sites<br/>(tabs, task modules, NAA)"]
  MEET["Meeting participants<br/>roster, recorder bot, room, phones"]
  LOCAL["Other local software<br/>D-Bus, portals, KWin, PipeWire, BlueZ"]
  ENG <-->|"TB1: HTTPS, WSS, DTLS-SRTP"| MS
  PEERS -->|"TB2: via Microsoft"| MS
  WE <-->|"TB3: HTTPS"| APPS
  MEET -->|"TB4: via Microsoft, media direct or relayed"| MS
  BE <-->|"TB5: local IPC"| LOCAL
```

OST has three parts:
- **Engine** (`src/`, the `teams-cli` crate): the Teams, Graph and calling
  protocols.
- **Desktop app** (`desktop/`): Rust and C++ behind a Qt Quick (QML)
  interface.
- **QtWebEngine:** hosts the sign-in page, Microsoft 365 and third-party
  Teams apps, Loop components and a few Microsoft pages.

Chat messages are drawn by QML `Text` items, not by a web view, and no
message content is run as script. The only `runJavaScript` path is the
test harness, which release builds don't contain (`desktop/qml/Main.qml:521-527`).

Boundaries TB6 (local files), TB7 (Flatpak versus native packages) and TB8
(build and release supply chain) aren't network flows, so they aren't
drawn.

### Assumptions and scope

- **Microsoft's services are trusted** for what they assert themselves:
  sign-in, routing, roster roles and policies. OST can't check those, and
  Teams desktop trusts them the same way. Data that Microsoft only relays
  from other people is *not* trusted (TB2, TB4).
- **Same-user local malware is out of scope.** Code that already runs as the
  signed-in Unix user can read the keyring, attach a debugger or replace the
  binary. This model only counts local threats from *other* users, from
  sandboxed apps, and from files or sockets that cross the user boundary.
- **The OS, Qt, OpenSSL and the desktop's portals** are trusted as
  installed. Their flaws go to their own projects (SECURITY.md, Scope).

## TB1: Microsoft services over TLS

**Assets:**
- The sign-in: refresh, access, Skype, IC3 and Graph tokens.
- The integrity of what Teams sends: messages, call invitations, Trouter
  pushes.
- Call media.

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| S | A network attacker impersonates a Microsoft host | HTTPS through reqwest with `native-tls` (system OpenSSL and trust store) (`Cargo.toml:15-16`). No code turns certificate checks off: no `danger_accept_invalid*` and no custom verifier in `src/` or `desktop/src`. The Trouter WebSocket uses the same TLS connector (`src/trouter/websocket.rs:29`). | No certificate pinning; OST trusts the system CA store, like a browser does (accepted). `src/trouter/websocket.rs:23-25` turns an `http://` socket.io address into an unencrypted `ws://`; the address comes from Microsoft's negotiate reply over TLS (open, low). |
| I | A token is sent to a host that isn't the service it's for | `token_hosts::allowed`/`ensure` (`src/auth/token_hosts.rs:101-124`): https only, no user info, no IP literals, host matched on whole labels against per-audience lists (`src/auth/token_hosts.rs:30-46`). `service_url` percent-encodes each path segment (`src/auth/token_hosts.rs:131-152`). `http_client()` is https-only and refuses redirects off Microsoft's domains (`src/auth/token_hosts.rs:156-200`). It is the main API client (`src/api/client.rs:126`). | Not every token-bearing request goes through it. The recorder `commandUrl` (H-03.1) and the call controller's acceptance, media-answer and acknowledgement links (H-03.2, `src/calling/signaling.rs:446-532,603-617`): **being fixed (TASK-0460)**. Ad-hoc `reqwest::Client::new()` clients with default redirects (`desktop/src/backend.rs`, `src/trouter/mod.rs:210,295`): partly **being fixed (TASK-0458)**. The Trouter session request sends `X-Skypetoken` to the `socketio` host named in the negotiate reply with no allowlist check (`src/trouter/session.rs:169-185`) (open, low; found while writing this model). |
| S | Sign-in is hijacked (code injection, CSRF) | The browser sign-in is an auth-code flow with PKCE S256 and a random `state` (`src/auth/spa.rs:88-128,277-279`). The code redemption sends the verifier (`src/auth/aad.rs:140-160`) to a fixed `login.microsoftonline.com` endpoint (`src/auth/aad.rs:114-115`). The pending sign-in is taken once (`desktop/src/backend.rs:12932-12936`). | `code_from` acts on an `error` before it checks `state` (`src/auth/spa.rs:156-176`), so a crafted return URL can cancel a sign-in and show up to 200 characters of text (L-03): **being fixed (TASK-0464)**. The sign-in view doesn't check `isMainFrame` (`desktop/qml/SignIn.qml:62-66`): **being fixed (TASK-0464)**. |
| S | Admins can't tell OST from Teams | — | OST signs in with Microsoft's own first-party Teams client IDs: Teams desktop `1fec8e78…` (`src/auth/mod.rs:39`), Teams on the web `5e3ce6c0…` (`src/auth/spa.rs:36`), and the personal-account clients (`src/auth/spa.rs:47`, `src/auth/mod.rs:103`). It sends Teams' `Origin` (`src/auth/spa.rs:42,52`). Entra ID sign-in logs and Conditional Access therefore see "Microsoft Teams", not OST (accepted: Microsoft offers no third-party Teams client registration; see [hardening.md](hardening.md#microsoft-365-side-controls)). |
| T | A Trouter push is forged or altered | Pushes arrive only on the TLS WebSocket opened with a negotiated session (`src/trouter/session.rs:115-143`). | Pushes carry no per-message signature, so trust rests on TLS (the same as Teams). A push to a path ending in `ost/controlInput/` is published like OST's own internal event (H-02, `src/trouter/mod.rs:754-781`; `desktop/src/backend.rs:10161-10174`): **being fixed (TASK-0460)**. |
| D | Oversized or malformed service data stalls or crashes OST | Bounded `msteams:` links (`desktop/src/teams_link.rs:43,106-135`). | Gunzipped Trouter payloads have no size cap, and `chat_event_json` recursion has no depth limit (`src/trouter/mod.rs:953-986`): **being fixed (TASK-0460)**. UTF-8 slicing panics on service text (overall review H1d): **being fixed (TASK-0456)**. Fuzzing of the parsers: **TASK-0466**. |
| I | Session ids leak through the log | The log masks credentials and personal data before writing (`desktop/src/main.rs:325-338`). | The Trouter session id and the WebSocket URL are logged at INFO (`src/trouter/session.rs:203`, `src/trouter/websocket.rs:27`): **being fixed (TASK-0460)**. |
| E | A malicious update | OST doesn't download or install updates. The check only reports a version and opens the release page (`src/api/updates.rs:18-46`, `desktop/src/backend.rs:36002-36050`). | Accepted; updates come from your package manager or a verified download (TB8). |

## TB2: Other Teams users and their messages, cards and files

**Who can cross this boundary:** any chat or channel member, a meeting chat,
a federated or personal account in a chat, a bot, or anyone who has an
incoming-webhook URL.

**Assets:**
- The user's IP address and read state (a remote image load gives both away).
- OST's availability.
- The user's files.
- The user's trust in links.

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| I | Message markup makes OST fetch a remote image (tracking pixel, IP leak) | Messages shown as rich text pass `sanitize_core`: a 24-tag allowlist, `script` and `style` dropped with their content, only `href` kept and only for http, https and mailto (`src/api/messages.rs:3624-3693,3869-3871,4797-4800`). The sanitized HTML is drawn by `desktop/qml/MessageText.qml:11-18`. Card images: https only, Microsoft hosts get a token, everyone else the anonymous client with no cookies (`src/api/emoticons.rs:421-464`). | **H-05 (high):** in-app banners and chat-list previews show message text with no `textFormat`, so Qt treats it as rich text, and `strip_html` turns `&lt;` back into `<` (`src/api/chat.rs:603-621`; `desktop/qml/NotificationBanners.qml:484-551`; `desktop/qml/ChatList.qml:1664-1668`). A plain message typed as `<img src=…>` makes OST fetch that URL on arrival. Being fixed, with the ForwardCard and HeroCard fallbacks (C-03 QML side) and the low-severity views of H-04: **TASK-0459**. Raw HTML in AppLinkCard, ConnectorCard, calendar and event bodies, CopilotPopover and `body_for_display` (`src/calling/meeting_info.rs:501-523`, a blocklist) (H-04, C-03 Rust side): **open**. OST installs no network-access filter for QML rich text, so these holes can load any http(s) or `file://` image; no script runs. |
| I | Card images fetched with no limits | https only and no credentials (above). | No timeout, no size cap and no cache limit. Remote SVG goes to Qt's SVG parser (the extension comes from the URL, `src/api/emoticons.rs:406-411`). `data:` URLs pass through (`desktop/src/backend.rs:26186-26221`). `thumbnail_allowed` is never called (`src/api/url_preview.rs:301-311`). All M-01: **open**. |
| T/S | A link opens something other than a web page | Link gate: only https, http, mailto and tel; http(s) needs a host; control characters are refused (`desktop/src/link_gate.rs:28,48-88`). Every QML link goes through `open_external`/`open_web_link` (`desktop/src/backend.rs:33089-33170`). Qt's own URL opener is routed through the gate (`desktop/src/native.cpp:189-195`). A unit test fails the build if QML calls `openUrlExternally` (`desktop/src/link_gate.rs:398-420`). | `msteams:` links with no `//` can glue text onto teams.microsoft.com (`msteams:.evil.com/x`). These only come from external launches, since chat refuses `msteams:` (M-02.1): **being fixed (TASK-0464)**. |
| E | A shared file is used to run code | Downloads keep only the last path component and reject `.` and `..` (`src/api/files.rs:703-732`). OST only opens local files that resolve, after symlinks, under its cache or the Downloads folder (`desktop/src/link_gate.rs:98-123`, `desktop/src/backend.rs:8899-8911,33172-33181`). Downloads aren't opened automatically. | Opening hands the file to `xdg-open` with no file-type check. A meeting invitation's attachment opened with **Preview** is saved under the organizer's file name and opened immediately (`desktop/src/backend.rs:34200-34212`; `desktop/qml/MeetingForm.qml:4439`). Downloads aren't marked executable, so a script or binary doesn't run directly, but its type's default app opens it (open, low; found while writing this model). |
| T | A bot's card acts without the user | Card actions that reach a bot (`invoke`, `messageBack`, `Action.Execute`) are sent only when the sender is a bot (`28:`) (`desktop/qml/Conversation.qml:5562-5576`). | A card with `refresh` calls its bot when shown, with no click (`desktop/qml/Conversation.qml:5577-5586`), as Teams does (accepted). |
| D | Crafted text crashes or hangs OST | — | Panics from slicing inside a multibyte character: unclosed `<blockquote>` (`src/api/messages.rs:4092-4095`) and `%`-decoding (`src/api/messages.rs:167`, `src/api/cloud_attach.rs:381`): **being fixed (TASK-0456)**. A `lang` attribute isn't filtered in `desktop/src/richtext.cpp` (M-06, not reachable from remote messages): **open**. |
| S | Spoofed notifications | — | The desktop notification's body is the unescaped preview (`desktop/src/backend.rs:20245-20259`), so a notification server that supports markup renders a sender's tags: **being fixed (TASK-0459)**. |

## TB3: Embedded web apps, tabs and NAA

**Who can cross this boundary:** any page loaded in an app's frame (the
app's own domains and anything they frame), task-module and dialog URLs,
and pop-ups.

**Assets:**
- Brokered tokens (NAA, `getAuthToken`).
- Identity in the TeamsJS context (UPN, object id, tenant id).
- Camera, microphone and location.
- The shared web profile's cookies (the Microsoft sign-in session).

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| S | A page that isn't the app calls TeamsJS | Messages must come from the app's frame (`e.source`) or a nested frame under OST's page (`desktop/src/app_host.js:635-666`). They must be https. Direct frames must be on the app's first origin or a declared valid domain (`desktop/src/app_host.js:69-74,151-156`; `src/api/app_host.rs:288-310`). Nested frames may only call `nestedAppAuth.execute` (`desktop/src/app_host.js:50,654`). Replies go to the sender's origin only (`desktop/src/app_host.js:161,170-171`). | Any https task-module URL is hosted as its own app whose first origin is that URL, so it gets `getContext` answers with UPN, oid and tid (`desktop/qml/WebApp.qml:176`; `desktop/qml/TaskModuleDialog.qml:110`). `joinedTeams` and `getChatMembers` are answered for every app (`desktop/src/app_host.js:441-454`; `desktop/src/backend.rs:28507-28510`). `startTask` and `saveTab` skip `validDomains`. All M-02.2/.3: **being fixed (TASK-0462)**. |
| I | Token theft through NAA or `getAuthToken` | `getAuthToken` re-checks the origin against valid domains, and the resource must match the origin (`desktop/src/backend.rs:28605-28607`; `src/api/app_host.rs:563-596`). Brokered tokens are cached in memory only (`src/auth/broker.rs:26-28`). The NAA redirect URI is `brk-multihub://<caller origin>` (`src/auth/spa.rs:254-260`), so Entra ID only issues to clients registered for that origin. | Nested NAA token requests ignore `trusted` (`src/auth/broker.rs:284-292`), and `deepNaa` stays on when the context call fails (`desktop/qml/WebApp.qml:130`) (H-01): **being fixed (TASK-0462)**. Impact is bounded by Entra ID's redirect check: a nested frame only gets tokens for its own consented app. |
| I | Camera, microphone or location without consent | `decidePermission` grants media, geolocation and notifications only when the requesting origin passes `device_origin_allowed` and the user's **App permissions** allow it; everything else is denied (`desktop/qml/WebApp.qml:714-728`; `desktop/src/backend.rs:28007-28075`; `src/api/app_host.rs:624-632`). The default is off unless the tenant pre-approves the app (`src/api/app_details.rs:2401-2407`). Pop-ups deny everything (`desktop/qml/WebApp.qml:756`). | A page can set `window.__ostMediaApp` itself (`desktop/src/media_gate.js:105`), but this only bypasses the camera pre-gate; `decidePermission` still decides (L-03): **being fixed (TASK-0462)**. AppAuthWindow's views and VideoFilterHost deny every permission request (TASK-0483); the recap and event players have no permission handler and depend on QtWebEngine's default of denying requests (not verified). |
| T | Script or HTML injection into pages OST builds | App config goes over WebChannel as data (`desktop/qml/WebApp.qml:243-248`; `desktop/src/app_host.js:89`). Values put into script are serialized with `script_json`, which escapes `<`, `>`, `&`, U+2028 and U+2029 (`src/api/app_host.rs:602-618`). The host page title is HTML-escaped (`desktop/src/backend.rs:28355-28366`). | None known. |
| T/I | Print abuse | The printer view runs with JavaScript off and no local file access (`desktop/qml/WebApp.qml:539-546`). | Any frame can send `ostPrint` with any https base. The page's subresources then load as that site (a GET-only CSRF), and the PDF is written to Downloads and opened (`desktop/src/app_host.js:644-648`; `desktop/qml/WebApp.qml:520-535`) (H-06): **being fixed (TASK-0462)**. |
| S | App sign-in pop-up result is forged | Results are only taken from the auth window's own host page: console messages count only when their source is that page, and the host view refuses every navigation once it has loaded, so the sign-in page (its opener's script) can't send it elsewhere. Addresses and message origins are matched on the parsed URL, label by label (`desktop/qml/AppAuthWindow.qml`, `desktop/qml/app_auth_domain.mjs`; TASK-0483). | A forged result would only go back to the same app's bot (H-07, low): **being fixed (TASK-0483)**. |
| I | Token posted to the wrong frame | Immersive Reader and the OneDrive Copilot pane check `e.source` (`desktop/qml/ImmersiveReader.qml:56-59`; `desktop/qml/OdspCopilotPane.qml:161-164`). Copilot tokens are limited to Microsoft hosts (`src/api/app_host.rs:828-856`). | Both use `'*'` as `targetOrigin`, and the ODSP token resource is broader than the tenant's site (H-08, low): **being fixed (TASK-0462)**. |
| I | Cookie persistence and cross-account leaks | Each account has its own web profile, `ost-apps[-<profile>]` (`desktop/src/backend.rs:8949-8988`). Desktop sign-out writes a marker, and the profile is deleted before WebEngine next starts (`desktop/src/backend.rs:9003-9022,13379-13399`; `desktop/src/main.rs:377,452`). | Being fixed (TASK-0483, M-03): session cookies stay in memory (`AllowPersistentCookies`, `desktop/qml/Main.qml`); `teams-cli logout` writes the same wipe marker (`src/config/mod.rs` `request_web_storage_wipe`); VideoFilterHost keeps its page on the app's origin, denies permissions and gives the effects socket's URL only to that origin; the recap and event players keep their page on the player's origin (`desktop/qml/pinned_nav.mjs`); Loop's clipboard goes only to Loop's own sites and the host page (`src/auth/token_hosts.rs` `loop_clipboard_allowed`). |
| E | Chromium sandbox escape | OST doesn't turn the Chromium sandbox off at run time. `QTWEBENGINE_DISABLE_SANDBOX` is set only in the Flatpak *build* environment (`desktop/packaging/flatpak/io.github.RandyNorthrup.ost.yml:118`). `desktop/src/main.rs` only adds throttling flags. Release builds drop `QTWEBENGINE_REMOTE_DEBUGGING` and every `QTWEBENGINE_CHROMIUM_FLAGS` switch but a few GPU workarounds before Qt WebEngine starts (`webengine_env`, TASK-0483); test-harness builds keep both for the test tooling. | Whoever controls OST's environment in a test-harness build can still open a DevTools port onto the signed-in profile (low; see [hardening.md](hardening.md#environment-variables)). Chromium's own bugs are patched through Qt WebEngine updates: the distribution's Qt for native packages, the KDE runtime for the Flatpak. |
| E | Third-party apps the organization blocked still run | — | OST applies no app permission or app setup policy locally. `isBlocked` only labels Store filters (`src/api/store_content.rs:566-574`), and apps run from the middle tier's definition (`src/api/app_host.rs:65-84`). Whether the middle tier enforces the policy is not verified (open; see [hardening.md](hardening.md#web-apps-and-tabs)). |

## TB4: Meeting participants

**Who can cross this boundary:** anyone admitted to a meeting, including
anonymous and federated users, bots (recorder, captions), Teams Rooms
devices, and phones paired through Better Together.

**Assets:**
- The recorder and Skype tokens.
- The user's keyboard and mouse (remote control).
- The screen contents.
- Call media.
- Meeting control (roles, lobby).

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| I | A participant gets the user's tokens through the recorder | The Skype token is attached only to caption and Copilot commands (`src/calling/recorder.rs:101-109`). | **H-03.1 (high):** `command_url` takes `commandUrl` from *any* roster participant, checking only `https://` (`src/calling/recorder.rs:437-450`). `send` then posts the Bearer token, plus `X-Skypetoken`, to it (`src/calling/recorder.rs:304-336`). Whether Microsoft passes a participant's own `endpointMetadata` through is not verified. **Being fixed (TASK-0460)**. |
| E | A participant takes control of the keyboard and mouse | Control needs the sharer's accept or give in the UI (`desktop/src/presenting.rs:359-378`) and is offered only for a whole-screen share (`desktop/src/presenting.rs:306`). The RemoteDesktop portal asks the user each session, with no persistence (`src/calling/remote_input.rs:53-87`). Input from the data channel is forwarded only from the granted controller (`src/calling/meeting_media.rs:663-672`; `src/calling/screen_control.rs:471`). | **H-02:** take-back only sends `Terminate`, and the injector and portal session stay alive until sharing stops (`desktop/src/presenting.rs:321,357`). The `ost/controlInput/` path can be reached from a Trouter frame (TB1). The viewer side accepts control messages from any participant, not only the sharer (`src/calling/screen_control.rs:868,892,905-910`). **Being fixed (TASK-0460)**. |
| I | Remote-control keystrokes in logs | The file log is INFO only (`desktop/src/main.rs:338`). | Key bytes are logged at DEBUG because of an operator-precedence bug (M-07.2, `src/calling/meeting_media.rs:659-660,745-746`). They don't reach the release file log, but can reach stderr with `RUST_LOG=debug`: **being fixed (TASK-0460)**. |
| I | The screen share shows more than intended | Sharing goes through the ScreenCast portal, which asks each time (`src/calling/screencast.rs:56-84`). A restore token is only used when `OST_SCREENCAST_RESTORE` names a file (`src/calling/screencast.rs:69-73,181-200`). On KDE, OST's annotation window is kept out of the share (`desktop/src/backend.rs:37991-38038`). | `OST_SCREENCAST_RESTORE` is a test hook read through `dev_env`, so release builds ignore it, and the token file is written 0600 (M-09): **fixed** (TASK-0479). The KWin script goes to OST's own 0700 runtime folder, created new, and the Flatpak doesn't ask KWin at all (C-01, H-09: **fixed**, TASK-0482). |
| T/D | Media tampering or call disruption | DTLS-SRTP. The peer certificate's SHA-256 must match the SDP fingerprint (`src/calling/webrtc_audio.rs:3559-3568`), and the SRTP profile is checked (`src/calling/webrtc_audio.rs:3570-3574`). | No SRTP replay window. Tag comparisons aren't constant-time (`src/calling/srtp.rs:424,580`). STUN responses aren't matched to a transaction, so a spoofer can pick the path: a denial of service, not an interception, because DTLS still checks the fingerprint (`src/calling/webrtc_audio.rs:2887-2895`; `src/calling/ice.rs:442-493`). TWCC is read before authentication (`src/calling/webrtc_audio.rs:2984-2996`). `raw_inflate` spins forever on an empty or truncated SDP blob and has no output cap (M-06.2, `src/calling/sdp_compress.rs:78-114`). All being fixed in **TASK-0454**. |
| R | Recording without the user's knowledge | A recording indicator follows the roster's recording state (`desktop/qml/CallWindow.qml:2169-2178`; `src/calling/roster.rs:609-632`). | OST has no explicit-consent prompt for meetings whose policy requires one. A grep finds no consent dialog in the calling code (open; whether the service enforces consent for clients that don't show the prompt is not verified). |
| S | A participant hides from the roster | Hidden flags are honoured as Teams honours them (`src/calling/roster.rs:133-147`). | The flags are read from the participant's own endpoint metadata. If the service passes a client's own value through, a participant could hide from OST's People pane. Not verified (open). |
| E | Meeting controls beyond the user's role | The UI offers mute-all and remove to organizers and presenters only (`desktop/qml/CallWindow.qml:266,4097`). | The service enforces roles; OST's gate is cosmetic (accepted). |
| S/E | A Teams Rooms remote or a Better Together phone drives OST | Room-remote sessions are accepted only in room mode and only for the connected meeting (`desktop/src/room_remote.rs:170-186`). Room mode needs `--room`, `OST_ROOM=1` or a room licence (`desktop/src/room_host.rs:18-30`). Better Together pairing always asks the user (Connect / Cancel) (`desktop/src/better_together.rs:453-460`). | Room-remote sessions outlive the meeting, and the 16-bit pairing salt has no attempt limit (`desktop/src/room_remote.rs:209,278-281,341-357`) (H-10). Better Together takes a phone's own `wired` claim, or a salt of 0, as proof it is nearby (`desktop/src/better_together.rs:320,423-426`) (M-08.4). Both **being fixed (TASK-0464)**. Better Together has no user switch; the admin policy (`"betterTogether": false`, hardening.md "Admin policy") turns it off (TASK-0501). |
| D | Live-event stream abuse | The local HLS proxy binds `127.0.0.1:0` behind a secret path (`src/calling/live_stream.rs:424-438`). Key and site tokens go only to the expected hosts (`src/calling/live_stream.rs:529-543`). | The upstream address isn't restricted, and the body has no size cap (M-08.1/.3): **open**. |
| T | A crafted background or avatar file | The user picks the file. | `vfxplayer.cpp` over-reads on 1-bit pixel formats (`desktop/src/vfxplayer.cpp:165`). The u32 frame-size math can wrap in release builds (`vfx/src/avatar.rs:127`). Both M-05: **open**. |

## TB5: Local IPC

**Who can cross this boundary:**
- Other processes on the user's D-Bus session bus.
- Other local users, through world-reachable loopback ports and `/tmp`.
- The system bus.
- Sandboxed apps.

**Assets:**
- OST's window and account actions.
- Unread counts and call state.
- The KWin scripting interface.
- The system-bus ModemManager name.

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| S/E | Another process drives OST through the single-instance socket | The socket sits in `$XDG_RUNTIME_DIR` (mode 0700), or in the Flatpak's own runtime folder. There is no `/tmp` fallback (`desktop/src/backend.rs:84-99`). A second instance forwards only `activate` or one Teams link, and the link is re-parsed (`desktop/src/main.rs:128-163`). Release builds refuse every argument except `--help`, `--version`, `--room`, Qt's options and one Teams link (`desktop/src/main.rs:212-284`). | There is no peer-credential check; the folder's mode is the only guard (accepted: same user). |
| I/E | Other local users reach OST's loopback listeners | The avatar, cameo, video-effects and live-event WebSockets bind `127.0.0.1:0` and require a random UUID path (`desktop/src/avatars.rs:97-121`, `desktop/src/cameo_feed.rs:21-45`, `desktop/src/video_effects.rs:376-438`, `src/calling/live_stream.rs:424-438`). | Accepted: guessing a 122-bit path isn't practical. The path does reach pages in VideoFilterHost (TB3, M-03). |
| S | Session-bus clients call OST's exported objects | The tray's StatusNotifierItem (`desktop/src/tray.rs:136-186`) and the Unity launcher entry, whose `Query` returns the unread count (`desktop/src/launcher_badge.rs:48-65`), are exported as the desktop specs require. | Any session-bus client can trigger the tray's menu actions (show, set status, Collect Support Files, Quit) and read the unread count (accepted: same user; the Flatpak can't reach other apps' names). |
| E | Abuse of the KWin scripting interface | Used only to keep OST's annotation window out of screen shares (`desktop/src/backend.rs:37991-38038`). | The Flatpak has no `--talk-name=org.kde.KWin`, so the sandbox can't load KWin scripts (C-01); the script is written to a 0700 runtime folder with `create_new` (H-09). Both **fixed** (TASK-0482). |
| S/E | The headset-call helper (fake ModemManager) | Only with the optional `install-hfp-calls.sh`, which asks before each change (`desktop/packaging/install-hfp-calls.sh:13-21`). Callers must have the user's uid and a known gateway process name (`desktop/src/hfp_calls.rs:90-145`). The bus policy covers only the user's own name (`desktop/packaging/ost-hfp-calls.dbus.conf:18-35`). | `--uninstall` reads its state file without running it and restores only a root-owned backup from `/var/lib/ost-hfp-calls`; a backup an earlier version left in the user's folder is shown, not installed as root (C-02: **fixed**, TASK-0482). |
| S | Bluetooth beacon and scan | Scanning happens only during proximity checks and room features (`desktop/src/better_together.rs:278,293`; `desktop/src/room_remote.rs:640,656`). A beacon is advertised only in room mode (`desktop/src/room_host.rs:110-120`; `desktop/src/room_ble.rs:346-371`). | The Flatpak's comment says BlueZ is for scanning, but the same grant also allows the room-mode advertisement (`desktop/packaging/flatpak/io.github.RandyNorthrup.ost.yml:81-88`) (documentation fix in this change). |
| T | The autostart entry runs something else | — | `Exec=` is written unescaped from the executable's path (`desktop/src/backend.rs:12459-12485`) (L-03): **being fixed (TASK-0464)**. The launcher entry OST writes for itself escapes correctly (`desktop/src/launcher_badge.rs:197-230`). |

## TB6: The local file system

**Assets:**
- Tokens.
- Message text in drafts and the outbox.
- Other people's names, pictures and files in caches.
- Logs.
- Downloads.

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| I | Token theft from disk | Tokens go to the Secret Service as one entry, service `ost` (`src/config/mod.rs:110-144,168-179`). Without a keyring they stay in memory (`src/config/mod.rs:577-588`). The 0600 file is used only with **Stay signed in without a keyring** or `OST_NO_KEYRING` (`src/config/mod.rs:43-47,148-150,290-296`). The Flatpak seals tokens with AES-256-CTR plus HMAC-SHA-256 (encrypt-then-MAC), using a key derived from a Secret-portal secret, into a 0600 `tokens.sealed` (`src/config/portal_secret.rs:94-199`). | Any process of the same user that can unlock the keyring reads the entry (accepted; out of scope). |
| I | Other local users read personal files | `write_private` creates a new 0600 temp file, syncs it and renames it (`src/config/mod.rs:753-781`). It is used for `config.toml`, `accounts.json`, `hub.json`, `hub-pins.json` and `tokens.sealed`. `desktop.json` and `drafts.json` are written 0600 in folders set to 0700 (`desktop/src/backend.rs:12121-12176`). The log is 0600 (`desktop/src/main.rs:299-319`). `~/.cache/ost` is set to 0700 (`desktop/src/backend.rs:11662-11675`). | `outbox.json`, `ddv.json`, `downloads.json`, `chat-requests.json`, `topn-people.json` and `calling-endpoint-id` used the umask's mode (0644), and `~/.local/state/ost` was made 0700 only when drafts were first saved. They are now written by `private_fs::write_private` (0600, atomic), and `~/.local/state/ost`, `~/.config/ost` and `~/.cache/ost` are made 0700 at start-up (`desktop/src/main.rs` `prepare_private_folders`). M-09, extended while writing this model: **fixed** (TASK-0479). |
| I | `/tmp` files | Event branding crops go to `~/.cache/ost/capture/`, stock event pictures to `$XDG_RUNTIME_DIR/ost/graphics/` and the headset control file to `$XDG_RUNTIME_DIR/ost/` (else `~/.local/state/ost/run/`), all owner-only. Without `HOME`, OST reads the home folder from the password database, or doesn't start (`desktop/src/main.rs` `prepare_private_folders`; TASK-0479). | The KWin script is covered under TB5. The `teams-cli call-test` command's call audio and Trouter frames are written only with `OST_CALL_DUMPS` in dev-hooks builds, to OST's 0700 runtime folder, created new (H-09: **fixed**, TASK-0482). |
| I | Credentials or personal data in logs | Every line is redacted before it is written. The file uses the Personal level: credentials, names, addresses, phone numbers and message text are removed (`desktop/src/main.rs:325-338`; `src/redact.rs`). stderr uses the Personal level when it isn't a terminal (`desktop/src/main.rs:70-80`). The file level is fixed at `info` (`desktop/src/main.rs:338`). Feedback log tails also run `mask_line` (`src/feedback.rs:193`; `desktop/src/backend.rs:22711-22712`). | Collect Support Files copies the log (already masked) without `mask_line` (`desktop/src/backend.rs:28321-28352`) (M-07): **open**. `RUST_LOG` raises stderr's level in release builds (`desktop/src/main.rs:324`). |
| I | Data left behind after sign-out | Sign-out deletes the tokens, the account's `accounts.json` entry and its web profile (TB3). Removing an added profile also deletes its folder and state files (`desktop/src/backend.rs:9028-9056`). | `~/.cache/ost`, drafts, the outbox, the download history, `hub.json`, `topn-people.json`, the log and support bundles stay (see [data-flows.md](data-flows.md#retention-and-deletion)). Caches have no size limit or expiry (perf review H-3) (open). |
| T | Race or corruption of state files | Atomic renames for config and drafts. | `outbox.json` is written through a shared `.tmp` with no lock, so a torn write can empty the outbox (overall review H6.1a) (open). |

## TB7: Flatpak versus native packages

| Aspect | Flatpak | .deb, .rpm, AppImage, AUR |
|---|---|---|
| Sandbox | Yes (`desktop/packaging/flatpak/io.github.RandyNorthrup.ost.yml:35-90`) | None; OST runs with the user's full rights |
| Tokens | Sealed with a Secret-portal secret. No Secret Service access, so it can't read other apps' secrets (`yml:69-75`) | Secret Service entry |
| Files | Downloads folder only (`yml:65`) | The whole home folder |
| Devices | GPU (`yml:51`). Cameras through the Camera portal (`src/calling/camera_pw.rs:225-228`). Sound through `pipewire-0` and PulseAudio (`yml:58-59`) | Everything the user can open, including `/dev/video*` and `/dev/hidraw*` (headset buttons, `src/calling/hid_telephony.rs:1474`) |
| Session bus | Notifications, StatusNotifierWatcher, Unity launcher (`yml:68-80`); no KWin | Everything |
| System bus | logind, NetworkManager, BlueZ (`yml:86-88`) | Everything the bus policy allows |
| Updates | Flatpak bundle from the release page; no repository yet | The distribution's package manager, or a manual download; AUR builds |

**Residual risks:**
- The Flatpak has no KWin grant, so a compromised sandbox can't run
  scripts in the compositor (C-01: **fixed**, TASK-0482). Inside it OST
  skips the KWin screen-share exclusion of its annotation window
  (`/.flatpak-info`); the native packages keep it.
- The raw `pipewire-0` socket gives the sandbox the PipeWire graph
  (accepted for now; the camera already uses the portal).
- Native packages have no maintainer scripts, setuid binaries or udev
  rules. Grepping `desktop/packaging` finds no `postinst`, `%post`,
  `setcap` or udev files.

## TB8: Build and release supply chain

**Assets:** the integrity of the binaries users install, the release
workflow's credentials, and the AUR SSH key.

| STRIDE | Threat | Mitigations in the code | Residual risk |
|---|---|---|---|
| T | A tampered release artifact | Every release file, `SHA256SUMS` included, gets a GitHub build-provenance attestation signed through Sigstore (`actions/attest-build-provenance`, `.github/workflows/release.yml:340-343`). It runs in the `release` job, which holds the only `id-token`/`attestations` write permissions (`.github/workflows/release.yml:295-300`); the top level is `contents: read` (`.github/workflows/release.yml:43-44`). Each package is built in its distribution's container (`.github/workflows/release.yml:93,154-157,188-191`), and the Flatpak builder image is pinned by digest (`.github/workflows/release.yml:220`). | Release packages aren't GPG-signed, and there is no Flatpak repository or apt/dnf repository with signed metadata. Verification relies on `gh attestation verify` (SECURITY.md) (accepted for now). The provenance is SLSA Build Level 2: the attestation step runs in the same workflow as the build, so a compromised workflow could attest what it didn't build; Level 3 needs the build and signing in a reusable workflow (SECURITY.md, "Build provenance") (open, low). Each release carries CycloneDX SBOMs bound to its packages by SBOM attestations. The distribution containers are tags, not digests. |
| T | A compromised dependency | Every crate comes from crates.io at the `Cargo.lock` checksum (`--locked`), except the zbus 6 ports of ksni and keyring's Secret Service store, copied into `vendor/` at a fixed upstream commit (`Cargo.toml` `[patch.crates-io]`) until they are released. `cargo deny` checks advisories, licences, sources and bans, and `cargo audit` runs too (`.github/workflows/ci.yml:118-121`). Unknown registries and git sources are denied (`deny.toml` `[sources]`). Yanked crates are denied (`deny.toml:19`). The tool binaries are pinned by version and SHA-256 (`.github/workflows/ci.yml:91-111`). | Dependabot proposes weekly updates (cargo, Actions, npm, pip; 7-day cooldown) and security updates (`.github/dependabot.yml`); the Advisories workflow re-runs the audit on `main` daily, and an accepted advisory past its review date fails it (`tools/ci/dependency-audit.sh`). CodeQL runs through the repository's default setup (Rust, C/C++, JavaScript, Python, Actions), and OpenSSF Scorecard weekly (`.github/workflows/scorecard.yml`). |
| T | A compromised GitHub Action | Every `uses:` is pinned to a 40-character commit SHA. The release workflow's checkouts set `persist-credentials: false`. | The checkout of CI's release-flag job doesn't set `persist-credentials: false` (`.github/workflows/ci.yml:223`) (L-01): **open**. |
| E | Test hooks shipped in a release | The harness is compiled only with `test-harness` (`desktop/Cargo.toml:43-51`). `dev_env` returns nothing without `dev-hooks` (`src/lib.rs:28-39`). Release builds refuse harness flags with exit code 2, and CI checks this along with the absence of the harness QML (`.github/workflows/ci.yml:215-260`; `desktop/src/main.rs:212-284`). | About 30 other `OST_*` variables are read directly in release builds. Most select devices or profiles, but `OST_SCREENCAST_RESTORE`, `OST_NO_KEYRING` and the room variables change security behaviour (see [hardening.md](hardening.md#environment-variables)) (open, low). |
| T | The AUR package is updated from a tampered source | `ost` builds the tagged source, and `ost-bin` pins the AppImage's SHA-256. | `update-aur.sh` pins AUR's ed25519 host key (from the Arch wiki, with a written rotation procedure) and refuses any other key before anything is pushed; ost-bin's sums are checked against the release's attested `SHA256SUMS` (L-01, TASK-0482 and TASK-0525): fixed. |
| T | A release published from a commit that failed its tests, or a published release's files replaced | The release workflow runs CI (ci.yml, as a called workflow) on the tag's exact commit and attaches nothing unless every job passed; `tools/ci/release-gate.mjs` refuses to attach to a published release, and the bundled-source backfill only adds new files with their own checksum file. Every file has a build-provenance attestation. | Immutable releases and a tag ruleset for `v*` are repository settings for the maintainer ([openssf-best-practices.md](openssf-best-practices.md#repository-settings-for-the-maintainer)); tags are not signed (TASK-0525). |
| S | A fake OST build | — | Anyone can repackage OST. Only artifacts that pass `gh attestation verify` against `RandyNorthrup/ost` and its `release.yml` come from this project (accepted). |

## Residual risk register

Each confirmed item, its review ID and its status as of this commit. Each
fix task's own notes record what it closed.

| Review ID | Boundary | Severity | Status |
|---|---|---|---|
| H-05 | TB2 | high | Being fixed: TASK-0459 |
| H-03.1, H-03.2 | TB1, TB4 | high, low | Being fixed: TASK-0460 |
| M-06.2 (`raw_inflate`), M-04, TWCC, STUN | TB4 | medium–low | Being fixed: TASK-0454 |
| H-02, M-07.2, Trouter caps, session id at INFO | TB1, TB4 | medium–low | Being fixed: TASK-0460 |
| H1a, H1b, H1c, H1d (UTF-8 and slice panics) | TB1, TB2 | high–low | Being fixed: TASK-0456 |
| H-01, H-06, H-08, M-02.2/.3, media gate | TB3 | medium–low | Being fixed: TASK-0462 |
| H-10, M-08.4, M-02.1, L-03 (sign-in, autostart, portal, `open_file`) | TB1, TB4, TB5 | low | Being fixed: TASK-0464 |
| H-12, perf C-6 (shared token-safe HTTP client) | TB1 | low | Partly being fixed: TASK-0458 |
| Fuzzing of network and peer parsers | TB1, TB2, TB4 | — | Planned: TASK-0466 |
| H-04, C-03 (Rust side), M-06 `lang` | TB2 | medium | Open |
| M-01 (card image caps, SVG, `data:`) | TB2 | medium | Open |
| H-07, M-03 (auth window, cookies, CLI logout, VideoFilterHost, players, Loop clipboard) | TB3 | low | Being fixed: TASK-0483 |
| C-01, H-09 (KWin grant, `/tmp` files) | TB5, TB6, TB7 | medium | Fixed (TASK-0482: no KWin grant; KWin script and call-test dumps in a 0700 runtime folder, created new; dumps only with `OST_CALL_DUMPS` in dev-hooks builds) |
| C-02 (headset helper uninstall) | TB5 | low | Fixed (TASK-0482: root-owned backup in `/var/lib/ost-hfp-calls`; state read, not sourced) |
| M-09 (file modes, restore token, `$TMPDIR` fallback) | TB4, TB6 | low | Fixed (TASK-0479) |
| M-05, H-11, clipedit (native media code) | TB4 | low | Open |
| M-08.1/.3, M-07.1/.3/.4/.5, L-02 | TB1, TB4, TB6 | low | Open |
| L-01 (AUR host key and checksum, `persist-credentials`) | TB8 | low | Fixed (TASK-0482: pinned host key; ost-bin's sums checked against the attested SHA256SUMS; every checkout `persist-credentials: false`) |
| Overall H6.1a (outbox write race) | TB6 | medium | Fixed (TASK-0479) |
| Trouter session request to an unchecked `socketio` host | TB1 | low | Open (found while writing this model) |
| `QTWEBENGINE_REMOTE_DEBUGGING` and `QTWEBENGINE_CHROMIUM_FLAGS` honoured | TB3 | low | Being fixed: TASK-0483 (found while writing this model) |
| Meeting attachment Preview opens any file type | TB2 | low | Open (found while writing this model) |
| No explicit recording-consent prompt | TB4 | not rated | Open (needs research into Teams' behaviour) |
| No off switch for Better Together or the update check | TB4, TB1 | not rated | Open (feature gap for managed deployments) |
