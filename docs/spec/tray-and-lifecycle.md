# Tray icon and app lifecycle — Teams desktop behaviour (spec)

The tray belongs to Teams' native Windows host (ms-teams.exe), not the web
client, so its strings aren't in the client bundles. Everything here was
read from the real app on winpc (ost-test1, build 26276.513) on 2026-11-06,
or comes from docs/parity/shell-settings.md.

## Tray icon
- The Teams icon carries the user's **presence badge** (a green check for Available).
  OST uses its own logo with the same badge.

## Tray menu (right-click), in order
1. **Account row**: the app icon with the presence badge, then "`{display name}` | `{organization}`"
   ("OST Test 1 | Secure Coast Network Solutions"). Selecting it opens the main window.
2. **Status**: the current status's presence icon and name ("Available"), with a submenu ›:
   - Available (green check)
   - Busy (red dot)
   - Do not disturb (red minus)
   - Be right back (yellow clock)
   - Appear away (yellow clock)
   - Appear offline (grey ⊗)
   - divider
   - **Reset Status** (refresh icon)
3. divider
4. **Help** ›, with one item: **Collect Support Files**. Teams brings its window forward and
   shows a full-width info banner under the title bar, "Downloading web logs...". It writes, to the
   **Desktop**, a folder "MSTeams Support Logs YYYY MM DD HH MM SS" (local time) and
   "PROD-WebLogs-<UTC ISO time>.zip", then opens File Explorer at the Desktop.
5. **Quit Teams**. This is the only place the app actually quits
   (docs/parity/shell-settings.md: Quit lives only in the tray).

Submenus open to the left of the menu when there's no room on the right
(Windows' own menu placement). The menu uses the Windows system menu
style, not Fluent.

## Lifecycle
- Settings › General › "On close, keep the application running" is on by
  default. Closing the window then hides it, and the app keeps running in the tray.
- Launching Teams again brings the running instance forward; a second
  instance never starts.
- Left-clicking the tray icon opens and raises the main window.

## Signed out

Read from Teams 26334.1703.5459.7547 on testpc1 as ost-test1, 2026-12-19 (TASK-0839).
- **Signing out** from the account menu asks first: "Sign out of Teams". The dialog reads: "We'll sign you out and remove any offline data, including message drafts." It offers a tip on multiple accounts and Add another account | Cancel | Sign out.
- **Afterwards**, Teams' main window ("Microsoft Teams") shows the account picker.
- **The notification-area icon stays** while signed out: Teams' logo with no presence badge.
- **Its right-click menu, signed out**: Open Teams | (a line) | Help › | Quit Teams.
- **Closing the signed-out window** (its X) doesn't quit. The window goes, Teams' processes keep running (checked 10 s and 30 s later), and the icon stays in the notification area. Open Teams brings the window back, and Quit Teams ends it.
- **The Help › submenu, signed out** (opened from that menu by the keyboard on 2026-12-19 at 12:00 UTC, nothing chosen): one item, **Collect Support Files**, as when signed in.

## OST mapping (Linux)
- **Tray**: a StatusNotifierItem through Qt's platform tray, the same menu, and the
  OST logo with the presence badge.
- **Quit**: "Quit OST", the OST equivalent of "Quit Teams"; OST keeps its own name and logo.
- **Collect Support Files**: an "OST Support Logs YYYY MM DD HH MM SS" folder on the
  Desktop, holding OST's log (`$XDG_STATE_HOME/ost/ost-desktop.log`) and its version; then the
  Desktop opens. OST has no separate web logs, so it has no zip and no "Downloading web logs..." banner.
- **Single instance**: a socket in `$XDG_RUNTIME_DIR`. A second launch tells the first
  to raise its window, then exits.
- **Signed out** (TASK-0839): the tray shows OST's logo with no badge, and its menu is Open OST | Help › Collect Support Files | Quit OST (Teams' signed-out Help › holds just Collect Support Files too). Closing the window hides it there, as when signed in. Signing out switches the signed-in tray to this one, and signing in switches it back.
- **No tray host** (no StatusNotifierItem watcher, e.g. GNOME without the AppIndicator extension): there's nothing to come back to or quit from, so closing the window quits. This is `desktop/qml/lifecycle.mjs` and the backend's `trayMissing`.
