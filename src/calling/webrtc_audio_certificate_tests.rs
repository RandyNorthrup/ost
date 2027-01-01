// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The certificates a peer presents in a call's DTLS handshake: our
//! handshake against an OpenSSL peer over local UDP sockets.

use super::*;

/// The longest list Teams sent in calls of 2026-12-27 (a meeting, 1:1 calls
/// with Teams desktop, voicemail), in bytes: one certificate each time, the
/// shortest 367.
const TEAMS_LIST: usize = 369;

// The limit leaves room for 40 times that.
const _: () = assert!(MAX_CERT_LIST as usize >= 40 * TEAMS_LIST);

/// What a peer presents: its certificate and key, and the certificates it
/// sends along.
struct Peer {
    cert: X509,
    key: PKey<Private>,
    along: Vec<X509>,
}

fn fingerprint(cert: &X509) -> String {
    let digest = cert.digest(MessageDigest::sha256()).unwrap();
    let hex: Vec<String> = digest.iter().map(|b| format!("{b:02X}")).collect();
    format!("sha-256 {}", hex.join(":"))
}

/// A certificate for `name`, signed by `issuer` (its own key: self-signed).
fn certificate(name: &str, issuer: Option<(&X509, &PKey<Private>)>) -> (X509, PKey<Private>) {
    let group = EcGroup::from_curve_name(Nid::SECP384R1).unwrap();
    let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
    let mut subject = X509NameBuilder::new().unwrap();
    subject.append_entry_by_nid(Nid::COMMONNAME, name).unwrap();
    let subject = subject.build();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    b.set_subject_name(&subject).unwrap();
    let (signed_by, with): (&openssl::x509::X509NameRef, &PKey<Private>) = match issuer {
        Some((c, k)) => (c.subject_name(), k),
        None => (&subject, &key),
    };
    b.set_issuer_name(signed_by).unwrap();
    b.set_pubkey(&key).unwrap();
    b.set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::days_from_now(1).unwrap())
        .unwrap();
    b.sign(with, MessageDigest::sha384()).unwrap();
    (b.build(), key)
}

/// A peer with a certificate like Teams' own, by its name and size.
fn self_signed() -> Peer {
    let (cert, key) = certificate("Skypert Self-Signed", None);
    let size = cert.to_der().unwrap().len();
    assert!(size.abs_diff(TEAMS_LIST) < 40, "{size} bytes");
    Peer {
        cert,
        key,
        along: Vec::new(),
    }
}

/// A peer whose certificate a CA's intermediate signed, sending all three.
fn chain_of_three() -> Peer {
    let (root, root_key) = certificate("root", None);
    let (middle, middle_key) = certificate("middle", Some((&root, &root_key)));
    let (cert, key) = certificate("peer", Some((&middle, &middle_key)));
    Peer {
        cert,
        key,
        along: vec![middle, root],
    }
}

/// Our handshake with `peer` (None: one without a certificate) as the SDP's
/// `expected` fingerprint has it, `client`: we are the DTLS client. Our
/// stream, or why it failed.
async fn handshake(
    peer: Option<Peer>,
    expected: String,
    client: bool,
) -> Result<openssl::ssl::SslStream<DtlsIo>> {
    struct Io(std::net::UdpSocket);
    impl std::io::Read for Io {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.0.recv(buf)
        }
    }
    impl std::io::Write for Io {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.send(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let ours = Arc::new(UdpSocket::bind("127.0.0.1:0").await?);
    let theirs = std::net::UdpSocket::bind("127.0.0.1:0")?;
    theirs.connect(ours.local_addr()?)?;
    theirs.set_read_timeout(Some(Duration::from_secs(5)))?;
    let their_addr = theirs.local_addr()?;
    // The peer's end: refused, it ends with our alert.
    std::thread::spawn(move || {
        let mut ctx = SslContext::builder(SslMethod::dtls()).unwrap();
        if let Some(peer) = peer {
            ctx.set_certificate(&peer.cert).unwrap();
            ctx.set_private_key(&peer.key).unwrap();
            for c in peer.along {
                ctx.add_extra_chain_cert(c).unwrap();
            }
        }
        ctx.set_tlsext_use_srtp(SRTP_PROFILES).unwrap();
        ctx.set_verify(SslVerifyMode::NONE);
        let ssl = openssl::ssl::Ssl::new(&ctx.build()).unwrap();
        let _ = if client {
            ssl.accept(Io(theirs))
        } else {
            ssl.connect(Io(theirs))
        };
    });
    let (tx, rx) = std::sync::mpsc::channel();
    let reader = {
        let ours = ours.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 2048];
            while let Ok((n, _)) = ours.recv_from(&mut buf).await {
                if tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        })
    };
    let identity = DtlsIdentity::generate()?;
    let done = tokio::task::spawn_blocking(move || {
        dtls_handshake(
            Arc::new(MediaSocket::from(ours)),
            PathFollow::fixed(their_addr.into()),
            rx,
            &identity,
            &expected,
            client,
        )
    })
    .await?;
    reader.abort();
    done.map(|(_, stream)| stream)
}

