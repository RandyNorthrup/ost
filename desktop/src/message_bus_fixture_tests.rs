// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What OST follows on the system's bus, on a private bus each test starts
//! for itself, with stand-ins for logind and NetworkManager; the test
//! restarts the bus, which cuts every connection to it. Ignored unless
//! built for the Coverage workflow (`--cfg ost_coverage`, which installs
//! dbus-daemon); elsewhere, run with `--include-ignored`.

use super::*;
use std::path::PathBuf;
use std::process::{Child, Command};
use tokio::sync::mpsc;

const LOGIND: &str = "/org/freedesktop/login1";
const SESSION: &str = "/org/freedesktop/login1/session/_31";

/// A private bus; it stops when it's dropped.
pub(crate) struct Bus {
    dir: PathBuf,
    daemon: Child,
}

impl Bus {
    pub(crate) async fn start() -> Bus {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ost-message-bus-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        Self::start_in(dir).await
    }

    /// In the folder `dir`, as `bus` (see `test_support::own_session`).
    pub(crate) async fn start_in(dir: PathBuf) -> Bus {
        let bus = Bus {
            daemon: Self::daemon(&dir),
            dir,
        };
        bus.up().await;
        bus
    }

    fn daemon(dir: &std::path::Path) -> Child {
        let root = std::env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        Command::new("dbus-daemon")
            .arg(format!(
                "--config-file={}",
                root.join("../tools/coverage/private-bus.conf").display()
            ))
            .arg(format!("--address={}", Self::address(dir)))
            .args(["--nofork", "--nopidfile"])
            .spawn()
            .expect("dbus-daemon (the Coverage job installs it)")
    }

    /// Until it listens.
    async fn up(&self) {
        for _ in 0..200 {
            if teams_cli::test_support::bus_listens(&self.dir.join("bus")) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the bus didn't come up");
    }

    fn address(dir: &std::path::Path) -> String {
        format!("unix:path={}", dir.join("bus").display())
    }

    /// The bus goes away, and every connection to it with it.
    pub(crate) fn stop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
        let _ = std::fs::remove_file(self.dir.join("bus"));
    }

    pub(crate) async fn start_again(&mut self) {
        self.daemon = Self::daemon(&self.dir);
        self.up().await;
    }

    /// OST's connections to it.
    pub(crate) fn connect(&self) -> Connect {
        let address = Self::address(&self.dir);
        Box::new(move || Box::pin(zbus::connection::Builder::address(address.as_str()).build()))
    }

    /// logind with one session, locked or not.
    async fn logind(&self, locked: bool) -> zbus::Connection {
        zbus::connection::Builder::address(Self::address(&self.dir).as_str())
            .serve_at(LOGIND, Manager)
            .serve_at("/org/freedesktop/login1/session/auto", Session { locked })
            .serve_at(SESSION, Session { locked })
            .name("org.freedesktop.login1")
            .build()
            .await
            .expect("the stand-in logind")
    }

    /// NetworkManager in `state`, with no primary connection.
    pub(crate) async fn network_manager(&self, state: u32) -> zbus::Connection {
        zbus::connection::Builder::address(Self::address(&self.dir).as_str())
            .serve_at("/org/freedesktop/NetworkManager", NetworkManager { state })
            .name("org.freedesktop.NetworkManager")
            .build()
            .await
            .expect("the stand-in NetworkManager")
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Manager;

#[zbus::interface(name = "org.freedesktop.login1.Manager")]
impl Manager {
    fn get_session(&self, id: &str) -> zbus::OwnedObjectPath {
        assert_eq!(id, "1");
        zbus::OwnedObjectPath::try_from(SESSION).unwrap()
    }
}

struct Session {
    locked: bool,
}

#[zbus::interface(name = "org.freedesktop.login1.Session")]
impl Session {
    #[zbus(property)]
    fn locked_hint(&self) -> bool {
        self.locked
    }
    #[zbus(property)]
    fn id(&self) -> String {
        "1".into()
    }
}

struct NetworkManager {
    state: u32,
}

#[zbus::interface(name = "org.freedesktop.NetworkManager")]
impl NetworkManager {
    #[zbus(property)]
    fn state(&self) -> u32 {
        self.state
    }
    #[zbus(property)]
    fn primary_connection(&self) -> zbus::OwnedObjectPath {
        zbus::OwnedObjectPath::try_from("/").unwrap()
    }
}

/// What was reported, up to the first `want` (a state may be reported
/// twice); in 40 s: OST's pauses while the bus is away are part of it.
async fn until(what: &str, seen: &mut mpsc::UnboundedReceiver<bool>, want: bool) {
    let found = async { while seen.recv().await.expect("still followed") != want {} };
    tokio::time::timeout(Duration::from_secs(40), found)
        .await
        .unwrap_or_else(|_| panic!("{what}: {want} not reported"));
}

async fn signal(logind: &zbus::Connection, member: &str) {
    logind
        .emit_signal(
            None::<()>,
            SESSION,
            "org.freedesktop.login1.Session",
            member,
            &(),
        )
        .await
        .expect(member);
}

/// "Turn off my camera and mic when my screen locks" after the system's bus
/// was restarted: the screen locked while OST had no connection is reported
/// as soon as it has one, and so is each change after that.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon (the Coverage job's fixtures)"
)]
async fn the_lock_is_followed_again_after_the_bus_was_restarted() {
    let mut bus = Bus::start().await;
    let logind = bus.logind(false).await;
    let (tx, mut seen) = mpsc::unbounded_channel();
    let lock = crate::lock_watch::ScreenLock(move |locked| {
        let _ = tx.send(locked);
    });
    let task = tokio::spawn(keep(bus.connect(), lock));
    until("at the start", &mut seen, false).await;
    signal(&logind, "Lock").await;
    until("locked", &mut seen, true).await;
    signal(&logind, "Unlock").await;
    until("unlocked", &mut seen, false).await;

    bus.stop();
    bus.start_again().await;
    let logind = bus.logind(true).await;
    until("locked while there was no connection", &mut seen, true).await;
    signal(&logind, "Unlock").await;
    until("unlocked after the restart", &mut seen, false).await;
    let sleep = (true,);
    let manager = "org.freedesktop.login1.Manager";
    logind
        .emit_signal(None::<()>, LOGIND, manager, "PrepareForSleep", &sleep)
        .await
        .unwrap();
    until("asleep after the restart", &mut seen, true).await;
    task.abort();
}

/// Teams' offline banner after the system's bus was restarted.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon (the Coverage job's fixtures)"
)]
async fn the_network_is_followed_again_after_the_bus_was_restarted() {
    let mut bus = Bus::start().await;
    let _nm = bus.network_manager(70).await;
    let (tx, mut seen) = mpsc::unbounded_channel();
    let net = crate::net_state::Net(move |offline| {
        let _ = tx.send(offline);
    });
    let task = tokio::spawn(keep(bus.connect(), net));
    until("at the start", &mut seen, false).await;
    bus.stop();
    bus.start_again().await;
    let _nm = bus.network_manager(20).await;
    until("offline after the restart", &mut seen, true).await;
    task.abort();
}
