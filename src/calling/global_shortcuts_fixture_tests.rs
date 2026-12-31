// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The global call keys against a stand-in desktop portal: the device
//! fixtures' mock portal (tools/coverage/mock_portal.py), its GlobalShortcuts
//! interface, on a private session bus each test starts for itself, so no
//! test shares its portal (one of them restarts it). The mock refuses a
//! connection that hasn't named OST first. Its control interface sets how the
//! next bind is answered and presses a key (Activated, as the desktop sends
//! it). Ignored unless built for the Coverage workflow (`--cfg ost_coverage`,
//! which installs dbus-daemon and Python's D-Bus and GLib bindings);
//! elsewhere, run with `--include-ignored`.
//!
//! What these prove is the path from the desktop's Activated to
//! `activated(id)`, for each of Teams' keys. What OST does with each id
//! (answer, decline, the sharing toolbar, the meeting toast) is
//! tst_call_keys.qml's.

use super::*;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PATH: &str = "/org/freedesktop/portal/desktop";
const CONTROL: &str = "io.github.RandyNorthrup.ost.MockPortal";

/// A private session bus with the mock portal on it; both stop when it's
/// dropped.
pub(crate) struct Bus {
    dir: PathBuf,
    daemon: Child,
    portal: Option<Child>,
    pub(crate) address: String,
}

impl Bus {
    pub(crate) async fn start() -> Bus {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ost-shortcuts-bus-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let mut bus = Self::start_in(dir).await;
        bus.start_portal().await;
        bus
    }

    /// The bus alone, in the folder `dir`, as `bus` (see `test_support::own_session`).
    pub(crate) async fn start_in(dir: PathBuf) -> Bus {
        let address = format!("unix:path={}", dir.join("bus").display());
        Bus {
            daemon: Self::daemon(&dir, &address).await,
            dir,
            portal: None,
            address,
        }
    }

    /// The message bus itself, listening at `address` in `dir`.
    async fn daemon(dir: &std::path::Path, address: &str) -> Child {
        // The fixtures' private bus configuration: no service directories,
        // so the machine's own portal (a real desktop's) is never started
        // on it while the mock is away.
        let daemon = Command::new("dbus-daemon")
            .arg(format!(
                "--config-file={}",
                tree().join("tools/coverage/private-bus.conf").display()
            ))
            .arg(format!("--address={address}"))
            .args(["--nofork", "--nopidfile"])
            .spawn()
            .expect("dbus-daemon (the Coverage job installs it)");
        let socket = dir.join("bus");
        wait_until("the bus", || crate::test_support::bus_listens(&socket)).await;
        daemon
    }

    /// The message bus ends, and everything on it with it.
    pub(crate) async fn stop(&mut self) {
        self.stop_portal().await;
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
        let _ = std::fs::remove_file(self.dir.join("bus"));
    }

    /// A new message bus after [`Self::stop`], at the same address. No
    /// portal is on it yet.
    pub(crate) async fn start_again(&mut self) {
        self.daemon = Self::daemon(&self.dir, &self.address).await;
    }

    /// OST's connection for the portal, on this bus.
    pub(in crate::calling) fn portal_bus(&self) -> PortalBus {
        let address = self.address.clone();
        PortalBus::new(Box::new(move || {
            let made = zbus::connection::Builder::address(address.as_str()).build();
            Box::pin(made)
        }))
    }

    /// The mock portal.
    fn mock() -> PathBuf {
        tree().join("tools/coverage/mock_portal.py")
    }

