# Personal data flows

This lists what personal data OST keeps on the device, where it keeps it,
with what file permissions and for how long, and what OST sends where. It
is built from the code at OST 0.4.2 (commit `6a611f67`); `path:line`
citations are as of that commit. [PRIVACY.md](../../PRIVACY.md) is the
user-facing summary of the same facts.

Paths use the XDG defaults: `~/.config` for `$XDG_CONFIG_HOME`,
`~/.local/state`, `~/.local/share` and `~/.cache`. In the Flatpak, all of
them are under `~/.var/app/io.github.RandyNorthrup.ost/`.

## Categories of personal data

| Category | Examples | Whose |
|---|---|---|
| Credentials | Refresh, access, Skype, IC3 and Graph tokens; Microsoft sign-in cookies | The user's |
| Identity | UPN, display name, object id, tenant id, licences | The user's and their other signed-in accounts' |
| Communications | Message text and HTML, drafts, unsent messages, chat ids | The user's and the people they talk to |
| People data | Names, profile pictures, presence, "top people" | Colleagues and contacts |
| Content | Message images, shared files, recordings, clips, thumbnails | Anyone who shared them |
| Device and usage | Device endpoint id, Wi-Fi network name (work location), call and sign-in states in the log | The user's |
| Media | Microphone, camera and screen during calls | The user's |

## Stored on the device

"Umask" means the file is created with the process's default mode (0644
under the usual umask 022). Whether other local users can read it then
depends on the folder's mode, which is listed where it matters.

### Credentials

| Where | What | Protection | Removed |
|---|---|---|---|
| Secret Service: service `ost`, account `teams-tokens[:<profile>]` (`src/config/mod.rs:113-147`) | All tokens, as one entry | The keyring's own encryption and unlock | At sign-out (`src/config/mod.rs:718-729`; `src/auth/oauth.rs:760-766`) |
| Flatpak: `config/teams-cli/tokens.sealed` (`src/config/portal_secret.rs:29`) | All tokens | AES-256-CTR plus HMAC-SHA-256 under a key derived from a Secret-portal secret (`src/config/portal_secret.rs:97-176`); file 0600 via `write_private` (`src/config/portal_secret.rs:197-202`) | At sign-out |
| `~/.config/teams-cli/config.toml`, only with **Stay signed in without a keyring** or `OST_NO_KEYRING=1` (`src/config/mod.rs:46-50,151-153`) | All tokens, unencrypted | 0600, atomic (`src/config/mod.rs:756-784`) | At sign-out |
| Memory only, when there is no keyring and no opt-in (`src/config/mod.rs:580-591`) | All tokens | Process memory | When OST quits |
| Brokered tokens for embedded apps (`src/auth/broker.rs:29-31`) | Per-app NAA tokens | Process memory only | At sign-out or quit |
| `~/.local/share/OST/QtWebEngine/ost-apps[-<profile>]` and `~/.cache/OST/QtWebEngine/…` (`desktop/src/backend.rs:8952-8991`) | Microsoft sign-in cookies, among them two that OST sets itself: the identity broker's (`desktop/src/web_sso.rs`) and SharePoint's `SPOIDCRL` for your organization's own sites (`desktop/src/sp_session.rs`), which leave the store as you sign out; embedded apps' cookies, local storage, IndexedDB and cache. Session cookies stay in memory for the run (`AllowPersistentCookies`, `desktop/qml/Main.qml`) | QtWebEngine's defaults | Desktop sign-out deletes the account's profile before WebEngine next starts (`desktop/src/backend.rs:9006-9025,13382-13402`). `teams-cli logout` writes the same marker, so the desktop deletes it at its next start (`src/auth/oauth.rs` `logout`). |

### Configuration and account state (`~/.config/teams-cli/`, `profiles/<name>/` for another account)

