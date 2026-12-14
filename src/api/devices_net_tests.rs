// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The device store's catalog through the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const CDN: &str = "https://res.cdn.office.net/devicescatalog";
const POINTER: &str = "https://res.cdn.office.net/devicescatalog/5mttl/pointer";
const ROOT: &str = "https://res.cdn.office.net/devicescatalog/1httl/2026/11/20/US_en-us/";

fn headset(id: u64, status: i64, name: &str) -> serde_json::Value {
    json!({
        "deviceId": id, "deviceName": name, "manufacturerName": " Maker ", "shortDescription": "Short",
        "price": 1234.5, "availabilityStatus": status, "collections": [9],
        "thumbnailImage": { "blobURI": "https://img.example/x.png", "altText": "alt" },
    })
}

#[tokio::test]
async fn a_collection_reads_the_catalog_once_through_its_pointer() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", POINTER, |_| Reply::text(200, "\"2026/11/20\"\n"));
    // The first catalog read fails: nothing is kept.
    server.on("GET", &format!("{ROOT}AllDevices"), |_| Reply::status(503));
    let err = format!("{:#}", collection(&client, "headsets").await.unwrap_err());
    assert!(err.contains("Device catalog"), "{err}");

    server.json(
        "GET",
        &format!("{ROOT}AllDevices"),
        200,
        json!([
            headset(30, 2, "Out"),
            headset(20, 1, "Avail B"),
            headset(10, 1, "Avail A"),
            headset(5, 6, "Low"),
            // No short description: left out.
            { "deviceId": 1, "deviceName": "X", "collections": [9] },
            // Another collection.
            { "deviceId": 2, "deviceName": "Cam", "shortDescription": "s", "collections": [5], "isFeatured": true },
        ]),
    );
    let page = collection(&client, "headsets").await.unwrap();
    assert_eq!(page.key, "headsets");
    assert_eq!(page.title, "Headsets");
    assert!(page.description.starts_with("Keep focused"));
    assert!(!page.description.ends_with(' '));
    let ids: Vec<&str> = page.devices.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["10", "20", "5", "30"]);
    let d = &page.devices[0];
    assert_eq!(d.maker, "Maker");
    assert_eq!(d.price_text, "$1,234.50");
    assert_eq!(d.availability, "Available");
    assert_eq!(d.image, "https://img.example/x.png");
    assert_eq!(d.image_alt, "alt");

    // Featured lists the devices marked so, from the kept catalog.
    let before = server.requests().len();
    let featured = collection(&client, "featured").await.unwrap();
    assert_eq!(featured.title, "Featured");
    assert_eq!(featured.description, "");
    assert_eq!(featured.devices.len(), 1);
    assert_eq!(featured.devices[0].name, "Cam");
    assert_eq!(server.requests().len(), before, "kept for an hour");

    // An unknown collection isn't asked for.
    assert!(collection(&client, "toasters").await.is_err());
    assert_eq!(server.requests().len(), before);
    let pointer = &server.requests_to(POINTER)[0];
    assert_eq!(pointer.method, "GET");
    assert!(pointer.header("authorization").is_none(), "no sign-in");
}

#[tokio::test]
async fn details_read_one_device_by_number() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", POINTER, |_| Reply::text(200, "2026/11/20"));
    server.json(
        "GET",
        &format!("{ROOT}123"),
        200,
        json!({
            "deviceId": 123, "deviceName": "Phone", "shortDescription": "s", "price": 0.5,
            "availabilityStatus": 12, "fullDescription": "  Full  ", "fulfillerPartner": "UC",
            "images": { "large": [{ "blobURI": "https://img.example/1.png" }, { "blobURI": "http://img.example/plain.png" }, {}] },
            "overview": [{ "Key": " Mic ", "Value": "Line 1\\n  Line 2 \n\n" }, { "Key": "no value" }],
            "techSpecs": [{ "Key": "Weight", "Value": "1 kg" }],
        }),
    );
    let d = details(&client, "123").await.unwrap();
    assert_eq!(d.device.id, "123");
    assert_eq!(d.device.availability, "AvailableIn3Weeks");
    assert_eq!(d.device.price_text, "$0.50");
    assert_eq!(d.images, ["https://img.example/1.png"]);
    assert_eq!(d.full_description, "Full");
    assert_eq!(
        d.highlights,
        [Entry {
            key: "Mic".into(),
            value: "Line 1\nLine 2".into()
        }]
    );
    assert_eq!(d.tech_specs[0].value, "1 kg");
    assert_eq!(d.fulfiller, "UC");

    // Not a device number: nothing is asked.
    let before = server.requests().len();
    assert!(details(&client, "12a").await.is_err());
    assert!(details(&client, "").await.is_err());
    assert!(details(&client, "../x").await.is_err());
    assert_eq!(server.requests().len(), before);

    // A missing device.
    server.on("GET", &format!("{ROOT}999"), |_| Reply::status(404));
    let err = format!("{:#}", details(&client, "999").await.unwrap_err());
    assert!(err.contains("Device details"), "{err}");
}

#[tokio::test]
async fn an_odd_or_failed_catalog_version_is_refused() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", POINTER, |_| Reply::text(200, "../../etc"));
    let err = format!("{:#}", details(&client, "1").await.unwrap_err());
    assert!(err.contains("Unexpected device catalog version"), "{err}");
    server.on("GET", POINTER, |_| Reply::text(200, "2026/11"));
    assert!(details(&client, "1").await.is_err());
    server.on("GET", POINTER, |_| Reply::status(500));
    let err = format!("{:#}", details(&client, "1").await.unwrap_err());
    assert!(err.contains("Device catalog version"), "{err}");
    // Only the pointer was asked each time.
    assert!(
        server
            .requests()
            .iter()
            .all(|r| r.url.starts_with(CDN) && r.url.ends_with("/pointer"))
    );
}

#[test]
fn every_collection_has_teams_words_and_prices_read_as_teams_writes_them() {
    for c in COLLECTIONS {
        let (title, _) = collection_text(c.key);
        assert!(!title.is_empty(), "{}", c.key);
    }
    assert_eq!(collection_text("nope"), (String::new(), String::new()));
    assert_eq!(price_text(0.0), "$0.00");
    assert_eq!(price_text(999.999), "$1,000.00");
    assert_eq!(price_text(1_234_567.0), "$1,234,567.00");
    assert_eq!(price_text(-12.3), "-$12.30");
    let names: Vec<&str> = (0..=13).map(availability_name).collect();
    assert_eq!(names[0], "Unknown");
    assert_eq!(names[3], "ComingSoon");
    assert_eq!(names[13], "Unknown");
    assert!(names.contains(&"NoShopAvailable") && names.contains(&"CallToOrder"));
    assert_eq!(availability_rank("OnBackOrder"), 3);
    assert_eq!(availability_rank("EndOfLife"), 5);
    // A device with nothing set.
    let d = device_from(&json!({}));
    assert_eq!(d.id, "");
    assert_eq!(d.availability, "Unknown");
    assert_eq!(d.image, "");
    // A plain-http picture isn't used.
    let d = device_from(&json!({ "deviceId": "7", "thumbnailImage": { "blobURI": "http://x/y" } }));
    assert_eq!(d.id, "7");
    assert_eq!(d.image, "");
}
