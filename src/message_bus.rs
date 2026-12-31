// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Connections to the desktop's message bus (D-Bus): how one is made. What
//! keeps one over the bus's restarts is the desktop crate's `message_bus`,
//! and [`crate::calling::portal_bus`] for the desktop's portal.

use ashpd::zbus;
use futures::future::BoxFuture;

/// Makes a connection to a bus (a test gives its own bus).
pub type Connect =
    Box<dyn Fn() -> BoxFuture<'static, zbus::Result<zbus::Connection>> + Send + Sync>;

/// The system's bus.
pub fn system() -> Connect {
    Box::new(|| Box::pin(zbus::Connection::system()))
}

/// The user's session bus.
pub fn session() -> Connect {
    Box::new(|| Box::pin(zbus::Connection::session()))
}
