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
#[cfg(unix)]
fn a_config_folder_that_is_a_link_is_followed() {
    // ~/.config/ost linked to a folder elsewhere (a dotfiles setup): a change in
    // the folder it names is a change to the device's config.
    let (base, runtime) = device("link");
    let real = base.parent().unwrap().join("real-ost");
    std::fs::rename(base.join("ost"), &real).unwrap();
    std::os::unix::fs::symlink(&real, base.join("ost")).unwrap();
    let iso = prepare(&base, &runtime, "link").unwrap();
    std::fs::write(real.join("desktop.json"), br#"{"theme":"light"}"#).unwrap();
    let found = changes(&iso.before, &snapshot(&iso.watched));
    assert!(
        found.iter().any(|c| c.ends_with("desktop.json (changed)")),
        "{found:?}"
    );
    assert!(iso.finish(false));
}

#[test]
#[cfg(unix)]
fn a_link_inside_the_config_folder_is_not_followed() {
    // Only the watched paths themselves are followed: a link further down (here
    // one back to the folder, a cycle) is not walked.
    let (base, runtime) = device("cycle");
    std::os::unix::fs::symlink(base.join("ost"), base.join("ost").join("loop")).unwrap();
    let snap = snapshot(&watched(&base));
    assert!(
        !snap.keys().any(|p| p.to_string_lossy().contains("loop/")),
        "{snap:?}"
    );
    let _ = runtime;
}

#[test]
fn another_accounts_window_from_a_run_gets_the_mark_not_the_runs_folder() {
    let mut cmd = std::process::Command::new("ost-desktop");
    cmd.env("OST_HARNESS_CONFIG", "/run/user/1/harness-config-1")
        .env(
            "OST_HARNESS_SETTINGS",
            "/run/user/1/harness-config-1/desktop.json",
        );
    child_env(&mut cmd, true);
    let envs: Vec<_> = cmd.get_envs().collect();
    let get = |k: &str| envs.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    assert_eq!(
        get("OST_HARNESS_CONFIG"),
        Some(None),
        "the run's folder is removed"
    );
    assert_eq!(
        get("OST_HARNESS_SETTINGS"),
        Some(None),
        "the run's settings file is removed"
    );
    assert_eq!(get(CHILD_MARK), Some(Some(std::ffi::OsStr::new("1"))));
    // That window, with the mark and no harness flags, is isolated itself.
    assert!(wanted(false, Some("1".into())));
}

#[test]
fn outside_an_isolated_run_another_accounts_window_is_left_alone() {
    let mut cmd = std::process::Command::new("ost-desktop");
    child_env(&mut cmd, false);
    assert_eq!(cmd.get_envs().count(), 0);
    assert!(!wanted(false, None));
    assert!(!wanted(false, Some("0".into())));
    assert!(wanted(true, None));
}

#[test]
fn nothing_is_isolated_outside_a_harness_run() {
    assert!(isolate(false).unwrap().is_none());
    let (base, runtime) = device("none");
    let mut marked = false;
    assert!(
        isolate_in(false, Some(base), Some(runtime), || marked = true)
            .unwrap()
            .is_none()
    );
    assert!(!marked, "not marked isolated outside a harness run");
}

#[test]
fn a_window_that_restarted_itself_is_marked_isolated_too() {
    // Another account's window that a run started, after Save and restart:
    // it came with the run's folder (reuse) and has no harness flags, so
    // only the mark sends its ddv.json there (Codex, harness_config.rs:185).
    let (base, runtime) = device("reuse");
    let first = prepare(&base, &runtime, "reuse").unwrap();
    let dir = first.dir.clone();
    let mut marked = false;
    let again = isolate_in(true, Some(base.clone()), Some(dir.clone()), || {
        marked = true
    })
    .unwrap()
    .expect("a folder");
    assert_eq!(again.dir, dir, "the folder it came with");
    assert!(marked, "marked isolated on the restart path too");
    // Its end check is the normal one: nothing changed, nothing found.
    assert!(!again.finish(false));
    let _ = std::fs::remove_dir_all(base.parent().unwrap());
}

#[test]
fn without_a_config_folder_the_run_is_refused_and_not_marked() {
    let mut marked = false;
    assert!(isolate_in(true, None, None, || marked = true).is_err());
    assert!(!marked);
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

/// The device's QML `Settings` files (`OST/calendar.ini`, `OST/podcast.ini`)
/// under `base`, with values in them.
fn seed_qml_settings(base: &Path) {
    std::fs::create_dir_all(base.join("OST")).unwrap();
    for (name, text) in [
        (
            "calendar.ini",
            r#"[calendar]
selectedCalendars="[\"seed-cal\"]"
unselectedReservationFilter=Seeded
weekPrefs="{\"weekStart\":3,\"workDays\":[1,2,3],\"workStart\":540,\"workEnd\":1020}"
"#,
        ),
        (
            "podcast.ini",
            "[podcast]\nlistenOnPhoneNewBadgeStartDateTime=2026-01-01T00:00:00.000Z\n",
        ),
    ] {
        std::fs::write(base.join("OST").join(name), text).unwrap();
    }
}

#[test]
fn a_run_starts_with_a_copy_of_the_devices_qml_settings() {
    let (base, runtime) = device("qml-copy");
    seed_qml_settings(&base);
    let iso = prepare(&base, &runtime, "qml-copy").unwrap();
    for name in ["calendar.ini", "podcast.ini"] {
        let (device, own) = (base.join("OST").join(name), iso.dir.join(name));
        let seeded = std::fs::read(&device).unwrap();
        assert_eq!(std::fs::read(&own).unwrap(), seeded, "{name}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&own).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{name}");
        }
        // Writing the run's copy leaves the device's alone.
        std::fs::write(&own, b"[calendar]\n").unwrap();
        assert_eq!(std::fs::read(&device).unwrap(), seeded, "{name}");
    }
    assert!(!iso.finish(false), "and the run passes");
    let _ = std::fs::remove_dir_all(base.parent().unwrap());
}

#[test]
fn a_run_that_changed_the_devices_qml_settings_fails() {
    type Change = fn(&Path);
    let cases: [(&str, Change); 4] = [
        ("calendar.ini (changed)", |d| {
            std::fs::write(d.join("calendar.ini"), b"[calendar]\n").unwrap()
        }),
        ("podcast.ini (changed)", |d| {
            std::fs::write(d.join("podcast.ini"), b"[podcast]\n").unwrap()
        }),
        ("podcast.ini (removed)", |d| {
            std::fs::remove_file(d.join("podcast.ini")).unwrap()
        }),
        ("other.ini (added)", |d| {
            std::fs::write(d.join("other.ini"), b"").unwrap()
        }),
    ];
    for (i, (what, change)) in cases.into_iter().enumerate() {
        let tag = format!("qml-change-{i}");
        let (base, runtime) = device(&tag);
        seed_qml_settings(&base);
        let iso = prepare(&base, &runtime, &tag).unwrap();
        change(&base.join("OST"));
        let found = changes(&iso.before, &snapshot(&iso.watched));
        assert!(
            found.len() == 1 && found[0].ends_with(what),
            "{what}: {found:?}"
        );
        assert!(iso.finish(false), "{what}: the run fails");
        let _ = std::fs::remove_dir_all(base.parent().unwrap());
    }
    // A device that never opened the calendar has no such folder at the start.
    let (base, runtime) = device("qml-new");
    let iso = prepare(&base, &runtime, "qml-new").unwrap();
    seed_qml_settings(&base);
    assert_eq!(changes(&iso.before, &snapshot(&iso.watched)).len(), 2);
    assert!(iso.finish(false));
    let _ = std::fs::remove_dir_all(base.parent().unwrap());
}

#[test]
fn only_an_isolated_run_has_its_own_place_for_qml_settings() {
    // (Characters a URL gives a meaning come back as they were.)
    let own = "/tmp/a b#1%2/calendar.ini";
    let url = location_for(true, Some(own.into()));
    assert_eq!(
        cxx_qt_lib::QUrl::from(&url)
            .to_local_file()
            .map(|p| p.to_string()),
        Some(own.to_string())
    );
    assert_eq!(
        location_for(false, Some(own.into())).to_string(),
        "",
        "a normal start, whatever its environment names"
    );
    assert_eq!(location_for(true, None).to_string(), "");
}

#[test]
fn every_qml_settings_object_asks_for_the_runs_place_first() {
    let mut asks = Vec::new();
    let qml = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    for entry in std::fs::read_dir(qml).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".qml") {
            continue;
        }
        let source = std::fs::read_to_string(entry.path()).unwrap();
        for line in source.lines().map(str::trim_start) {
            if !line.starts_with("Settings {") {
                continue;
            }
            let file = line
                .split_once("location: Backends.qmlSettingsLocation(\"")
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(file, _)| file)
                .unwrap_or_else(|| panic!("{name}: {line}"));
            assert!(
                line.contains(&format!(
                    "\"{file}\") || (StandardPaths.writableLocation(StandardPaths.AppConfigLocation) + \"/{file}\");"
                )),
                "{name}: the same file in Qt's own place otherwise: {line}"
            );
            assert!(COPIED.contains(&("OST", file)), "{name}: {file} is copied");
            asks.push(format!("{name}: {file}"));
        }
    }
    asks.sort();
    assert_eq!(
        asks,
        [
            "CalendarView.qml: calendar.ini",
            "ChannelCalendarTab.qml: calendar.ini",
            "MeetingRecapsView.qml: podcast.ini",
        ]
    );
}

