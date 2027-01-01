// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Whether the machine is online, as Teams' offline banner reads the OS's
//! network state (its `isOnline()`): NetworkManager's connectivity (none
//! or portal-free "limited" without a route counts as offline). Without
//! NetworkManager the machine counts as online.

use futures::StreamExt;

use crate::message_bus::{Follow, Up};

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    /// NM_STATE: 70 connected global, 60 site, 50 local, 40 connecting,
    /// 30 disconnecting, 20 disconnected, 10 asleep, 0 unknown.
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

/// Offline for Teams' banner: NetworkManager says disconnected or asleep
/// (a local-only or connecting network still counts as online, as the
/// browser's `navigator.onLine` does).
pub(crate) fn offline_state(state: u32) -> bool {
    matches!(state, 10 | 20)
}

/// Follow the network state until the app exits, over a lost connection to
/// the system's bus too; `changed(offline)` on each change (and once each
/// time it starts to follow).
pub(crate) async fn watch(changed: impl Fn(bool) + Send + Sync) {
    let net = Net(changed);
    crate::message_bus::keep(crate::message_bus::system(), net).await;
}

/// NetworkManager's state; whether it's offline goes to the function.
pub(crate) struct Net<F>(pub(crate) F);

impl<F: Fn(bool) + Send + Sync> Follow for Net<F> {
    fn what(&self) -> &'static str {
        "the network state"
    }

    async fn follow(&mut self, bus: &zbus::Connection, up: &mut Up<'_>) -> zbus::Result<()> {
        let nm = NetworkManagerProxy::new(bus).await?;
        let mut states = nm.receive_state_changed().await;
        (self.0)(offline_state(nm.state().await?));
        up.following();
        while let Some(s) = states.next().await {
            if let Ok(v) = s.get().await {
                (self.0)(offline_state(v));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    #[test]
    fn only_a_disconnected_or_sleeping_machine_is_offline() {
        for (s, off) in [
            (70, false),
            (60, false),
            (50, false),
            (40, false),
            (30, false),
            (20, true),
            (10, true),
            (0, false),
        ] {
            assert_eq!(super::offline_state(s), off, "{s}");
        }
    }
}
