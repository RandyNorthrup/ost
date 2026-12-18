# OST security assurance case

Why there is reason to believe OST meets its security requirements, and
where it doesn't yet. It ties together the [threat model](threat-model.md)
(the detailed evidence, cited as `path:line`), the [data flows](data-flows.md),
the [hardening guide](hardening.md), the [unsafe audit](unsafe-audit.md) and
[SECURITY.md](../../SECURITY.md). It is the assurance case the
[OpenSSF Best Practices](openssf-best-practices.md) silver criterion
`assurance_case` asks for: a threat model, the trust boundaries, an argument
that secure design principles are applied, and an argument that common
implementation weaknesses are countered.

As of OST 0.4.2 (December 2026; re-checked on `65c74e6f`). Where the
evidence below says **open** or **being fixed**, the claim doesn't fully
hold yet; the threat model's
[residual risk register](threat-model.md#residual-risk-register) tracks each
one to its fix.

## Top-level claim

**OST protects the user's Microsoft account, data and computer at least as
well as the Teams desktop app does, against the attackers in the threat
model.**

It's split into four sub-claims, each with its argument and evidence.

| | Sub-claim | Argument | Evidence |
|---|---|---|---|
| C1 | The security requirements are stated | What users can and can't expect is written down: [SECURITY.md "How OST protects your account"](../../SECURITY.md#how-ost-protects-your-account) and "Data, tokens and system changes", [PRIVACY.md](../../PRIVACY.md), the threat model's assumptions | Those documents |
| C2 | The threats to those requirements are known | A STRIDE threat model, built from the code, per trust boundary | [threat-model.md](threat-model.md); its inputs include two AI-assisted code reviews whose findings were verified by hand (December 2026; the second is the [pre-0.5.0 re-audit](audit-2026-12-05.md)) |
| C3 | The design counters them | Secure design principles are applied ([below](#secure-design-principles)) | Mitigations cited in the threat model |
| C4 | The implementation counters common weaknesses | Each common weakness class is countered by the language, a design rule, a test or a tool ([below](#common-implementation-weaknesses)) | Tests, CI checks, CodeQL, fuzzing, sanitizers |

## Threat model and trust boundaries

The [threat model](threat-model.md) describes the system (engine, desktop
app, QtWebEngine), its assets (the sign-in tokens, messages and files, call
media, the screen and input devices, the release artifacts) and these trust
boundaries:

| Boundary | What crosses it | Main defences |
|---|---|---|
| [TB1](threat-model.md#tb1-microsoft-services-over-tls) Microsoft services over TLS | Tokens, messages, Trouter pushes, call signalling | TLS with certificate verification, token host allowlist, PKCE sign-in |
| [TB2](threat-model.md#tb2-other-teams-users-and-their-messages-cards-and-files) Other Teams users | Messages, cards, files from anyone in a chat | HTML sanitizer (allowlist), link gate (scheme allowlist), file-name and path checks |
| [TB3](threat-model.md#tb3-embedded-web-apps-tabs-and-naa) Embedded web apps | TeamsJS calls, token requests, device permissions | Origin checks against declared valid domains, per-profile web storage, permission gate, Chromium sandbox |
| [TB4](threat-model.md#tb4-meeting-participants) Meeting participants | Roster data, media, remote control | DTLS-SRTP with fingerprint check, consent for remote control and screen sharing (portals) |
| [TB5](threat-model.md#tb5-local-ipc) Local IPC | Single-instance socket, D-Bus, loopback listeners | 0700 runtime folder, argument allowlist, random UUID paths |
| [TB6](threat-model.md#tb6-the-local-file-system) Local files | Tokens, drafts, caches, logs | Keyring, 0600/0700 modes, atomic writes, log redaction |
| [TB7](threat-model.md#tb7-flatpak-versus-native-packages) Flatpak vs native | Sandbox permissions | Minimal Flatpak permissions, portals |
| [TB8](threat-model.md#tb8-build-and-release-supply-chain) Supply chain | Dependencies, Actions, release artifacts | Locked dependencies, cargo deny/audit, SHA-pinned Actions, Sigstore attestations, SBOMs |

Out of scope, as for Teams itself: malware already running as the same
Unix user, and Microsoft's own services (trusted for what they assert).

## Secure design principles

The principles of Saltzer and Schroeder, and how OST applies each:

| Principle | How OST applies it | Evidence |
|---|---|---|
| Economy of mechanism | One gate per decision, used everywhere: one token host check (`token_hosts::allowed`), one link gate (`link_gate.rs`), one HTML sanitizer for remote HTML (`src/html_safe.rs`; chat messages through `sanitize_core`, which writes only its own tags), one log redactor (`src/redact.rs`) | TB1, TB2, TB6 |
| Fail-safe defaults | Deny unless allowed: tokens only to listed hosts; links only for https, http, mailto, tel; web-app permissions denied unless the origin and the user allow them; release builds refuse test-harness flags; no keyring means tokens stay in memory, not in a file | TB1, TB2, TB3, TB6, TB8 |
| Complete mediation | Every QML link goes through the gate (a unit test fails the build if QML calls `openUrlExternally`); every TeamsJS message is checked for its source frame and origin; every token-bearing request through the shared API clients is checked, and so are the recorder, signalling and Trouter session requests (TASK-0460, TASK-0467). What's left is in the register | TB1, TB2, TB3 |
| Open design | All code and the threat model are public; security rests on keys and tokens, not on secrecy of the design | This repository |
| Separation of privilege | Remote control needs both the sharer's grant in OST and the RemoteDesktop portal's consent; releases need a tag and the workflow's own identity to be attested | TB4, TB8 |
| Least privilege | Tokens scoped per audience; the Flatpak gets Downloads, GPU, sound and portals only; the release workflow's top-level permissions are read-only, with signing rights in one job; embedded pages get device access only per app and origin | TB1, TB3, TB7, TB8 |
| Least common mechanism | Each account has its own web profile, so cookies and storage aren't shared between accounts; brokered tokens stay in memory per app | TB3 |
| Psychological acceptability | OST looks and works like Teams, so security prompts (screen sharing, remote control, device permissions) appear where users expect them; the system's own portals ask for consent | TB4, TB7 |

Input is validated against allowlists where it crosses a boundary: hosts,
URL schemes, HTML tags and attributes, file names and types, launch
arguments, `msteams:` links, origins. [input-validation.md](input-validation.md)
lists every kind of external input, what validates it (with the function
that does) and the tests and fuzz targets that check it.

## Common implementation weaknesses

The 2024 [CWE Top 25](https://cwe.mitre.org/top25/archive/2024/2024_cwe_top25.html)
and how OST counters each:

| Weakness | Countered by | Status |
|---|---|---|
| CWE-787, 125, 119, 416, 476 (memory safety) | Rust: the engine and almost all of the desktop backend are safe Rust. `unsafe` is limited, each block justified with a `// SAFETY:` comment (Clippy enforces it in CI) and listed in the [unsafe audit](unsafe-audit.md). The C++ Qt glue (about 4,000 lines) and the unsafe Rust run under AddressSanitizer, UBSan and Miri every week ([sanitizers.yml](../../.github/workflows/sanitizers.yml)); parsers of network input are fuzzed under AddressSanitizer ([fuzzing.md](../fuzzing.md)) | Fixed: `vfxplayer.cpp` refuses 1-bit formats and checks its sizes (M-05, TASK-0472) |
| CWE-79 (cross-site scripting) | Messages are drawn by QML, not a web view, after an allowlist sanitizer; no message content runs as script; values put into pages are serialized with `script_json` | Fixed: plain text everywhere else, kept so by a CI lint (H-05, TASK-0459); every other remote HTML field through `src/html_safe.rs` (H-04, TASK-0508) |
| CWE-89 (SQL injection) | OST uses no SQL database | Not applicable |
| CWE-78, 77 (command injection) | OST never runs a shell; external programs (`xdg-open`) get arguments as a list; launch arguments are allowlisted in release builds | — |
| CWE-94 (code injection) | No `eval` of received data; the only `runJavaScript` path is the test harness, absent from release builds | — |
| CWE-22 (path traversal) | Downloads keep only the last path component and reject `.` and `..`; local files open only if they resolve, after symlinks, under OST's cache or Downloads | — |
| CWE-352 (CSRF) | Sign-in uses PKCE and a random `state`; there's no local web server taking requests except loopback listeners behind random paths | Fixed: `ostPrint` only from the app's own pages, under their own origin (H-06, TASK-0462) |
| CWE-20 (input validation) | Allowlists at every boundary (above); parsers fuzzed | Every external input and what validates it: [input-validation.md](input-validation.md). UTF-8 slicing panics fixed (H1, TASK-0456) |
| CWE-862, 863, 306, 287 (authorization, authentication) | Microsoft's services authenticate and authorize; OST checks origins and frames for TeamsJS, the sharer's grant for remote control, the sender for bot card actions | Fixed: three wrong pairing salts drop a room-remote session (H-10, TASK-0464) |
| CWE-200 (information exposure) | Token host allowlist; log redaction; 0600 files and 0700 folders; anonymous client for third-party images | Fixed (H-03, H-12, TASK-0460, TASK-0458, TASK-0500, TASK-0467, TASK-0497) |
| CWE-798 (hard-coded credentials) | None: the Microsoft client IDs in the code are public identifiers, not secrets; secret scanning and push protection are on | — |
| CWE-502 (unsafe deserialization) | Received data is parsed as JSON or XML into plain data (serde); nothing deserializes objects with behaviour or code | — |
| CWE-918 (server-side request forgery) | Not a server; client requests that carry tokens go only to listed hosts | Fixed: the live-event proxy fetches only https at public addresses, capped at 32 MiB (M-08, TASK-0500) |
| CWE-190 (integer overflow) | Rust checks overflow in debug builds, and tests and fuzzing run in debug | Fixed: frame sizes through the checked `yuv420_len` (M-05, TASK-0472) |
| CWE-400 (resource consumption) | Bounded `msteams:` links; connect and read timeouts on the main HTTP clients | Fixed: Trouter gunzip capped and unwrapping depth-limited (TASK-0460), SDP inflate capped (TASK-0454), card pictures capped at 10 MB and 30 s (M-01, TASK-0500), files streamed to disk (TASK-0468) |
| CWE-434 (dangerous file upload) | Downloads aren't marked executable or opened automatically | Fixed: a file from someone else is handed to the desktop's app only when its type is on an allowlist (`link_gate::previewable_locally`; TASK-0477, TASK-0528) |
| CWE-269 (privilege management) | No setuid binaries or maintainer scripts; one udev rule, which gives the active local session's user access to Telephony HID devices only (headsets, speakerphones; checked from the report descriptor, `desktop/tests/hid_telephony_udev.test.mjs`); the optional headset helpers ask before each system change | — |

## Assurance that this stays true

- **Every change** passes CI (Clippy with warnings as errors, tests, the
  dependency audit) and CodeQL, and is reviewed
  ([CONTRIBUTING.md "Code review"](../../CONTRIBUTING.md#code-review)); a
  change to a trust boundary updates the threat model.
- **Every week**: fuzzing, sanitizers, OpenSSF Scorecard; **every day**:
  the advisory audit of the dependencies.
- **Every release**: Sigstore-signed provenance and SBOMs for every file
  ([SECURITY.md](../../SECURITY.md#verifying-a-download)).
- **Vulnerability reports** are handled as
  [SECURITY.md](../../SECURITY.md#reporting-a-vulnerability) describes.

## Known gaps

Every finding of the first December 2026 review is fixed (re-checked on
`65c74e6f`, TASK-0528, and again in the
[pre-0.5.0 re-audit](audit-2026-12-05.md), which lists its own findings,
their fixes and what is left as low-severity follow-up work). What the register still lists as open or accepted:
whether Microsoft's middle tier enforces the tenant's app permission policy
(not verified; the admin policy blocks apps locally), three default HTTP
clients for a fixed call-signalling address (low), and two accepted
defence-in-depth limits (no network filter behind QML rich text; images in
HTML the user pastes are shown). The register is the authoritative list;
this case is updated when it changes.
