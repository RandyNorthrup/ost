// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' Bluetooth room discovery for the pre-join screen's Room audio
//! ("Nearby"), as its BluetoothLEService does it: while Room audio looks
//! for rooms, scan for Bluetooth LE advertisements with Microsoft's
//! manufacturer data and keep the Teams Rooms devices heard (their room
//! account, signal and validation code; `api::rooms::parse_beacon`) for 30
//! seconds after the last advertisement (Teams' houseKeep).
//!
//! Teams scans through Windows' Bluetooth LE watcher; OST asks BlueZ
//! (org.bluez on the system bus): the adapter's Powered state is Teams'
//! radio state, discovery with an LE transport filter is its scan, and
//! each device's ManufacturerData and RSSI are its advertisements.

use std::collections::HashMap;

use std::time::{Duration, Instant};

use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use crate::message_bus;

// Its decisions and BlueZ's answers read, apart from the system bus I/O
// below, so they're measured and unit-tested.
#[path = "room_ble_logic.rs"]
mod logic;
use logic::*;
pub use logic::{ScanFor, ScanGuard, companions, set_scanning, snapshot};

/// Tests that start scans hold this: the scans wanted are counted
/// process-wide.
#[cfg(test)]
pub(crate) static SCANS_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Tests: a Teams Rooms device heard now (its beacon), as a scan notes it.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn hear_room_for_tests(b: teams_cli::api::rooms::Beacon) {
    note_beacon(b, Instant::now());
}

/// Start the scan task (BlueZ discovery while anything wants it).
fn spawn_scan() {
    crate::backend::runtime().spawn(async {
        let mut pace = message_bus::Pace::default();
        loop {
            let mut answered = false;
            if let Err(e) = scan(&message_bus::system(), &mut answered).await {
                let (say, pause) = scan_lost(&mut pace, answered, tokio::time::Instant::now());
                if say {
                    tracing::info!("Bluetooth discovery: {e}; trying again");
                }
                tokio::time::sleep(pause).await;
            }
            if !scan_task_ended() {
                return;
            }
        }
    });
}

/// Teams' state for the Room audio hints.
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct BleState {
    /// There is a Bluetooth adapter (Teams' isBleSupported).
    pub supported: bool,
    /// It's powered (Teams' isRadioOn).
    pub radio_on: bool,
}

type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;