| File | Personal data | Mode | Written | Retention |
|---|---|---|---|---|
| `config.toml` | Tenant, name, sign-in address, service endpoints, licences (`src/config/mod.rs:364-376`) | 0600, atomic | On save | Tokens cleared at sign-out; the rest stays |
| `accounts.json` | UPN, name, object id, presence and organization of each signed-in account | 0600; each OST's change is made under a lock (`.accounts.json.lock`) so profiles don't drop each other's (`src/config/mod.rs` `record_account`) | Sign-in, presence changes | The account's entry is removed at sign-out (`desktop/src/backend.rs:13357`) |
| `hub.json`, `hub-pins.json` | Unread counts, recent chats, pinned accounts | 0600; `hub-pins.json` changed under a lock (`src/config/mod.rs`) | When they change | Kept |
| `topn-people.json` | Microsoft's "top people" list: colleagues' names | 0600 (`src/api/search.rs`) | On refresh | Kept |
| `calling-endpoint-id` | A random id for this device's calls | 0600 (`src/trouter/registrar.rs`) | Once | Kept |
| `chat-list.json`, `chat-names.json` | The chat list as last shown (names, previews) with the Activity feed's first page as shown (each item's kind, people, place, preview and ids, without the banner texts, template and context fields no view draws) and its read position, how many saved messages, followed threads, unread mentions and due reminders you had (numbers alone, with the version the service gave the saved messages' list), and group chats' members and their short profiles, for the next start; each names its account and is used only for it | 0600, atomic, written only while the account is signed in, at most every 30 s | On list and feed reads | An explicit sign-out deletes them. A sign-in that ends on its own (its refresh token refused) moves them aside (`*.aside`, tagged with the account's MRI and the time in `kept-aside.json`); they come back only if the same account signs back in within 15 minutes, and any other account's sign-in, the 15 minutes passing, or the next start after that deletes them (`src/auth/kept_aside.rs`, TASK-0886) |

Every file here is written by `write_private` (a new 0600 file, synced,
renamed over the old one; `src/private_fs.rs`, `src/config/mod.rs`), and the
folder is made 0700 by whichever write gets there first.

### Desktop settings (`~/.config/ost/`)

| File | Contents | Mode | Retention |
|---|---|---|---|
| `desktop.json` | OST's settings, paired Better Together phones (`BTPairedDevices`, `desktop/src/better_together.rs:34`), app device permissions (`appDevicePermissions`) | 0600 in a 0700 folder (`desktop/src/backend.rs:12139-12179`) | Kept |
| `ddv.json` | Diagnostic Data Viewer state and connection string | 0600 (`src/api/ddv.rs`), in the 0700 folder | Kept; the connection lasts 24 hours (`src/api/ddv.rs:27`) |

### State (`~/.local/state/ost/`)

| File | Personal data | Mode | Retention |
|---|---|---|---|
| `ost-desktop[-<profile>].log` | Sign-in and call states, services called and errors, with credentials and personal data masked (below) | 0600 (`desktop/src/main.rs:302-322`) | Truncated at each start. With **Extended diagnostics data**, appended across starts. Only at start is a log over 64 MB moved to `.previous.log` (one generation); while OST runs the log has no size limit (`desktop/src/main.rs:103-108,312-319`) |
| `drafts.json` | Unsent drafts (HTML) per chat | 0600 (`desktop/src/backend.rs` `save_drafts`) | Until sent or cleared; deleted at sign-out (`desktop/src/backend.rs` `forget_signed_out_account_state`) |
| `draft-deletes.json` | Synced drafts sent or cleared here whose delete Teams hasn't answered: draft id, chat id, the account, the time and a digest of the text, not the text | 0600 (`desktop/src/draft_deletes.rs` `save`) | Until answered, 30 days at most; deleted at sign-out and when another account signs in |
| `outbox.json` | Queued messages: conversation id, HTML, display name, sender id (`src/api/outbox.rs:32-49`) | 0600, atomic, saves in order (`src/api/outbox.rs` `save_and_notify`); an unreadable file is kept as `outbox.json.bad` | Delivered entries are dropped 10 minutes later, when the outbox next opens; failed ones are kept until sign-out, which empties it in memory and deletes the file (`src/api/outbox.rs` `clear`) |
| `held.json` | Messages Send was pressed on that hadn't gone: text and HTML, file paths and where each led when it was held (a path that leads elsewhere since is never sent), the chat id or the new chat's people (ids and names) and topic, the writer's id | 0600, atomic (`desktop/src/held.rs` `save`); an unreadable file is kept as it is | Until sent or deleted by the user; deleted at sign-out (`desktop/src/backend.rs` `forget_signed_out_account_state`) |
| `chat-requests.json` | Chat ids and the user's answers to chat requests | 0600 (`desktop/src/backend.rs` `remember_request_answer`) | Until sign-out |
| `event-forms.json` | A webinar or town hall form not saved when a sign-in was refused: its title, description, times and the people picked or typed, with the account it is for | 0600 (`desktop/src/event_forms_kept.rs` `keep`) | Until that account signs in again (given back once); deleted at sign-out and when another account signs in |
| `downloads.json` | Names and paths of files downloaded with OST | 0600 (`src/api/downloads.rs`) | The last 200 (`src/api/downloads.rs:32,65`) |
| `user-actions.json` | The user's own chat changes waiting out a chat-service hold: which one, the chat's id and name, the message's id, a reaction's key, the account's id and the time; the message's edit time then; for an edit its text (HTML), quote, pictures and options, its request as it will be sent (HTML, quote, the mentioned people's ids and names, options), and a SHA-256 of how the message then looks. Also scheduled messages whose deletion waits in the same way: the message's row (its text too), the chat's id, its time, the account's id, and an unsaved edit of it | 0600, atomic (`desktop/src/user_actions.rs` `save`) | An entry until its change is saved or refused, a deletion's until the service has answered; an edit, a delete, an undelete or a reaction a run left is sent at that account's next start once its message was read, for 48 h after it was made and at most 10 failed requests, and dropped if the message was changed or deleted elsewhere (`judge`); what isn't sent is told once, then taken out; deleted at sign-out and when another account signs in |
| `scheduled-cancels.json` | An earlier version's file of the scheduled messages whose deletion waits | 0600 | Taken over into `user-actions.json` at the first start and removed (`desktop/src/user_actions.rs` `open`, `save`); deleted at sign-out and when another account signs in |
| `account.json` | The ids of the account whose drafts, queued messages and waiting changes are kept here | 0600 (`desktop/src/backend.rs` `forget_another_accounts_files_in`) | Until sign-out, or until another account signs in, whose ids replace it |

The folder is made 0700 at start-up, before anything is written to it
(`desktop/src/main.rs` `prepare_private_folders`), as are `~/.config/ost`
and `~/.cache/ost`.

### Cache (`~/.cache/ost/`)

The folder is made 0700 at start-up (`desktop/src/main.rs`
`prepare_private_folders`) and whenever OST writes a cached image or
picture. Files inside are 0600 or umask; the 0700 folder keeps both
private.

| Folder | Contents | Retention |
|---|---|---|
| `timelines[-<profile>]/` | The newest 100 messages of the last 64 conversations opened, each file naming its account; with a chat its members' ids, its thread's properties (topic, meeting with its join link, tabs, pins; no call's liveness) and your saved, followed and reminder marks (0600, `desktop/src/timeline_cache.rs`, `desktop/src/backend_open_kept.rs` `open_to_keep`) | An explicit sign-out deletes them. A sign-in that ends on its own moves the folder aside (`.aside`) with `chat-list.json`, by the same rules (`src/auth/kept_aside.rs`, TASK-0917) |
| `images/` | Inline message images (0600, `desktop/src/backend.rs:11923-11954`), recording thumbnails, app icons | No eviction |
| `photos/` | Profile pictures (0600), refetched after 24 hours (`desktop/src/backend.rs:12495,12514-12519`) | No eviction |
| `card-images/`, `emoticons/`, `custom-emoji/` | Pictures from cards (any https host), cards' Fluent icons (their drawings, as JSON), and emoji and stickers (`src/api/emoticons.rs`) | No eviction |
| `thumbs/`, `preview/`, `sitelogos/` | File thumbnails and previews (`src/api/drive.rs:998,1087,1423`) | No eviction |
| `open/<id>/` | Full copies of OneDrive or SharePoint files opened in a desktop app (`src/api/drive.rs:1436-1459`) | No eviction |
| `attachments/` | Meeting invitation attachments opened with Preview (`desktop/src/backend.rs:34203-34215`) | No eviction |
| Clips, shared videos, music, backgrounds, translated strings, feature settings, models | As named | No eviction; models are checked against a pinned SHA-256 (`src/calling/sign_detection.rs:35,196-206`; `src/calling/voice_isolation.rs:33,148`) |
| `feedback/<time>/` | Feedback reports: details file (0600, in a 0700 folder; `desktop/src/backend.rs:8917-8945`), screenshots, optional masked log tail | Never cleaned |

No cache has a size limit or expiry (perf review H-3). Everything in
`~/.cache/ost` can be deleted safely; OST fetches what it needs again.

### Other places

| Where | Contents | Mode | Retention |
|---|---|---|---|
| Downloads folder (`downloadDir`, else `$XDG_DOWNLOAD_DIR`, else `~/Downloads`; `desktop/src/backend.rs:7420-7435`) | Downloaded files; printed pages as PDF; profile exports (`desktop/src/backend.rs:36087`) | Umask | The user's |
| `~/.local/share/ost/backgrounds/uploads/` | Call backgrounds the user added (`desktop/src/video_effects.rs:123-129,208-238`) | Not verified (written by C++) | The user's |
| `~/.config/autostart/ost-desktop.desktop` | Only while **Auto-start OST** is on (`desktop/src/backend.rs:12462-12488`) | Umask | Removed when turned off |
| `~/.local/share/applications/io.github.RandyNorthrup.ost.desktop` | Only for builds not installed by a package, and not in the Flatpak or Snap (`desktop/src/launcher_badge.rs:265-319`) | Umask | Kept |
| `~/Desktop/OST Support Logs <time>/` | Collect Support Files: copies of the log (keeping 0600) and `version.txt` (`desktop/src/backend.rs:28324-28355`) | Folder umask | Never cleaned |
| `~/.local/share/ost/hfp-calls/` | Only after the headset setup: what it changed | Umask | Removed by `--uninstall` |
| `~/.cache/ost/capture/branding-*.jpg` | Cropped event branding pictures (`desktop/qml/EventsView.qml` `saveCrop`) | In the 0700 folder | Never deleted |
| `$XDG_RUNTIME_DIR/ost/graphics/` | Stock event pictures (`src/api/event_form.rs` `graphics_file`) | 0600 in a 0700 folder | Until logout |
| `$TMPDIR/ost-exclude-<pid>.js` | KWin script with a window title, for about a second (`desktop/src/backend.rs:38010-38039`) | Umask | Deleted after use |
| `$XDG_RUNTIME_DIR/ost-desktop[-<profile>].sock`, `ost/hid-control` | Single-instance socket; headset control PID (`desktop/src/backend.rs:87-102`; `src/calling/hid_telephony.rs` `control_file`) | In the 0700 runtime folder; the PID file 0600 | Until logout |
| `teams-cli call-test` only: `/tmp/received_audio.*`, `/tmp/add_recorder_response.json`, raw Trouter frames | Received call audio and call data (`src/calling/call_test.rs:634,1131`; `src/calling/recording.rs:187,614,622`) | Umask, fixed names | Never deleted |

With `HOME` unset, OST takes the home folder from the password database;
without one it doesn't start, rather than keep its files in `$TMPDIR`
(`desktop/src/main.rs` `prepare_private_folders`; `src/private_fs.rs`).

## What the log keeps

- **File log:** fixed at `info` in every build (`desktop/src/main.rs:341`).
  Every line passes the Personal redaction before it is written: tokens,
  `Authorization` and cookie headers, client secrets, signed-address
  parameters, sign-in codes, meeting passcodes and sharing links; and also
  e-mail addresses and UPNs, phone numbers, and names and message text in
  JSON fields (`desktop/src/main.rs:328-340`; `src/redact.rs`).
- **stderr:**
  - Defaults to `warn`, but `RUST_LOG` can raise it in release builds
    (`desktop/src/main.rs:327`).
  - It gets the same Personal redaction when it isn't a terminal, which is
    the case when OST is started from the desktop and the journal keeps
    stderr. At a terminal only credentials are removed (`desktop/src/main.rs:73-83`).
- **Known exceptions:** the Trouter session id and the WebSocket URL are
  logged at INFO (`src/trouter/session.rs:206`, `src/trouter/websocket.rs:30`;
  being fixed in TASK-0460).

## Sent off the device

### To Microsoft, for the signed-in account

All over HTTPS, WSS or DTLS-SRTP. A token is attached only after
`token_hosts::allowed` passes, except for the gaps listed in the threat
model (TB1).

| Destination | What | When |
|---|---|---|
| `login.microsoftonline.com`, `login.microsoft.com`, `login.live.com` | Sign-in, token refresh, NAA brokered tokens | Sign-in; then as tokens expire |
| `teams.microsoft.com`, `teams.cloud.microsoft`, `teams.live.com`, `*.teams.office.com`, `*.skype.com` (`src/auth/token_hosts.rs:33-43`) | Chats, messages, presence, calendar, calls, settings, read receipts; the user's own messages and reactions | While OST runs |
| `*.trouter.teams.microsoft.com`, `*.trouter.io` | Push channel registration (device endpoint id) | While OST runs |
| `graph.microsoft.com`, `substrate.office.com`, `outlook.office.com`, `*.sharepoint.com`, `*.officeapps.live.com` | Files, search, people, calendar, Office viewers | On use |
| `urlp.sfbassets.com` | Link-preview pictures through Teams' preview service (`src/auth/token_hosts.rs:47`) | When a preview shows |
| `teams.microsoft.com/trap/tokens` and Teams' media relays (`default.relay.teams.microsoft.com`, UDP 3478, TCP and TLS 443, and the relay it redirects to) | The relays' TURN credentials (TRAP token, with the calling token: `src/calling/relays.rs`); a STUN Binding and a TURN allocation for each WebRTC call; call audio, video and screen share when the call's path runs through the relay | The token once the push channel is up and every few hours after; the rest during calls. No third-party STUN server is asked |
| `augloop.office.com` | Draft text for **Write with Copilot** (`src/api/compose_copilot.rs:4-23`) | Only when the user asks |
| Copilot, Loop, Whiteboard and other Microsoft 365 web apps | Whatever the user does in them; Microsoft's web code can send its usual web telemetry | On use |
| Microsoft content networks (`statics.teams.cdn.office.net`, `*.onecdn.static.microsoft`, `res.cdn.office.net`) | Requests for Teams' own pictures, strings and emoji | On use |

### To others

| Destination | What is sent | When | Can be avoided |
|---|---|---|---|
| `api.github.com` | IP address and `User-Agent: ost/<version>` (`src/api/updates.rs:21-30`) | 20 seconds after start, then every 24 hours (`desktop/qml/Main.qml:2854-2859`) | No setting turns it off ([hardening.md](hardening.md#updates)) |
| Any https host named by a card, connector card or bot | IP address and the request, with no cookies or tokens (`src/api/emoticons.rs:435-467`) | When a message with a card picture is shown | No |
| Any http(s) host named in message markup (H-05, H-04) | IP address and request | When the message, banner or preview is shown | Being fixed (TASK-0459); see the threat model, TB2 |
| `media*.giphy.com` | IP address; the GIF requested | When the GIF picker is open, or a received message shows a GIF (`desktop/qml/Conversation.qml:3591-3596`) | **Optional connected experiences** off empties the picker (`desktop/qml/FunPicker.qml:36-40`); GIFs in received messages still load (block `media*.giphy.com` at a proxy to stop them) |
| `huggingface.co`, `github.com` | IP address; model download | First use of sign language detection or voice isolation | Don't use those features |
| Third-party Teams app publishers' sites | Whatever the app's pages load; TeamsJS context (UPN, object id, tenant id) and brokered tokens for that app (threat model, TB3) | When the user opens the app | Organization app policies ([hardening.md](hardening.md#web-apps-and-tabs)) |
| A Diagnostic Data Viewer address the user enters | Update-check and feedback events | 24 hours after the user turns it on (`src/api/ddv.rs:27,111-149`) | Off by default |
| `github.com` (in the user's browser) | Feedback title, text and the contact answer, in the issue form's address | Only when the user submits feedback that way | The "Copy text" option sends nothing until the user pastes it |
| Bluetooth (local radio) | Room mode advertises a beacon (`desktop/src/room_ble.rs:349-374`); proximity checks scan | Room mode; Better Together and room proximity checks | Room mode is opt-in |

### To local desktop services

| Service | What | Where |
|---|---|---|
| Notification server | Sender name as the title, message preview as the body | `desktop/src/backend.rs:20248-20262,20578-20586` |
| Session bus (any client) | Unread count through the Unity launcher entry's `Query` | `desktop/src/launcher_badge.rs:51-68` |
| NetworkManager | Reads the Wi-Fi network name and access point for work location | `desktop/src/work_location.rs:37-129` |
| logind | Reads the lock state (away when the screen locks) | `desktop/src/lock_watch.rs:13-36` |

## Retention and deletion

- **Sign-out removes:**
  - the tokens;
  - the account's `accounts.json` entry;
  - the account's web profile, before WebEngine next starts
    (`desktop/src/backend.rs:13356-13416`, `9003-9022`);
  - the account's state files on the one list both sign-outs use
    (`src/profile_state.rs`: `drafts.json`, `outbox.json`, `held.json`,
    `user-actions.json`, `chat-requests.json`, `account.json`,
    `scheduled-cancels.json`, `draft-deletes.json`, `missed-channels.json`,
    `meeting-masks.json` and `event-forms.json`). A test fails when the
    code names a per-profile file that is neither on it nor on its list of
    exceptions;
  - its kept timelines (those set aside when a sign-in ended by itself
    too), GIFs and stickers, and its folder of account files
    (`~/.cache/ost/accounts/<first|p-name>` and the runtime folder's:
    recordings, pasted pictures, documents opened in an app; one edited
    there is moved to Downloads first);
  - what can be fetched again: `~/.cache/ost`'s pictures, videos,
    thumbnails and file listings (every profile's), the organization's
    settings, `hub.json`, `topn-people.json` and `downloads.json`.

  All but the first three go by one function, `src/sign_out.rs`
  `remove_account`, for the desktop's sign-out and for `teams-cli logout`,
  which refuses while the desktop runs in that profile.
- **Removing an added account** also deletes its profile folder, web
  storage and its own state files (`desktop/src/backend.rs:9031-9059`).
- **Sign-out leaves:**
  - anything else in `~/.cache/ost`;
  - `calling-endpoint-id`;
  - the log;
  - support bundles on the Desktop;
  - feedback folders;
  - the `/tmp` files above.
- **Removing everything:**
  - Sign out of every account.
  - Delete the folders listed above.
  - Delete every keyring entry with service `ost`. There is one per
    account: `teams-tokens`, `teams-tokens:<profile>` for each added
    account, and a `@io.github.RandyNorthrup.ost` suffix for the Flatpak's
    older entries (`src/config/mod.rs:135-147`). `secret-tool clear service
    ost` removes them all; Seahorse or KWalletManager work too.
  - In the Flatpak, also remove the secret the Secret portal keeps for OST
    in the keyring.
- **Nothing is kept on any OST project server.** OST has none. Data sent
  to Microsoft is governed by your organization's Microsoft 365 retention
  policies.
