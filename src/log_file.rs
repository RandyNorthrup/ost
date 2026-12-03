//! OST desktop's log file, kept to a size limit while the app runs.
//!
//! The file is owner-only (0600). Once it reaches its limit, it moves to
//! the "previous" log (replacing an older one) and a fresh file starts, at
//! an event's boundary: the log never holds more than about twice the
//! limit however long the session runs.

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

/// A log file that rotates at `limit` bytes.
pub struct RotatingLog {
    path: PathBuf,
    previous: PathBuf,
    limit: u64,
    file: Option<File>,
    len: u64,
}

fn open_owner_only(path: &std::path::Path, append: bool) -> std::io::Result<File> {
    let mut open = std::fs::OpenOptions::new();
    open.create(true).write(true);
    if append {
        open.append(true);
    } else {
        open.truncate(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        open.mode(0o600);
        let f = open.open(path)?;
        // An older log may have been made with the umask's mode.
        f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        Ok(f)
    }
    #[cfg(not(unix))]
    open.open(path)
}

impl RotatingLog {
    /// Open the log at `path`. `keep` (extended diagnostics) continues
    /// the earlier sessions' log, moving it to `previous` first when it is
    /// already past `limit`; otherwise the log starts empty and an older
    /// previous log is removed.
    pub fn open(path: PathBuf, previous: PathBuf, limit: u64, keep: bool) -> std::io::Result<Self> {
        if keep {
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > limit) {
                let _ = std::fs::rename(&path, &previous);
            }
        } else {
            let _ = std::fs::remove_file(&previous);
        }
        let file = open_owner_only(&path, keep)?;
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(Self {
            path,
            previous,
            limit,
            file: Some(file),
            len,
        })
    }

    /// Move the full log to `previous` and start a fresh one.
    fn rotate(&mut self) -> std::io::Result<()> {
        if let Some(mut f) = self.file.take() {
            let _ = f.flush();
        }
        std::fs::rename(&self.path, &self.previous)?;
        self.file = Some(open_owner_only(&self.path, false)?);
        self.len = 0;
        Ok(())
    }
}

impl Write for RotatingLog {
    /// One whole event (the redacting writer hands each over in one
    /// piece), so a rotation never splits an event.
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.len > 0 && self.len + b.len() as u64 > self.limit {
            // A failed rotation keeps writing where it can.
            if let Err(e) = self.rotate()
                && self.file.is_none()
            {
                return Err(e);
            }
        }
        let f = self
            .file
            .as_mut()
            .ok_or_else(|| std::io::Error::other("log closed"))?;
        f.write_all(b)?;
        self.len += b.len() as u64;
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.as_mut().map_or(Ok(()), |f| f.flush())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ost-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_log_rotates_at_its_limit_during_the_session() {
        let d = dir("rotate");
        let (path, prev) = (d.join("ost.log"), d.join("ost.previous.log"));
        let mut log = RotatingLog::open(path.clone(), prev.clone(), 100, true).unwrap();
        for i in 0..10 {
            log.write_all(format!("event {i:02} {}\n", "x".repeat(20)).as_bytes())
                .unwrap();
        }
        log.flush().unwrap();
        let now = std::fs::read_to_string(&path).unwrap();
        let before = std::fs::read_to_string(&prev).unwrap();
        assert!(
            now.len() <= 100 && before.len() <= 100,
            "{now:?} {before:?}"
        );
        // Whole events on each side, the newest in the current file.
        assert!(now.ends_with(&format!("event 09 {}\n", "x".repeat(20))));
        assert!(
            now.lines()
                .chain(before.lines())
                .all(|l| l.starts_with("event "))
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_session_starts_fresh_or_continues_the_kept_log() {
        let d = dir("start");
        let (path, prev) = (d.join("ost.log"), d.join("ost.previous.log"));
        std::fs::write(&path, "old session\n").unwrap();
        std::fs::write(&prev, "older\n").unwrap();
        // Extended diagnostics: continue it (under the limit).
        drop(RotatingLog::open(path.clone(), prev.clone(), 1000, true).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old session\n");
        // Past the limit, it moves aside first.
        drop(RotatingLog::open(path.clone(), prev.clone(), 4, true).unwrap());
        assert_eq!(std::fs::read_to_string(&prev).unwrap(), "old session\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        // Otherwise a fresh log, and no previous one.
        std::fs::write(&path, "x\n").unwrap();
        drop(RotatingLog::open(path.clone(), prev.clone(), 1000, false).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        assert!(!prev.exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
