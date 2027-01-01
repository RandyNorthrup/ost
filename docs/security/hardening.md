# Hardening OST for an organization

This guide covers recommended settings for deploying OST to managed Linux
desktops. It names the real settings, keys and variables, as of OST 0.4.2
(commit `6a611f67`). For the reasons behind each recommendation, see
[threat-model.md](threat-model.md); for what OST stores and sends, see
[data-flows.md](data-flows.md).

**Before you start:**
- **Use the admin policy file** to lock settings and turn features off
  for every user of a machine: see [Admin policy](#admin-policy). Without
  one, every local setting is per user and writable by the user. Settings
  marked *local* below are in `~/.config/ost/desktop.json`. Settings marked
  *account* are stored by Microsoft with the user's Teams settings, so
  they follow the user to Teams on other devices.
- **Your central controls are on the Microsoft 365 side.** Teams policies,
  Entra ID Conditional Access, app policies and licences apply to OST the
  way they apply to Teams, as far as Microsoft's services enforce them.
- **OST is not certified.** It is not a Microsoft product and holds no
  security certification. Assess it the way you would any open-source
  client.

## Admin policy

OST reads a policy file that administrators control. Each key that is set
locks that setting, or turns that feature off, for every user of the
machine; a key that is left out leaves the choice to the user.

**Where it goes:**
- **Native packages** (.deb, .rpm, AppImage, AUR): `/etc/ost/policy.json`.
  Make it owned by root and not writable by others (`chmod 644`); OST
  warns otherwise.
- **The Flatpak**: Flatpak reserves `/etc`, so `--filesystem=/etc/ost:ro`
  is refused ("Path /etc is reserved by Flatpak"). OST's Flatpak declares
  an unmanaged extension point instead, the mechanism Firefox's and
  Chromium's Flatpaks use for their policies. Put the file at
  `/var/lib/flatpak/extension/io.github.RandyNorthrup.ost.Policy/x86_64/1/policy.json`;
  Flatpak mounts that folder read-only at `/app/etc/ost` inside the
  sandbox. As a fallback, OST also reads `/run/host/etc/ost/policy.json`
  when you grant the host's `/etc`
  (`flatpak override --system --filesystem=host-etc:ro io.github.RandyNorthrup.ost`),
  but that exposes all of `/etc` to the sandbox.

**How it applies:**
- OST reads the file once, when it starts. Restart OST after you change
  it.
- A locked setting reads as the policy sets it, whatever the user chose
  before; Settings shows it with a lock and "Managed by your
  organization", its control disabled, and OST refuses to save a change
  to it.
- A feature the policy turns off doesn't start: it makes no network
  calls and runs no background task (for example, with `updateCheck`
  off, GitHub is never contacted; with `betterTogether` off, no Better
  Together endpoint is registered with Microsoft).
- Unknown keys, and keys with a wrong value, are ignored with a warning.
  A file that isn't a JSON object is ignored as a whole, with a warning in
  the log. Either way, check with `ost-desktop --print-policy`.
- **Limits.** The policy governs OST, not the user. A user who can run
  other software can run another copy of OST, or another client. A
  Flatpak user can also add a user-level extension or override. Combine
  the policy with application allow-listing and Microsoft 365's own
  controls where that matters.

**Check it:** `ost-desktop --print-policy` (or `flatpak run
io.github.RandyNorthrup.ost --print-policy`) prints the file read, its
schema version, the policy in force, the settings it locks, and every
warning, then exits.

### Schema (version 1)

| Key | Value | Effect | Locks (*local* `desktop.json` key / *account* setting) |
|---|---|---|---|
| `schemaVersion` | `1` | The schema the file follows. A newer version is read too: known keys apply, others are ignored with a warning. | |
| `updateCheck` | `false` | No update check: GitHub is never contacted; About says "Updates are managed by your organization." | *local* `publicPreview` (off) |
| `betterTogether` | `false` | No Better Together: no endpoint registered, no phone pairing; Manage devices is disabled. | |
| `teamsRooms` | `false` | No Teams Rooms proximity: no Bluetooth scan for nearby rooms, no room remote, no automatic room-audio selection. | *local* `pushToRoomAudio` (off) |
| `allowedApps` | list of app IDs | Only these apps run (besides Teams' core apps: Chat, Teams, Calendar, Calling, Files…). | |
| `blockedApps` | list of app IDs | These apps don't run: they're left out of the app bar, conversations' tabs and the compose box's apps, can't be added, get no context or tokens from OST, don't unfurl links, and their cards' bots get no requests. | |
| `copilot` | `false` | No Copilot or other AI feature: the Copilot app, Write with Copilot, meeting and channel Copilot, a recap's Custom summary, audio recaps, events' AI highlights, Rename's suggested names, Channel Agent, AI interpretation and OneDrive's Ask a question. | *account* `userPersonalSettings.messagingSettings.shouldShowMetaOSCopilotApp` (off) |
| `connectedExperiences` | `true` / `false` | Optional connected experiences. Off: no GIF search, GIFs in messages aren't loaded from Giphy, no link previews. | *account* `controllerConnectedServicesEnabled` |
| `maxLogLevel` | `error`, `warn`, `info`, `debug`, `trace` | The most detail OST logs, in its log file and on stderr, whatever `RUST_LOG` says. | |
| `extendedDiagnostics` | `true` / `false` | Settings ▸ Privacy ▸ Extended diagnostics data. | *local* `shouldPersistLogsIntoIDB` |
| `feedback` | `false` | No feedback form, call quality surveys or View Diagnostic Data. | *local* `callQualitySurvey` (off) |
| `fileOpenIn` | `teams`, `desktop`, `web` | Where Word, PowerPoint and Excel files open. | *local* `fileOpenIn` |
| `linkBrowser` | a browser key (`default`, `edge`, …) | Which browser web links open in. | *local* `linkBrowser` |
| `downloadFolder` | an absolute path, or one starting `~/` | The download folder. In the Flatpak, it must be inside the Downloads folder. | *local* `downloadDir` |
| `askDownloadLocation` | `true` / `false` | Always ask where to save downloaded files. | *local* `askDownloadLocation` |
| `autoStart` | `true` / `false` | Auto-start OST; the autostart entry is written or removed at each start. | *local* `autoStart` |
| `allowedCameras` | list of name parts | Only cameras whose name contains one of these (any case) are listed or opened; `[]` allows none. | |
| `allowedMicrophones` | list of name parts | The same for microphones. While either list is set, web apps embedded in OST get no camera or microphone at all (Chromium's own capture can't be held to the names). | |
| `personalAccounts` | `false` | Personal Microsoft accounts can't sign in. | |
| `allowedTenants` | list of directory (tenant) IDs | Work accounts only from these tenants. | |

A refused account is signed out before OST reads anything with it, and
the sign-in screen says why. This also applies to an account that was
signed in before the policy came.

### Example

[`policy.example.json`](policy.example.json):

```json
{
  "schemaVersion": 1,
  "updateCheck": false,
  "betterTogether": false,
  "teamsRooms": false,
  "blockedApps": ["26bc2873-6023-480c-a11b-76b66605ce8c"],
  "copilot": false,
  "connectedExperiences": false,
  "maxLogLevel": "info",
  "extendedDiagnostics": false,
  "feedback": false,
  "fileOpenIn": "web",
  "linkBrowser": "default",
  "downloadFolder": "~/Downloads",
  "askDownloadLocation": false,
  "autoStart": false,
  "allowedCameras": ["Logitech", "Integrated"],
  "personalAccounts": false,
  "allowedTenants": ["00000000-0000-0000-0000-000000000000"]
}
```

## Microsoft 365 side controls

- **OST signs in as Microsoft Teams.** It uses Teams' own first-party
  client IDs:
  - Teams desktop's for device-code sign-in (`src/auth/mod.rs:42`);
  - Teams on the web's for the browser sign-in (`src/auth/spa.rs:39`).

  Entra ID sign-in logs show those apps, and Conditional Access policies
  that target Microsoft Teams apply to OST. You **can't** allow or block OST
  separately from Teams by application.
- **Device-based Conditional Access.** Policies that require a compliant or
  hybrid-joined device need the device to be registered and compliant.
  OST doesn't register devices. On a Linux device that Intune enrolled,
  where Microsoft's identity broker (microsoft-identity-broker) holds the
  device's sign-in, OST's embedded web pages sign in through it as Edge
  does (`desktop/src/web_sso.rs`, TASK-0773): Microsoft then sees the
  compliant device. Without the broker, expect such policies to block
  OST. Test this before you roll out.
- **Teams policies are enforced by Microsoft's services:** meeting, calling,
  messaging, recording and update management. OST reads some of them to
  shape its interface (for example, `teamsUpdateManagementPolicy` for
  public preview, `desktop/src/backend.rs:36019-36025`). Don't rely on
  OST's interface to enforce a policy the service doesn't.
- **App permission and app setup policies.** OST doesn't apply them on the
  device (`src/api/store_content.rs:569-577`; `src/api/app_host.rs:68-87`).
  If an app must not run, make sure the service refuses it: block it in the
  Teams admin center **and** remove its consent in Entra ID (Enterprise
  applications), so NAA and `getAuthToken` can't get tokens for it.
- **Copilot** is governed by licences and Microsoft's Copilot settings;
  see [Copilot](#copilot) below.

## Flatpak or native

| | Flatpak (`io.github.RandyNorthrup.ost`) | .deb, .rpm, AppImage, AUR |
|---|---|---|
| Sandbox | Yes: network, GPU, sound, Downloads folder only | None; OST runs with the user's full rights |
| Sign-in storage | Sealed file under a Secret-portal secret; can't read other apps' secrets | Secret Service entry |
| Headset call buttons (HID) | Only with `--device=all` and OST's udev rule on the host | OST's udev rule: the .deb, .rpm and AUR install it; AppImage and tarball: `packaging/install-hid-uaccess.sh` |
| Cameras | Camera portal | Direct (PipeWire or V4L2) |
| Updates | Re-install the bundle from the release page | Your package management |

**Recommendation:** use the Flatpak unless you need headset call buttons or
the Bluetooth headset call setup. The Flatpak has no KWin grant (its
scripting interface would let a compromised sandbox run code outside it),
so on KDE Plasma it doesn't keep OST's annotation window out of screen
shares; the native packages do.

On machines with no Teams Rooms or Better Together use, you can also take
away the Bluetooth grant (`flatpak override --system
--system-no-talk-name=org.bluez io.github.RandyNorthrup.ost`); proximity
features then stop working.

The Flatpak may talk to Microsoft's identity broker
(`--talk-name=com.microsoft.identity.broker1`), the Linux equivalent of
Teams using WAM on Windows (TASK-0773). OST calls it only where it exists
(Intune-enrolled devices), and only getAccounts and acquirePrtSsoCookie,
for single sign-on of its web pages with the device's account. Flatpak
can't narrow a grant to some methods, so the sandbox could call the
broker's others too. Where devices aren't enrolled there is no broker
and the grant does nothing; to take it away anyway, run `flatpak override
--system --no-talk-name=com.microsoft.identity.broker1
io.github.RandyNorthrup.ost` (the embedded pages then sign in as on other
devices).

For native packages:
- Install from the release page after verifying the attestation
  (SECURITY.md, Verifying a download), or from your distribution's
  package.
- The packages add no maintainer scripts or setuid binaries. They add one
  udev rule (see [Headset access](#headset-access-udev-rule)).
- Don't run `install-hfp-calls.sh` (the Bluetooth headset answer and
  hang-up setup) unless users need it. It changes the system D-Bus
  policy (its `--uninstall` puts back only a root-owned copy of what it
  replaced, kept in `/var/lib/ost-hfp-calls`).

## Headset access (udev rule)

A headset's call buttons (answer, hang up, mute, and their lights) are a
HID device, and its `/dev/hidraw*` node is root's alone. The .deb, .rpm
and AUR packages install `/usr/lib/udev/rules.d/70-ost-hid-telephony.rules`
and its helper `/usr/lib/udev/ost-hid-telephony`; the AppImage and the
tarball's `packaging/install-hid-uaccess.sh` installs the same rule under
`/etc/udev/rules.d` (with sudo, after listing the change; `--uninstall`
removes it).

What it grants: `TAG+="uaccess"`, which systemd-logind turns into an ACL
for the user of the active local session (the person at the computer),
taken away again when that session ends or another user's becomes active.
That user can read the device's HID input reports and write its output
and feature reports, as browsers' WebHID and FIDO keys' rules (systemd's
70-uaccess, libfido2's 70-u2f) allow for theirs.

Why the scope is safe: the rule applies only to hidraw nodes of USB HID
interfaces whose report descriptor has input reports on the Telephony
usage page (0x0B) and nothing of a keyboard or keypad, which
`ost-hid-telephony` checks item by item (POSIX sh, reading the descriptor
from sysfs; nothing else). Keyboards, mice, FIDO keys, game controllers
and other HID devices keep their default permissions, and so does an
interface that carries keyboard reports beside telephony ones, so no
keystrokes can be read through it. Remote (SSH) and inactive sessions get
nothing. An open node stays readable after its ACL is taken away, so a
user who kept a headset's node open past switching users could see the
next user's headset button presses and set its lights, and nothing more.
What a user gains is control of their own headset's telephony controls
and lights, which any app they run could already reach through the audio
stack's own mute. Where that isn't wanted, don't install the rule
(native packages: delete it, or mask it with an empty
`/etc/udev/rules.d/70-ost-hid-telephony.rules`); OST then just doesn't
see the buttons, and Settings ▸ Devices says why.

## Updates

- OST never downloads or installs updates. The check calls GitHub's
  `releases/latest` API 20 seconds after start and then every 24 hours, and
  only shows a notice.
- **Turn the check off with the policy** (`"updateCheck": false`): then
  GitHub is never contacted. Users have no switch for it.
- **Public preview** (*local*, key `publicPreview`) only switches which
  releases the notice offers, and only if your `teamsUpdateManagementPolicy`
  allows preview. Leave it off on managed machines.
- Roll out updates through your own package management. Pin versions and
  verify each release with `gh attestation verify` before you publish it
  internally. Security fixes go into the newest release only (SECURITY.md).

## Sign-in storage

- Keep a working Secret Service (GNOME Keyring or KWallet) on native
  installs, or the Secret portal for the Flatpak.
- Leave **Stay signed in without a keyring** off (Settings ▸ Accounts and
  orgs; `allow_token_file` in `~/.config/teams-cli/config.toml`,
  `src/config/mod.rs:46-50`). When it's on, tokens are written unencrypted
  to a 0600 file.
- Don't set `OST_NO_KEYRING`; it has the same effect.
- On shared or kiosk machines, make sure users sign out from OST's
  desktop app, not with `teams-cli logout`: after that one the web
  profile's cookies go only when the desktop app next starts (threat model,
  TB3).

## Logging and diagnostics

- **Log level.** The log file is at `info`, with credentials and
  personal data masked before writing. The policy's `maxLogLevel` caps
  it, and stderr, lower.
- **`RUST_LOG`** only changes what goes to stderr, which the systemd
  journal keeps when OST is started from the desktop. Don't set `RUST_LOG`
  in managed sessions. At `debug`, stderr carries more detail, including
  remote-control key codes until TASK-0460 lands.
- **Extended diagnostics data** (Settings ▸ Privacy; *local*, key
  `shouldPersistLogsIntoIDB`, default off; `desktop/qml/SettingsView.qml:2903-2908`)
  keeps the log across starts. The size is checked only when OST starts: a
  log over 64 MB is then moved to `.previous.log` (`desktop/src/main.rs:312-316`).
  While OST runs, the log grows without a limit, so there is no disk-usage
  bound for long sessions. Leave it off unless support asks for it, and
  turn it off again afterwards.
- **Collect Support Files** (the tray menu's Help ▸ Collect Support Files) copies the log to a
  folder on the Desktop that OST never deletes. Review it before sending,
  and delete it afterwards.
- **View Diagnostic Data** (Settings ▸ Privacy ▸ Manage, **Enable data
  viewing**; stored in `~/.config/ost/ddv.json`, off by default) streams
  update-check and feedback events to the address entered. Leave it off.
- **Feedback** opens a public GitHub issue form in the user's browser. If
  your users must not post publicly, tell them to use your own support
  channel instead.

## Better Together, Teams Rooms and room remote

- **Room mode** (OST acting as a Teams Rooms device) starts only with
  `--room`, `OST_ROOM=1`, or a Teams Rooms licence on the account
  (`desktop/src/room_host.rs:21-33`). In room mode OST advertises a
  Bluetooth beacon and accepts remote-control sessions from the meeting it
  is in. Its auto-accept defaults can only be changed with
  `OST_ROOM_AUTO_ACCEPT` and `OST_ROOM_VIDEO` (`desktop/src/room_host.rs:34-48`).
  - Don't set `--room` or `OST_ROOM` on personal machines.
  - On room machines, use a dedicated room account and keep the machine
    physically controlled.
  - Room-remote sessions currently outlive the meeting, and pairing has no
    attempt limit (H-10, being fixed in TASK-0464).
- **Automatically activate meeting room mode when in a meeting** (Settings
  ▸ Devices; *local*, key `pushToRoomAudio`, default on;
  `desktop/qml/SettingsView.qml:3869-3875`) only controls whether OST picks
  a connected USB room device (a room's speaker, microphone and camera)
  automatically (`desktop/src/backend.rs:34793-34798`). Turning it off
  doesn't stop users from finding nearby Teams Rooms or picking a room when
  they join (`desktop/qml/PreJoin.qml:83-109`); the policy's
  `"teamsRooms": false` stops finding nearby rooms. Restrict room use
  through your Teams Rooms and meeting policies too.
- **Better Together** (Teams phones paired to the PC) listens once the
  push channel connects. Turn it off with the policy
  (`"betterTogether": false`). Otherwise pairing always asks the user
  (Connect / Cancel), and paired phones are listed in Settings ▸ Devices ▸
  Manage devices. Tell users to accept only phones they own. Removing the
  Flatpak's BlueZ grant (above) makes the Bluetooth proximity check fail.
- **Teams Rooms proximity** (nearby rooms over Bluetooth, the room
  remote): turn it off with the policy (`"teamsRooms": false`).

## Web apps and tabs

- **App permissions** (Settings ▸ App permissions; *local*, key
  `appDevicePermissions`) holds each app's camera, microphone, location and
  notification permissions. They start off unless your tenant pre-approves
  the app (`src/api/app_details.rs:2404-2410`).
- To grant devices centrally, use Teams' pre-approved device permissions
  rather than asking users to turn them on.
- Restrict third-party apps in the Teams admin center **and** in Entra ID
  consent (see [Microsoft 365 side controls](#microsoft-365-side-controls)).
  OST doesn't block apps on the device.
- **Optional connected experiences** (Settings ▸ Privacy; *account*,
  `controllerConnectedServicesEnabled`, default on) turns off GIF search
  (Giphy) and link previews. GIFs in messages users receive still load
  from Giphy (`desktop/qml/Conversation.qml:3591-3596`); to stop that
  traffic, block `media*.giphy.com` at your proxy. The switch doesn't turn
  off web apps or Copilot either.

## Copilot

| Feature | Gate | Data sent |
|---|---|---|
| Copilot app in the rail and chat list | ECS flag, app installed, and the user's **Copilot** switch (Settings ▸ Chats; *account*, `shouldShowMetaOSCopilotApp`; `desktop/qml/SettingsView.qml:1472-1479`) | What the user types in Copilot, to Microsoft |
| Write with Copilot (compose box) | Copilot licence plus ECS flags (`desktop/src/backend.rs:8635-8683`) | The draft, to `augloop.office.com`, only when the user asks |
| Channel and meeting Copilot | Licence plus ECS (`desktop/src/backend.rs:8649,8664-8668`) | The thread or meeting context, to Microsoft |
| OneDrive **Ask a question** | Shown in My files without a licence check (`desktop/qml/OneDriveView.qml:557`); the service decides | The question and file context, to Microsoft |

Control Copilot through licences and Microsoft's Copilot settings. On
machines where users must not see the Copilot app, turn off the **Copilot**
switch. It is an account setting, so it also applies to Teams. Copilot
plans for OneDrive run in a seccomp-sandboxed QuickJS process and announce
only read-only actions (`desktop/src/ka_sandbox.rs:4-22`;
`src/api/knowledge_agent.rs:18-38`).

## Other settings

| Setting | Key | Recommendation |
|---|---|---|
| Auto-start OST (Settings ▸ General) | *local* `autoStart`, default off | Your choice. It writes `~/.config/autostart/ost-desktop.desktop`. |
| On close, keep the application running | *local* `keepRunning`, default on | Your choice. On shared machines, turn it off so closing the window ends the session. |
| Downloads location, and **Always ask where to save downloaded file** | *local* `downloadDir`, `askDownloadLocation` (default off) | Point downloads at a folder your endpoint protection scans, or turn on asking. |
| Read receipts | *account* | Policy-driven, as in Teams. |

## Environment variables

Release builds honour these variables. Make sure your session or launcher
doesn't set the ones marked "don't set", and check `/etc/environment`, the
user's `~/.config/environment.d/` and any wrapper scripts.

| Variable | Effect | Recommendation |
|---|---|---|
| `OST_NO_KEYRING` | Tokens go to a plain 0600 file | Don't set |
| `OST_SCREENCAST_RESTORE` | Test builds only (release builds ignore it): names a file with a screen-share restore token, so later shares skip the picker (`src/calling/screencast.rs`) | Don't set |
| `OST_ROOM`, `OST_ROOM_AUTO_ACCEPT`, `OST_ROOM_VIDEO` | Room mode and its auto-accept | Room machines only |
| `QTWEBENGINE_REMOTE_DEBUGGING` | Ignored by release builds (a warning in the log). Test-harness builds open a DevTools port onto OST's signed-in web profile, which other local users can reach on 127.0.0.1 | Don't set |
| `QTWEBENGINE_CHROMIUM_FLAGS` | Release builds keep only the GPU workarounds `--disable-gpu`, `--disable-gpu-compositing`, `--disable-gpu-rasterization`, `--enable-gpu-rasterization` and `--ignore-gpu-blocklist`, and log the rest as ignored (`desktop/src/main.rs` `webengine_env`). Test-harness builds pass everything to Chromium | Only those GPU workarounds, when a driver needs them |
| `RUST_LOG` | stderr verbosity | Don't set |
| `OST_PROFILE` | Selects a second account's profile | As needed |
| `OST_MIC_DEVICE`, `OST_SPEAKER_DEVICE`, `OST_CAMERA_DEVICE` | Device selection | As needed |

The protocol research variables (`OST_TROUTER_DUMP_DIR`, `OST_DUMP_RTP`,
`OST_DUMP_MIC`, `OST_PICKER_DEBUG`, `TEAMS_EPCONV_URL`) and the
test-harness flags do nothing in release builds (`src/lib.rs:31-42`;
`desktop/src/main.rs:215-287`).

## Multi-user machines

OST writes its settings and state files 0600 and makes `~/.config/ost`,
`~/.local/state/ost` and `~/.cache/ost` 0700 at start-up (threat model,
TB6). On machines with several local users:
- A session umask of 077 still helps for what OST doesn't create itself
  (downloads, autostart entry, support bundles).
- Keep `fs.protected_regular` and `fs.protected_symlinks` on (most
  distributions' default). They blunt the `/tmp` races listed in the
  threat model.

## Checklist

- [ ] Admin policy in place (`/etc/ost/policy.json`, or the Flatpak's
      policy extension) and checked with `ost-desktop --print-policy`.
- [ ] Flatpak, unless HID or the headset call setup is needed (it has no
      KWin grant).
- [ ] Release verified with `gh attestation verify` before internal
      publishing; updates through your own channel.
- [ ] Update check off in the policy (or `api.github.com` blocked) if the update notice must not reach out.
- [ ] Keyring or Secret portal working; **Stay signed in without a
      keyring** off; `OST_NO_KEYRING` not set.
- [ ] No `RUST_LOG`, `QTWEBENGINE_REMOTE_DEBUGGING`,
      `QTWEBENGINE_CHROMIUM_FLAGS` or `OST_SCREENCAST_RESTORE` in the
      session.
- [ ] **Extended diagnostics data** and **View Diagnostic Data** off.
- [ ] Room mode only on room machines; room use limited through Teams
      Rooms and meeting policies (OST's room switch only controls automatic
      USB room-device selection).
- [ ] Apps restricted in the Teams admin center and in Entra ID consent.
- [ ] Copilot controlled through licences.
- [ ] Conditional Access tested against OST (it appears as Microsoft
      Teams).
- [ ] Session umask 077 on multi-user machines.
