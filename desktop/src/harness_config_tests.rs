// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

/// A config base (`$XDG_CONFIG_HOME` stand-in) with OST's settings in it,
/// and a runtime folder beside it.
fn device(tag: &str) -> (PathBuf, PathBuf) {
    let root =
        std::env::temp_dir().join(format!("ost-harness-config-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let base = root.join("config");
    std::fs::create_dir_all(base.join("ost")).unwrap();
    std::fs::create_dir_all(base.join("autostart")).unwrap();
    std::fs::write(
        base.join("ost").join("desktop.json"),
        br#"{"theme":"dark"}"#,
    )
    .unwrap();
    std::fs::write(base.join("ost").join("ddv.json"), br#"{"enabled":true}"#).unwrap();
    let runtime = root.join("runtime");
    std::fs::create_dir_all(&runtime).unwrap();
    (base, runtime)
}

#[test]
fn a_run_starts_with_a_copy_of_the_devices_settings_in_a_folder_of_its_own() {
    let (base, runtime) = device("copy");
    let iso = prepare(&base, &runtime, "t1").unwrap();
    assert!(iso.dir.starts_with(&runtime));
    assert_eq!(
        std::fs::read(iso.dir.join("desktop.json")).unwrap(),
        br#"{"theme":"dark"}"#
    );
    assert_eq!(
        std::fs::read(iso.dir.join("ddv.json")).unwrap(),
        br#"{"enabled":true}"#
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&iso.dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(iso.dir.join("desktop.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    // Writing the run's copy leaves the device's alone, and the run passes.
    std::fs::write(iso.dir.join("desktop.json"), br#"{"theme":"light"}"#).unwrap();
    let dir = iso.dir.clone();
    assert!(!iso.finish(false));
    assert_eq!(
        std::fs::read(base.join("ost").join("desktop.json")).unwrap(),
        br#"{"theme":"dark"}"#
    );
    assert!(!dir.exists(), "the run's folder is removed at its end");
}

#[test]
fn a_run_that_changed_the_devices_config_fails() {
    // A setting written to the device's file, a file added beside it, one
    // removed, and an autostart entry made: each one fails the run.
    type Change = fn(&Path);
    let cases: [(&str, Change); 4] = [
        ("changed", |b| {
            std::fs::write(b.join("ost").join("desktop.json"), br#"{"theme":"light"}"#).unwrap()
        }),
        ("added", |b| {
            std::fs::write(b.join("ost").join("other.json"), b"{}").unwrap()
        }),
        ("removed", |b| {
            std::fs::remove_file(b.join("ost").join("ddv.json")).unwrap()
        }),
        ("autostart", |b| {
            std::fs::write(
                b.join("autostart").join("ost-desktop.desktop"),
                b"[Desktop Entry]",
            )
            .unwrap()
        }),
    ];
    for (what, change) in cases {
        let (base, runtime) = device(what);
        let iso = prepare(&base, &runtime, what).unwrap();
        change(&base);
        let found = changes(&iso.before, &snapshot(&iso.watched));
        assert_eq!(found.len(), 1, "{what}: {found:?}");
        assert!(
            found[0].contains(&format!(
                "({})",
                if what == "autostart" { "added" } else { what }
            )),
            "{what}: {found:?}"
        );
        assert!(iso.finish(false), "{what}: the run fails");
    }
}

#[test]
fn the_same_length_but_other_bytes_is_a_change() {
    let (base, runtime) = device("bytes");
    let iso = prepare(&base, &runtime, "bytes").unwrap();
    std::fs::write(
        base.join("ost").join("desktop.json"),
        br#"{"theme":"daRk"}"#,
    )
    .unwrap();
    assert!(iso.finish(false));
}

#[test]
fn nothing_is_isolated_outside_a_harness_run() {
    assert!(isolate(false).unwrap().is_none());
}

#[test]
fn a_change_before_a_restart_still_fails_the_run_at_its_end() {
    // The first process changes the device's file and restarts: its folder
    // stays, with what it found; the next process (a new snapshot, nothing
    // changed in it) still fails, and then removes the folder.
    let (base, runtime) = device("restart");
    let first = prepare(&base, &runtime, "restart").unwrap();
    let dir = first.dir.clone();
    std::fs::write(
        base.join("ost").join("desktop.json"),
        br#"{"theme":"light"}"#,
    )
    .unwrap();
    assert!(first.finish(true));
    assert!(dir.join(CARRIED).exists(), "the finding is carried");
    let next = Isolation {
        dir: dir.clone(),
        watched: watched(&base),
        before: snapshot(&watched(&base)),
    };
    assert!(next.finish(false), "the restarted run fails too");
    assert!(!dir.exists());
    // A restart with nothing changed carries nothing, and the run passes.
    let (base, runtime) = device("restart-clean");
    let first = prepare(&base, &runtime, "restart-clean").unwrap();
    let dir = first.dir.clone();
    assert!(!first.finish(true));
    assert!(dir.exists() && !dir.join(CARRIED).exists());
    let next = Isolation {
        dir: dir.clone(),
        watched: watched(&base),
        before: snapshot(&watched(&base)),
    };
    assert!(!next.finish(false));
}