#[tokio::test]
async fn a_peers_own_certificate_and_a_cas_chain_are_taken_by_fingerprint() {
    for client in [true, false] {
        for (what, peer, sent) in [
            ("self-signed", self_signed(), 1),
            ("a chain of three", chain_of_three(), 3),
        ] {
            let expected = fingerprint(&peer.cert);
            let stream = handshake(Some(peer), expected, client)
                .await
                .unwrap_or_else(|e| panic!("{what}, client {client}: {e:#}"));
            let ssl = stream.ssl();
            // (A server's list leaves the client's own certificate out.)
            assert_eq!(
                ssl.peer_cert_chain().map_or(0, |c| c.len()) + usize::from(!client),
                sent,
                "{what}, client {client}"
            );
            assert!(
                ssl.verified_chain().is_none(),
                "{what}, client {client}: the chain was looked at"
            );
        }
    }
}

#[tokio::test]
async fn another_certificate_than_the_sdp_names_is_refused() {
    for client in [true, false] {
        let expected = fingerprint(&self_signed().cert);
        let Err(e) = handshake(Some(self_signed()), expected, client).await else {
            panic!("client {client}: taken");
        };
        assert_eq!(
            e.to_string(),
            "DTLS certificate does not match the SDP fingerprint"
        );
    }
}

/// Only a DTLS client can leave its certificate out.
#[tokio::test]
async fn a_client_without_a_certificate_is_refused() {
    let expected = fingerprint(&self_signed().cert);
    let Err(e) = handshake(None, expected, false).await else {
        panic!("taken");
    };
    assert_eq!(e.to_string(), "Peer sent no DTLS certificate");
}

/// Both sides of [`MAX_CERT_LIST`], and both past what OpenSSL takes
/// whatever is set (17 KB). It refuses the list at its first piece, before
/// keeping any of it, and doesn't say why.
#[tokio::test]
async fn a_certificate_list_is_taken_up_to_the_limit_and_refused_past_it() {
    /// A peer whose list takes this many quarters of the limit.
    fn sending(quarters: usize) -> Peer {
        let mut peer = self_signed();
        let one = peer.cert.to_der().unwrap().len();
        let copies = MAX_CERT_LIST as usize * quarters / 4 / one;
        peer.along = vec![peer.cert.clone(); copies];
        peer
    }
    for client in [true, false] {
        let peer = sending(3);
        let expected = fingerprint(&peer.cert);
        if let Err(e) = handshake(Some(peer), expected, client).await {
            panic!("client {client}, below the limit: {e:#}");
        }
        let peer = sending(6);
        let expected = fingerprint(&peer.cert);
        let Err(e) = handshake(Some(peer), expected, client).await else {
            panic!("client {client}, past the limit: taken");
        };
        assert!(
            e.to_string().starts_with("DTLS handshake failed"),
            "client {client}: {e:#}"
        );
    }
}

/// A DTLS 1.2 record, the peer's `record`th, with the first 100 bytes of the
/// handshake message `seq`, which says it's `whole` bytes long (RFC 6347
/// §4.1 and §4.2.2).
fn first_piece(record: u64, seq: u16, whole: u32) -> Vec<u8> {
    const HANDSHAKE: u8 = 22;
    const CERTIFICATE: u8 = 11;
    const HERE: u8 = 100;
    let mut r = vec![HANDSHAKE, 0xfe, 0xfd];
    // The epoch, 0, and the record's 48-bit number; the record's length.
    r.extend_from_slice(&record.to_be_bytes());
    r.extend_from_slice(&[0, 12 + HERE]);
    r.push(CERTIFICATE);
    r.extend_from_slice(&whole.to_be_bytes()[1..]);
    r.extend_from_slice(&seq.to_be_bytes());
    // The piece's offset and length.
    r.extend_from_slice(&[0, 0, 0, 0, 0, HERE]);
    r.resize(r.len() + usize::from(HERE), 0);
    r
}

