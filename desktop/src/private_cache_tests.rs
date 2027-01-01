// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST's own folders and cache files are the user's alone (TASK-0995): the
//! folders 0700 at every start, whatever they were; each file 0600.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

/// main's first step in a process of its own (it reads the environment):
/// this test again, with a home that holds an earlier version's folders,
/// open to others.
#[test]
fn every_start_makes_osts_folders_owner_only() {
    const START: &str = "OST_TEST_PRIVATE_START";
    if std::env::var_os(START).is_some() {
        super::prepare_private_folders();
        return;
    }
    let me = std::thread::current().name().unwrap().to_string();
    let home = std::env::temp_dir().join(format!("ost-start-{}", uuid::Uuid::new_v4().simple()));
    let start = |vars: &[(&str, &Path)]| {
        let mut c = std::process::Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", &me]).env(START, "1").env("HOME", &home);
        for v in ["CACHE", "CONFIG", "DATA", "STATE"] {
            c.env_remove(format!("XDG_{v}_HOME"));
        }
        for (k, v) in vars {
            c.env(k, v);
        }
        let out = c.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success() && text.contains("1 passed"), "{text}");
    };
    let ours = [
        ".cache/OST",
        ".config/OST",
        ".cache/ost",
        ".config/ost",
        ".local/share/ost",
        ".local/state/ost",
    ];
    let open = |p: &Path| std::fs::set_permissions(p, PermissionsExt::from_mode(0o755)).unwrap();
    for d in ours {
        std::fs::create_dir_all(home.join(d)).unwrap();
        open(&home.join(d));
    }
    open(&home.join(".cache"));
    // The first start, and one after something opened them again.
    for _ in 0..2 {
        start(&[]);
        for d in ours {
            assert_eq!(mode(&home.join(d)), 0o700, "{d}");
        }
        assert_eq!(mode(&home.join(".cache")), 0o755, "not OST's to close");
        for d in ours {
            open(&home.join(d));
        }
    }
    // Nothing there yet, in folders named by the environment.
    let x = home.join("x");
    start(&[("XDG_CACHE_HOME", &x), ("XDG_CONFIG_HOME", &x)]);
    for d in ["OST", "ost"] {
        assert_eq!(mode(&x.join(d)), 0o700, "{d}");
    }
    std::fs::remove_dir_all(&home).unwrap();
}

/// Every file OST writes goes through private_fs (0600) or is in this list
/// with why it isn't: a new `fs::write` or `File::create`, whose file takes
/// the umask's rights, fails here.
#[test]
fn a_file_with_the_umasks_rights_is_listed() {
    let mut listed = [
        // The desktop's own files, read by it: the menu's icon, the
        // autostart entry.
        ("launcher_badge.rs", "register_desktop_entry"),
        ("backend.rs", "set_autostart"),
        // OST's version, in the 0700 folder Collect Support Files makes on
        // the Desktop.
        ("backend.rs", "collect_support_files_now"),
        // An empty mark for the next start.
        ("backend_qobject.rs", "dismiss_personal_refused"),
        ("backend_qobject.rs", "sign_out"),
        // 0600 as they're opened; this way only without such rights
        // (not(unix)).
        ("backend.rs", "cached_image"),
        ("backend.rs", "public_image_file"),
        // Test runs' and developers' own.
        ("backend_qobject.rs", "save_video_frame"),
        ("backend_identity_mask_walk.rs", "stand_in"),
        ("net_guard_test.rs", "start"),
        ("box_pictures_test.rs", "start"),
        ("audio.rs", "open_capture"),
    ]
    .map(|(f, n)| (f.to_string(), n.to_string()));
    listed.sort();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for dir in [root.join("src"), root.join("../src")] {
        unlisted_writes(&dir, &mut found);
    }
    found.sort();
    found.dedup();
    assert_eq!(found, listed);
}

fn unlisted_writes(dir: &Path, found: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            unlisted_writes(&path, found);
            continue;
        }
        if !name.ends_with(".rs") || name.ends_with("_tests.rs") || name == "test_support.rs" {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        let (mut in_fn, mut test) = (String::new(), None::<usize>);
        for line in src.lines() {
            let t = line.trim_start();
            let indent = line.len() - t.len();
            // (A #[cfg(test)] item: up to the brace that closes it, or the
            // `mod x;` that names a file.)
            if let Some(at) = test {
                if (indent == at && t.starts_with('}'))
                    || (indent == at && t.ends_with(';') && !t.starts_with('#'))
                {
                    test = None;
                }
                continue;
            }
            if t.starts_with("#[cfg(") && t.contains("test") && !t.contains("not(") {
                test = Some(indent);
                continue;
            }
            for p in [
                "fn ",
                "pub fn ",
                "pub(super) fn ",
                "pub(crate) fn ",
                "async fn ",
                "pub async fn ",
            ] {
                if let Some(rest) = t.strip_prefix(p) {
                    in_fn = rest.split(['(', '<']).next().unwrap_or("").to_string();
                }
            }
            if !t.starts_with("//") && (t.contains("fs::write(") || t.contains("File::create(")) {
                found.push((name.clone(), in_fn.clone()));
            }
        }
    }
}
