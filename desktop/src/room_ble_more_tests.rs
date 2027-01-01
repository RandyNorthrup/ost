// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Room audio's Bluetooth side without Bluetooth: BlueZ's answers read,
//! the rooms and phones heard kept, and the beacon's properties.

use super::*;

fn bytes(v: &[u8]) -> OwnedVariant {
    OwnedVariant::try_from(Variant::from(v.to_vec())).unwrap()
}

/// BlueZ's ManufacturerData (company → bytes, each wrapped in a variant)
/// is read; anything else is no data.
#[test]
fn manufacturer_data_is_read_from_bluez() {
    let mut data: HashMap<u16, OwnedVariant> = HashMap::new();
    data.insert(
        0x0006,
        OwnedVariant::try_from(Variant::Variant(Box::new(Variant::from(vec![1u8, 2, 3])))).unwrap(),
    );
    data.insert(0x004c, bytes(&[9]));
    let mut props = HashMap::new();
    props.insert(
        "ManufacturerData".to_string(),
        OwnedVariant::try_from(Variant::from(data)).unwrap(),
    );
    let mut got = manufacturer_data(&props);
    got.sort();
    assert_eq!(got, vec![(0x0006, vec![1, 2, 3]), (0x004c, vec![9])]);

    assert!(manufacturer_data(&HashMap::new()).is_empty());
    let mut wrong = HashMap::new();
    wrong.insert(
        "ManufacturerData".to_string(),
        OwnedVariant::try_from(Variant::from("text")).unwrap(),
    );
    assert!(manufacturer_data(&wrong).is_empty());
}

/// The first adapter by name, whatever order BlueZ lists them in; devices
/// aren't adapters.
#[test]
fn the_first_adapter_is_used() {
    if std::env::var("OST_BT_ADAPTER").is_ok_and(|a| !a.trim().is_empty()) {
        return;
    }
    let path = |p: &str| OwnedObjectPath::try_from(p).unwrap();
    let iface = |name: &str| {
        let mut i = HashMap::new();
        i.insert(name.to_string(), HashMap::new());
        i
    };
    let mut objs: Objects = HashMap::new();
    objs.insert(path("/org/bluez/hci1"), iface("org.bluez.Adapter1"));
    objs.insert(path("/org/bluez/hci0"), iface("org.bluez.Adapter1"));
    objs.insert(
        path("/org/bluez/hci0/dev_00_11_22_33_44_55"),
        iface("org.bluez.Device1"),
    );
    let (p, _) = pick_adapter(&objs).unwrap();
    assert_eq!(p.as_str(), "/org/bluez/hci0");
    let mut none: Objects = HashMap::new();
    none.insert(path("/org/bluez/hci0/dev_x"), iface("org.bluez.Device1"));
    assert!(pick_adapter(&none).is_none());
}

/// Rooms heard are listed strongest first for 30 s after the last
/// advertisement; phones likewise, one per user and endpoint.
#[test]
fn rooms_and_phones_are_kept_for_30_seconds() {
    let now = Instant::now();
    let beacon = |mri: &str, rssi: i16| Beacon {
        mri: mri.into(),
        rssi,
        code: Some(7),
        adjacent: false,
    };
    note_beacon(beacon("28:ble-test-weak", -80), now);
    note_beacon(beacon("28:ble-test-strong", -40), now);
    note_beacon(
        beacon("28:ble-test-old", -10),
        now - KEEP - Duration::from_secs(1),
    );
    let (_, rooms) = snapshot();
    let ours: Vec<&str> = rooms
        .iter()
        .map(|b| b.mri.as_str())
        .filter(|m| m.starts_with("28:ble-test-"))
        .collect();
    assert_eq!(ours, ["28:ble-test-strong", "28:ble-test-weak"]);
    // Heard again: the newer signal.
    note_beacon(beacon("28:ble-test-weak", -30), now);
    let (_, rooms) = snapshot();
    assert_eq!(
        rooms
            .iter()
            .find(|b| b.mri == "28:ble-test-weak")
            .map(|b| b.rssi),
        Some(-30)
    );

    let phone = |oid: &str, tail: Option<[u8; 2]>| Companion {
        oid: oid.into(),
        salt: None,
        tail,
        rssi: -50,
    };
    note_companion(phone("ble-test-a", Some([1, 2])), now);
    note_companion(phone("ble-test-a", Some([1, 2])), now);
    note_companion(phone("ble-test-a", Some([3, 4])), now);
    note_companion(
        phone("ble-test-gone", None),
        now - KEEP - Duration::from_secs(1),
    );
    let mine: Vec<_> = companions()
        .into_iter()
        .filter(|(c, _)| c.oid.starts_with("ble-test-"))
        .map(|(c, _)| (c.oid, c.tail))
        .collect();
    assert_eq!(
        mine,
        [
            ("ble-test-a".to_string(), Some([1, 2])),
            ("ble-test-a".to_string(), Some([3, 4]))
        ]
    );
}

