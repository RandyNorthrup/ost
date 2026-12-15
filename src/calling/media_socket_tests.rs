// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The media socket straight and through the loopback relay (super::
//! super::turn::loopback): datagrams both ways on each route, checks
//! answered along the route they came, and a relayed route without a
//! relay refused.

use super::*;
use crate::calling::turn::loopback::{self, LoopbackTurn};
use std::time::Duration;

async fn recv(s: &MediaSocket) -> (Vec<u8>, Route) {
    let mut buf = [0u8; 2048];
    let (n, from) = tokio::time::timeout(Duration::from_secs(5), s.recv_from(&mut buf))
        .await
        .expect("a datagram in time")
        .unwrap();
    (buf[..n].to_vec(), from)
}

#[test]
fn routes_say_how_they_go() {
    let a: SocketAddr = "192.0.2.4:5000".parse().unwrap();
    assert_eq!(Route::from(a), Route::direct(a));
    assert!(!Route::direct(a).relayed && Route::relayed(a).relayed);
    assert_ne!(Route::direct(a), Route::relayed(a));
    assert_eq!(Route::direct(a).to_string(), "192.0.2.4:5000");
    assert_eq!(
        Route::relayed(a).to_string(),
        "192.0.2.4:5000 (through our relay)"
    );
}

#[tokio::test]
async fn without_a_relay_the_socket_is_all() {
    let udp = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let ours = udp.local_addr().unwrap();
    let s = MediaSocket::from(udp);
    assert!(s.relay().is_none());
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let them = peer.local_addr().unwrap();
    s.send_to(b"hi", Route::direct(them)).await.unwrap();
    s.try_send_to(b"there", them.into()).unwrap();
    let mut buf = [0u8; 64];
    assert_eq!(peer.recv_from(&mut buf).await.unwrap(), (2, ours));
    assert_eq!(peer.recv_from(&mut buf).await.unwrap(), (5, ours));
    peer.send_to(b"back", ours).await.unwrap();
    assert_eq!(recv(&s).await, (b"back".to_vec(), Route::direct(them)));
    // No relay: nothing goes through one.
    for e in [
        s.send_to(b"x", Route::relayed(them)).await.unwrap_err(),
        s.try_send_to(b"x", Route::relayed(them)).unwrap_err(),
    ] {
        assert_eq!(e.kind(), std::io::ErrorKind::NotConnected);
    }
}

/// Through the relay: the peer's datagrams come from its relayed route,
/// ours reach it from the relayed address, and its ICE check is answered
/// back through the relay (a direct one straight).
#[tokio::test]
async fn relayed_routes_go_through_the_relay() {
    let relay = LoopbackTurn::start();
    let client = crate::calling::turn::allocate_at(&relay.udp(), loopback::USER, loopback::pass())
        .await
        .unwrap();
    let relayed = client.relay_addr().unwrap();
    let udp = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let ours = udp.local_addr().unwrap();
    let s = MediaSocket::new(udp, Some(Arc::new(client)));
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let them = peer.local_addr().unwrap();
    assert_eq!(s.relay().unwrap().create_permissions(&[them]).await, 1);

    s.send_to(b"via", Route::relayed(them)).await.unwrap();
    s.try_send_to(b"via-try", Route::relayed(them)).unwrap();
    let mut buf = [0u8; 2048];
    for want in [&b"via"[..], b"via-try"] {
        let (n, from) = peer.recv_from(&mut buf).await.unwrap();
        assert_eq!((&buf[..n], from), (want, relayed));
    }
    peer.send_to(b"to-relay", relayed).await.unwrap();
    assert_eq!(recv(&s).await, (b"to-relay".to_vec(), Route::relayed(them)));
    peer.send_to(b"to-socket", ours).await.unwrap();
    assert_eq!(recv(&s).await, (b"to-socket".to_vec(), Route::direct(them)));

    // The peer's check (signed with our password) through the relay is
    // answered through it: the answer names the peer's address as the
    // relay saw it.
    let pwd = uuid::Uuid::new_v4().simple().to_string();
    let txn = [4u8; 12];
    let check = ice::build_ice_binding_request(&txn, "us:them", pwd.as_bytes(), 1, true, 7);
    peer.send_to(&check, relayed).await.unwrap();
    let (data, from) = recv(&s).await;
    assert_eq!(from, Route::relayed(them));
    assert!(s.answer_check(&data, from, &pwd).await);
    let (n, at) = peer.recv_from(&mut buf).await.unwrap();
    assert_eq!(at, relayed);
    assert_eq!(ice::get_transaction_id(&buf[..n]), Some(txn));
    assert_eq!(ice::parse_binding_response(&buf[..n]), Some(them));
    // One not signed with our password gets nothing (another password,
    // made at run time: tests keep no fixed keys).
    let other = uuid::Uuid::new_v4().simple().to_string();
    assert!(!s.answer_check(&data, from, &other).await);
    assert_eq!(relay.counts().to_peers, 3);
}

/// Under Teams' relay policy nothing goes straight from the socket, and
/// what comes straight to it is dropped: only the relay counts.
#[tokio::test]
async fn under_the_relay_policy_only_the_relay_counts() {
    let relay = LoopbackTurn::start();
    let client = crate::calling::turn::allocate_at(&relay.udp(), loopback::USER, loopback::pass())
        .await
        .unwrap();
    let relayed = client.relay_addr().unwrap();
    let udp = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let ours = udp.local_addr().unwrap();
    let s = MediaSocket::new(udp.clone(), Some(Arc::new(client))).relay_only(true);
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let them = peer.local_addr().unwrap();
    assert_eq!(s.relay().unwrap().create_permissions(&[them]).await, 1);
    for e in [
        s.send_to(b"x", Route::direct(them)).await.unwrap_err(),
        s.try_send_to(b"x", Route::direct(them)).unwrap_err(),
    ] {
        assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
    }
    // Straight to the socket: dropped; through the relay: taken.
    peer.send_to(b"straight", ours).await.unwrap();
    peer.send_to(b"relayed", relayed).await.unwrap();
    assert_eq!(recv(&s).await, (b"relayed".to_vec(), Route::relayed(them)));
    s.send_to(b"back", Route::relayed(them)).await.unwrap();
    let mut buf = [0u8; 64];
    let (n, from) = peer.recv_from(&mut buf).await.unwrap();
    assert_eq!((&buf[..n], from), (&b"back"[..], relayed));
    // Without a relay the policy can't apply: the socket works as ever.
    let plain = MediaSocket::new(udp, None).relay_only(true);
    plain.send_to(b"y", Route::direct(them)).await.unwrap();
}
