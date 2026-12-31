// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST while an update has put another file where the running one was
//! (TASK-1323): what belongs to this OST starts from the running file, what
//! starts OST anew takes the file there now.

use super::*;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The folder of a run whose own file gets replaced.
const REPLACED: &str = "OST_TEST_REPLACED_EXE";

/// The file there "after the update": it writes down how it was started.
const NEW_OST: &str = r#"#!/bin/sh
{ echo "profile=$OST_PROFILE"; for a; do echo "arg=$a"; done; } > "$0.part"
mv "$0.part" "$0.started"
"#;

/// Run `test` (the calling one) again from a file of its own and replace
/// that file as a package update does (another file moved into its place). In
/// that run: the program's path. In the first one, once the other has
/// passed: None.
fn replaced_on_disk(test: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(REPLACED) {
        let exe = PathBuf::from(dir).join("deps/ost-desktop");
        let new = exe.with_extension("new");
        std::fs::write(&new, NEW_OST).unwrap();
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::rename(&new, &exe).unwrap();
        let running = std::env::current_exe().unwrap();
        assert!(!running.exists(), "{running:?} is replaced");
        assert!(binary_replaced());
        return Some(exe);
    }
    let (_, here) = module_path!().split_once("::").unwrap();
    let own = std::env::current_exe().unwrap();
    // Beside the test binary, so that a link does (it is hundreds of MB), in
    // a folder called deps like its own, which marks a test binary
    // (token_hosts.rs).
    let dir = own
        .parent()
        .unwrap()
        .join(format!("ost-replaced-{}", uuid::Uuid::new_v4().simple()));
    let exe = dir.join("deps/ost-desktop");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    std::fs::hard_link(&own, &exe).unwrap();
    let out = std::process::Command::new(&exe)
        .args(["--exact", &format!("{here}::{test}"), "--nocapture"])
        .env(REPLACED, &dir)
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("XDG_DATA_HOME", dir.join("data"))
        .env("XDG_DATA_DIRS", dir.join("no-data"))
        .env_remove("APPIMAGE")
        .env_remove("FLATPAK_ID")
        .env_remove("SNAP")
        .output();
    std::fs::remove_dir_all(&dir).unwrap();
    let out = out.unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("1 passed"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    None
}

/// Copilot's code sandbox is a part of this OST: the production command,
/// the running file with its flag, runs a plan. (The tests' constructor
/// takes the sandbox's part before the test framework reads the flag.)
#[tokio::test]
async fn the_sandbox_starts_from_the_running_file() {
    if replaced_on_disk("the_sandbox_starts_from_the_running_file").is_none() {
        return;
    }
    let mut cmd = crate::ka_sandbox::command().unwrap();
    cmd.env("OST_KA_SANDBOX_TEST", "run");
    let plan = crate::ka_sandbox::Plan {
        code: "return 6 * 7".into(),
        timeout_ms: 10_000,
        ..Default::default()
    };
    let bounds = crate::ka_sandbox::Bounds {
        max_calls: 1,
        parallel: 1,
        call_timeout: std::time::Duration::from_secs(5),
    };
    let run = crate::ka_sandbox::run(
        cmd,
        plan,
        bounds,
        |_| false,
        |c| async move { unreachable!("no call is allowed: {}", c.call_id) },
    )
    .await;
    assert!(run.finish.success, "{:?}", run.finish);
    assert_eq!(
        run.finish.result.as_deref(),
        Some(r#"{"ok":true,"result":"42"}"#)
    );
}

/// Another account's window is a new OST: the file there now, with the
/// account and the link.
#[test]
fn another_accounts_window_is_the_new_file() {
    let Some(exe) = replaced_on_disk("another_accounts_window_is_the_new_file") else {
        return;
    };
    launch_profile_with("work", Some("msteams:/l/chat/0/0"));
    let started = exe.with_extension("started");
    let t = std::time::Instant::now();
    while !started.exists() && t.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(
        std::fs::read_to_string(&started).unwrap_or_default(),
        "profile=work\narg=msteams:/l/chat/0/0\n"
    );
}

/// The entries that start OST later name the file there now, not
/// "ost-desktop (deleted)".
#[test]
fn the_desktops_entries_name_the_new_file() {
    let Some(exe) = replaced_on_disk("the_desktops_entries_name_the_new_file") else {
        return;
    };
    let exec = |file: &Path| {
        let text = std::fs::read_to_string(file).unwrap();
        let line = text.lines().find(|l| l.starts_with("Exec="));
        line.unwrap_or_default().to_string()
    };
    let from = |var: &str| PathBuf::from(std::env::var_os(var).unwrap());
    set_autostart(true).unwrap();
    assert_eq!(
        exec(&from("XDG_CONFIG_HOME").join("autostart/ost-desktop.desktop")),
        format!("Exec=\"{}\" --autostart", exe.display())
    );
    crate::launcher_badge::register_desktop_entry();
    let entry =
        exec(&from("XDG_DATA_HOME").join("applications/io.github.RandyNorthrup.ost.desktop"));
    assert!(
        entry.starts_with(&format!("Exec=\"{}\" ", exe.display())),
        "{entry}"
    );
}
