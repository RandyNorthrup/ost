// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The app's secret from a stand-in Secret portal: the device fixtures' mock
//! portal (tools/coverage/mock_portal.py) on a private session bus. Ignored
//! unless built for the Coverage workflow (`--cfg ost_coverage`, which
//! installs dbus-daemon and Python's D-Bus and GLib bindings); elsewhere, run
//! with `--include-ignored`.

use super::*;
use crate::calling::global_shortcuts::fixture_tests::Bus;

/// The Flatpak reads its sign-in with the Secret portal's secret at every
/// start, before anything else asks a portal. The screen share, the camera
/// and the call keys, which ask on one shared connection
/// (`calling::portal_bus`), still get their portal after it. In a child
/// process: that connection is one per process, and the session bus is the
/// environment's.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and the mock portal (the Coverage job's fixtures)"
)]
async fn the_other_portals_still_answer_after_the_secret_was_read() {
    let bus = Bus::start().await;
    let out = tokio::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "config::portal_secret::bus_tests::secret_then_other_portals_child",
            "--ignored",
            "--nocapture",
        ])
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        .env("OST_TEST_SECRET_CHILD", "1")
        .output()
        .await
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    let said = format!("{said}{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("1 passed"),
        "the child test didn't run: {said}"
    );
}

#[test]
#[ignore = "run by the_other_portals_still_answer_after_the_secret_was_read, in a child process"]
fn secret_then_other_portals_child() {
    if std::env::var_os("OST_TEST_SECRET_CHILD").is_none() {
        return;
    }
    let secret = retrieve().expect("the mock portal's secret");
    assert_eq!(secret, (0..64).collect::<Vec<u8>>());
    // OST's runtime, as at every start.
    let rt = tokio::runtime::Runtime::new().unwrap();
    let present = rt.block_on(async {
        let asked = async {
            let bus = crate::calling::portal_bus::connection().await?;
            ashpd::desktop::camera::Camera::with_connection(bus)
                .await?
                .is_present()
                .await
        };
        tokio::time::timeout(Duration::from_secs(10), asked).await
    });
    assert!(
        matches!(present, Ok(Ok(true))),
        "the camera's portal after the secret's: {present:?}"
    );
}
