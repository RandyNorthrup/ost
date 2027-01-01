// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A session bus that takes connections and never answers doesn't keep
//! OST's window away (TASK-1349).
//!
//! Most of a desktop program reaches that bus through libdbus, which waits
//! for its first answer with no limit, and holds a lock of its own meanwhile
//! that every other libdbus call of the process waits for. On the main
//! thread alone that is Qt on X11 and Wayland, as the application is made,
//! and each PipeWire client (its realtime module asks for realtime
//! priority): Qt's audio devices, OST's own look at the speakers.
//!
//! So `main` says hello to the bus itself first, for [`LIMIT`] at most. When
//! nothing comes back, libdbus is told that there is no bus
//! ([`keep_libdbus_off`]), and a sign-in's load doesn't wait long for the
//! keyring either ([`KEYRING_LIMIT`]). The rest of OST's own calls go over
//! zbus, off the main thread, and still try the bus.
//!
//! A bus that answers does so in less than a millisecond. One that isn't
//! there, or refuses, keeps nobody waiting: nothing changes then.
//!
//! A bus that is only slow counts as silent too: when many programs start at
//! login, OST among them, its answer may take longer than [`LIMIT`]. Until
//! OST's next start Qt then has no tray icon, no screen reader and no colour
//! scheme from the desktop, and a signed-in start may show the sign-in page.
//! Accepted: that is better than no window.

use std::ffi::OsStr;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// How long the bus may take to answer. Long, as a wrong "silent" costs more
/// than the wait: a dead bus is rare, and a slow one at login isn't.
pub const LIMIT: Duration = Duration::from_secs(15);
/// How long a load of the sign-in then waits for the keyring, once.
const KEYRING_LIMIT: Duration = Duration::from_secs(2);
/// How soon a bus that takes no more connections is tried again.
const AGAIN: Duration = Duration::from_millis(50);
/// Where the session bus is, for libdbus, zbus and the programs OST starts.
const ADDRESS: &str = "DBUS_SESSION_BUS_ADDRESS";

/// What a session bus did when it was asked.
#[derive(Debug, PartialEq, Eq)]
pub enum Bus {
    /// It answered, after this long.
    Answers(Duration),
    /// It took the connection, or let it wait, and said nothing in time.
    Silent,
    /// There is none to wait for: no address, nobody there, or it hung up.
    Gone,
}

/// The socket addresses in `address` (`DBUS_SESSION_BUS_ADDRESS`), in their
/// order; without one the runtime folder's `bus`, as libdbus has it. Others
/// than Unix sockets (tcp, autolaunch) aren't asked.
fn sockets(address: Option<&OsStr>, runtime_dir: Option<&OsStr>) -> Vec<Vec<u8>> {
    let Some(address) = address.filter(|a| !a.is_empty()) else {
        let Some(dir) = runtime_dir.filter(|d| !d.is_empty()) else {
            return Vec::new();
        };
        return vec![
            std::path::Path::new(dir)
                .join("bus")
                .into_os_string()
                .into_vec(),
        ];
    };
    address
        .as_bytes()
        .split(|b| *b == b';')
        .filter_map(|a| a.strip_prefix(b"unix:"))
        .filter_map(|a| {
            a.split(|b| *b == b',').find_map(|kv| {
                if let Some(p) = kv.strip_prefix(b"path=") {
                    return Some(unescaped(p));
                }
                // (An abstract socket's name starts with a zero byte.)
                let name = kv.strip_prefix(b"abstract=")?;
                Some([&[0][..], &unescaped(name)].concat())
            })
        })
        .collect()
}

