//! A 1:1 call's data line on a transport of its own (TASK-0503).
//!
//! Teams desktop's re-offers in a 1:1 call (right after it connects and with
//! each share) add `m=x-data … 127 126` (`a=label:data`,
//! `a=x-data-protocol: rtp sctp`) outside the call's BUNDLE group: its own
//! port, ICE candidates and DTLS session, peer to peer (measured between two
//! Teams desktops on the LAN, 2026-12-03: audio and video on one pair of
//! ports, the data line on another). Give / take control runs on the SCTP
//! data channel in it. This is that transport: our socket and candidates for
//! the answer, then ICE and DTLS against the offer's data line, then the
//! data channel ([`super::datachannel`]).

use anyhow::{Context, Result};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;

use super::datachannel::{self, DataEvent, DataSender};
use super::ice;
use super::webrtc_audio::DtlsIdentity;

/// How long ICE may take to find the peer on the data line.
const ICE_TIMEOUT: Duration = Duration::from_secs(20);
/// Consent checks on the found path, as on the call's own.
const CONSENT_INTERVAL: Duration = Duration::from_secs(4);
/// DTLS datagrams waiting for the handshake or the data channel.
const DTLS_QUEUE: usize = 256;

/// The offer's data line: what we need to reach it.
#[derive(Debug, Clone)]
pub struct RemoteLine {
    pub ufrag: String,
    pub pwd: String,
    pub fingerprint: String,
    pub candidates: Vec<ice::IceCandidate>,
    /// Its `a=setup` (`actpass` when it names none).
    pub setup: String,
}

impl RemoteLine {
    /// The data line `mid` of `offer`; ICE credentials and the fingerprint
    /// may be the session's.
    pub fn parse(offer: &str, mid: &str) -> Option<Self> {
        let section = section(offer, mid)?;
        let head = offer.split("\nm=").next().unwrap_or_default();
        let attr = |name: &str| {
            section
                .lines()
                .chain(head.lines())
                .find_map(|l| l.trim_end().strip_prefix(name).map(str::to_string))
        };
        let candidates = section
            .lines()
            .filter_map(|l| l.trim_end().strip_prefix("a="))
            .filter(|l| l.starts_with("candidate:"))
            .filter_map(|l| ice::parse_candidate(l).ok())
            .filter(|c| c.transport == ice::Transport::Udp && c.component == 1)
            .collect();
        Some(Self {
            ufrag: attr("a=ice-ufrag:")?,
            pwd: attr("a=ice-pwd:")?,
            fingerprint: attr("a=fingerprint:")?,
            candidates,
            setup: attr("a=setup:").unwrap_or_else(|| "actpass".into()),
        })
    }

    /// Whether we are the DTLS client against this line: unless it says it
    /// is (`active`), as an answerer is by choice (RFC 8842).
    pub fn we_are_dtls_client(&self) -> bool {
        !self.setup.eq_ignore_ascii_case("active")
    }
}

/// The m-section with `mid` (from its `m=` line).
fn section<'a>(sdp: &'a str, mid: &str) -> Option<&'a str> {
    let mut rest = sdp;
    while let Some(i) = rest.find("m=") {
        let body = &rest[i..];
        let end = body[2..].find("\nm=").map(|e| e + 3).unwrap_or(body.len());
        let s = &body[..end];
        if s.lines().any(|l| l.trim_end() == format!("a=mid:{mid}")) {
            return Some(s);
        }
        rest = &body[end..];
    }
    None
}

/// Our side of the data line, before it runs.
pub struct DataTransport {
    socket: Arc<UdpSocket>,
    ufrag: String,
    pwd: String,
    candidates: Vec<ice::IceCandidate>,
    identity: DtlsIdentity,
}

/// A running data line: its tasks end with it.
pub struct DataLink {
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl Drop for DataLink {
    fn drop(&mut self) {
        for t in &self.tasks {
            t.abort();
        }
    }
}

impl DataTransport {
    /// A socket with host and server-reflexive candidates, ICE credentials
    /// and a DTLS certificate of its own.
    pub async fn prepare() -> Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .await
            .context("Bind the data line's socket")?;
        let port = socket.local_addr()?.port();
        let mut candidates = vec![ice::IceCandidate {
            foundation: "1".into(),
            component: 1,
            transport: ice::Transport::Udp,
            priority: 2130706431,
            address: super::sdp::get_local_ip(),
            port,
            candidate_type: ice::CandidateType::Host,
            raddr: None,
            rport: None,
        }];
        if let Some(srflx) = ice::gather_srflx_candidate(&socket, ice::DEFAULT_STUN_SERVER).await {
            candidates.push(srflx);
        }
        Ok(Self {
            socket: Arc::new(socket),
            ufrag: super::sdp::generate_ice_ufrag(),
            pwd: super::sdp::generate_ice_pwd(),
            candidates,
            identity: DtlsIdentity::generate()?,
        })
    }

