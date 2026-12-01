# Changelog

Notable changes to OST, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Releases up to 0.4.0 are
described on their [GitHub release pages](https://github.com/RandyNorthrup/ost/releases).

## [Unreleased]

## [0.4.1] - 2026-12-01

### Added

- A .deb for Ubuntu 26.10 (`ost-desktop_<version>-1.ubuntu26.10_amd64.deb`
  and `teams-cli_<version>-1.ubuntu26.10_amd64.deb`), built in Ubuntu 26.10
  against its Qt 6.11, in `SHA256SUMS` and with a build-provenance
  attestation like every release file. The Ubuntu 26.04 .deb doesn't
  install on 26.10: it needs Qt 6.10's private ABI. CI builds the 26.10
  package, installs it with apt and starts the app headless on every change.
- Join on this device, as in Teams: when your account is already in a
  meeting on another device, joining it in OST asks "How would you like to
  join on this device?". Add this device joins with no audio and the camera
  off and leaves the other device in; Transfer to this device moves the
  meeting here and the other device leaves. A device the meeting moves away
  from shows "This device is no longer in the meeting." and closes its
  window, in OST and in Teams.
- "You're in … on another device. Want to join on this one?": Teams'
  banner, with Join call and Close, in the main window, every pop-out, the
  pre-join and the meeting window.
- The pre-join and the meeting window have Teams' title row and menu: Pin
  window on top (Ctrl+Shift+T), a Zoom row (Zoom out, Zoom in, Reset zoom)
  and Report a problem. Every pop-out's menu has the Zoom row too, and zoom
  is one level for every window, as in Teams.
- Open in new window for OneDrive and Calendar in the app bar's menu. Each
  window keeps its own folder or week, and its actions answer in that
  window.
- Communities in the chat list: your Viva Engage communities, which open
  their community page beside the list as in Teams.
- See more in the chat list (20 chats, then 25 more each time, with the
  count of unread chats below; communities 10 at a time), and Teams'
  tooltips on chat, channel, team and community rows.
- Find in Settings searches every setting, not just page names, as Teams
  does: "Category > setting" results that open the page at that setting, a
  clear button, keyboard navigation and Teams' empty state.
- An Activity channel item (reply, mention, reaction) opens its post beside
  the feed, with its replies, Reply in thread, Go to channel, Open in new
  window, Copilot and Find in post, and scrolls to the item's message. A
  message that's gone shows "This message has been deleted." or "Unable to
  find the message".
- Reply in thread in a channel's posts opens Teams' full reply box in
  place, with @ mentions, formatting, attachments and emoji. Several can be
  open at once, and each keeps its draft while the channel updates or you
  switch channels. Esc closes an empty box, and Discard asks first.
- @ in a channel suggests the channel's people: its members for a bare "@",
  then Teams' people search as you type a name, followed by the team, the
  channel and tags.
- Profile cards show when someone is next free ("Free at 8:00 AM", "Free
  on 11/30", out of office), their work hours and local time, and "Last
  seen" for Away and Be right back as well as Offline. The Profile tab has
  Teams' two-column contact information with Copy.
- Presence on the pictures of channel posts and replies.
- A channel with no posts shows Teams' welcome picture and text.
- Phone-number calls in the Calls history: named by the number, with Teams'
  picture and External badge, Call back, Add to speed dial, Add contact,
  Block / Unblock and Report call. Report a concern offers to block the
  number.
- Loop components in a meeting's chat pane and in a chat's pop-out window.

### Changed

- Meeting chats read as in Teams: "Meeting started" while the meeting
  runs, "joined the conversation." for someone who joins by themselves, the
  meeting's chat settings ("Chat has been turned on for this meeting."), and
  the Attendance card only where Teams shows it (organizers, five minutes
  after the end, not in a chat of one or two people). The meeting pane's
  compose box is compact, as Teams'.
- More ▸ Facilitator turns Facilitator on and off; its chevron holds Enable
  voice. The Meet now name box is Teams' input box.
- Calendar: on a Sunday, Work week shows the coming week. Tiles show the
  organizer and location as Outlook does, and all-day bars show them too.
  In a narrow window, Today, Meet now and New become icons below 1000 px,
  the side pane folds into an overlay, and toolbar items go into "…" in
  Teams' order. Today's icon points toward today when it's out of view.
- Menus open where Teams opens them: below their button, or above it when
  there's no room, and never off the window. A channel row's menu has
  Teams' items. Settings and more, Feedback and the profile flyout close
  with Esc or a click outside, and switching apps moves the keyboard into
  the new app.
- OneDrive at narrow widths: the side pane hides below 1024 px, the filter
  pills fold to icons or one "All ▾" menu, and the dropped columns'
  activity, people and dates move into the Name cell, as in Teams. Agent in
  the file type menus has the colour Copilot icon, and View more apps has
  Teams' app tiles.
- Activity opens its newest item when you open it, and reply items read
  "replied to message" or "… in a thread" as in Teams, with "This message
  has been deleted." for a deleted message.
- Mentions comes from Teams' own mentions list, with Teams' rows, Save,
  Mark as read / unread and Go to conversation. Quick views show times as
  Teams does (the time today, else the date), and Saved and Followed
  threads have their chat's picture.
- A message's ··· menu lists its secondary items by how often you use
  them, the same order Teams shows.
- Building from source: an unchanged desktop build no longer reruns its
  build script and rebuilds all the QML each time, and adding a QML or
  JavaScript file rebuilds as it should.

### Fixed

- The chat list's filter pills keep Teams' order (Meeting chats and
  Communities could come first).
- The Chat badge no longer counts hidden breakout room chats.
- Any kind of new message makes a chat unread, as in Teams, and a group
  chat you left stays in the list with its unread state.
- "Seen" no longer shows when some members have read receipts off, and Read
  by counts the chat's members. Mentions no longer shows an unread mention
  as read, or mentions from a deleted team's channels.
- Clicking a channel's or team's ··· no longer opens the channel or folds
  the team as well, so Esc closes its menu. Calendar event cards take the
  keyboard, and Esc puts it back on the event.
- App bar tooltips are no longer hidden behind the panes.
- An org-wide team's General no longer shows "Unknown user added … to the
  chat." for every member change.
- Other people's deleted posts and replies in a channel show Teams'
  "This message has been deleted." instead of disappearing, in the channel
  and in its post view. A reply that was sent twice shows once.
- Go to today in the calendar's "…" menu has its icon.

### Fixed

- A file from this device sent in a channel (a post, a reply, a Threads
  channel or the channel's window) now goes to the channel's folder in the
  team's SharePoint library, as Teams sends it, instead of the sender's
  OneDrive. The posts list and the post view now show a post's and a
  reply's file cards (TASK-0421).

### Security

Follow-ups to a public review of 0.2.1 (TASK-0412):

- Signing out of your first account while other accounts stay signed in
  now deletes its web profile (cookies, local storage, IndexedDB, cache,
  service workers) as its window closes, instead of at its next start.
  Other accounts' web profiles are untouched.
- Release builds no longer contain the test harness's QML: the script
  runners that evaluated JavaScript from harness launch flags
  (`--cal-page-steps`, `--loop-steps`) and the QtTest-driven checks are
  compiled only with the `test-harness` feature, and CI checks that the
  release build leaves them out. The engine's traffic-dump and endpoint
  override variables (`OST_TROUTER_DUMP_DIR`, `OST_DUMP_RTP`,
  `OST_DUMP_MIC`, `OST_PICKER_DEBUG`, `TEAMS_EPCONV_URL`) only work in
  test-harness builds.
- The Flatpak no longer has access to the session's Secret Service
  (`--talk-name=org.freedesktop.secrets` is gone). It keeps the sign-in
  sealed with a secret of its own from the desktop's Secret portal
  (GNOME Keyring, KWallet). After updating, sign in to the Flatpak once
  more, then delete the old keyring entry, which the sandbox can no longer
  reach: `secret-tool clear service ost username
  teams-tokens@io.github.RandyNorthrup.ost` (the log names it too).
- Logs redact JSON fields by name (any `…token`, `…secret` or `…password`
  key, `Authorization`, `sig`, `client_secret`…, also in JSON inside a
  string or in a body cut short), meeting passcodes, sharing links
  (`/:w:/…`, `1drv.ms`, `?e=`, `?share=`) and `authkey`. The log file also
  masks e-mail addresses, phone numbers, names and message text, and is
  created owner-only (0600). Qt's and QML's own messages (which went to
  stderr unredacted) now pass through the same redaction; stderr of a
  release build started from the desktop (kept by the session's journal)
  masks people as the log file does. A calendar test hook no longer prints
  calendar replies (people's addresses) outside `--cal-test`.
- The Bluetooth headset call setup's documentation says that nothing runs
  it for you and how to undo it by hand; the PipeWire notes no longer say
  `--yes` skips the ModemManager question (it never did).