    pub(crate) async fn start_portal(&mut self) {
        let portal = Command::new("python3")
            .arg("-I")
            .arg(Self::mock())
            .env("DBUS_SESSION_BUS_ADDRESS", &self.address)
            .env("XDG_RUNTIME_DIR", &self.dir)
            .env("OST_MOCK_PORTAL_REQUIRE_REGISTRATION", "1")
            .spawn()
            .expect("python3 with the D-Bus and GLib bindings");
        self.portal = Some(portal);
        let c = self.connect().await;
        let bus = zbus::fdo::DBusProxy::new(&c).await.expect("the bus");
        let name = zbus::names::BusName::try_from(PORTAL_NAME).unwrap();
        for _ in 0..200 {
            if bus.name_has_owner(name.clone()).await.unwrap_or(false) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the mock portal didn't come up");
    }

    /// The portal goes away (as when the desktop session restarts it).
    pub(crate) async fn stop_portal(&mut self) {
        if let Some(mut p) = self.portal.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }

    pub(crate) async fn connect(&self) -> zbus::Connection {
        zbus::connection::Builder::address(self.address.as_str())
            .build()
            .await
            .expect("a connection to the private bus")
    }

    /// The mock's control interface: how the next binds are answered (0
    /// bound, 1 cancelled by the person, 2 refused) and the keys the person
    /// picked instead of the preferred ones.
    async fn set_bind_answer(&self, response: u32, picked: &[(&str, &str)]) {
        let picked: std::collections::HashMap<&str, &str> = picked.iter().copied().collect();
        self.connect()
            .await
            .call_method(
                Some(PORTAL_NAME),
                PATH,
                Some(CONTROL),
                "SetBindAnswer",
                &(response, picked),
            )
            .await
            .expect("SetBindAnswer");
    }

    /// The next bind that binds `id` also reports it pressed, while it's
    /// being answered: before the bind's Response (TASK-0620).
    async fn press_during_bind(&self, id: &str) {
        self.connect()
            .await
            .call_method(
                Some(PORTAL_NAME),
                PATH,
                Some(CONTROL),
                "SetActivateOnBind",
                &(id,),
            )
            .await
            .expect("SetActivateOnBind");
    }

    /// The desktop reports `id` pressed; how many sessions it went to.
    async fn press(&self, id: &str) -> u32 {
        self.connect()
            .await
            .call_method(Some(PORTAL_NAME), PATH, Some(CONTROL), "Activate", &(id,))
            .await
            .expect("Activate")
            .body()
            .deserialize()
            .expect("Activate's count")
    }
}

/// The mock's "no answer" (NEVER): the person leaves the desktop's dialog
/// open, or its settings never say they opened.
const NEVER: u32 = 99;

/// The rest of the mock's control interface (TASK-1100).
impl Bus {
    /// Calls the control interface's `method`.
    async fn control<B>(&self, method: &str, body: &B) -> zbus::Message
    where
        B: serde::Serialize + zbus::wire::Type,
    {
        self.connect()
            .await
            .call_method(Some(PORTAL_NAME), PATH, Some(CONTROL), method, body)
            .await
            .unwrap_or_else(|e| panic!("{method}: {e}"))
    }

    /// The desktop's GlobalShortcuts version.
    async fn set_version(&self, version: u32) {
        self.control("SetVersion", &(version,)).await;
    }

    /// What ConfigureShortcuts does: answers (0; the person then assigns
    /// `picked` in the settings it opened), fails (2) or NEVER answers.
    async fn set_configure_answer(&self, answer: u32, picked: &[(&str, &str)]) {
        let picked: std::collections::HashMap<&str, &str> = picked.iter().copied().collect();
        self.control("SetConfigureAnswer", &(answer, picked)).await;
    }

    /// How often the desktop's settings for the keys were asked for.
    async fn configured(&self) -> u32 {
        let count = self.control("Configured", &()).await;
        count.body().deserialize().expect("Configured's count")
    }

    /// How many sessions are open.
    async fn sessions(&self) -> usize {
        let sessions = self.control("Sessions", &()).await;
        let sessions: Vec<(String, Vec<String>)> =
            sessions.body().deserialize().expect("Sessions' list");
        sessions.len()
    }