#[test]
fn main_checks_the_config_at_every_end_after_qml_is_gone() {
    let main = include_str!("main.rs");
    let main = &main[main.find("\nfn main() {").unwrap()..];
    let main = &main[..main.find("\n}\n").unwrap()];
    let last_exec = main.find("let _qml_status = app").unwrap();
    let ends: Vec<&str> = main[last_exec..].split("    drop(app);\n").collect();
    // --check-web, the guard's, the message box's pictures', the glue's and the
    // video item's tests, a quit.
    assert_eq!(ends.len() - 1, 6);
    for end in &ends[1..] {
        let gone = ["libc::_exit(", "exit_without_static_teardown();"]
            .iter()
            .filter_map(|e| end.find(e))
            .min()
            .unwrap();
        assert!(end[..gone].contains("check_config(false);"), "{end}");
    }
    assert!(!ends[0].contains("check_config(false);"), "not before");
    // A restart runs no more QML and drops nothing: right before its exec.
    let restart = &main[main.find("if backend::restart_requested()").unwrap()..];
    let exec = restart.find("restart_fds::exec(").unwrap();
    assert!(restart[..exec].contains("check_config(true);"));
}

/// Set in the process [`real_views`] starts, which runs its test once more:
/// "harness" for a harness run, "normal" for a normal start.
const VIEWS: &str = "OST_TEST_QML_SETTINGS";
/// What that process prints once every check in it held.
const VIEWS_DONE: &str = "OST_TEST_QML_SETTINGS: done";

