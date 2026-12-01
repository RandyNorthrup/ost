# Changelog

Notable changes to OST, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Releases up to 0.4.0 are
described on their [GitHub release pages](https://github.com/RandyNorthrup/ost/releases).

## [Unreleased]

### Added

- A .deb for Ubuntu 26.10 (`ost-desktop_<version>-1.ubuntu26.10_amd64.deb`
  and `teams-cli_<version>-1.ubuntu26.10_amd64.deb`), built in Ubuntu 26.10
  against its Qt 6.11, in `SHA256SUMS` and with a build-provenance
  attestation like every release file. The Ubuntu 26.04 .deb doesn't
  install on 26.10: it needs Qt 6.10's private ABI. CI builds the 26.10
  package, installs it with apt and starts the app headless on every change.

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
