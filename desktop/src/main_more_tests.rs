// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! main.rs' start-up helpers that run before Qt.

use super::*;

/// --version, --help and --print-policy print and stop; anything else
/// starts OST.
#[test]
fn only_the_print_options_stop_start_up() {
    for arg in ["-V", "--version", "-h", "--help", "--print-policy"] {
        assert!(print_and_exit_for(Some(arg)), "{arg}");
    }
    for arg in [None, Some("--room"), Some("msteams:"), Some("-v")] {
        assert!(!print_and_exit_for(arg), "{arg:?}");
    }
}

/// The log is per profile, in OST's state folder, with its older half
/// beside it.
#[test]
fn the_log_is_the_profiles_own() {
    let log = log_path();
    let name = log.file_name().unwrap().to_string_lossy().into_owned();
    match teams_cli::config::profile() {
        Some(p) => assert_eq!(name, format!("ost-desktop-{p}.log")),
        None => assert_eq!(name, "ost-desktop.log"),
    }
    if let Some(state) = teams_cli::private_fs::state_dir() {
        assert!(log.starts_with(&state), "{}", log.display());
    }
    let previous = previous_log_path();
    assert_eq!(previous.parent(), log.parent());
    assert!(
        previous.to_string_lossy().ends_with(".previous.log"),
        "{}",
        previous.display()
    );
}

/// Names stay on stderr only at a terminal or in harness builds.
#[test]
fn stderr_keeps_names_only_where_safe() {
    use std::io::IsTerminal;
    let want = if cfg!(feature = "test-harness") || std::io::stderr().is_terminal() {
        teams_cli::redact::Level::Secrets
    } else {
        teams_cli::redact::Level::Personal
    };
    assert_eq!(stderr_level(), want);
}

/// The instance socket is this profile's (none without a runtime folder).
#[test]
fn the_instance_socket_is_the_profiles() {
    let profile = teams_cli::config::profile().unwrap_or_default();
    assert_eq!(instance_socket(), backend::instance_socket_for(&profile));
    if let Some(p) = instance_socket() {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            name.starts_with("ost-desktop") && name.ends_with(".sock"),
            "{name}"
        );
    }
}
