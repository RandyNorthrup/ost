# Roadmap

What OST intends to do, and not do, over the next year (December 2026 to
December 2027). It shows the direction, not promises or dates. The
individual tasks are the [issues](https://github.com/RandyNorthrup/ost/issues):
look there for something to do and to offer help. The files in
[backlog/tasks](backlog/tasks) are each task's detailed log. The maintainer
updates this file as plans change ([GOVERNANCE.md](GOVERNANCE.md)).

## The goal

OST is the Microsoft Teams desktop app, rebuilt natively for Linux: it
should look and work like Teams for Windows, screen for screen, with only
the name and logo different, and use less memory and CPU than Teams does.

## Planned

**Teams parity**

- Close the remaining gaps with the Teams desktop app found in the
  [parity inventories](docs/parity): calls (call waiting, give and take
  control in 1:1 calls, dialling from a call's People pane), meetings, and
  what's still missing for personal (Teams for personal use) accounts, such
  as recording for Microsoft 365 subscribers and chats between work and
  personal accounts.
- Follow Teams as it changes: new features and changed screens in the Teams
  desktop app are matched as they ship.

**Performance**

- Beat Teams desktop on starting a 1:1 call, joining a meeting, CPU in
  calls and idle memory, measured as in [docs/perf](docs/perf).
- Cheaper message lists and video tiles (GPU colour conversion).

**Security and quality**

- Fix the open items in the threat model's
  [residual risk register](docs/security/threat-model.md#residual-risk-register).
- Raise the Rust code's statement coverage towards the
  [80% target](CONTRIBUTING.md#test), and keep fuzzing every parser of
  network input ([docs/fuzzing.md](docs/fuzzing.md)).
- Keep the [OpenSSF Best Practices](docs/security/openssf-best-practices.md)
  badge and work towards its silver level; raise the
  [OpenSSF Scorecard](https://scorecard.dev/viewer/?uri=github.com/RandyNorthrup/ost)
  score.

**Distribution**

- Publish the Arch Linux packages on the AUR.
- Signed package repositories (apt, dnf) and Flathub, so updates come
  through the system's own package manager.
- Keep building for the current Ubuntu, Debian, Fedora and openSUSE
  releases as they come out.

**Community**

- Grow the contributor base so the project has more than one maintainer
  ([GOVERNANCE.md](GOVERNANCE.md#becoming-a-maintainer)), and label small
  tasks for new contributors.

## Not planned

- **Windows or macOS versions.** Microsoft's own Teams app covers them.
- **A web app or a browser wrapper.** OST is a native Qt Quick app; only
  Microsoft's own embedded web apps (Whiteboard, Loop and so on) run in a
  web view, as Teams hosts them.
- **Features Teams doesn't have**, or deliberate changes to how Teams
  looks and works, except where Linux needs it (system tray, portals,
  packaging).
- **A server or service of OST's own.** OST talks only to Microsoft's
  services, with the user's own account; it has no backend, telemetry or
  accounts of its own.
- **Other chat or meeting services** (Slack, Zoom, Matrix and so on).
- **Bypassing an organization's Teams policies** or Microsoft's licensing.