    /// The person changes keys in the desktop's settings ("" takes one
    /// away): ShortcutsChanged, to the sessions it returns the count of.
    async fn assign_outside(&self, triggers: &[(&str, &str)]) -> u32 {
        let triggers: std::collections::HashMap<&str, &str> = triggers.iter().copied().collect();
        self.control("ChangeTriggers", &(triggers,))
            .await
            .body()
            .deserialize()
            .expect("ChangeTriggers' count")
    }
}

/// Every call key's id with no key: what a desktop answers when nobody
/// assigned any.
fn unassigned() -> Vec<(&'static str, &'static str)> {
    CALL_KEYS.iter().map(|k| (k.id, "")).collect()
}

impl Drop for Bus {
    fn drop(&mut self) {
        if let Some(p) = self.portal.as_mut() {
            let _ = p.kill();
            let _ = p.wait();
        }
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn wait_until(what: &str, ready: impl Fn() -> bool) {
    for _ in 0..200 {
        if ready() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{what} didn't come up");
}

/// A bus that has made its socket but doesn't listen on it yet isn't up: a
/// connection to it is still refused (TASK-1421).
#[test]
fn a_bus_is_up_once_it_listens_not_once_its_socket_is_there() {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    let dir = std::env::temp_dir().join(format!("ost-late-bus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let socket = dir.join("bus");
    assert!(!crate::test_support::bus_listens(&socket), "nothing there");

    // SAFETY: a new descriptor, owned here alone.
    let late = unsafe {
        let fd = libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0);
        assert!(fd >= 0);
        OwnedFd::from_raw_fd(fd)
    };
    // SAFETY: all zeros is an empty sockaddr_un.
    let mut at: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    at.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let path = socket.as_os_str().as_bytes();
    assert!(path.len() < at.sun_path.len(), "{socket:?} is too long");
    for (to, from) in at.sun_path.iter_mut().zip(path) {
        *to = *from as libc::c_char;
    }
    let len = std::mem::size_of_val(&at) as libc::socklen_t;
    // SAFETY: `at` is a whole sockaddr_un that ends in a zero, `len` its size.
    let bound = unsafe { libc::bind(late.as_raw_fd(), std::ptr::from_ref(&at).cast(), len) };
    assert_eq!(bound, 0, "{}", std::io::Error::last_os_error());
    assert!(socket.exists());
    assert!(!crate::test_support::bus_listens(&socket), "only bound");

    // SAFETY: listen on this test's own socket.
    assert_eq!(unsafe { libc::listen(late.as_raw_fd(), 1) }, 0);
    assert!(crate::test_support::bus_listens(&socket), "listening");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The tree the tests run from (cargo sets CARGO_MANIFEST_DIR when it runs
/// them; a test executable copied to another box is run with it set to a
/// checkout), else the one built.
fn tree() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

/// What `serve` reported: each bound list, each activation, each loss.
#[derive(Default)]
struct Heard {
    bound: Vec<Vec<String>>,
    activated: Vec<String>,
    lost: usize,
    /// When each bind and each loss was reported.
    bound_at: Vec<std::time::Instant>,
    /// For each activation, how many binds had been reported before it.
    binds_before: Vec<usize>,
    lost_at: Vec<std::time::Instant>,
}

/// The tests' pace of binding again: as serve's, shorter.
const TEST_PACE: Pace = Pace {
    first: Duration::from_millis(200),
    most: Duration::from_millis(1600),
    assign: Duration::from_secs(10),
};

/// `serve_on` on its own connection to `bus`, in the background, with what
/// it reports in `heard`.
async fn serve_in_background(
    bus: &Bus,
    back: Duration,
) -> (Arc<Mutex<Heard>>, tokio::task::JoinHandle<Result<()>>) {
    let heard = Arc::new(Mutex::new(Heard::default()));
    let portal = bus.portal_bus();
    let h = heard.clone();
    let task = tokio::spawn(async move {
        // (Nobody presses Assign: run_in_background's tests do.)
        let (_, mut assign) = tokio::sync::mpsc::unbounded_channel();
        let report = move |r: Report| {
            let mut h = h.lock().unwrap();
            match r {
                Report::Assigned(keys) => {
                    h.bound.push(keys.into_iter().map(|(id, _)| id).collect());
                    h.bound_at.push(std::time::Instant::now());
                }
                Report::Activated(id) => {
                    h.activated.push(id);
                    let n = h.bound.len();
                    h.binds_before.push(n);
                }
                Report::Lost => {
                    h.lost += 1;
                    h.lost_at.push(std::time::Instant::now());
                }
                Report::Asking { .. } | Report::Configured(_) => {}
            }
        };
        serve_on(&portal, back, TEST_PACE, &mut assign, false, &report).await
    });
    (heard, task)
}

async fn eventually(what: &str, heard: &Arc<Mutex<Heard>>, check: impl Fn(&Heard) -> bool) {
    for _ in 0..200 {
        if check(&heard.lock().unwrap()) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let h = heard.lock().unwrap();
    panic!(
        "{what}: bound {:?}, activated {:?}, lost {}",
        h.bound, h.activated, h.lost
    );
}

fn all_ids() -> Vec<String> {
    let mut ids: Vec<String> = CALL_KEYS.iter().map(|k| k.id.to_string()).collect();
    ids.sort();
    ids
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn each_key_the_desktop_reports_reaches_ost_by_its_id() {
    let bus = Bus::start().await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the six keys bound", &heard, |h| h.bound.len() == 1).await;
    assert_eq!(sorted(heard.lock().unwrap().bound[0].clone()), all_ids());
    // Each of Teams' keys, as the desktop reports a press: to OST's one
    // session, then to OST as the key's id.
    for k in CALL_KEYS {
        assert_eq!(bus.press(k.id).await, 1, "{} went to one session", k.id);
    }
    eventually("each press", &heard, |h| {
        h.activated.len() == CALL_KEYS.len()
    })
    .await;
    let want: Vec<String> = CALL_KEYS.iter().map(|k| k.id.to_string()).collect();
    assert_eq!(heard.lock().unwrap().activated, want);
    // A key OST never asked for isn't bound, so nothing reaches it.
    assert_eq!(bus.press("mute").await, 0);
    assert_eq!(heard.lock().unwrap().lost, 0);
    task.abort();
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_bind_the_person_cancels_or_the_desktop_refuses_binds_nothing() {
    for (response, what) in [(1u32, "cancelled"), (2, "refused")] {
        let bus = Bus::start().await;
        bus.set_bind_answer(response, &[]).await;
        let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
        let result = tokio::time::timeout(Duration::from_secs(10), task)
            .await
            .unwrap_or_else(|_| panic!("serve ends when the bind is {what}"))
            .expect("serve's task");
        let e = result.expect_err(what);
        assert!(
            format!("{e:#}").contains("BindShortcuts refused"),
            "{what}: {e:#}"
        );
        {
            let h = heard.lock().unwrap();
            assert!(h.bound.is_empty(), "{what}: bound {:?}", h.bound);
            assert_eq!(h.lost, 0);
        }
        // Nothing reaches OST: no session bound a key.
        assert_eq!(bus.press("decline").await, 0, "{what}");
    }
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_key_the_person_changed_still_acts_by_its_id() {
    let bus = Bus::start().await;
    // The person gave Decline and the sharing toolbar other keys.
    bus.set_bind_answer(0, &[("decline", "CTRL+ALT+x"), ("sharing-toolbar", "F9")])
        .await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the keys bound", &heard, |h| h.bound.len() == 1).await;
    assert_eq!(sorted(heard.lock().unwrap().bound[0].clone()), all_ids());
    assert_eq!(bus.press("decline").await, 1);
    assert_eq!(bus.press("sharing-toolbar").await, 1);
    eventually("both presses", &heard, |h| h.activated.len() == 2).await;
    assert_eq!(
        heard.lock().unwrap().activated,
        ["decline", "sharing-toolbar"]
    );
    task.abort();
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_portal_that_goes_away_and_comes_back_gets_the_keys_again() {
    let mut bus = Bus::start().await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the keys bound", &heard, |h| h.bound.len() == 1).await;
    assert_eq!(bus.press("accept-audio").await, 1);
    eventually("the first press", &heard, |h| h.activated.len() == 1).await;

    // The desktop session restarts its portal: OST hears it's gone.
    bus.stop_portal().await;
    eventually("the loss", &heard, |h| h.lost == 1).await;
    // A new portal knows no session and no app: OST names itself to it
    // again (the mock refuses an unnamed connection) and binds anew.
    bus.start_portal().await;
    eventually("the keys bound again", &heard, |h| h.bound.len() == 2).await;
    assert_eq!(sorted(heard.lock().unwrap().bound[1].clone()), all_ids());
    assert_eq!(bus.press("accept-video").await, 1);
    eventually("a press on the new portal", &heard, |h| {
        h.activated.len() == 2
    })
    .await;
    assert_eq!(
        heard.lock().unwrap().activated,
        ["accept-audio", "accept-video"]
    );
    task.abort();
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn the_keys_are_bound_again_after_the_message_bus_was_restarted() {
    let mut bus = Bus::start().await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the keys bound", &heard, |h| h.bound.len() == 1).await;
    // The whole bus goes, the portal and OST's connection with it, and stays
    // away for longer than OST's first tries take.
    bus.stop().await;
    eventually("the loss", &heard, |h| h.lost == 1).await;
    tokio::time::sleep(TEST_PACE.first * 4).await;
    // A new bus, and only then a portal on it.
    bus.start_again().await;
    tokio::time::sleep(TEST_PACE.first).await;
    bus.start_portal().await;
    eventually("the keys bound again", &heard, |h| h.bound.len() == 2).await;
    assert_eq!(sorted(heard.lock().unwrap().bound[1].clone()), all_ids());
    assert_eq!(bus.press("decline").await, 1);
    eventually("a press on the new bus", &heard, |h| {
        h.activated == ["decline"]
    })
    .await;
    assert_eq!(heard.lock().unwrap().lost, 1);
    task.abort();
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_portal_that_doesnt_come_back_leaves_application_shortcuts() {
    let mut bus = Bus::start().await;
    let (heard, task) = serve_in_background(&bus, Duration::from_millis(500)).await;
    eventually("the keys bound", &heard, |h| h.bound.len() == 1).await;
    bus.stop_portal().await;
    // Gone, and not back in time: OST says so and stops (the keys stay
    // application shortcuts).
    let result = tokio::time::timeout(Duration::from_secs(20), task)
        .await
        .expect("serve ends when no portal comes back")
        .expect("serve's task");
    let e = result.expect_err("no portal");
    assert!(format!("{e:#}").contains("GlobalShortcuts"), "{e:#}");
    assert_eq!(heard.lock().unwrap().lost, 1);
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_portal_that_keeps_going_away_is_bound_again_ever_more_slowly() {
    let mut bus = Bus::start().await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the keys bound", &heard, |h| h.bound.len() == 1).await;
    // The portal goes away as soon as the keys are bound, and is back at
    // once, three times over: each bind waits longer than the one before
    // (TEST_PACE: 200 ms, then 400, then 800), never a tight loop.
    for round in 1..=3usize {
        bus.stop_portal().await;
        eventually("the loss", &heard, |h| h.lost == round).await;
        bus.start_portal().await;
        eventually("the keys bound again", &heard, |h| {
            h.bound.len() == round + 1
        })
        .await;
    }
    {
        let h = heard.lock().unwrap();
        let gaps: Vec<Duration> = (0..3).map(|i| h.bound_at[i + 1] - h.lost_at[i]).collect();
        for (i, want) in [200u64, 400, 800].into_iter().enumerate() {
            assert!(
                gaps[i] >= Duration::from_millis(want),
                "bind {} came {:?} after the loss, wanted at least {want} ms (all: {gaps:?})",
                i + 2,
                gaps[i]
            );
        }
    }
    // Still working at the end.
    assert_eq!(bus.press("decline").await, 1);
    eventually("the press", &heard, |h| h.activated == ["decline"]).await;
    task.abort();
}

// A key pressed while the keys are being bound (the mock sends Activated as
// it answers BindShortcuts, before the bind's Response goes out) reaches OST,
// after `bound` (TASK-0620). OST listens for activations before it binds;
// subscribed after the bind, as before, the press was lost every time: no
// wait in the mock or here decides it.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_key_pressed_while_the_keys_are_bound_still_reaches_ost() {
    let bus = Bus::start().await;
    bus.press_during_bind("accept-audio").await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the keys bound", &heard, |h| h.bound.len() == 1).await;
    eventually("the press made while binding", &heard, |h| {
        h.activated.len() == 1
    })
    .await;
    {
        let h = heard.lock().unwrap();
        assert_eq!(h.activated, ["accept-audio"]);
        // Handled after the keys were reported bound, not before.
        assert_eq!(h.binds_before, [1]);
    }
    // Later presses go on as before.
    assert_eq!(bus.press("decline").await, 1);
    eventually("a later press", &heard, |h| h.activated.len() == 2).await;
    assert_eq!(heard.lock().unwrap().activated, ["accept-audio", "decline"]);
    task.abort();
}

// KDE binds a key nobody assigned like any other, with an empty trigger
// (TASK-1100): it isn't active, so it doesn't count as bound.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_key_nobody_assigned_isnt_bound() {
    let bus = Bus::start().await;
    bus.set_bind_answer(0, &[("decline", ""), ("accept-audio", "")])
        .await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the bind's answer", &heard, |h| h.bound.len() == 1).await;
    assert_eq!(
        heard.lock().unwrap().bound[0],
        [
            "sharing-toolbar",
            "accept-video",
            "join-from-toast",
            "chat-from-toast"
        ],
        "only the keys somebody assigned are bound"
    );
    task.abort();
}

// The person assigns a key in the desktop's settings, and takes another
// away, while OST runs (in a call or not: nothing here depends on one).
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_key_assigned_or_taken_away_while_ost_runs_changes_whats_bound() {
    let bus = Bus::start().await;
    bus.set_bind_answer(0, &unassigned()).await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the bind's answer", &heard, |h| h.bound.len() == 1).await;
    assert_eq!(bus.press("decline").await, 0, "nobody can press it yet");
    assert_eq!(bus.assign_outside(&[("decline", "Ctrl+Shift+D")]).await, 1);
    eventually("the key assigned meanwhile", &heard, |h| {
        h.bound.len() == 2 && h.bound[1] == ["decline"]
    })
    .await;
    assert_eq!(bus.press("decline").await, 1);
    eventually("its press", &heard, |h| h.activated == ["decline"]).await;
    assert_eq!(bus.assign_outside(&[("decline", "")]).await, 1);
    eventually("the key taken away", &heard, |h| {
        h.bound.len() == 3 && h.bound[2].is_empty()
    })
    .await;
    task.abort();
}

/// What `run_on` showed and the presses it passed on.
#[derive(Default)]
struct Shown {
    states: Vec<CallKeysStatus>,
    activated: Vec<String>,
}

impl Shown {
    fn now(&self) -> &CallKeysStatus {
        self.states.last().expect("shown from the start")
    }

    /// The shortcuts list's JSON.
    fn json(&self) -> serde_json::Value {
        serde_json::to_value(self.now()).unwrap()
    }
}

/// `run_on` on its own connection to `bus`, in the background: what it
/// shows, and the Assign button.
async fn run_in_background(
    bus: &Bus,
    pace: Pace,
) -> (
    Arc<Mutex<Shown>>,
    tokio::sync::mpsc::UnboundedSender<()>,
    tokio::task::JoinHandle<()>,
) {
    let shown = Arc::new(Mutex::new(Shown::default()));
    let portal = bus.portal_bus();
    let (press, assign) = tokio::sync::mpsc::unbounded_channel();
    let (s, a) = (shown.clone(), shown.clone());
    let task = tokio::spawn(async move {
        run_on(
            portal,
            PORTAL_BACK,
            pace,
            CallKeysStatus::new("KDE"),
            assign,
            &move |status| s.lock().unwrap().states.push(status.clone()),
            &move |id| a.lock().unwrap().activated.push(id),
        )
        .await
    });
    (shown, press, task)
}

async fn shows(what: &str, shown: &Arc<Mutex<Shown>>, check: impl Fn(&CallKeysStatus) -> bool) {
    for _ in 0..200 {
        if shown.lock().unwrap().states.last().is_some_and(&check) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{what}: {:?}", shown.lock().unwrap().states);
}

/// Decline is pressed, and reaches OST.
async fn presses_decline(bus: &Bus, shown: &Arc<Mutex<Shown>>) {
    assert_eq!(bus.press("decline").await, 1);
    wait_until("the press", || !shown.lock().unwrap().activated.is_empty()).await;
    assert_eq!(shown.lock().unwrap().activated, ["decline"]);
}

// GNOME's portal leaves the trigger out for a key nobody assigned, where
// KDE's gives an empty one: the other keys are bound all the same.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_key_listed_without_any_trigger_isnt_bound_and_spoils_no_other() {
    let bus = Bus::start().await;
    bus.control("SetOmitEmpty", &(true,)).await;
    bus.set_bind_answer(0, &[("decline", "")]).await;
    let (heard, task) = serve_in_background(&bus, PORTAL_BACK).await;
    eventually("the bind's answer", &heard, |h| {
        h.bound.len() == 1 && h.bound[0].len() == 5 && !h.bound[0].contains(&"decline".into())
    })
    .await;
    assert_eq!(bus.assign_outside(&[("accept-audio", "")]).await, 1);
    eventually("one more taken away", &heard, |h| {
        h.bound.len() == 2 && h.bound[1].len() == 4
    })
    .await;
    task.abort();
}

// Assign (TASK-1100): the desktop's own page for the keys, and what the
// person assigns there shows and works at once.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn assign_opens_the_desktops_page_and_shows_whats_assigned_there() {
    let bus = Bus::start().await;
    bus.set_version(2).await;
    bus.set_bind_answer(0, &unassigned()).await;
    bus.set_configure_answer(0, &[("decline", "Meta+D")]).await;
    let (shown, press, task) = run_in_background(&bus, TEST_PACE).await;
    shows("bound, nothing assigned", &shown, |s| s.state == "bound").await;
    assert_eq!(
        shown.lock().unwrap().json(),
        serde_json::json!({"state": "bound", "version": 2, "keys": {}, "assign_failed": false, "kde": true})
    );
    assert_eq!(bus.configured().await, 0, "nothing opens by itself");
    press.send(()).unwrap();
    shows("the key assigned there", &shown, |s| {
        s.bound() == ["decline"]
    })
    .await;
    assert_eq!(bus.configured().await, 1);
    assert_eq!(
        shown.lock().unwrap().json()["keys"],
        serde_json::json!({"decline": "Meta+D"})
    );
    presses_decline(&bus, &shown).await;
    task.abort();
}

// The desktop's page doesn't open, or it never says so: the list says that,
// and the keys go on working meanwhile.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn assign_says_when_the_desktops_page_doesnt_open() {
    for answer in [2, NEVER] {
        let bus = Bus::start().await;
        bus.set_version(2).await;
        bus.set_configure_answer(answer, &[]).await;
        let pace = Pace {
            assign: Duration::from_millis(300),
            ..TEST_PACE
        };
        let (shown, press, task) = run_in_background(&bus, pace).await;
        shows("the keys bound", &shown, |s| s.bound().len() == 6).await;
        press.send(()).unwrap();
        shows("it didn't open", &shown, |s| s.assign_failed).await;
        assert_eq!(shown.lock().unwrap().now().bound().len(), 6);
        // Pressed again, it asks again.
        bus.set_configure_answer(0, &[]).await;
        press.send(()).unwrap();
        shows("it opened", &shown, |s| !s.assign_failed).await;
        assert_eq!(bus.configured().await, 2);
        task.abort();
    }
}

// A key works while the desktop's page is opening and doesn't answer.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_page_that_doesnt_answer_holds_up_no_key() {
    let bus = Bus::start().await;
    bus.set_version(2).await;
    bus.set_configure_answer(NEVER, &[]).await;
    let pace = Pace {
        assign: Duration::from_secs(3600),
        ..TEST_PACE
    };
    let (shown, press, task) = run_in_background(&bus, pace).await;
    shows("the keys bound", &shown, |s| s.bound().len() == 6).await;
    press.send(()).unwrap();
    // Pressed again meanwhile: the one that's opening is enough.
    press.send(()).unwrap();
    for _ in 0..200 {
        if bus.configured().await > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    presses_decline(&bus, &shown).await;
    assert_eq!(bus.configured().await, 1);
    task.abort();
}

// The person closes the desktop's dialog: nothing asks again by itself.
// Assign does, and where the desktop then binds without a dialog and with
// no key (KDE), its page for them opens too.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn after_the_dialog_was_closed_only_assign_asks_again() {
    let bus = Bus::start().await;
    bus.set_version(2).await;
    bus.set_bind_answer(1, &[]).await;
    let (shown, press, task) = run_in_background(&bus, TEST_PACE).await;
    // (Pressed before the desktop answered: it asks nothing later.)
    press.send(()).unwrap();
    shows("refused", &shown, |s| s.state == "refused").await;
    assert_eq!(shown.lock().unwrap().now().version, 2);
    assert_eq!(bus.sessions().await, 0, "the refused session is closed");
    // KDE's next answer.
    bus.set_bind_answer(0, &unassigned()).await;
    assert_eq!(bus.sessions().await, 0, "nothing asks by itself");
    bus.set_configure_answer(0, &[("accept-audio", "F9")]).await;
    press.send(()).unwrap();
    shows("the key assigned there", &shown, |s| {
        s.bound() == ["accept-audio"]
    })
    .await;
    assert_eq!(bus.configured().await, 1);
    let asked = |s: &&CallKeysStatus| s.state == "asking" && s.version == 2;
    assert_eq!(
        shown.lock().unwrap().states.iter().filter(asked).count(),
        2,
        "asked at the start and by Assign, never by itself"
    );
    task.abort();
}

// The dialog brought back by Assign, and answered there: no page on top.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_dialog_answered_after_assign_opens_no_page_too() {
    let bus = Bus::start().await;
    bus.set_version(2).await;
    bus.set_bind_answer(1, &[]).await;
    let (shown, press, task) = run_in_background(&bus, TEST_PACE).await;
    shows("refused", &shown, |s| s.state == "refused").await;
    bus.set_bind_answer(0, &[]).await;
    press.send(()).unwrap();
    shows("the keys bound", &shown, |s| s.bound().len() == 6).await;
    // A press goes through the loop that would have opened the page.
    presses_decline(&bus, &shown).await;
    assert_eq!(bus.configured().await, 0);
    task.abort();
}

// The portal restarts while the person has its dialog open: that answer
// never comes, the keys show as not assigned, and the new portal is asked
// only when Assign is pressed: no dialog comes up by itself (TASK-1100 #4).
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn a_portal_that_restarts_during_its_dialog_waits_for_assign() {
    let mut bus = Bus::start().await;
    bus.set_version(2).await;
    bus.set_bind_answer(NEVER, &[]).await;
    let (shown, press, task) = run_in_background(&bus, TEST_PACE).await;
    shows("asked", &shown, |s| s.version == 2).await;
    assert_eq!(shown.lock().unwrap().now().state, "asking");
    bus.stop_portal().await;
    shows("not assigned, Assign to ask", &shown, |s| {
        s.state == "refused" && s.bound().is_empty()
    })
    .await;
    bus.start_portal().await;
    bus.set_version(2).await;
    bus.set_bind_answer(0, &[]).await;
    // Longer than a bind again by itself would take (the pace's first gap).
    tokio::time::sleep(TEST_PACE.first * 5).await;
    assert_eq!(bus.sessions().await, 0, "no dialog nobody asked for");
    assert_eq!(shown.lock().unwrap().now().state, "refused");
    press.send(()).unwrap();
    shows("the keys bound by Assign", &shown, |s| s.bound().len() == 6).await;
    presses_decline(&bus, &shown).await;
    assert_eq!(bus.configured().await, 0, "bound: no page on top");
    task.abort();
}

// No portal at all: said so, and nothing else goes on.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn without_a_portal_the_list_says_there_is_none() {
    let mut bus = Bus::start().await;
    bus.stop_portal().await;
    let (shown, press, task) = run_in_background(&bus, TEST_PACE).await;
    shows("none", &shown, |s| s.state == "none").await;
    assert!(shown.lock().unwrap().now().bound().is_empty());
    drop(press);
    tokio::time::timeout(Duration::from_secs(10), task)
        .await
        .expect("it ends with the app")
        .unwrap();
}
