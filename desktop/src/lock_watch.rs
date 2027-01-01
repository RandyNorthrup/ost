// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The machine's lock state, as Teams' host reports it to presence
//! (docs/spec/presence.md "Machine lock / unlock"): logind's session
//! `LockedHint` (lockers set it, or call Lock/Unlock), and suspend as
//! locked until resume.

use futures::StreamExt;
use teams_cli::api::presence;

use crate::message_bus::{Follow, Up};

#[zbus::proxy(
    interface = "org.freedesktop.login1.Session",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1/session/auto"
)]
trait Session {
    #[zbus(property)]
    fn locked_hint(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn id(&self) -> zbus::Result<String>;
    #[zbus(signal)]
    fn lock(&self) -> zbus::Result<()>;
    #[zbus(signal)]
    fn unlock(&self) -> zbus::Result<()>;
}

#[zbus::proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait Manager {
    #[zbus(signal)]
    fn prepare_for_sleep(&self, start: bool) -> zbus::Result<()>;
    fn get_session(&self, id: &str) -> zbus::Result<zbus::OwnedObjectPath>;
}

/// Presence follows the lock, and so does Teams' "Turn off my camera and
/// mic when my screen locks".
fn set_locked(locked: bool) {
    presence::set_machine_locked(locked);
    crate::backend::machine_lock_changed(locked);
}

/// Follow the session's lock state until the app exits, over a lost
/// connection to the system's bus too: "Turn off my camera and mic when my
/// screen locks" depends on it.
pub async fn run() {
    let lock = ScreenLock(set_locked);
    crate::message_bus::keep(crate::message_bus::system(), lock).await;
}

/// The session's lock on logind; what it is goes to the function.
pub(crate) struct ScreenLock<F>(pub(crate) F);

impl<F: Fn(bool) + Send + Sync> Follow for ScreenLock<F> {
    fn what(&self) -> &'static str {
        "the screen lock"
    }

    async fn follow(&mut self, bus: &zbus::Connection, up: &mut Up<'_>) -> zbus::Result<()> {
        let manager = ManagerProxy::new(bus).await?;
        // Signals come from the session's own object, not the `auto` alias
        // (which resolves to the user's display session even for processes
        // the compositor started outside it).
        let id = SessionProxy::new(bus).await?.id().await?;
        let path = manager.get_session(&id).await?;
        let session = SessionProxy::builder(bus).path(path).build().await?;
        // Subscribed before the state is read, so no lock falls in between.
        let mut hint = session.receive_locked_hint_changed().await;
        let mut locks = session.receive_lock().await?;
        let mut unlocks = session.receive_unlock().await?;
        let mut sleeps = manager.receive_prepare_for_sleep().await?;
        (self.0)(locked_now(&session).await?);
        up.following();
        loop {
            tokio::select! {
                Some(c) = hint.next() => {
                    if let Ok(v) = c.get().await {
                        (self.0)(v);
                    }
                }
                Some(_) = locks.next() => (self.0)(true),
                Some(_) = unlocks.next() => (self.0)(false),
                Some(s) = sleeps.next() => {
                    // Suspending counts as locked; on resume, logind's hint decides.
                    if let Ok(args) = s.args() {
                        (self.0)(*args.start() || locked_now(&session).await?);
                    }
                }
                else => return Ok(()),
            }
        }
    }
}

/// The session's lock by logind's hint: a logind that has none to give
/// counts as unlocked, a connection that ended says nothing about it.
async fn locked_now(session: &SessionProxy<'_>) -> zbus::Result<bool> {
    match session.locked_hint().await {
        Err(zbus::Error::FDO(_) | zbus::Error::MethodError(..)) => Ok(false),
        hint => hint,
    }
}
