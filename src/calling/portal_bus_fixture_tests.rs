// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The portal's connection against the device fixtures' mock portal
//! (tools/coverage/mock_portal.py) on a private session bus, which is
//! restarted under it. The mock refuses a connection that hasn't named OST.
//! Ignored unless built for the Coverage workflow (`--cfg ost_coverage`,
//! which installs dbus-daemon and Python's D-Bus and GLib bindings);
//! elsewhere, run with `--include-ignored`.

use super::*;
use crate::calling::global_shortcuts::fixture_tests::Bus;

/// The camera asked for on `portal`'s connection, as OST does. (No answer
/// is an error too: what's broken here waits for good.)
async fn camera_asked(portal: &PortalBus) -> anyhow::Result<()> {
    let asked = async {
        let camera = ashpd::desktop::camera::Camera::with_connection(portal.get().await?).await?;
        camera
            .request_access(Default::default())
            .await?
            .response()?;
        anyhow::Ok(())
    };
    tokio::time::timeout(Duration::from_secs(5), asked).await?
}

/// The connection on `portal` once OST has noticed that `old` ended.
async fn noticed(old: &zbus::Connection) {
    tokio::time::timeout(Duration::from_secs(5), old.closed())
        .await
        .expect("the connection's end is noticed");
}

#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn the_portal_answers_again_after_the_message_bus_was_restarted() {
    let mut bus = Bus::start().await;
    let portal = bus.portal_bus();
    camera_asked(&portal).await.expect("before the restart");
    let old = portal.get().await.unwrap();
    assert_eq!(
        portal.get().await.unwrap().unique_name(),
        old.unique_name(),
        "one connection for all while it's open"
    );
    bus.stop().await;
    noticed(&old).await;
    assert!(
        camera_asked(&portal).await.is_err(),
        "no bus, and it says so"
    );
    bus.start_again().await;
    bus.start_portal().await;
    camera_asked(&portal).await.expect("after the restart");
}

/// OST can be quicker than the portal after a restart (or when the session
/// starts): it's named by the next request then, or the portal would refuse
/// it for the rest of the run.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn ost_is_named_to_a_portal_that_comes_later() {
    let mut bus = Bus::start().await;
    bus.stop_portal().await;
    let portal = bus.portal_bus();
    let early = portal.get().await.expect("a bus without a portal");
    bus.start_portal().await;
    camera_asked(&portal)
        .await
        .expect("the portal is there now");
    let now = portal.get().await.unwrap();
    assert_eq!(now.unique_name(), early.unique_name());
}

/// The desktop's portal alone was restarted (an update does that): the new
/// one is told whose the connection is, or it would refuse OST for the rest
/// of the run.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn ost_is_named_to_a_restarted_portal() {
    let mut bus = Bus::start().await;
    let portal = bus.portal_bus();
    camera_asked(&portal).await.expect("before the restart");
    let old = portal.get().await.unwrap();
    bus.stop_portal().await;
    bus.start_portal().await;
    camera_asked(&portal).await.expect("the new portal");
    let now = portal.get().await.unwrap();
    assert_eq!(now.unique_name(), old.unique_name());
}

/// What sharing your screen and giving control of it end with. The mock's
/// dialogs are cancelled: whoever hears that got as far as the dialog.
#[cfg(feature = "screencast")]
async fn share_and_control_asked() -> [String; 2] {
    use crate::calling::{remote_input::Injector, screencast};
    let asked = async {
        let share = screencast::ScreenCapture::start().await.err();
        let control = Injector::start(screencast::Source::Screen).await.err();
        [share, control].map(|e| e.expect("nothing is shared here").to_string())
    };
    tokio::time::timeout(Duration::from_secs(10), asked)
        .await
        .expect("an answer, or an error")
}

/// Sharing your screen and giving control of it get to the desktop's dialog
/// again after the message bus was restarted, on the one connection OST
/// has for them ([`connection`]).
#[cfg(feature = "screencast")]
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn sharing_and_control_ask_again_after_the_message_bus_was_restarted() {
    let Some(dir) = crate::test_support::own_session(
        "calling::portal_bus::fixture_tests::sharing_and_control_ask_again_after_the_message_bus_was_restarted",
    ) else {
        return;
    };
    let cancelled = ["Sharing was cancelled", "Control wasn't allowed"];
    let mut bus = Bus::start_in(dir).await;
    bus.start_portal().await;
    assert_eq!(share_and_control_asked().await, cancelled, "at first");
    let old = connection().await.unwrap();
    bus.stop().await;
    noticed(&old).await;
    assert_eq!(
        share_and_control_asked().await,
        [
            "The desktop's screen-sharing portal isn't available",
            "The desktop's remote control portal isn't available"
        ],
        "no bus, and it says so"
    );
    bus.start_again().await;
    bus.start_portal().await;
    assert_eq!(
        share_and_control_asked().await,
        cancelled,
        "after the restart"
    );
}

/// Whoever asks first may do so on a runtime that ends right after it, as
/// the sign-in's Secret portal did (TASK-1325).
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn the_connection_outlives_the_runtime_that_asked_first() {
    let bus = Bus::start().await;
    let portal = bus.portal_bus();
    let first = portal.clone();
    let made = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(first.get()).expect("the first connection")
    })
    .join()
    .unwrap();
    camera_asked(&portal).await.expect("on another runtime");
    let now = portal.get().await.unwrap();
    assert_eq!(
        now.unique_name(),
        made.unique_name(),
        "still open for whoever holds it"
    );
}

/// Two callers that ask first at the same moment each make a runtime: one
/// is kept for both, and the other goes without a panic.
#[tokio::test]
async fn the_slower_of_two_first_callers_lets_its_runtime_go() {
    let make = || {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .build()
            .unwrap()
    };
    let slot = OnceLock::new();
    let first = kept(&slot, make()).unwrap().handle().id();
    let second = kept(&slot, make()).unwrap().handle().id();
    assert_eq!(first, second, "one runtime for both");
    slot.into_inner().unwrap().shutdown_background();
}
