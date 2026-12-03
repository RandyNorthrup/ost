# Hardening OST for an organization

This guide covers recommended settings for deploying OST to managed Linux
desktops. It names the real settings, keys and variables, as of OST 0.4.2
(commit `6a611f67`). For the reasons behind each recommendation, see
[threat-model.md](threat-model.md); for what OST stores and sends, see
[data-flows.md](data-flows.md).

**Before you start:**
- **OST has no admin policy file.** Every local setting is per user and
  writable by the user. OST reads nothing from `/etc` except `os-release`,
  the host name, `machine-id` and the time zone. Settings marked *local*
  below are in `~/.config/ost/desktop.json` (`desktop/src/backend.rs:12136-12176`).
  Settings marked *account* are stored by Microsoft with the user's Teams
  settings, so they follow the user to Teams on other devices.
- **Your central controls are on the Microsoft 365 side.** Teams policies,
  Entra ID Conditional Access, app policies and licences apply to OST the
  way they apply to Teams, as far as Microsoft's services enforce them.
- **OST is not certified.** It is not a Microsoft product and holds no
  security certification. Assess it the way you would any open-source
  client.

## Microsoft 365 side controls

- **OST signs in as Microsoft Teams.** It uses Teams' own first-party
  client IDs:
  - Teams desktop's for device-code sign-in (`src/auth/mod.rs:39`);
  - Teams on the web's for the browser sign-in (`src/auth/spa.rs:36`).

  Entra ID sign-in logs show those apps, and Conditional Access policies
  that target Microsoft Teams apply to OST. You **can't** allow or block OST
  separately from Teams by application.
- **Device-based Conditional Access.** Policies that require a compliant or
  hybrid-joined device need the device to be registered and compliant.
  OST has no code for Microsoft's Linux identity broker or device
  registration (none in `src/auth`), so expect such policies to block OST.
  Test this before you roll out.
- **Teams policies are enforced by Microsoft's services:** meeting, calling,
  messaging, recording and update management. OST reads some of them to
  shape its interface (for example, `teamsUpdateManagementPolicy` for
  public preview, `desktop/src/backend.rs:36016-36022`). Don't rely on
  OST's interface to enforce a policy the service doesn't.
- **App permission and app setup policies.** OST doesn't apply them on the
  device (`src/api/store_content.rs:566-574`; `src/api/app_host.rs:65-84`).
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
| Headset call buttons (HID) | Not available | Need `/dev/hidraw*` access, which no package grants |
| Cameras | Camera portal | Direct (PipeWire or V4L2) |
| Updates | Re-install the bundle from the release page | Your package management |

**Recommendation:** use the Flatpak unless you need headset call buttons or
the Bluetooth headset call setup. Optionally take away the KWin grant. It
only keeps OST's annotation window out of screen shares on KDE Plasma, and
it is the one grant that lets a compromised sandbox reach outside it
(threat model, TB7):

```sh
flatpak override --system --no-talk-name=org.kde.KWin io.github.RandyNorthrup.ost
```

On machines with no Teams Rooms or Better Together use, you can also take
away the Bluetooth grant (`flatpak override --system
--system-no-talk-name=org.bluez io.github.RandyNorthrup.ost`); proximity
features then stop working.

For native packages:
- Install from the release page after verifying the attestation
  (SECURITY.md, Verifying a download), or from your distribution's
  package.
- The packages add no maintainer scripts, setuid binaries or udev rules.
- Don't run `install-hfp-calls.sh` (the Bluetooth headset answer and
  hang-up setup) unless users need it. It changes the system D-Bus
  policy, and its `--uninstall` has an open issue (C-02).

## Updates

- OST never downloads or installs updates. The check calls GitHub's
  `releases/latest` API 20 seconds after start and then every 24 hours, and
  only shows a notice (`desktop/qml/Main.qml:2851-2856`; `src/api/updates.rs:18-27`).
- **There is no setting to turn the check off.** If GitHub must not be
  contacted, block `api.github.com` for these machines at your proxy. OST
  keeps working without it.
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
  `src/config/mod.rs:43-47`). When it's on, tokens are written unencrypted
  to a 0600 file.
- Don't set `OST_NO_KEYRING`; it has the same effect.
- On shared or kiosk machines, make sure users sign out from OST's
  desktop app, not with `teams-cli logout`. Only the desktop sign-out
  deletes the web profile's cookies (threat model, TB3).

## Logging and diagnostics

- **Log level.** The log file is always at `info`, with credentials and
  personal data masked before writing (`desktop/src/main.rs:325-338`).
  There is no setting for it.
- **`RUST_LOG`** only changes what goes to stderr, which the systemd
  journal keeps when OST is started from the desktop. Don't set `RUST_LOG`
  in managed sessions. At `debug`, stderr carries more detail, including
  remote-control key codes until TASK-0460 lands.