/// A D-Bus address value with its `%xx` read.
fn unescaped(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        let hex = (v[i] == b'%')
            .then(|| v.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(v[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    out
}

/// Connects to the socket `name` without waiting. (std's connect waits
/// while a stopped bus has as many connections waiting as it takes.)
fn connect(name: &[u8]) -> std::io::Result<UnixStream> {
    // SAFETY: sockaddr_un is plain bytes; all zero is a valid one.
    let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
    // (A path ends in a zero byte, which the zeroed address has.)
    if name.is_empty() || name.len() >= addr.sun_path.len() {
        return Err(ErrorKind::InvalidInput.into());
    }
    for (to, from) in addr.sun_path.iter_mut().zip(name) {
        *to = *from as libc::c_char;
    }
    let len =
        std::mem::offset_of!(libc::sockaddr_un, sun_path) + name.len() + usize::from(name[0] != 0);
    // SAFETY: plain system calls; the new descriptor is owned at once, and
    // `addr` is valid for `len` bytes.
    unsafe {
        let fd = libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            0,
        );
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        if libc::connect(
            fd.as_raw_fd(),
            (&raw const addr).cast(),
            len as libc::socklen_t,
        ) != 0
        {
            return Err(std::io::Error::last_os_error());
        }
        let stream = UnixStream::from(fd);
        stream.set_nonblocking(false)?;
        Ok(stream)
    }
}

/// [`connect`], tried again until `end` while the bus has as many connections
/// waiting as it takes: a slow one gets through them.
fn connect_by(name: &[u8], end: Instant) -> std::io::Result<UnixStream> {
    loop {
        let left = end.saturating_duration_since(Instant::now());
        match connect(name) {
            Err(e) if e.kind() == ErrorKind::WouldBlock && !left.is_zero() => {
                std::thread::sleep(left.min(AGAIN));
            }
            said => return said,
        }
    }
}

/// org.freedesktop.DBus.Hello, the call every client starts with.
fn hello() -> Vec<u8> {
    let mut fields = Vec::new();
    for (code, kind, value) in [
        (1, b'o', "/org/freedesktop/DBus"),
        (2, b's', "org.freedesktop.DBus"),
        (3, b's', "Hello"),
        (6, b's', "org.freedesktop.DBus"),
    ] {
        fields.resize(fields.len().next_multiple_of(8), 0);
        fields.extend([code, 1, kind, 0]);
        fields.extend((value.len() as u32).to_le_bytes());
        fields.extend(value.as_bytes());
        fields.push(0);
    }
    // Little-endian, a method call, no flags, version 1; no body, serial 1.
    let mut m = vec![b'l', 1, 0, 1];
    for n in [0, 1, fields.len() as u32] {
        m.extend(n.to_le_bytes());
    }
    m.extend(fields);
    m.resize(m.len().next_multiple_of(8), 0);
    m
}

/// Says hello on `bus` until `end`: signs in as this user, then the call.
fn greet(bus: &mut UnixStream, end: Instant) -> std::io::Result<()> {
    // SAFETY: getuid only returns this process's user.
    let uid = unsafe { libc::getuid() }.to_string();
    let hex: String = uid.bytes().map(|b| format!("{b:02x}")).collect();
    let mut answer = |ask: &[u8]| {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::Error::from(ErrorKind::TimedOut));
        }
        bus.set_write_timeout(Some(left))?;
        bus.set_read_timeout(Some(left))?;
        bus.write_all(ask)?;
        // (That something comes is the answer: what it is, the clients see.)
        match bus.read(&mut [0; 256])? {
            0 => Err(ErrorKind::ConnectionReset.into()),
            _ => Ok(()),
        }
    };
    answer(format!("\0AUTH EXTERNAL {hex}\r\n").as_bytes())?;
    answer(&[&b"BEGIN\r\n"[..], &hello()].concat())
}

