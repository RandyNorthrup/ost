// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A profile's running desktop: the socket it listens on (one OST per
//! profile), and whether one runs before `teams-cli` changes what it uses.

use std::path::{Path, PathBuf};

use crate::private_fs::{FileLock, TryLock};

/// Where a profile's instance socket lives (the desktop listens on it), ""
/// for the default profile. Inside Flatpak, in the app's own runtime
/// folder, the one every instance of the app shares.
pub fn socket_for(profile: &str) -> Option<PathBuf> {
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    socket_in(&runtime, std::env::var_os("FLATPAK_ID"), profile)
}

/// [`socket_for`] in runtime folder `runtime`: only when that is
/// a real folder of this user's that no one else can enter (0700, as XDG
/// requires), so nobody else can put a socket of theirs where another
/// launch hands its links, or reach this one.
fn socket_in(
    runtime: &Path,
    flatpak_id: Option<std::ffi::OsString>,
    profile: &str,
) -> Option<PathBuf> {
    if !crate::private_files::users_own_dir(runtime) {
        static WARNED: std::sync::Once = std::sync::Once::new();
        WARNED.call_once(|| {
            tracing::warn!(
                "the runtime folder isn't this user's own or others can write to it: no single-instance socket"
            )
        });
        return None;
    }
    let mut dir = runtime.to_path_buf();
    if let Some(id) = flatpak_id.filter(|i| !i.is_empty()) {
        dir = dir.join("app").join(id);
    }
    Some(if profile.is_empty() {
        dir.join("ost-desktop.sock")
    } else {
        dir.join(format!("ost-desktop-{profile}.sock"))
    })
}

/// Whether a profile's desktop runs ([`claim`]).
pub enum Claim {
    /// It runs, or is starting or leaving.
    Running,
    /// None does; none starts here either while the lock (when the runtime
    /// folder has one) is held.
    Free(Option<FileLock>),
}

/// `profile`'s ("" for the first account's) desktop, before something it
/// uses is changed under it: [`Claim::Running`] when its socket answers or
/// it holds the instance lock.
pub fn claim(profile: &str) -> Claim {
    socket_for(profile).map_or(Claim::Free(None), |s| claim_at(&s))
}

fn claim_at(socket: &Path) -> Claim {
    if std::os::unix::net::UnixStream::connect(socket).is_ok() {
        return Claim::Running;
    }
    match FileLock::try_exclusive(socket) {
        TryLock::Locked(l) => Claim::Free(Some(l)),
        TryLock::Busy => Claim::Running,
        TryLock::Unavailable => Claim::Free(None),
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// The socket goes only in a runtime folder that is the user's own and
    /// not writable by others: not a shared folder, a link or a file.
    #[test]
    fn the_socket_needs_the_users_own_runtime_folder() {
        let base = std::env::temp_dir().join(format!("ost-instance-socket-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let run = base.join("run");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            socket_in(&run, None, ""),
            Some(run.join("ost-desktop.sock"))
        );
        assert_eq!(
            socket_in(&run, Some("io.github.ost".into()), "test2"),
            Some(run.join("app/io.github.ost/ost-desktop-test2.sock"))
        );
        for mode in [0o777, 0o775, 0o757, 0o1777, 0o755, 0o750, 0o710, 0o701] {
            std::fs::set_permissions(&run, std::fs::Permissions::from_mode(mode)).unwrap();
            assert_eq!(socket_in(&run, None, ""), None, "{mode:o}");
        }
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o700)).unwrap();
        let link = base.join("link");
        std::os::unix::fs::symlink(&run, &link).unwrap();
        assert_eq!(socket_in(&link, None, ""), None);
        let file = base.join("file");
        std::fs::write(&file, "").unwrap();
        assert_eq!(socket_in(&file, None, ""), None);
        assert_eq!(socket_in(&base.join("missing"), None, ""), None);
        assert_eq!(socket_in(Path::new(""), None, ""), None);
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// A running desktop is found by its socket or its lock; with neither,
    /// the claim holds the lock, so none starts here until it's dropped.
    #[test]
    fn a_claim_finds_a_running_desktop_and_keeps_others_out() {
        let dir = std::env::temp_dir().join(format!("ost-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let socket = dir.join("ost-desktop-test2.sock");
        // One listens there.
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        assert!(matches!(claim_at(&socket), Claim::Running));
        drop(listener);
        // Its socket is left behind (a crash): nobody runs.
        let Claim::Free(Some(lock)) = claim_at(&socket) else {
            panic!("a left-behind socket isn't a running OST");
        };
        // The lock is held: one is starting or leaving, or logs out.
        assert!(matches!(claim_at(&socket), Claim::Running));
        drop(lock);
        assert!(matches!(claim_at(&socket), Claim::Free(Some(_))));
        // Another profile's is its own.
        let other = dir.join("ost-desktop.sock");
        let _held = claim_at(&socket);
        assert!(matches!(claim_at(&other), Claim::Free(Some(_))));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
