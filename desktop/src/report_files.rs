// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a problem report made on this device before it was sent
//! (FeedbackWindow.qml, TASK-1259): its folder and the pictures it saved
//! there itself. Taken off the report they go, and with a report never
//! sent they all go. Files attached from elsewhere are never in here, so
//! never deleted. A sent report's files stay for the reporter to attach on
//! GitHub, until sign-out.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use teams_cli::private_fs;

/// A report not sent yet: its folder and the files it made in it.
struct Report {
    dir: PathBuf,
    made: Vec<PathBuf>,
}

static UNSENT: Mutex<Vec<Report>> = Mutex::new(Vec::new());

fn unsent() -> MutexGuard<'static, Vec<Report>> {
    UNSENT.lock().unwrap_or_else(|e| e.into_inner())
}

/// A report's folder was made.
pub(crate) fn began(dir: &Path) {
    let mut all = unsent();
    if !all.iter().any(|r| r.dir == dir) {
        all.push(Report {
            dir: dir.to_path_buf(),
            made: Vec::new(),
        });
    }
}

/// The report whose folder `path` is in made that file itself.
pub(crate) fn made(path: &Path) {
    if let Some(r) = unsent()
        .iter_mut()
        .find(|r| path.parent() == Some(r.dir.as_path()))
    {
        r.made.push(path.to_path_buf());
    }
}

/// `path` was taken off its report: deleted when the report made it.
/// Whether it was.
pub(crate) fn taken_off(path: &Path) -> bool {
    let mut all = unsent();
    let Some(r) = all.iter_mut().find(|r| r.made.iter().any(|m| m == path)) else {
        return false;
    };
    r.made.retain(|m| m != path);
    private_fs::remove_file_inside(&r.dir, path)
}

/// The report in `dir` was sent: its files stay.
pub(crate) fn sent(dir: &Path) {
    unsent().retain(|r| r.dir != dir);
}

/// The report in `dir` was closed: never sent, the files it made go.
pub(crate) fn closed(dir: &Path) {
    let report = {
        let mut all = unsent();
        all.iter().position(|r| r.dir == dir).map(|i| all.remove(i))
    };
    if let Some(r) = report {
        discard(&r);
    }
}

/// At quit: the same for a report still open.
pub(crate) fn at_quit() {
    let gone = std::mem::take(&mut *unsent());
    gone.iter().for_each(discard);
}

/// (The folder only once it's empty: a file somebody put there stays, and
/// the folder with it.)
fn discard(r: &Report) {
    for f in &r.made {
        private_fs::remove_file_inside(&r.dir, f);
    }
    match std::fs::remove_dir(&r.dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            tracing::warn!("a report not sent: its folder stays: {e}");
        }
        _ => {}
    }
}
