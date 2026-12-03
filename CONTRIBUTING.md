# Contributing to OST

Thanks for helping. OST is a native Linux client for Microsoft Teams: the
desktop app (`ost-desktop`, Rust and Qt Quick through CXX-Qt in `desktop/`),
the terminal client (`teams-cli`) and the engine they share (`src/`), plus the
video effects crate (`vfx/`). By taking part you agree to the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Where to ask

- Questions: [Q&A](https://github.com/RandyNorthrup/ost/discussions/categories/q-a) in Discussions.
- Ideas: [Ideas](https://github.com/RandyNorthrup/ost/discussions/categories/ideas).
- Bugs: [open an issue](https://github.com/RandyNorthrup/ost/issues/new?template=report-a-problem.yml),
  or Settings and more ▸ Feedback ▸ Report a problem in OST.
- Security problems: privately, as [SECURITY.md](SECURITY.md) describes,
  never in a public issue.

For a larger change, open an issue or discussion first so the approach can
be agreed before you write it.

## Build

The dependencies and commands are in [docs/desktop.md](docs/desktop.md#build)
(and the wiki's
[Building from source](https://github.com/RandyNorthrup/ost/wiki/Building-from-source)):
Rust stable (edition 2024), Qt 6.9 or newer, FFmpeg, PipeWire, ALSA, Opus,
D-Bus, OpenSSL, webrtc-audio-processing, clang, lld, CMake and NASM. CI builds on Ubuntu 26.04 with the packages listed in
[desktop/packaging/debian/control](desktop/packaging/debian/control)
(`sudo sh desktop/packaging/build-deb.sh --deps-only` installs them there).

```bash
cargo build -p ost-desktop                  # the desktop app
cargo build --bin teams-cli --features audio  # the terminal client, with call audio
```

The C++ parts are heavy; on machines with little memory use `-j 2`.

## Test

```bash
cargo test --features audio,video --lib   # engine
cargo test -p ost-desktop                 # desktop backend
cargo test -p ost-vfx                     # video effects
node --test desktop/tests/*.test.mjs      # the desktop app's page scripts (Node 20+, no packages)
```

**Tests come with the change.** New functionality, and every bug fix, comes
with automated tests that fail without it: Rust unit tests next to the code
(`#[cfg(test)]`), Node tests in `desktop/tests` for the desktop app's page
scripts and other JavaScript, and for UI behaviour a test-harness check
([docs/desktop.md](docs/desktop.md#test-harness)) described in the pull
request. CI runs the unit and JavaScript tests on every pull request; a
change to a parser of network input also adds its fuzz target or seeds
([docs/fuzzing.md](docs/fuzzing.md)).

`just e2e` runs the terminal client's end-to-end tests, and the desktop app
drives itself with test flags
([docs/desktop.md](docs/desktop.md#test-harness)). Both work on the
signed-in account and send real messages, so use a test account, never your
work account or other people's chats.

## Code style

- `cargo fmt --all` (rustfmt defaults) and
  `cargo clippy --workspace --all-targets -- -D warnings` must be clean; CI
  checks both. `just check` runs them locally.
- Keep changes focused, and follow the patterns of the code around them.
  Comments say why, not what.
- Don't commit secrets, tokens, logs with personal data, Microsoft's
  translated strings (OST downloads them at run time) or large binaries such
  as models (download them on first use with a pinned SHA-256).
- After changing dependencies (Cargo.lock) or bundled assets, regenerate
  the third-party notices with `just notices` (needs
  `cargo install --locked cargo-about@0.9.3`) and commit them; CI fails
  when they're out of date. A new asset needs its row in
  `desktop/assets/NOTICE.md` first. A new Fluent UI System Icon instead
  goes in `desktop/assets/icons/fluent-sources.tsv` (release, upstream
  file); `python3 desktop/fluent_icons.py --write` copies it from upstream
  and `--check` (part of the notices check) fails on an icon with no
  source.

## How features are matched to Teams

OST aims to look and work like the Teams desktop app, natively, with only
the name and logo different. Features aren't designed from screenshots:

1. Find out exactly what Teams does: its behavior in the live Windows app
   and its own code and service calls. The results are written up in
   [docs/spec](docs/spec), which is authoritative. The inventories in
   [docs/parity](docs/parity) list what exists, from Microsoft's documentation.
2. Build it with the same services and protocols Teams uses
   ([docs/architecture.md](docs/architecture.md)), as native Qt Quick, not
   web views. Microsoft's own embedded web apps (Whiteboard, Loop and so on)
   are hosted as Teams hosts them.
3. Check the result side by side with Teams on a test account.

If something deliberately works differently from Teams, say so in the pull
request and in [docs/desktop.md](docs/desktop.md).

## Backlog

Work is tracked as tasks in [backlog/tasks](backlog/tasks), managed with
the [Backlog.md](https://github.com/MrLesk/Backlog.md) CLI
(`backlog task list --plain`, `backlog task 42 --plain`). Each task has a
description and acceptance criteria; add or update tasks with the CLI, not by
editing the files. Reference the task (for example `TASK-0285`) in your
commits and pull request.

## Pull requests

- Base them on `main`. CI (format, clippy with warnings as errors, build,
  tests and the dependency audit) must pass before merging.
- Include tests for what changed (see [Test](#test)).
- A dependency change follows the
  [dependency policy](SECURITY.md#dependency-policy): crates.io only,
  allowed licences, and the notices regenerated.
- Describe what changed, why, and how you tested it; include screenshots for
  UI changes.
- Contributions are licensed under the project's [MIT License](LICENSE).