/// A message number no handshake keeps a message for this early.
const FAR_AHEAD: u16 = 100;

/// What [`fed`] ends with when the records it was fed didn't end it.
const NO_MORE_RECORDS: &str = "DTLS handshake failed: the call's receive loop ended";

/// Our handshake fed the first pieces of these messages (number, length) and
/// nothing else: why it ended. `taken` is called as each is taken, when the
/// ones before it are dealt with, and once more after the last.
async fn fed(
    client: bool,
    messages: &[(u16, u32)],
    mut taken: impl FnMut() + Send + 'static,
) -> String {
    let ours = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    // Where our own records go; nobody reads them.
    let nobody = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let to = nobody.local_addr().unwrap();
    let records: Vec<Vec<u8>> = messages
        .iter()
        .chain([&(FAR_AHEAD, 200)])
        .zip(0..)
        .map(|(&(seq, whole), record)| first_piece(record, seq, whole))
        .collect();
    // Without room, a record is sent only as the handshake takes it.
    let (tx, rx) = std::sync::mpsc::sync_channel(0);
    let feeder = std::thread::spawn(move || {
        for r in records {
            if tx.send(r).is_err() {
                return; // the handshake has ended
            }
            taken();
        }
    });
    let identity = DtlsIdentity::generate().unwrap();
    let ended = tokio::task::spawn_blocking(move || {
        let socket = Arc::new(MediaSocket::from(ours));
        dtls_handshake(
            socket,
            PathFollow::fixed(to.into()),
            rx,
            &identity,
            "",
            client,
        )
        .map(|_| ())
    })
    .await
    .unwrap();
    feeder.join().unwrap();
    ended.expect_err("no handshake to finish").to_string()
}

/// The next ten messages are kept when they come ahead of their turn, so
/// their length counts from the first piece on. One further ahead is passed
/// over, whatever it says.
#[tokio::test]
async fn a_message_ahead_of_its_turn_is_taken_up_to_the_limit_and_refused_past_it() {
    let limit = u32::try_from(MAX_CERT_LIST).unwrap();
    for client in [true, false] {
        for seq in [1, 10] {
            assert_eq!(
                fed(client, &[(seq, limit)], || ()).await,
                NO_MORE_RECORDS,
                "client {client}, message {seq} at the limit"
            );
            let e = fed(client, &[(seq, limit + 1)], || ()).await;
            assert!(
                e.starts_with("DTLS handshake failed") && e != NO_MORE_RECORDS,
                "client {client}, message {seq} past the limit: {e}"
            );
        }
        assert_eq!(
            fed(client, &[(11, limit + 1)], || ()).await,
            NO_MORE_RECORDS,
            "client {client}, the eleventh message"
        );
    }
}

/// Ten messages ahead of their turn, each at the limit, take their length and
/// an eighth more (which bytes came): 360 KB, and it doesn't grow with more of
/// them. A child process counts what OpenSSL allocates: its allocator is
/// replaced, which it allows only before its first use.
#[test]
fn messages_ahead_of_their_turn_take_360_kb_at_most() {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "calling::webrtc_audio::certificate_tests::messages_ahead_of_their_turn_child",
            "--ignored",
            "--nocapture",
        ])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}{errors}");
    assert!(
        said.contains("1 passed"),
        "the child test didn't run: {said}"
    );
}