    /// Our data line in the answer: Teams' x-data with SCTP, our candidates,
    /// our DTLS role, and our data source as its SSRC.
    pub fn section(&self, mid: &str, setup: &str, ssrc: u32) -> String {
        let port = self.socket.local_addr().map(|a| a.port()).unwrap_or(9);
        let addr = self
            .candidates
            .iter()
            .find(|c| c.candidate_type == ice::CandidateType::ServerReflexive)
            .or(self.candidates.first())
            .map(|c| c.address.clone())
            .unwrap_or_else(|| "0.0.0.0".into());
        let line = super::meeting_media::data_line(
            port,
            &addr,
            &self.ufrag,
            &self.pwd,
            &self.identity.fingerprint,
            ssrc,
            mid,
            setup,
        );
        let candidates: String = self
            .candidates
            .iter()
            .map(|c| format!("a={}\r\n", c.to_sdp_line()))
            .collect();
        let c = format!("c=IN IP4 {addr}\r\n");
        line.replacen(&c, &(c.clone() + &candidates), 1)
    }

    /// Find the peer's data line with ICE (`controlling` as in the call),
    /// run DTLS (`dtls_client`: our role) and open the data channel in it.
    /// Messages queue until it's open; the events end with Closed if it
    /// never comes up.
    pub fn start(
        self,
        theirs: RemoteLine,
        controlling: bool,
        dtls_client: bool,
    ) -> (
        DataSender,
        tokio::sync::mpsc::UnboundedReceiver<DataEvent>,
        DataLink,
    ) {
        let (sender, events, pending) = datachannel::later();
        let (dtls_tx, dtls_rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(DTLS_QUEUE);
        let (peer_tx, mut peer_rx) = tokio::sync::mpsc::channel::<SocketAddr>(8);
        let pending_checks = ice::PendingChecks::default();
        let username = format!("{}:{}", theirs.ufrag, self.ufrag);
        let tie_breaker: u64 = rand_u64();
        let mut tasks = Vec::new();

        // Everything that comes in: checks (ours answered, theirs noted)
        // and DTLS.
        {
            let (socket, local_pwd, remote_pwd, pending_checks) = (
                self.socket.clone(),
                self.pwd.clone(),
                theirs.pwd.clone(),
                pending_checks.clone(),
            );
            let their_ufrag = theirs.ufrag.clone();
            tasks.push(tokio::spawn(async move {
                let mut buf = vec![0u8; 65536];
                let mut announced = std::collections::HashSet::<SocketAddr>::new();
                loop {
                    let Ok((len, from)) = socket.recv_from(&mut buf).await else {
                        continue;
                    };
                    let data = &buf[..len];
                    match data.first().copied().unwrap_or(255) {
                        0..=3 => {
                            let signed = ice::is_stun_request(data)
                                && ice::answer_check(&socket, data, from, &local_pwd).await;
                            let theirs = signed && ice::check_is_from(data, &their_ufrag);
                            if (theirs || pending_checks.answered(data, &remote_pwd))
                                && announced.len() < 8
                                && announced.insert(from)
                            {
                                tracing::info!(%from, their_check = theirs, "1:1 data line: ICE path");
                                let _ = peer_tx.try_send(from);
                            }
                        }
                        20..=63 => {
                            let _ = dtls_tx.try_send(data.to_vec());
                        }
                        _ => {}
                    }
                }
            }));
        }

        let socket = self.socket.clone();
        let identity = self.identity;
        let pwd = theirs.pwd.clone();
        tasks.push(tokio::spawn(async move {
            let targets: Vec<SocketAddr> = theirs
                .candidates
                .iter()
                .filter_map(ice::IceCandidate::socket_addr)
                .collect();
            let checks = {
                let (socket, username, pwd, pending_checks) = (
                    socket.clone(),
                    username.clone(),
                    pwd.clone(),
                    pending_checks.clone(),
                );
                tokio::spawn(async move {
                    for _ in 0..40 {
                        for t in &targets {
                            let txn = ice::generate_transaction_id();
                            let req = ice::build_ice_binding_request(
                                &txn,
                                &username,
                                pwd.as_bytes(),
                                1694498815,
                                controlling,
                                tie_breaker,
                            );
                            pending_checks.sent(txn);
                            let _ = socket.send_to(&req, t).await;
                        }
                        tokio::time::sleep(Duration::from_millis(500)).await;
                    }
                })
            };
            let peer = tokio::time::timeout(ICE_TIMEOUT, peer_rx.recv()).await;
            checks.abort();
            let Ok(Some(peer)) = peer else {
                tracing::warn!("1:1 data line: ICE found no path");
                pending.fail();
                return;
            };
            tracing::info!(%peer, dtls_client, "1:1 data line: ICE connected");
            // Consent freshness on the path.
            let consent = {
                let (socket, username, pwd, pending_checks) = (
                    socket.clone(),
                    username.clone(),
                    pwd.clone(),
                    pending_checks.clone(),
                );
                tokio::spawn(async move {
                    loop {
                        tokio::time::sleep(CONSENT_INTERVAL).await;
                        let txn = ice::generate_transaction_id();
                        let req = ice::build_ice_binding_request(
                            &txn,
                            &username,
                            pwd.as_bytes(),
                            1694498815,
                            controlling,
                            tie_breaker,
                        );
                        pending_checks.sent(txn);
                        let _ = socket.send_to(&req, peer).await;
                    }
                })
            };
            let expected = theirs.fingerprint.clone();
            let session = tokio::task::spawn_blocking(move || {
                super::webrtc_audio::dtls_session(
                    socket,
                    peer,
                    dtls_rx,
                    &identity,
                    &expected,
                    dtls_client,
                )
            })
            .await;
            match session {
                Ok(Ok(mut dtls)) => {
                    tracing::info!("1:1 data line: DTLS up");
                    dtls.get_mut().set_wait(datachannel::RECV_WAIT);
                    // RFC 8832: the DTLS client's channels are even.
                    let stream = if dtls_client { 0 } else { 1 };
                    pending.start(dtls, super::meeting_media::DATA_LABEL, stream);
                    // Consent goes on as long as the call's tasks do.
                    let _ = consent.await;
                }
                Ok(Err(e)) => {
                    tracing::warn!("1:1 data line: DTLS failed: {e:#}");
                    consent.abort();
                    pending.fail();
                }
                Err(e) => {
                    tracing::warn!("1:1 data line: DTLS task failed: {e}");
                    consent.abort();
                    pending.fail();
                }
            }
        }));
        (sender, events, DataLink { tasks })
    }
}

fn rand_u64() -> u64 {
    let mut b = [0u8; 8];
    openssl::rand::rand_bytes(&mut b).unwrap_or_default();
    u64::from_ne_bytes(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Teams desktop's data line in a 1:1 re-offer: its own candidates, the
    /// session's ICE credentials and fingerprint.
    #[test]
    fn reads_the_offers_data_line() {
        let offer = "v=0\r\no=- 1 3 IN IP4 127.0.0.1\r\na=ice-ufrag:sessU\r\na=ice-pwd:sessP\r\n\
a=fingerprint:sha-256 11:22\r\n\
m=audio 3480 RTP/SAVP 111\r\na=candidate:1 1 UDP 100 10.0.0.5 50011 typ host\r\na=mid:1\r\n\
m=x-data 3481 RTP/SAVP 127 126\r\na=candidate:2 1 UDP 90 10.0.0.5 50054 typ host\r\n\
a=candidate:3 2 UDP 90 10.0.0.5 50055 typ host\r\na=ice-ufrag:dataU\r\na=mid:3\r\na=label:data\r\n";
        let line = RemoteLine::parse(offer, "3").unwrap();
        assert_eq!(line.ufrag, "dataU", "the line's own ufrag wins");
        assert_eq!(line.pwd, "sessP", "else the session's");
        assert_eq!(line.fingerprint, "sha-256 11:22");
        assert_eq!(line.candidates.len(), 1, "UDP component 1 only");
        assert_eq!(line.candidates[0].port, 50054);
        assert!(line.we_are_dtls_client());
        assert!(RemoteLine::parse(offer, "9").is_none());
        let active = offer.replace("a=label:data", "a=label:data\r\na=setup:active");
        assert!(
            !RemoteLine::parse(&active, "3")
                .unwrap()
                .we_are_dtls_client()
        );
    }

    /// Two of our transports find each other with ICE, run DTLS and carry
    /// data channel messages, as OST and a Teams peer do on the data line.
    #[tokio::test]
    async fn two_data_lines_connect_and_carry_messages() {
        let a = DataTransport::prepare().await.unwrap();
        let b = DataTransport::prepare().await.unwrap();
        let line = |t: &DataTransport| {
            let s = t.section("3", "actpass", 5);
            let sdp = format!("v=0\r\n{s}");
            let mut l = RemoteLine::parse(&sdp, "3").unwrap();
            // Loopback, whatever the host's own address.
            l.candidates
                .retain(|c| c.candidate_type == ice::CandidateType::Host);
            for c in &mut l.candidates {
                c.address = "127.0.0.1".into();
            }
            l
        };
        let (la, lb) = (line(&a), line(&b));
        let (tx_a, mut ev_a, _link_a) = a.start(lb, true, true);
        let (tx_b, mut ev_b, _link_b) = b.start(la, false, false);
        async fn next(
            e: &mut tokio::sync::mpsc::UnboundedReceiver<DataEvent>,
        ) -> Option<DataEvent> {
            tokio::time::timeout(Duration::from_secs(15), e.recv())
                .await
                .unwrap()
        }
        assert_eq!(next(&mut ev_a).await, Some(DataEvent::Open));
        assert_eq!(next(&mut ev_b).await, Some(DataEvent::Open));
        tx_a.send(b"from a".to_vec());
        assert_eq!(
            next(&mut ev_b).await,
            Some(DataEvent::Message(b"from a".to_vec()))
        );
        tx_b.send(b"from b".to_vec());
        assert_eq!(
            next(&mut ev_a).await,
            Some(DataEvent::Message(b"from b".to_vec()))
        );
    }
}
