// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A problem report's own files until it's sent (report_files.rs,
//! TASK-1259), in the folder the window's report gets, in a home of the
//! test's own. The QObject's own steps run in the integration flow
//! tools/coverage/flows/chat_sent_files.

use super::*;
use crate::report_files;
use std::path::{Path, PathBuf};
use teams_cli::private_fs::test_home::TestHome;

/// The reports are the process's, and a quit ends them all: one of these
/// tests at a time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// A report's folder in `home`, as Capture screenshot or a paste makes it,
/// and a screenshot and a pasted picture in it.
fn report() -> (PathBuf, PathBuf, PathBuf) {
    let dir = new_feedback_dir().unwrap();
    report_files::began(&dir);
    let shot = crate::account_files::new_recorder_file(&dir, "Screenshot 2.png").unwrap();
    report_files::made(&shot);
    let pasted = crate::account_files::new_pasted_image_in(&dir).unwrap();
    report_files::made(&pasted);
    (dir, shot, pasted)
}

/// The user's own picture, named as the report's.
fn theirs(home: &TestHome, name: &str) -> PathBuf {
    let f = home.path().join(name);
    std::fs::write(&f, b"theirs").unwrap();
    f
}

fn names(dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    all.sort();
    all
}

#[test]
fn a_picture_the_report_made_goes_once_its_taken_off() {
    let _one = alone();
    let home = TestHome::new("report-taken-off");
    let (dir, shot, pasted) = report();
    assert!(report_files::taken_off(&shot));
    assert_eq!(names(&dir), ["Pasted image 2.png"]);
    assert!(report_files::taken_off(&pasted));
    assert!(names(&dir).is_empty());
    // (Gone already: not again.)
    assert!(!report_files::taken_off(&pasted));
    // Attached from elsewhere, though it's named as the report's own.
    let (_, shot, _) = report();
    for name in ["Screenshot 2.png", "Pasted image 2.png"] {
        let f = theirs(&home, name);
        assert!(!report_files::taken_off(&f), "{name}");
        assert_eq!(std::fs::read(&f).unwrap(), b"theirs", "{name}");
    }
    assert!(shot.exists());
}

#[test]
fn a_report_closed_unsent_leaves_nothing() {
    let _one = alone();
    let home = TestHome::new("report-closed");
    let attached = theirs(&home, "Screenshot 2.png");
    let (dir, shot, _) = report();
    assert!(report_files::taken_off(&shot));
    report_files::closed(&dir);
    assert!(!dir.exists(), "{:?}", names(&dir));
    assert!(attached.exists());
    // A file somebody put into the folder isn't the report's: it stays,
    // and so does the folder, without what the report made.
    let (dir, ..) = report();
    std::fs::write(dir.join("notes.txt"), b"theirs").unwrap();
    report_files::closed(&dir);
    assert_eq!(names(&dir), ["notes.txt"]);
    // A folder that isn't an open report's is never touched.
    report_files::closed(&dir);
    report_files::closed(home.path());
    assert!(attached.exists());
}

#[test]
fn a_sent_reports_files_stay_for_the_reporter() {
    let _one = alone();
    let _home = TestHome::new("report-sent");
    let (dir, shot, pasted) = report();
    report_files::sent(&dir);
    report_files::closed(&dir);
    report_files::at_quit();
    assert!(!report_files::taken_off(&shot));
    assert!(shot.exists() && pasted.exists());
}

#[test]
fn a_report_open_at_quit_leaves_nothing() {
    let _one = alone();
    let _home = TestHome::new("report-quit");
    let (dir, ..) = report();
    report_files::at_quit();
    assert!(!dir.exists(), "{:?}", names(&dir));
}
