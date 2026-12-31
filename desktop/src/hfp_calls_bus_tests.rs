// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST's ModemManager objects over a private D-Bus connection (a socket
//! pair, no bus daemon): what a client that isn't the user's PipeWire
//! gateway sees and may do.

use super::*;
use zbus::Variant;

/// A client connected to OST's modem objects (and `call`, if given, at
/// `CALL`), peer to peer.
async fn connect(call: Option<Call>) -> (zbus::Connection, zbus::Connection) {
    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
    let guid = zbus::Guid::generate();
    let server = async {
        let mut builder = zbus::connection::Builder::unix_stream(b)
            .server(guid)
            .p2p()
            .serve_at(mm::ROOT, Manager)
            .serve_at(
                mm::ROOT,
                Modems {
                    asked: Arc::new(AtomicBool::new(false)),
                },
            )
            .serve_at(mm::MODEM, Modem)
            .serve_at(mm::MODEM, Modem3gpp)
            .serve_at(mm::MODEM, Voice { calls: Vec::new() });
        if let Some(c) = call {
            builder = builder.serve_at(CALL, c);
        }
        builder.build().await.unwrap()
    };
    let client = async {
        zbus::connection::Builder::unix_stream(a)
            .p2p()
            .build()
            .await
            .unwrap()
    };
    let (client, server) = futures::join!(client, server);
    (client, server)
}

const CALL: &str = "/org/freedesktop/ModemManager1/Call/1";

async fn get(conn: &zbus::Connection, path: &str, iface: &str, prop: &str) -> OwnedVariant {
    conn.call_method(
        None::<&str>,
        path,
        Some("org.freedesktop.DBus.Properties"),
        "Get",
        &(iface, prop),
    )
    .await
    .unwrap()
    .body()
    .deserialize::<OwnedVariant>()
    .unwrap()
}

async fn call(conn: &zbus::Connection, path: &str, iface: &str, method: &str) -> zbus::Result<()> {
    conn.call_method(None::<&str>, path, Some(iface), method, &())
        .await
        .map(|_| ())
}

fn refused(r: zbus::Result<()>) -> String {
    match r {
        Err(zbus::Error::MethodError(name, msg, _)) => {
            format!("{} {}", name.as_str(), msg.unwrap_or_default())
        }
        // zbus hands the freedesktop errors back as their own type
        // (`AccessDenied("…")`, `NotSupported("…")`, `Failed("…")`).
        Err(zbus::Error::FDO(e)) => format!("{e:?}"),
        other => panic!("{other:?}"),
    }
}

