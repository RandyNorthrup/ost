// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call's media transport: its UDP socket, and the TURN allocation its
//! relay candidate stands for. Everything a WebRTC call sends and receives
//! (ICE checks and their answers, DTLS, RTP and RTCP for audio, video and
//! sharing) goes through [`MediaSocket`], to and from a [`Route`]: an
//! address reached straight from the socket, or through the relay.
//!
//! A route through the relay is a pair ICE checked from our relay
//! candidate. Its datagrams go out as ChannelData once a channel is bound
//! to the peer, as Send indications before; the relay's ChannelData and
//! Data indications come back as the peer's datagrams, from that peer's
//! relayed route.

use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;

use tokio::net::UdpSocket;

use super::ice;
use super::turn::TurnClient;

/// Where a datagram goes or came from: an address, straight from the
/// socket or through our relay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Route {
    pub addr: SocketAddr,
    /// Through our TURN relay (from our relay candidate).
    pub relayed: bool,
}

impl Route {
    pub fn direct(addr: SocketAddr) -> Self {
        Self {
            addr,
            relayed: false,
        }
    }

    pub fn relayed(addr: SocketAddr) -> Self {
        Self {
            addr,
            relayed: true,
        }
    }
}

impl From<SocketAddr> for Route {
    fn from(addr: SocketAddr) -> Self {
        Self::direct(addr)
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.relayed {
            write!(f, "{} (through our relay)", self.addr)
        } else {
            write!(f, "{}", self.addr)
        }
    }
}

/// A call's media socket and, when gathering got one, its relay.
pub struct MediaSocket {
    udp: Arc<UdpSocket>,
    relay: Option<Arc<TurnClient>>,
    /// Teams' `relay` ICE transport policy: nothing goes or counts
    /// straight from the socket, only through the relay.
    relay_only: bool,
}

impl From<Arc<UdpSocket>> for MediaSocket {
    fn from(udp: Arc<UdpSocket>) -> Self {
        Self::new(udp, None)
    }
}

impl MediaSocket {
    pub fn new(udp: Arc<UdpSocket>, relay: Option<Arc<TurnClient>>) -> Self {
        Self {
            udp,
            relay,
            relay_only: false,
        }
    }

    /// Under Teams' `relay` policy (with a relay): datagrams straight to
    /// or from the socket are refused and dropped.
    pub fn relay_only(mut self, on: bool) -> Self {
        self.relay_only = on && self.relay.is_some();
        self
    }

    /// The relay, when this call has one.
    pub fn relay(&self) -> Option<&Arc<TurnClient>> {
        self.relay.as_ref()
    }

    /// The next datagram, from the socket or through the relay, and its
    /// route. (One reader: the call's receive loop.)
    pub async fn recv_from(&self, buf: &mut [u8]) -> std::io::Result<(usize, Route)> {
        let Some(relay) = &self.relay else {
            let (n, from) = self.udp.recv_from(buf).await?;
            return Ok((n, Route::direct(from)));
        };
        loop {
            let relayed = tokio::select! {
                r = self.udp.recv_from(buf) => {
                    let (n, from) = r?;
                    // (Under the relay policy the socket is drained, its
                    // datagrams dropped.)
                    if self.relay_only {
                        continue;
                    }
                    return Ok((n, Route::direct(from)));
                }
                got = relay.recv() => got,
            };
            return match relayed {
                Some((peer, data)) => {
                    let n = data.len().min(buf.len());
                    buf[..n].copy_from_slice(&data[..n]);
                    Ok((n, Route::relayed(peer)))
                }
                // The relay is gone: the socket still works (not under
                // the relay policy: nothing more comes).
                None if self.relay_only => std::future::pending().await,
                None => {
                    let (n, from) = self.udp.recv_from(buf).await?;
                    Ok((n, Route::direct(from)))
                }
            };
        }
    }

    /// Send `buf` along `to`.
    pub async fn send_to(&self, buf: &[u8], to: Route) -> std::io::Result<usize> {
        match (to.relayed, &self.relay) {
            (false, _) if self.relay_only => Err(std::io::ErrorKind::PermissionDenied.into()),
            (false, _) => self.udp.send_to(buf, to.addr).await,
            (true, Some(relay)) => relay.send_to(buf, to.addr).await,
            (true, None) => Err(std::io::ErrorKind::NotConnected.into()),
        }
    }

    /// [`Self::send_to`] without waiting (from the DTLS thread): a full
    /// buffer gives `WouldBlock` (the socket) or drops it (the relay).
    pub fn try_send_to(&self, buf: &[u8], to: Route) -> std::io::Result<usize> {
        match (to.relayed, &self.relay) {
            (false, _) if self.relay_only => Err(std::io::ErrorKind::PermissionDenied.into()),
            (false, _) => self.udp.try_send_to(buf, to.addr),
            (true, Some(relay)) => relay.try_send_to(buf, to.addr),
            (true, None) => Err(std::io::ErrorKind::NotConnected.into()),
        }
    }

    /// Answer the peer's check in `data` (from `from`) along the route it
    /// came, if it is signed with our password; whether it was.
    pub async fn answer_check(&self, data: &[u8], from: Route, local_pwd: &str) -> bool {
        let Some(answer) = ice::check_answer(data, from.addr, local_pwd) else {
            return false;
        };
        if let Err(e) = self.send_to(&answer, from).await {
            tracing::debug!("Failed to send STUN response to {}: {}", from, e);
        }
        true
    }
}

#[cfg(test)]
#[path = "media_socket_tests.rs"]
mod tests;
