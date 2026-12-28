// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The one connection to the message bus that OST asks the desktop's portal
//! on: screen sharing, remote control, the portal's camera and the global
//! call keys (TASK-1307).
//!
//! ashpd has a connection of its own for that, but keeps it for good: once
//! the session bus was restarted, every portal stayed out of reach until OST
//! was started again. And it's made on whichever runtime asks first, and
//! ends with that one (TASK-1325). So every portal is made on [`connection`]
//! (`with_connection`), and clippy.toml doesn't allow ashpd's own.

use std::sync::{Arc, LazyLock, OnceLock};
use std::time::Duration;

use ashpd::zbus;

use crate::message_bus::{Connect, session};

/// The app id the portal knows OST by (its .desktop file).
pub const APP_ID: &str = "io.github.RandyNorthrup.ost";

/// The desktop portal's bus name.
pub(super) const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";

/// How long a request waits for the portal's host registry to answer.
pub(super) const REGISTER_TIMEOUT: Duration = Duration::from_secs(10);

/// The runtime the connection is made on, and works on. It lives as long as
/// OST; a caller's may end sooner.
pub(super) fn runtime() -> std::io::Result<&'static tokio::runtime::Runtime> {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    if let Some(rt) = RT.get() {
        return Ok(rt);
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("ost-portal")
        .enable_all()
        .build()?;
    kept(&RT, rt).ok_or_else(|| std::io::Error::other("the portal's runtime isn't there"))
}

/// The runtime in `slot`: `made`, or the one of a caller that was quicker.
/// (Callers are async, where tokio panics when a runtime is just dropped,
/// so the spare one is let go in the background.)
fn kept(
    slot: &OnceLock<tokio::runtime::Runtime>,
    made: tokio::runtime::Runtime,
) -> Option<&tokio::runtime::Runtime> {
    if let Err(spare) = slot.set(made) {
        spare.shutdown_background();
    }
    slot.get()
}

/// A connection for the portal, kept while it's open.
#[derive(Clone)]
pub(super) struct PortalBus(Arc<Inner>);

struct Inner {
    connect: Connect,
    kept: tokio::sync::Mutex<Option<Kept>>,
}

struct Kept {
    bus: zbus::Connection,
    /// The portal knows whose it is, or never will.
    named: bool,
}

impl PortalBus {
    pub(super) fn new(connect: Connect) -> Self {
        Self(Arc::new(Inner {
            connect,
            kept: tokio::sync::Mutex::new(None),
        }))
    }

    /// The connection there while it's open, else a new one, named to the
    /// portal ([`name`]) before anyone gets it.
    pub(super) async fn get(&self) -> zbus::Result<zbus::Connection> {
        let this = self.clone();
        let made = runtime()
            .map_err(zbus::Error::from)?
            .spawn(async move { this.0.get().await });
        made.await
            .unwrap_or_else(|e| Err(std::io::Error::other(e).into()))
    }

    /// A new portal took the old one's place: it knows no connection yet.
    pub(super) async fn portal_is_new(&self) {
        if let Some(kept) = self.0.kept.lock().await.as_mut() {
            kept.named = false;
        }
    }
}

impl Inner {
    async fn get(&self) -> zbus::Result<zbus::Connection> {
        let mut slot = self.kept.lock().await;
        let mut kept = match slot.take().filter(|k| !k.bus.is_closed()) {
            Some(kept) => kept,
            None => Kept {
                bus: (self.connect)().await?,
                named: false,
            },
        };
        if !kept.named {
            kept.named = name(&kept.bus).await;
        }
        let bus = kept.bus.clone();
        *slot = Some(kept);
        Ok(bus)
    }
}

/// OST's connection to the desktop's portal.
fn ours() -> &'static PortalBus {
    static OURS: LazyLock<PortalBus> = LazyLock::new(|| PortalBus::new(session()));
    &OURS
}

/// The connection to make a portal on. It isn't to be kept: after the
/// session bus was restarted there is a new one.
pub async fn connection() -> zbus::Result<zbus::Connection> {
    ours().get().await
}

/// For the global call keys, which follow the portal's restarts as well.
pub(super) fn portal_bus() -> PortalBus {
    ours().clone()
}

/// Name OST to xdg-desktop-portal as [`APP_ID`] (the host app registry).
/// Unsandboxed (the .deb, the tarball) the portal otherwise guesses the app
/// from the process's systemd scope, and a desktop that keys permissions by
/// app (KDE's camera portal) finds none and cancels (TASK-0819).
///
/// The registry names a connection once, and only before its first portal
/// call, so no request may come before this. A refusal (an older portal
/// without the registry, one that knows the connection) is logged and
/// otherwise ignored; a Flatpak or Snap is named by its sandbox, so there is
/// nothing to do. False when no portal is there: the next request asks
/// again.
async fn name(bus: &zbus::Connection) -> bool {
    if ashpd::is_sandboxed() {
        return true;
    }
    let Ok(id) = ashpd::AppID::try_from(APP_ID) else {
        return true;
    };
    let register = ashpd::register_host_app_with_connection(bus.clone(), id);
    match tokio::time::timeout(REGISTER_TIMEOUT, register).await {
        Ok(Ok(())) => {
            tracing::info!("named to the desktop portal as {APP_ID}");
            true
        }
        Ok(Err(e)) => {
            tracing::info!("the desktop portal's host registry: {e}");
            is_there(bus).await
        }
        Err(_) => {
            tracing::info!("the desktop portal's host registry didn't answer");
            true
        }
    }
}

/// Whether some portal has the portal's name on `bus`.
async fn is_there(bus: &zbus::Connection) -> bool {
    let asked = async {
        let name = zbus::names::BusName::try_from(PORTAL_NAME)?;
        zbus::Result::Ok(
            zbus::fdo::DBusProxy::new(bus)
                .await?
                .name_has_owner(name)
                .await?,
        )
    };
    asked.await.unwrap_or(false)
}

#[cfg(test)]
#[path = "portal_bus_fixture_tests.rs"]
mod fixture_tests;