/// Anyone may read the manager and the modem's properties; only the
/// gateway is shown the modem itself.
#[tokio::test]
async fn others_see_a_modem_manager_without_modems() {
    let (client, _server) = connect(None).await;
    let version: String = get(
        &client,
        mm::ROOT,
        "org.freedesktop.ModemManager1",
        "Version",
    )
    .await
    .try_into()
    .unwrap();
    assert_eq!(version, format!("OST {}", env!("CARGO_PKG_VERSION")));
    call(
        &client,
        mm::ROOT,
        "org.freedesktop.ModemManager1",
        "ScanDevices",
    )
    .await
    .unwrap();

    let objects = client
        .call_method(
            None::<&str>,
            mm::ROOT,
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .await
        .unwrap();
    let objects: HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>> =
        objects.body().deserialize().unwrap();
    assert!(objects.is_empty(), "{objects:?}");

    let modem = "org.freedesktop.ModemManager1.Modem";
    let state: i32 = get(&client, mm::MODEM, modem, "State")
        .await
        .try_into()
        .unwrap();
    assert_eq!(state, mm::MODEM_STATE_REGISTERED);
    for (prop, want) in [
        ("Manufacturer", "OST"),
        ("Model", "OST calls"),
        ("Revision", env!("CARGO_PKG_VERSION")),
        ("EquipmentIdentifier", "ost"),
        ("Device", "ost"),
    ] {
        let v: String = get(&client, mm::MODEM, modem, prop)
            .await
            .try_into()
            .unwrap();
        assert_eq!(v, want, "{prop}");
    }
    let numbers: Vec<String> = get(&client, mm::MODEM, modem, "OwnNumbers")
        .await
        .try_into()
        .unwrap();
    assert!(numbers.is_empty());
    let quality = get(&client, mm::MODEM, modem, "SignalQuality").await;
    let quality: zbus::Structure = quality.try_into().unwrap();
    assert_eq!(quality.fields(), &[Variant::U32(100), Variant::Bool(true)]);

    let gpp = "org.freedesktop.ModemManager1.Modem.Modem3gpp";
    let reg: u32 = get(&client, mm::MODEM, gpp, "RegistrationState")
        .await
        .try_into()
        .unwrap();
    assert_eq!(reg, mm::REGISTRATION_HOME);
    let op: String = get(&client, mm::MODEM, gpp, "OperatorName")
        .await
        .try_into()
        .unwrap();
    assert_eq!(op, "OST");

    // The headset can't place calls through OST.
    let voice = "org.freedesktop.ModemManager1.Modem.Voice";
    let props: HashMap<String, OwnedVariant> = HashMap::new();
    let r = client
        .call_method(
            None::<&str>,
            mm::MODEM,
            Some(voice),
            "CreateCall",
            &(props,),
        )
        .await
        .map(|_| ());
    assert!(refused(r).contains("NotSupported"));
    let calls: Vec<OwnedObjectPath> = client
        .call_method(None::<&str>, mm::MODEM, Some(voice), "ListCalls", &())
        .await
        .unwrap()
        .body()
        .deserialize()
        .unwrap();
    assert!(calls.is_empty());
}

/// A ringing call: its state is public, the caller's name only for the
/// gateway, and answering or rejecting it from anyone else is refused (no
/// action reaches OST).
#[tokio::test]
async fn only_the_gateway_answers_or_names_a_call() {
    let actions = Arc::new(Mutex::new(Vec::new()));
    let seen = actions.clone();
    let ringing = Call {
        state: mm::CALL_STATE_RINGING_IN,
        reason: 0,
        direction: 1,
        number: "OST Test 2".into(),
        on_action: Arc::new(move |a| seen.lock().unwrap().push(format!("{a:?}"))),
    };
    let (client, _server) = connect(Some(ringing)).await;
    let iface = "org.freedesktop.ModemManager1.Call";
    let state: i32 = get(&client, CALL, iface, "State").await.try_into().unwrap();
    assert_eq!(state, mm::CALL_STATE_RINGING_IN);
    let dir: i32 = get(&client, CALL, iface, "Direction")
        .await
        .try_into()
        .unwrap();
    assert_eq!(dir, 1);
    let reason: i32 = get(&client, CALL, iface, "StateReason")
        .await
        .try_into()
        .unwrap();
    assert_eq!(reason, 0);
    let multi: bool = get(&client, CALL, iface, "Multiparty")
        .await
        .try_into()
        .unwrap();
    assert!(!multi);
    let number: String = get(&client, CALL, iface, "Number")
        .await
        .try_into()
        .unwrap();
    assert_eq!(number, "", "the caller's name is the gateway's only");

    for method in ["Accept", "Hangup"] {
        let why = refused(call(&client, CALL, iface, method).await);
        assert!(why.contains("AccessDenied"), "{method}: {why}");
        assert!(why.contains("gateway"), "{method}: {why}");
    }
    for method in ["Start"] {
        assert!(refused(call(&client, CALL, iface, method).await).contains("NotSupported"));
    }
    let r = client
        .call_method(None::<&str>, CALL, Some(iface), "SendDtmf", &("1",))
        .await
        .map(|_| ());
    assert!(refused(r).contains("NotSupported"));
    assert!(actions.lock().unwrap().is_empty());
}

/// Accept on a call that isn't ringing fails before anything else.
#[tokio::test]
async fn an_active_call_cant_be_answered_again() {
    let active = Call {
        state: mm::CALL_STATE_ACTIVE,
        reason: 0,
        direction: 1,
        number: String::new(),
        on_action: Arc::new(|_| {}),
    };
    let (client, _server) = connect(Some(active)).await;
    let why = refused(
        call(
            &client,
            CALL,
            "org.freedesktop.ModemManager1.Call",
            "Accept",
        )
        .await,
    );
    assert!(why.contains("the call isn't ringing"), "{why}");
}

/// The message bus restarted during a call: OST's modem and the call are on
/// the new bus, and OST has ModemManager's name there again.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon (the Coverage job installs it)"
)]
async fn a_call_is_there_again_after_the_message_bus_was_restarted() {
    let mut private = crate::message_bus::fixture_tests::Bus::start().await;
    let mut bus = Bus::open(BusKind::Session, private.connect())
        .await
        .unwrap();
    bus.acquire().await;
    assert!(bus.owned, "ModemManager's name");
    let path = OwnedObjectPath::try_from(CALL).unwrap();
    let active = Call {
        state: mm::CALL_STATE_ACTIVE,
        reason: mm::REASON_ACCEPTED,
        direction: mm::CALL_DIRECTION_INCOMING,
        number: "OST Test 2".into(),
        on_action: Arc::new(|_| {}),
    };
    bus.add_call(&path, active.clone()).await.unwrap();
    let current = Some((path, active));

    private.stop();
    tokio::time::timeout(Duration::from_secs(20), bus.conn.closed())
        .await
        .expect("the loss is noticed");
    assert!(
        bus.again(current.as_ref()).await.is_err(),
        "no bus to be on"
    );
    private.start_again().await;
    bus.again(current.as_ref()).await.expect("the new bus");
    assert!(!bus.conn.is_closed());
    bus.acquire().await;
    assert!(bus.owned, "ModemManager's name on the new bus");
    let client = private.connect()().await.unwrap();
    let state = client
        .call_method(
            Some(mm::SERVICE),
            CALL,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &("org.freedesktop.ModemManager1.Call", "State"),
        )
        .await
        .expect("the call on the new bus")
        .body()
        .deserialize::<OwnedVariant>()
        .unwrap();
    assert_eq!(i32::try_from(state).unwrap(), mm::CALL_STATE_ACTIVE);
}