/// Asks the session bus, for `limit` at most in all: the first of its
/// addresses that takes the connection.
pub fn ask(address: Option<&OsStr>, runtime_dir: Option<&OsStr>, limit: Duration) -> Bus {
    let begun = Instant::now();
    let end = begun + limit;
    for name in sockets(address, runtime_dir) {
        let said = connect_by(&name, end).and_then(|mut bus| greet(&mut bus, end));
        match said.map_err(|e| e.kind()) {
            Ok(()) => return Bus::Answers(begun.elapsed()),
            Err(ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Bus::Silent,
            Err(_) => {}
        }
    }
    Bus::Gone
}

/// `DBusConnection *dbus_bus_get_private(DBusBusType type, DBusError *error)`.
type GetPrivate = unsafe extern "C" fn(libc::c_int, *mut libc::c_void) -> *mut libc::c_void;
const DBUS_BUS_SESSION: libc::c_int = 0;

/// libdbus' own way to connect to a bus, where there is a libdbus. It stays
/// loaded: Qt and PipeWire then find this same one.
fn libdbus() -> Option<GetPrivate> {
    // SAFETY: both names end in a zero byte, and nothing unloads the library
    // (no dlclose).
    let found = unsafe {
        let lib = libc::dlopen(c"libdbus-1.so.3".as_ptr(), libc::RTLD_NOW);
        if lib.is_null() {
            return None;
        }
        libc::dlsym(lib, c"dbus_bus_get_private".as_ptr())
    };
    // SAFETY: libdbus-1.so.3 declares that function so, and a null one is
    // None.
    unsafe { std::mem::transmute::<*mut libc::c_void, Option<GetPrivate>>(found) }
}

/// Tells libdbus that there is no session bus, for as long as this process
/// runs: it reads the address at its first connection and keeps it (dbus-bus.c,
/// init_connections_unlocked). So that first connection is made here, with
/// an address of no kind it knows, which fails at once. The environment then
/// has the real one again, for zbus and for the programs OST starts.
///
/// # Safety
///
/// No other thread may exist, as this changes the environment.
unsafe fn keep_libdbus_off() {
    // (Where there is none, nothing waits in it.)
    let Some(get_private) = libdbus() else { return };
    let real = std::env::var_os(ADDRESS);
    // SAFETY: the caller has no other thread to read or write the
    // environment. libdbus takes NULL for an error nobody wants to read.
    unsafe {
        std::env::set_var(ADDRESS, "disabled:");
        let none = get_private(DBUS_BUS_SESSION, std::ptr::null_mut());
        debug_assert!(none.is_null(), "a connection to no bus");
        match real {
            Some(a) => std::env::set_var(ADDRESS, a),
            None => std::env::remove_var(ADDRESS),
        }
    }
}

/// Asks the session bus, and keeps the start from waiting for a silent one.
///
/// # Safety
///
/// No other thread may exist: call it in `main` before any, and before Qt.
pub unsafe fn keep_from_waiting(limit: Duration) -> Bus {
    let bus = ask(
        std::env::var_os(ADDRESS).as_deref(),
        std::env::var_os("XDG_RUNTIME_DIR").as_deref(),
        limit,
    );
    if bus == Bus::Silent {
        // SAFETY: as this function's own.
        unsafe { keep_libdbus_off() };
        teams_cli::config::limit_keyring_wait(KEYRING_LIMIT);
    }
    bus
}

/// What the log says of [`keep_from_waiting`]'s answer (it is asked before
/// the log is open).
pub fn log(bus: &Bus) {
    match bus {
        Bus::Answers(t) => tracing::info!(
            "session bus: it answered in {:.1} ms",
            t.as_secs_f64() * 1000.0
        ),
        Bus::Gone => tracing::info!("session bus: there is none"),
        Bus::Silent => tracing::warn!(
            "session bus: it takes connections and doesn't answer ({} s): OST starts without it, with no tray icon, screen reader or keyring (TASK-1349)",
            LIMIT.as_secs()
        ),
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::os::unix::net::UnixListener;

    /// A folder of the test's own, gone with it.
    struct Dir(std::path::PathBuf);
    impl Dir {
        fn new() -> Dir {
            let d = std::env::temp_dir().join(format!("ost-bus-{}", uuid::Uuid::new_v4().simple()));
            std::fs::create_dir(&d).unwrap();
            Dir(d)
        }
        fn address(&self) -> OsString {
            format!("unix:path={}", self.0.join("bus").display()).into()
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A bus at `dir`'s address that gives `answers` in turn, one for each
    /// thing it reads, then reads on and says nothing.
    fn bus(dir: &Dir, answers: &'static [&'static [u8]]) -> std::thread::JoinHandle<Vec<Vec<u8>>> {
        let listener = UnixListener::bind(dir.0.join("bus")).unwrap();
        std::thread::spawn(move || {
            let (mut c, _) = listener.accept().unwrap();
            let mut heard = Vec::new();
            let mut buf = [0; 512];
            while let Ok(n @ 1..) = c.read(&mut buf) {
                heard.push(buf[..n].to_vec());
                if let Some(a) = answers.get(heard.len() - 1) {
                    c.write_all(a).unwrap();
                }
            }
            heard
        })
    }

    const SHORT: Duration = Duration::from_millis(300);
    const NOTHING: &[&[u8]] = &[];
    const SIGNED_IN: &[&[u8]] = &[b"OK 1234\r\n"];

    #[test]
    fn a_bus_that_answers_is_heard() {
        let dir = Dir::new();
        let heard = bus(&dir, &[b"OK 1234\r\n", b"l\x02\x01\x01"]);
        assert!(matches!(
            ask(Some(&dir.address()), None, Duration::from_secs(20)),
            Bus::Answers(_)
        ));
        let heard = heard.join().unwrap();
        assert_eq!(heard.len(), 2);
        assert!(heard[0].starts_with(b"\0AUTH EXTERNAL 3"), "{heard:?}");
        assert!(heard[1].starts_with(b"BEGIN\r\nl\x01\0\x01"), "{heard:?}");
        assert_eq!(heard[1].len(), 7 + 128);
    }

    /// Silent from the start, and silent once signed in (a bus that is
    /// stopped, or stuck, at either place).
    #[test]
    fn a_bus_that_says_nothing_is_silent_in_time() {
        for answers in [NOTHING, SIGNED_IN] {
            let dir = Dir::new();
            let heard = bus(&dir, answers);
            let begun = Instant::now();
            assert_eq!(ask(Some(&dir.address()), None, SHORT), Bus::Silent);
            let took = begun.elapsed();
            assert!(took >= SHORT, "{took:?}");
            assert!(took < Duration::from_secs(20), "{took:?}");
            assert_eq!(heard.join().unwrap().len(), answers.len() + 1);
        }
    }

    /// A bus in `dir` that has as many connections waiting as it takes, and
    /// those connections.
    fn full_queue(dir: &Dir) -> (UnixListener, Vec<UnixStream>) {
        let listener = UnixListener::bind(dir.0.join("bus")).unwrap();
        // SAFETY: listen on a listener's own descriptor, with the shortest queue.
        assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 0) }, 0);
        let path = dir.0.join("bus").into_os_string().into_vec();
        let mut waiting = Vec::new();
        while let Ok(c) = connect(&path) {
            waiting.push(c);
            assert!(waiting.len() < 100, "the queue never fills");
        }
        (listener, waiting)
    }

    /// A stopped bus takes no more connections at some point: the next one
    /// would wait in connect(). It has the whole limit, too.
    #[test]
    fn a_bus_with_its_queue_full_is_silent() {
        let dir = Dir::new();
        let _full = full_queue(&dir);
        let begun = Instant::now();
        assert_eq!(ask(Some(&dir.address()), None, SHORT), Bus::Silent);
        let took = begun.elapsed();
        assert!(took >= SHORT, "{took:?}");
        assert!(took < Duration::from_secs(20), "{took:?}");
    }

    /// One that is only slow (many programs start at login) gets through its
    /// queue, and then answers.
    #[test]
    fn a_queue_worked_off_in_time_is_waited_for() {
        let dir = Dir::new();
        let (listener, waiting) = full_queue(&dir);
        let slow = std::thread::spawn(move || {
            std::thread::sleep(SHORT);
            for _ in &waiting {
                drop(listener.accept().unwrap());
            }
            let (mut c, _) = listener.accept().unwrap();
            for answer in [&b"OK 1234\r\n"[..], b"l\x02\x01\x01"] {
                assert!(c.read(&mut [0; 512]).unwrap() > 0);
                c.write_all(answer).unwrap();
            }
        });
        let said = ask(Some(&dir.address()), None, Duration::from_secs(20));
        assert!(
            matches!(said, Bus::Answers(took) if took >= SHORT),
            "{said:?}"
        );
        slow.join().unwrap();
    }

    #[test]
    fn no_bus_is_nothing_to_wait_for() {
        let dir = Dir::new();
        let limit = Duration::from_secs(20);
        let begun = Instant::now();
        assert_eq!(ask(None, None, limit), Bus::Gone);
        assert_eq!(ask(Some(&dir.address()), None, limit), Bus::Gone);
        assert_eq!(
            ask(Some(OsStr::new("tcp:host=127.0.0.1,port=1")), None, limit),
            Bus::Gone
        );
        // One that hangs up.
        let listener = UnixListener::bind(dir.0.join("bus")).unwrap();
        let hangs_up = std::thread::spawn(move || drop(listener.accept().unwrap()));
        assert_eq!(ask(Some(&dir.address()), None, limit), Bus::Gone);
        hangs_up.join().unwrap();
        assert!(begun.elapsed() < limit);
    }

    #[test]
    fn the_addresses_are_read_as_libdbus_reads_them() {
        let s = |a: &str| sockets(Some(OsStr::new(a)), Some(OsStr::new("/run/user/1")));
        assert_eq!(s("unix:path=/run/user/1000/bus"), [b"/run/user/1000/bus"]);
        assert_eq!(s("unix:path=/tmp/a%20b%2c,guid=12"), [b"/tmp/a b,"]);
        assert_eq!(s("unix:guid=12,abstract=/tmp/x"), [b"\0/tmp/x"]);
        assert_eq!(s("tcp:host=h;unix:path=/a;unix:path=/b"), [b"/a", b"/b"]);
        assert_eq!(s("unix:path=/a%zz%4"), [b"/a%zz%4"]);
        assert_eq!(s(""), [b"/run/user/1/bus"]);
        assert_eq!(
            sockets(None, Some(OsStr::new("/run/user/1"))),
            [b"/run/user/1/bus"]
        );
        assert!(sockets(None, None).is_empty());
        assert!(s("autolaunch:").is_empty());
    }

    /// libdbus finds no bus from then on, the environment still names it,
    /// and only on a silent one. In a process of its own: libdbus keeps the
    /// address, and the environment is every thread's.
    #[test]
    fn libdbus_is_kept_off_a_silent_bus_only() {
        const ALONE: &str = "OST_SILENT_BUS_TEST_ALONE";
        const NAME: &str = "silent_bus::tests::libdbus_is_kept_off_a_silent_bus_only";
        if let Some(silent) = std::env::var_os(ALONE) {
            let address = std::env::var_os(ADDRESS);
            // SAFETY: this process runs this one test and nothing beside it.
            let bus = unsafe { keep_from_waiting(SHORT) };
            assert_eq!(bus == Bus::Silent, silent == "silent", "{bus:?}");
            assert_eq!(std::env::var_os(ADDRESS), address);
            let get_private = libdbus().expect("libdbus");
            // SAFETY: as in keep_libdbus_off.
            let connected = unsafe { get_private(DBUS_BUS_SESSION, std::ptr::null_mut()) };
            assert!(connected.is_null());
            return;
        }
        let run = |kind: &str, dir: &Dir| {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME, "--test-threads=1"])
                .env(ALONE, kind)
                .env(ADDRESS, dir.address())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let begun = Instant::now();
            while child.try_wait().unwrap().is_none() {
                if begun.elapsed() > Duration::from_secs(20) {
                    child.kill().unwrap();
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let out = child.wait_with_output().unwrap();
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && stdout.contains("1 passed"),
                "{kind}: {}: {stdout}{}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            );
        };
        // Silent: libdbus would wait for good, and the child be killed.
        let dir = Dir::new();
        let listener = UnixListener::bind(dir.0.join("bus")).unwrap();
        run("silent", &dir);
        // Nobody but the hello itself came.
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_ok());
        assert!(listener.accept().is_err(), "libdbus came too");
        // Not silent: libdbus asks it as ever. (It hangs up on everybody.)
        let dir = Dir::new();
        let listener = UnixListener::bind(dir.0.join("bus")).unwrap();
        let came = std::thread::spawn(move || {
            for _ in 0..2 {
                drop(listener.accept().unwrap());
            }
        });
        run("gone", &dir);
        came.join().unwrap();
    }

    #[test]
    fn main_asks_before_any_thread_and_before_qt() {
        let main = include_str!("main.rs");
        let main = &main[main.find("\nfn main() {").unwrap()..];
        let at = |s: &str| main.find(s).unwrap_or_else(|| panic!("{s}"));
        let asks = at("silent_bus::keep_from_waiting(silent_bus::LIMIT)");
        assert!(at("print_and_exit_for(") < asks, "not for --version");
        assert!(
            asks < at("hand_over_to_running_instance("),
            "while main is the only thread"
        );
        assert!(asks < at("ost_webengine_initialize()"));
        assert!(asks < at("QGuiApplication::new()"));
    }
}
