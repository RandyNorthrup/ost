// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The tray icon on a private session bus, with a stand-in for the bar that
//! shows it, over a restart of that bus. Ignored unless built for the
//! Coverage workflow (`--cfg ost_coverage`, which installs dbus-daemon);
//! elsewhere, run with `--include-ignored`.

use super::*;
use crate::message_bus::fixture_tests::Bus;
use std::collections::HashMap;
use teams_cli::test_support::own_session;
use tokio::sync::mpsc;

/// The bar's side (StatusNotifierWatcher): the items that register, by the
/// name they're reached at.
struct Bar(mpsc::UnboundedSender<String>);

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Bar {
    fn register_status_notifier_item(&self, item: &str) {
        self.0.send(item.to_owned()).unwrap();
    }
    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        true
    }
}

async fn bar(bus: &Bus) -> (zbus::Connection, mpsc::UnboundedReceiver<String>) {
    let (tx, items) = mpsc::unbounded_channel();
    let conn = bus.connect()().await.expect("the bar's connection");
    conn.object_server()
        .at("/StatusNotifierWatcher", Bar(tx))
        .await
        .unwrap();
    conn.request_name("org.kde.StatusNotifierWatcher")
        .await
        .unwrap();
    (conn, items)
}

/// The labels in the menu of `item`, as the bar reads them.
async fn labels(bar: &zbus::Connection, item: &str) -> Vec<String> {
    type Row = (i32, HashMap<String, zbus::OwnedVariant>);
    let reply = bar
        .call_method(
            Some(item),
            "/MenuBar",
            Some("com.canonical.dbusmenu"),
            "GetGroupProperties",
            &(Vec::<i32>::new(), vec!["label"]),
        )
        .await
        .expect("the item's menu");
    let rows: Vec<Row> = reply.body().deserialize().unwrap();
    rows.into_iter()
        .filter_map(|(_, mut row)| String::try_from(row.remove("label")?).ok())
        .collect()
}

async fn soon<T>(what: &str, f: impl Future<Output = Option<T>>) -> T {
    tokio::time::timeout(Duration::from_secs(20), f)
        .await
        .unwrap_or_else(|_| panic!("{what}: not in 20 s"))
        .unwrap_or_else(|| panic!("{what}: never"))
}

fn status(label: &str) -> Shown {
    Shown {
        name_line: "OST Test 1".into(),
        kind: "busy".into(),
        status_label: label.into(),
    }
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon (the Coverage job installs it)"
)]
async fn the_tray_icon_is_back_after_the_message_bus_was_restarted() {
    let Some(dir) =
        own_session("tray::bus_tests::the_tray_icon_is_back_after_the_message_bus_was_restarted")
    else {
        return;
    };
    let mut bus = Bus::start_in(dir).await;
    let (conn, mut items) = bar(&bus).await;
    let (show, shown) = watch::channel(status("In a meeting"));
    let (actions, _asked) = mpsc::unbounded_channel();
    let (tx, mut missing) = mpsc::unbounded_channel();
    let task = tokio::spawn(keep(shown, actions, move |m| tx.send(m).unwrap()));
    let item = soon("the icon", items.recv()).await;
    assert!(!soon("told of it", missing.recv()).await, "there is a tray");
    let menu = labels(&conn, &item).await;
    assert!(menu.contains(&"In a meeting".to_owned()), "{menu:?}");

    bus.stop();
    // No bar to be found: closing the window quits meanwhile.
    assert!(soon("told of the loss", missing.recv()).await, "no tray");
    show.send(status("Away")).unwrap();
    bus.start_again().await;
    let (conn, mut items) = bar(&bus).await;
    let item = soon("the icon again", items.recv()).await;
    while soon("told of it", missing.recv()).await {}
    let menu = labels(&conn, &item).await;
    assert!(menu.contains(&"Away".to_owned()), "{menu:?}");
    task.abort();
}