async fn objects(bus: &zbus::Connection) -> zbus::Result<Objects> {
    let reply = bus
        .call_method(
            Some("org.bluez"),
            "/",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .await?;
    reply.body().deserialize::<Objects>()
}

/// Scan until nothing wants it any more. An error is the connection's to
/// the message bus, which had `answered` before or not.
async fn scan(connect: &message_bus::Connect, answered: &mut bool) -> zbus::Result<()> {
    let bus = connect()
        .await
        .inspect_err(|_| set_state(BleState::default()))?;
    let mut adapter: Option<OwnedObjectPath> = None;
    loop {
        let wanted = scanning_wanted();
        let found = objects(&bus).await;
        // (An error from the bus is an answer: no BlueZ here.)
        *answered |= matches!(found, Ok(_) | Err(zbus::Error::MethodError(..)));
        let objs = match found {
            Ok(o) => o,
            // The connection was lost, not BlueZ: scan again on a new one.
            Err(e) if bus.is_closed() => return Err(e),
            Err(e) => {
                // No BlueZ: no Bluetooth (Teams' isBleSupported false).
                set_state(BleState::default());
                if !wanted {
                    return Ok(());
                }
                tracing::info!("Bluetooth: {e}");
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
        };
        let (path, state) = adapter_state(&objs);
        let powered = state.radio_on;
        set_state(state);
        let call = |method: &'static str, p: OwnedObjectPath| {
            let bus = bus.clone();
            async move {
                bus.call_method(
                    Some("org.bluez"),
                    p.as_str(),
                    Some("org.bluez.Adapter1"),
                    method,
                    &(),
                )
                .await
                .map(|_| ())
            }
        };
        if !wanted {
            if let Some(p) = adapter.take() {
                let _ = call("StopDiscovery", p).await;
                tracing::info!("Bluetooth room discovery stopped");
            }
            return Ok(());
        }
        if adapter.is_none()
            && powered
            && let Some(p) = path.clone()
        {
            let mut filter: HashMap<&str, Variant> = HashMap::new();
            filter.insert("Transport", Variant::from("le"));
            filter.insert("DuplicateData", Variant::from(true));
            let _ = bus
                .call_method(
                    Some("org.bluez"),
                    p.as_str(),
                    Some("org.bluez.Adapter1"),
                    "SetDiscoveryFilter",
                    &(filter,),
                )
                .await;
            match call("StartDiscovery", p.clone()).await {
                Ok(()) => {
                    tracing::info!("Bluetooth room discovery started");
                    adapter = Some(p);
                }
                Err(e) => tracing::info!("Bluetooth discovery: {e}"),
            }
        }
        if !powered {
            adapter = None;
        }
        // The advertisements heard.
        hear(&objs, assumed_rssi(), Instant::now());
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

/// A Teams Rooms device's Bluetooth beacon (Teams Rooms' DevicesBLEService):
/// Microsoft's manufacturer data naming the room account and its current
/// proximity validation code, advertised non-connectable, so laptops nearby
/// list the room under Room audio's Nearby and send the code back as their
/// invitation's autoAcceptAuthorization.
struct Advertisement {
    data: Vec<u8>,
}

#[zbus::interface(name = "org.bluez.LEAdvertisement1")]
impl Advertisement {
    #[zbus(property, name = "Type")]
    fn kind(&self) -> String {
        "broadcast".into()
    }
    #[zbus(property)]
    fn manufacturer_data(&self) -> HashMap<u16, OwnedVariant> {
        advert_data(&self.data)
    }
    /// BlueZ dropped the advertisement (its adapter went away).
    fn release(&self) {
        tracing::info!("Teams Rooms beacon released by BlueZ");
    }
}

const ADVERT_PATH: &str = "/com/ost/room/beacon";

/// Advertise the room `object_id`'s beacon with each validation code
/// `codes` sends, until it closes (BlueZ reads an advertisement's data
/// once, so each new code registers it again). BlueZ drops it when OST's
/// connection to the message bus is lost: then it's registered again too.
pub fn advertise(object_id: String, mut codes: tokio::sync::watch::Receiver<u16>) {
    crate::backend::runtime().spawn(async move {
        let mut registered: Option<(zbus::Connection, OwnedObjectPath)> = None;
        let mut pace = message_bus::Pace::default();
        loop {
            let code = *codes.borrow_and_update();
            match register(&object_id, code, registered.take()).await {
                Ok(now) => {
                    tracing::debug!(adapter = now.1.as_str(), "Teams Rooms beacon advertised");
                    pace.following();
                    registered = Some(now);
                }
                Err(e) => tracing::info!("Teams Rooms beacon: {e}"),
            }
            let lost = async {
                match &registered {
                    Some((bus, _)) => bus.closed().await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                r = codes.changed() => if r.is_err() { break },
                () = lost => {
                    registered = None;
                    if pace.ended(true, tokio::time::Instant::now()).is_some() {
                        tracing::info!("Teams Rooms beacon: the connection to the message bus was lost; advertising again");
                    }
                    tokio::time::sleep(pace.pause()).await;
                }
                // A failed advertisement is tried again (no adapter yet,
                // the radio off).
                _ = tokio::time::sleep(Duration::from_secs(30)), if registered.is_none() => {}
            }
        }
        if let Some((_, adapter)) = registered {
            let _ = unregister(&adapter).await;
        }
    });
}

async fn system_bus() -> zbus::Result<zbus::Connection> {
    static BUS: tokio::sync::Mutex<Option<zbus::Connection>> = tokio::sync::Mutex::const_new(None);
    let (bus, _) = message_bus::kept(&BUS, &message_bus::system()).await?;
    Ok(bus)
}

async fn unregister(adapter: &OwnedObjectPath) -> zbus::Result<()> {
    let bus = system_bus().await?;
    let path = zbus::ObjectPath::try_from(ADVERT_PATH)?;
    let r = bus
        .call_method(
            Some("org.bluez"),
            adapter.as_str(),
            Some("org.bluez.LEAdvertisingManager1"),
            "UnregisterAdvertisement",
            &(path,),
        )
        .await;
    let _ = bus
        .object_server()
        .remove::<Advertisement, _>(ADVERT_PATH)
        .await;
    r.map(|_| ())
}

async fn register(
    object_id: &str,
    code: u16,
    previous: Option<(zbus::Connection, OwnedObjectPath)>,
) -> zbus::Result<(zbus::Connection, OwnedObjectPath)> {
    if let Some((_, p)) = previous {
        let _ = unregister(&p).await;
    }
    let data = teams_cli::api::rooms::beacon_data(object_id, code)
        .ok_or_else(|| zbus::Error::Failure("not a room id".into()))?;
    let bus = system_bus().await?;
    let objs = objects(&bus).await?;
    let adapter = advertising_adapter(&objs).map_err(|e| zbus::Error::Failure(e.into()))?;
    bus.object_server()
        .at(ADVERT_PATH, Advertisement { data })
        .await?;
    let path = zbus::ObjectPath::try_from(ADVERT_PATH)?;
    let options: HashMap<&str, Variant> = HashMap::new();
    bus.call_method(
        Some("org.bluez"),
        adapter.as_str(),
        Some("org.bluez.LEAdvertisingManager1"),
        "RegisterAdvertisement",
        &(path, options),
    )
    .await?;
    Ok((bus, adapter))
}