/// The real Calendar, channel calendar and recaps page read their settings and
/// change them, then the application quits before Settings' delayed write.
const VIEWS_QML: &str = r#"
import QtQuick
import com.ost.desktop
Item {
    id: root
    width: 1200; height: 800
    Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend }
    CalendarView { id: cal; anchors.fill: parent }
    ChannelCalendarTab { id: channel; width: 800; height: 600 }
    MeetingRecapsView { id: recaps; width: 800; height: 600 }
    function settingsOf(item, name) {
        return Array.from(item.data).find(o => o && o.category !== undefined && o[name] !== undefined)
    }
    function differs(what, is, wanted) {
        if (is === wanted) return false
        console.error("QML-SETTINGS:", what, "is", is, "and not", wanted)
        return true
    }
    Component.onCompleted: {
        const calendar = settingsOf(cal, "unselectedReservationFilter")
        const podcast = settingsOf(recaps, "listenOnPhoneNewBadgeStartDateTime")
        if (differs("the calendars", calendar.selectedCalendars, '["seed-cal"]')
                || differs("the filter", calendar.unselectedReservationFilter, "Seeded")
                || differs("the channel's week", channel.weekStart, 3)
                || differs("the badge's day", podcast.listenOnPhoneNewBadgeStartDateTime, "2026-01-01T00:00:00.000Z")) {
            Qt.callLater(() => Qt.exit(11))
            return
        }
        cal.toggleCalendar("written-cal")
        cal.applyPrefs({ week: { weekStart: 4, workDays: [1, 2, 3, 4], workStart: 480, workEnd: 960 } })
        podcast.listenOnPhoneNewBadgeStartDateTime = "2026-02-02T00:00:00.000Z"
        Qt.callLater(Qt.quit)
    }
}
"#;