#[tokio::test]
#[ignore = "run by messages_ahead_of_their_turn_take_360_kb_at_most, in a child process"]
async fn messages_ahead_of_their_turn_child() {
    use std::sync::atomic::Ordering::SeqCst;
    openssl_heap::count();
    let limit = u32::try_from(MAX_CERT_LIST).unwrap();
    // Two that are passed over, the next ten, and ten more past those.
    let messages: Vec<(u16, u32)> = [(FAR_AHEAD, limit); 2]
        .into_iter()
        .chain((1..=20).map(|seq| (seq, limit)))
        .collect();
    for client in [true, false] {
        let readings = Arc::new(std::sync::Mutex::new(Vec::new()));
        let noted = readings.clone();
        let ended = fed(client, &messages, move || {
            noted.lock().unwrap().push(openssl_heap::HELD.load(SeqCst));
        })
        .await;
        assert_eq!(ended, NO_MORE_RECORDS, "client {client}");
        let readings = readings.lock().unwrap();
        assert_eq!(readings.len(), messages.len() + 1);
        // Each as a message that's passed over is taken: before the ten,
        // after them, and after the ten past them.
        let [before, ten, twenty] = [readings[1], readings[12], readings[22]];
        println!(
            "client {client}, {}: ten messages ahead take {} bytes, ten more {}",
            openssl::version::version(),
            ten.saturating_sub(before),
            twenty.saturating_sub(ten)
        );
        assert!(
            ten >= before + 10 * limit as usize,
            "client {client}: the ten weren't kept: {before}, then {ten}"
        );
        // (4 KB more for the ten entries' own records.)
        assert!(
            ten <= before + (360 + 4) * 1024,
            "client {client}: {before}, then {ten}"
        );
        assert!(
            twenty <= ten + 1024,
            "client {client}: more past the ten are kept: {ten}, then {twenty}"
        );
    }
}

/// OpenSSL's allocations, counted.
mod openssl_heap {
    use std::ffi::{c_char, c_int, c_void};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    /// What OpenSSL has allocated and not freed yet, in bytes.
    pub static HELD: AtomicUsize = AtomicUsize::new(0);

    type Malloc = unsafe extern "C" fn(usize, *const c_char, c_int) -> *mut c_void;
    type Realloc = unsafe extern "C" fn(*mut c_void, usize, *const c_char, c_int) -> *mut c_void;
    type Free = unsafe extern "C" fn(*mut c_void, *const c_char, c_int);

    unsafe extern "C" {
        /// openssl/crypto.h's, which the openssl crates don't declare. 1
        /// when set; 0 once OpenSSL has allocated anything.
        fn CRYPTO_set_mem_functions(malloc: Malloc, realloc: Realloc, free: Free) -> c_int;
    }

    /// Counts from here on. For a process that hasn't used OpenSSL yet.
    pub fn count() {
        // SAFETY: three functions of the types OpenSSL calls them with, which
        // live as long as the program and are the C library's allocator.
        let set = unsafe { CRYPTO_set_mem_functions(malloc, realloc, free) };
        assert_eq!(set, 1, "OpenSSL was in use already");
    }

    /// # Safety
    /// `p` is null or a live block of the C library's allocator.
    unsafe fn size(p: *mut c_void) -> usize {
        // SAFETY: the caller's promise; null has size 0.
        unsafe { libc::malloc_usable_size(p) }
    }

    /// # Safety
    /// As the C library's `malloc`.
    unsafe extern "C" fn malloc(n: usize, _: *const c_char, _: c_int) -> *mut c_void {
        // SAFETY: any size may be asked for.
        let p = unsafe { libc::malloc(n) };
        // SAFETY: the block just allocated, or null.
        HELD.fetch_add(unsafe { size(p) }, SeqCst);
        p
    }

    /// # Safety
    /// As the C library's `realloc`: `p` is null or a live block of its.
    unsafe extern "C" fn realloc(
        p: *mut c_void,
        n: usize,
        _: *const c_char,
        _: c_int,
    ) -> *mut c_void {
        // SAFETY: the caller's promise.
        let old = unsafe { size(p) };
        // SAFETY: the caller's promise.
        let new = unsafe { libc::realloc(p, n) };
        // (Null for a size of 0 is a block freed, else one left as it was.)
        if !new.is_null() || n == 0 {
            HELD.fetch_sub(old, SeqCst);
            // SAFETY: the block just allocated, or null.
            HELD.fetch_add(unsafe { size(new) }, SeqCst);
        }
        new
    }

    /// # Safety
    /// As the C library's `free`: `p` is null or a live block of its.
    unsafe extern "C" fn free(p: *mut c_void, _: *const c_char, _: c_int) {
        // SAFETY: the caller's promise.
        HELD.fetch_sub(unsafe { size(p) }, SeqCst);
        // SAFETY: the caller's promise; not used after this.
        unsafe { libc::free(p) };
    }
}