/// The room's beacon: a broadcast with Microsoft's data.
#[test]
fn the_beacon_advertises_microsofts_data() {
    let ad = Advertisement {
        data: vec![1, 2, 3],
    };
    assert_eq!(ad.kind(), "broadcast");
    let m = ad.manufacturer_data();
    assert_eq!(m.len(), 1);
    let v = m.get(&teams_cli::api::rooms::BEACON_COMPANY).unwrap();
    assert_eq!(
        Vec::<u8>::try_from(v.try_clone().unwrap()).unwrap(),
        [1, 2, 3]
    );
    ad.release();
}

/// The tries after a lost connection come less often, but not later than a
/// proximity check waits; once the bus answered a scan, the next loss starts
/// again with the shortest pause.
#[test]
fn a_scan_is_tried_again_soon_after_each_loss() {
    let (mut pace, start) = (message_bus::Pace::default(), tokio::time::Instant::now());
    let mut lost = |answered: bool, secs: u64| {
        let (say, pause) = scan_lost(&mut pace, answered, start + Duration::from_secs(secs));
        (say, pause.as_secs())
    };
    let mut tries = |answered: &[bool], from: u64| -> Vec<(bool, u64)> {
        (from..).zip(answered).map(|(s, a)| lost(*a, s)).collect()
    };
    // No bus: said once.
    assert_eq!(
        tries(&[false; 6], 0),
        [
            (true, 1),
            (false, 2),
            (false, 4),
            (false, 5),
            (false, 5),
            (false, 5)
        ]
    );
    // It was back meanwhile, and lost again a while later.
    assert_eq!(
        tries(&[true, false, false, false, false], 100),
        [(true, 1), (false, 1), (false, 2), (false, 4), (false, 5)]
    );
}

/// A scan says whether the bus answered it before the connection was lost.
#[tokio::test]
async fn a_scan_knows_whether_the_bus_answered() {
    let _scans = SCANS_LOCK.lock().await;
    // A scan task is "running" for a room remote's check.
    {
        let mut s = shared();
        (s.task, s.remote_scans) = (true, s.remote_scans + 1);
    }
    let no_bus: message_bus::Connect =
        Box::new(|| Box::pin(async { Err(zbus::Error::Failure("no bus".into())) }));
    let mut answered = false;
    let none = super::super::scan(&no_bus, &mut answered).await;
    let without = (none.is_err(), answered);

    // The other end answers with an empty object list, then goes away.
    let bus: message_bus::Connect = Box::new(|| {
        Box::pin(async {
            let (ours, other) = message_bus::tests::pair().await;
            other
                .object_server()
                .at("/", zbus::fdo::ObjectManager)
                .await?;
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let _ = other.close().await;
            });
            Ok(ours)
        })
    });
    let lost = tokio::time::timeout(
        Duration::from_secs(20),
        super::super::scan(&bus, &mut answered),
    )
    .await;
    {
        let mut s = shared();
        (s.task, s.remote_scans) = (false, s.remote_scans - 1);
    }
    assert_eq!(without, (true, false), "no connection, no answer");
    assert!(lost.expect("noticed").is_err(), "the lost connection");
    assert!(answered, "it had answered");
}