/// This process, started by [`real_views`]: the views above in a harness run
/// or a normal start, its files read once the engine is gone, as main does.
fn the_views_in_this_process(harness: bool) {
    use cxx_qt_lib::{QByteArray, QGuiApplication, QQmlApplicationEngine, QString, QUrl};
    let device = PathBuf::from(std::env::var_os("HOME").unwrap()).join(".config/OST");
    let read = |dir: &Path| {
        ["calendar.ini", "podcast.ini"]
            .map(|name| std::fs::read_to_string(dir.join(name)).unwrap_or_default())
    };
    let seeded = read(&device);
    let iso = isolate(harness).unwrap();
    assert_eq!(iso.is_some(), harness);

    let mut app = QGuiApplication::new();
    app.as_mut()
        .unwrap()
        .set_application_name(&QString::from("OST"));
    let mut engine = QQmlApplicationEngine::new();
    // SAFETY: on the GUI thread, with `engine` alive, before any QML loads:
    // what they attach is the engine's own (native.cpp).
    unsafe {
        let ptr = engine.as_mut().unwrap().get_unchecked_mut() as *mut QQmlApplicationEngine
            as *mut core::ffi::c_void;
        crate::ost_add_icon_provider(ptr);
        crate::ost_quit_on_load_failure(ptr);
    }
    engine.as_mut().unwrap().load_data(
        &QByteArray::from(VIEWS_QML),
        &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/QmlSettingsTest.qml"),
    );
    assert_eq!(app.as_mut().unwrap().exec(), 0, "the views' QML");
    drop(engine);
    drop(app);

    let written = |[calendar, podcast]: [String; 2]| {
        assert!(
            calendar.contains("written-cal") && calendar.contains(r#"weekStart\":4"#),
            "{calendar}"
        );
        assert!(podcast.contains("2026-02-02T00:00:00.000Z"), "{podcast}");
    };
    if let Some(iso) = iso {
        written(read(&iso.dir));
        assert_eq!(
            read(&device),
            seeded,
            "the device's files stay as they were"
        );
        assert!(!iso.finish(false), "and the run passes");
    } else {
        written(read(&device));
        // (A folder an earlier harness run left in the environment.)
        let stale = PathBuf::from(std::env::var_os("OST_HARNESS_CONFIG").unwrap());
        assert_eq!(std::fs::read_dir(stale).unwrap().count(), 0);
    }
}

/// The calling test again in a process of its own, with a home of its own:
/// [`the_views_in_this_process`] there.
fn real_views(harness: bool) {
    if let Ok(mode) = std::env::var(VIEWS) {
        the_views_in_this_process(mode == "harness");
        println!("{VIEWS_DONE}");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        crate::write_coverage_profile();
        // SAFETY: `_exit` only ends this process, whose one test is over. (As
        // main ends: Qt Multimedia's exit handlers can crash now and then.)
        unsafe { libc::_exit(0) };
    }
    let me = std::thread::current().name().unwrap().to_string();
    let root = std::env::temp_dir().join(format!("ost-views-{}", uuid::Uuid::new_v4().simple()));
    let (home, stale) = (root.join("home"), root.join("stale"));
    seed_qml_settings(&home.join(".config"));
    std::fs::create_dir_all(&stale).unwrap();
    teams_cli::private_files::private_dir(&root.join("run")).unwrap();
    let mut c = std::process::Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", &me, "--nocapture"])
        .env(VIEWS, if harness { "harness" } else { "normal" })
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", root.join("run"))
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QT_QUICK_BACKEND", "software")
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
        .env("OST_NO_KEYRING", "1")
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("HTTP_PROXY", "http://127.0.0.1:9");
    for v in ["CACHE", "CONFIG", "DATA", "STATE"] {
        c.env_remove(format!("XDG_{v}_HOME"));
    }
    for v in ["OST_HARNESS_CONFIG", "OST_HARNESS_SETTINGS", CHILD_MARK] {
        c.env_remove(v);
    }
    if !harness {
        c.env("OST_HARNESS_CONFIG", &stale);
    }
    let out = c.output().unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains(VIEWS_DONE),
        "{:?}\n{text}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_harness_runs_views_keep_their_settings_in_the_runs_folder() {
    real_views(true);
}

#[test]
fn a_normal_starts_views_keep_their_settings_on_the_device() {
    real_views(false);
}
