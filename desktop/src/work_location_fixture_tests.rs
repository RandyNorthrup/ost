// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Work location's NetworkManager on a private bus that goes away
//! (message_bus's fixture tests say what these need).

use super::*;
use crate::message_bus::fixture_tests::Bus;

/// A lost connection isn't "offline" and isn't silence either: the network
/// can't be told, NetworkManager counts as gone, and the next connection
/// works.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon (the Coverage job's fixtures)"
)]
async fn a_lost_message_bus_counts_as_network_manager_gone() {
    let mut bus = Bus::start().await;
    let _nm = bus.network_manager(70).await;
    let mut w = System::on(bus.connect());
    assert!(!w.connected());
    w.connect().await;
    assert!(w.connected());
    assert_eq!(
        w.network().await,
        Some(Network::Offline),
        "no connection up"
    );
    bus.stop();
    let gone = async { while w.changed().await.is_some() {} };
    tokio::time::timeout(Duration::from_secs(20), gone)
        .await
        .expect("the loss noticed");
    assert_eq!(w.network().await, None, "not known");
    w.disconnect();
    assert!(!w.connected());
    bus.start_again().await;
    let _nm = bus.network_manager(70).await;
    w.connect().await;
    assert_eq!(w.network().await, Some(Network::Offline));
}
