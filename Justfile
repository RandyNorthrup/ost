# Teams CLI - Justfile

# List available recipes
default:
    @just --list

# --- Build ---

# Build teams-cli (debug)
build:
    cargo build

# Build teams-cli (release)
build-release:
    cargo build --release

# Build with audio support (microphone/speaker)
build-audio:
    cargo build --features audio

# Build with video capture support (camera/display)
build-video:
    cargo build --features video-capture

# Build with full A/V support
build-full:
    cargo build --features "audio,video-capture"

# --- Quality ---

# Regenerate the third-party notices (desktop/THIRD-PARTY-NOTICES.md, shown in Settings ▸ About ▸ Third party notice,
# and THIRD-PARTY-NOTICES-teams-cli.md) after changing dependencies or assets; needs cargo-about 0.9.3
notices:
    python3 desktop/third_party_notices.py

# Fail if the third-party notices are out of date (as CI does)
notices-check:
    python3 desktop/third_party_notices.py --check

# Run every linter CI runs: Clippy, then qmllint, clang-format and clang-tidy, ESLint, ShellCheck and Ruff
# (tools/lint/lint.sh; ESLint needs `npm ci --prefix tools/lint` once)
lint: lint-rust lint-other

# Clippy (as CI does)
lint-rust:
    cargo clippy --workspace --all-targets -- -D warnings

# The other languages' linters (tools/lint/lint.sh); pass parts to run only those: just lint-other qml cpp
lint-other *parts:
    sh tools/lint/lint.sh {{parts}}

# Lower the qmllint baseline after fixing findings (with CI's qmllint: Ubuntu 26.04's Qt)
lint-qml-baseline:
    python3 tools/lint/qmllint.py --update

# Format code (Rust with rustfmt, the C++ glue with clang-format)
fmt:
    cargo fmt --all
    clang-format -i desktop/src/*.cpp desktop/src/*.h

# Check formatting without changes
fmt-check:
    cargo fmt --all -- --check

# Run all quality checks
check: fmt-check lint
    cargo test --no-run

# --- Test ---

# Run unit tests (the engine's, and the video effects crate's, as CI does)
test:
    cargo test
    cargo test --locked -p ost-vfx

# Run e2e tests (requires valid login session)
e2e: build
    ./tests/e2e_trouter.sh
    ./tests/e2e_read.sh
    ./tests/e2e_chats.sh
    ./tests/e2e_teams.sh

# Run call test (requires valid login + call service access)
e2e-call: build
    ./tests/e2e_echo123.sh

# --- Run ---

# Show CLI help
help:
    cargo run -- --help

# Login with device code flow
login:
    cargo run -- login

# Show authentication status
status:
    cargo run -- status

# Show current user info
whoami:
    cargo run -- whoami

# List recent chats
chats:
    cargo run -- chats

# List joined teams and channels
teams:
    cargo run -- teams

# Connect to Trouter for real-time notifications
trouter:
    cargo run -- trouter

# --- Audio/Video ---

# Test microphone (record 3s, playback)
mic-test: build-audio
    ./target/debug/teams-cli mic-test

# Test camera (capture 3s, display)
cam-test: build-video
    ./target/debug/teams-cli cam-test

# Place audio call to Echo bot (20s)
call-echo: build-audio
    ./target/debug/teams-cli call-test --echo --duration 20

# --- TUI ---

# Launch the terminal UI
tui: build
    ./target/debug/teams-cli tui

# Place A/V call to Echo bot with camera and display (20s)
call-echo-video: build-full
    ./target/debug/teams-cli call-test --echo --camera --display --duration 20