- **Extended diagnostics data** (Settings ▸ Privacy; *local*, key
  `shouldPersistLogsIntoIDB`, default off; `desktop/qml/SettingsView.qml:2900-2905`)
  keeps the log across starts. The size is checked only when OST starts: a
  log over 64 MB is then moved to `.previous.log` (`desktop/src/main.rs:309-313`).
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
  (`desktop/src/room_host.rs:18-30`). In room mode OST advertises a
  Bluetooth beacon and accepts remote-control sessions from the meeting it
  is in. Its auto-accept defaults can only be changed with
  `OST_ROOM_AUTO_ACCEPT` and `OST_ROOM_VIDEO` (`desktop/src/room_host.rs:31-45`).
  - Don't set `--room` or `OST_ROOM` on personal machines.
  - On room machines, use a dedicated room account and keep the machine
    physically controlled.
  - Room-remote sessions currently outlive the meeting, and pairing has no
    attempt limit (H-10, being fixed in TASK-0464).
- **Automatically activate meeting room mode when in a meeting** (Settings
  ▸ Devices; *local*, key `pushToRoomAudio`, default on;
  `desktop/qml/SettingsView.qml:3866-3872`) only controls whether OST picks
  a connected USB room device (a room's speaker, microphone and camera)
  automatically (`desktop/src/backend.rs:34790-34795`). Turning it off
  doesn't stop users from finding nearby Teams Rooms or picking a room when
  they join (`desktop/qml/PreJoin.qml:80-106`); OST has no setting for
  that. Restrict room use through your Teams Rooms and meeting policies.
- **Better Together** (Teams phones paired to the PC) has no off switch.
  It listens once the push channel connects (`desktop/src/backend.rs:13462`).
  Pairing always asks the user (Connect / Cancel), and paired phones are
  listed in Settings ▸ Devices ▸ Manage devices. Tell users to accept only
  phones they own. Removing the Flatpak's BlueZ grant (above) makes the
  Bluetooth proximity check fail.

## Web apps and tabs

- **App permissions** (Settings ▸ App permissions; *local*, key
  `appDevicePermissions`) holds each app's camera, microphone, location and
  notification permissions. They start off unless your tenant pre-approves
  the app (`src/api/app_details.rs:2401-2407`).
- To grant devices centrally, use Teams' pre-approved device permissions
  rather than asking users to turn them on.
- Restrict third-party apps in the Teams admin center **and** in Entra ID
  consent (see [Microsoft 365 side controls](#microsoft-365-side-controls)).
  OST doesn't block apps on the device.
- **Optional connected experiences** (Settings ▸ Privacy; *account*,
  `controllerConnectedServicesEnabled`, default on) turns off GIF search
  (Giphy) and link previews. GIFs in messages users receive still load
  from Giphy (`desktop/qml/Conversation.qml:3588-3593`); to stop that
  traffic, block `media*.giphy.com` at your proxy. The switch doesn't turn
  off web apps or Copilot either.

## Copilot

| Feature | Gate | Data sent |
|---|---|---|
| Copilot app in the rail and chat list | ECS flag, app installed, and the user's **Copilot** switch (Settings ▸ Chats; *account*, `shouldShowMetaOSCopilotApp`; `desktop/qml/SettingsView.qml:1469-1476`) | What the user types in Copilot, to Microsoft |
| Write with Copilot (compose box) | Copilot licence plus ECS flags (`desktop/src/backend.rs:8632-8680`) | The draft, to `augloop.office.com`, only when the user asks |
| Channel and meeting Copilot | Licence plus ECS (`desktop/src/backend.rs:8646,8661-8665`) | The thread or meeting context, to Microsoft |
| OneDrive **Ask a question** | Shown in My files without a licence check (`desktop/qml/OneDriveView.qml:554`); the service decides | The question and file context, to Microsoft |

Control Copilot through licences and Microsoft's Copilot settings. On
machines where users must not see the Copilot app, turn off the **Copilot**
switch. It is an account setting, so it also applies to Teams. Copilot
plans for OneDrive run in a seccomp-sandboxed QuickJS process and announce
only read-only actions (`desktop/src/ka_sandbox.rs:1-19`;
`src/api/knowledge_agent.rs:15-35`).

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
test-harness flags do nothing in release builds (`src/lib.rs:28-39`;
`desktop/src/main.rs:212-284`).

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

- [ ] Flatpak, with the KWin grant removed, unless HID or the headset call
      setup is needed.
- [ ] Release verified with `gh attestation verify` before internal
      publishing; updates through your own channel.
- [ ] `api.github.com` blocked if the update notice must not reach out.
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
