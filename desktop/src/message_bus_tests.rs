// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Keeping what OST follows over a lost connection: on socket pairs instead
//! of a bus, and its pauses and log lines on made-up times.

use super::*;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

/// A connection as OST has one to a bus (a socket pair, no bus daemon), and
/// its other end.
pub(super) async fn pair() -> (zbus::Connection, zbus::Connection) {
    let (ours, other) = std::os::unix::net::UnixStream::pair().unwrap();
    let other = zbus::connection::Builder::unix_stream(other)
        .server(zbus::Guid::generate())
        .p2p()
        .build();
    let ours = zbus::connection::Builder::unix_stream(ours).p2p().build();
    let (ours, other) = futures::join!(ours, other);
    (ours.unwrap(), other.unwrap())
}

/// Connects to a new [`pair`] each time; the other ends go to the receiver.
pub(super) fn pairs() -> (Connect, mpsc::UnboundedReceiver<zbus::Connection>) {
    let (tx, others) = mpsc::unbounded_channel();
    let connect: Connect = Box::new(move || {
        let tx = tx.clone();
        Box::pin(async move {
            let (ours, other) = pair().await;
            tx.send(other).unwrap();
            Ok(ours)
        })
    });
    (connect, others)
}

pub(super) async fn soon<T>(what: &str, f: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(20), f)
        .await
        .unwrap_or_else(|_| panic!("{what}: not in 20 s"))
}

/// Something that never says anything again once it's followed, as a
/// property's stream on a connection that ended.
struct Silent(mpsc::UnboundedSender<()>);

impl Follow for Silent {
    fn what(&self) -> &'static str {
        "the test"
    }

    async fn follow(&mut self, _bus: &zbus::Connection, up: &mut Up<'_>) -> zbus::Result<()> {
        up.following();
        self.0.send(()).unwrap();
        std::future::pending().await
    }
}

#[tokio::test]
async fn a_lost_connection_is_noticed_and_made_again() {
    let (connect, mut others) = pairs();
    let (tx, mut followed) = mpsc::unbounded_channel();
    let task = tokio::spawn(keep(connect, Silent(tx)));
    for n in 1..=2 {
        let other = soon("a connection", others.recv()).await.unwrap();
        soon("followed", followed.recv()).await.unwrap();
        assert!(others.try_recv().is_err(), "{n}: one connection at a time");
        other.close().await.unwrap();
    }
    let _third = soon("a third", others.recv()).await.unwrap();
    soon("followed", followed.recv()).await.unwrap();
    task.abort();
}

#[tokio::test(start_paused = true)]
async fn a_bus_that_is_gone_is_tried_less_and_less_often() {
    let tries = Arc::new(Mutex::new(Vec::new()));
    let seen = tries.clone();
    let connect: Connect = Box::new(move || {
        seen.lock().unwrap().push(Instant::now());
        Box::pin(async { Err(zbus::Error::Failure("no bus".into())) })
    });
    let (tx, mut followed) = mpsc::unbounded_channel();
    let task = tokio::spawn(keep(connect, Silent(tx)));
    tokio::time::sleep(Duration::from_secs(1200)).await;
    task.abort();
    let tries = tries.lock().unwrap();
    let pauses: Vec<u64> = tries.windows(2).map(|w| (w[1] - w[0]).as_secs()).collect();
    assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300]);
    assert!(followed.try_recv().is_err(), "nothing to follow");
}

fn at(start: Instant, secs: u64) -> Instant {
    start + Duration::from_secs(secs)
}

/// Not there at all (no NetworkManager, no logind): one line, however long.
#[test]
fn what_is_never_there_is_said_once() {
    let (mut p, t) = (Pace::default(), Instant::now());
    assert_eq!(p.ended(false, t), Some(1));
    for s in 1..500 {
        assert_eq!(p.ended(false, at(t, s * 30)), None);
    }
    assert_eq!(p.pause(), NEVER_THERE_PAUSE);
    assert!(p.following(), "there at last: said");
    assert!(!p.following(), "once");
    for s in 500..600 {
        p.ended(false, at(t, s * 30));
    }
    assert_eq!(p.pause(), LONGEST_PAUSE, "lost, so it can come back");
}

/// Lost and back again and again: one pair of lines a minute, which counts
/// the losses since the last.
#[test]
fn a_connection_lost_over_and_over_does_not_fill_the_log() {
    let (mut p, t) = (Pace::default(), Instant::now());
    let mut lines = Vec::new();
    for s in 0..180 {
        let back = p.following();
        assert_eq!(p.pause(), FIRST_PAUSE);
        if let Some(times) = p.ended(true, at(t, s)) {
            lines.push((s, times));
        }
        assert_eq!(
            back,
            s == 0 || lines.iter().any(|(at, _)| *at + 1 == s),
            "{s}"
        );
    }
    assert_eq!(lines, [(0, 1), (60, 60), (120, 60)]);
}

/// Lost soon after the last line and not coming back: said all the same, so
/// the log never goes on claiming that it's followed.
#[test]
fn a_loss_that_lasts_is_said_soon_after_another() {
    let (mut p, t) = (Pace::default(), Instant::now());
    p.following();
    assert_eq!(p.ended(true, t), Some(1));
    assert!(p.following());
    assert_eq!(p.ended(true, at(t, 2)), None);
    assert_eq!(p.ended(false, at(t, 3)), None);
    assert_eq!(p.ended(false, at(t, 4)), None);
    assert_eq!(p.ended(false, at(t, 6)), Some(4));
    assert_eq!(p.ended(false, at(t, 10)), None);
    assert!(p.following(), "back: said");
}

/// A connection kept for now and then: the same one while it's open, a new
/// one (said, for what OST serves on it) after it was lost.
#[tokio::test]
async fn a_kept_connection_is_replaced_only_once_it_is_lost() {
    let (connect, mut others) = pairs();
    let slot = tokio::sync::Mutex::new(None);
    let (bus, new) = kept(&slot, &connect).await.unwrap();
    assert!(new);
    let other = others.recv().await.unwrap();
    assert!(!kept(&slot, &connect).await.unwrap().1, "still open");
    assert!(others.try_recv().is_err(), "no second connection");
    other.close().await.unwrap();
    soon("the end noticed", bus.closed()).await;
    let (bus, new) = kept(&slot, &connect).await.unwrap();
    assert!(new && !bus.is_closed());
    // Without a bus there is none to give.
    bus.close().await.unwrap();
    let none: Connect = Box::new(|| Box::pin(async { Err(zbus::Error::Failure("no bus".into())) }));
    assert!(kept(&slot, &none).await.is_err());
}
