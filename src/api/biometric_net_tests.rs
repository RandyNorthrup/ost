// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' biometric service through the local test server.

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};
use serde_json::json;

const BASE: &str = "https://teams.microsoft.com/api/biometric/amer";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";

fn service(client: &TeamsClient) -> Biometric {
    Biometric {
        base: format!("{BASE}/"),
        token: "bio-token".into(),
        http: client.http().clone(),
    }
}

/// Azure AD mints any token asked for from the stored refresh token.
fn mint(server: &MockServer, token: &str) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": token, "token_type": "Bearer", "expires_in": 3600 }),
    );
}

#[tokio::test]
async fn the_service_comes_from_the_region_and_a_token_for_its_resource() {
    let server = MockServer::start();
    let client = server.sign_in();
    // No biometric service in the account's region: no Recognition.
    let err = Biometric::new(&client).await.err().unwrap();
    assert!(
        format!("{err:#}").contains("no biometric service"),
        "{err:#}"
    );

    let mut cfg = signed_in_config();
    cfg.set_region_gtms(json!({ "biometricService": format!("{BASE}/") }));
    let client = server.sign_in_with(cfg);
    mint(&server, "minted-bio");
    let b = Biometric::new(&client).await.unwrap();
    assert_eq!(b.base, format!("{BASE}/"));
    assert_eq!(b.token, "minted-bio");
    let minted = server.requests_to("https://login.microsoftonline.com/");
    assert_eq!(minted.len(), 1);
    let form = minted[0].text();
    assert!(form.contains("grant_type=refresh_token"), "{form}");
    assert!(form.contains(RESOURCE), "{form}");
    assert!(form.contains("test-refresh"), "{form}");
}

#[tokio::test]
async fn status_reads_both_profiles_with_teams_headers() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{BASE}/v2/voice/enroll/status"),
        200,
        json!({ "enrollments": [{ "version": "v4_5" }], "hasVoiceRecording": true }),
    );
    server.json(
        "GET",
        &format!("{BASE}/v2/face/enroll/status"),
        200,
        json!({ "enrollments": [], "hasFaceCapture": false }),
    );
    let s = service(&client).status().await.unwrap();
    assert_eq!(
        s,
        Status {
            voice: true,
            voice_recording: true,
            face: false,
            face_capture: false
        }
    );
    let sent = server.requests();
    assert_eq!(sent.len(), 2);
    let voice = &sent[0];
    assert_eq!(voice.method, "GET");
    assert_eq!(voice.path(), "/api/biometric/amer/v2/voice/enroll/status");
    assert_eq!(voice.query("enrollmentFilter").as_deref(), Some("Enrolled"));
    assert_eq!(voice.query("checkVoiceRecording").as_deref(), Some("true"));
    assert_eq!(voice.header("authorization"), Some("Bearer bio-token"));
    assert_eq!(voice.header("accept"), Some("application/json"));
    assert_eq!(
        voice.header("x-ms-client-version").map(str::to_string),
        Some(app_enrolled_from())
    );
    assert!(app_enrolled_from().starts_with("ost-desktop,"));
    assert!(
        voice
            .header("x-ringoverride")
            .is_some_and(|r| !r.is_empty())
    );
    let cv = voice.header("x-ms-correlation-id").unwrap();
    assert!(uuid::Uuid::parse_str(cv).is_ok(), "{cv}");
    assert_eq!(sent[1].query("checkFaceCapture").as_deref(), Some("true"));
}

#[tokio::test]
async fn a_refused_status_names_the_answer_and_an_empty_one_is_no_profile() {
    let server = MockServer::start();
    let client = server.sign_in();
    let long = "x".repeat(1000);
    server.on("GET", &format!("{BASE}/v2/voice/"), move |_| {
        Reply::text(403, &long)
    });
    let err = format!("{:#}", service(&client).status().await.unwrap_err());
    assert!(err.contains("HTTP 403"), "{err}");
    assert!(err.contains("v2/voice/enroll/status"), "{err}");
    // The service's text is cut to 300 characters.
    assert!(err.len() < 500, "{}", err.len());

    // A success that isn't JSON reads as nothing enrolled.
    server.on("GET", &format!("{BASE}/v2/"), |_| Reply::text(200, "ok"));
    assert_eq!(service(&client).status().await.unwrap(), Status::default());
}

#[tokio::test]
async fn removing_profiles_deletes_them_and_reports_refusals() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("DELETE", &format!("{BASE}/unenroll"), 200, json!({}));
    server.on("DELETE", &format!("{BASE}/me/face/unenroll"), |_| {
        Reply::status(204)
    });
    let b = service(&client);
    b.remove_voice().await.unwrap();
    b.remove_face().await.unwrap();
    let sent = server.requests();
    assert_eq!(sent[0].method, "DELETE");
    assert_eq!(sent[0].path(), "/api/biometric/amer/unenroll");
    assert_eq!(sent[1].path(), "/api/biometric/amer/me/face/unenroll");
    assert_eq!(sent[1].header("authorization"), Some("Bearer bio-token"));

    server.on("DELETE", BASE, |_| Reply::status(500));
    let v = format!("{:#}", b.remove_voice().await.unwrap_err());
    assert!(v.contains("removing the voice profile: HTTP 500"), "{v}");
    let f = format!("{:#}", b.remove_face().await.unwrap_err());
    assert!(f.contains("removing the face profile: HTTP 500"), "{f}");
}

#[tokio::test]
async fn the_cognition_token_is_checked_before_use() {
    let server = MockServer::start();
    let client = server.sign_in();
    let b = service(&client);
    server.json(
        "GET",
        &format!("{BASE}/beta/cognition/token"),
        200,
        json!({ "Data": { "endPointUrl": "westus.api.cognitive.microsoft.com/face/v1.0/x", "azureToken": "az", "identifier": "ident" } }),
    );
    let t = b.cognition_token("face").await.unwrap();
    assert_eq!(t.endpoint, "westus.api.cognitive.microsoft.com/face/v1.0/x");
    assert_eq!(t.azure_token, "az");
    assert_eq!(t.identifier, "ident");
    let sent = server.requests_to(&format!("{BASE}/beta/cognition/token"));
    assert_eq!(sent[0].query("type").as_deref(), Some("face"));

    // A token naming another service's address is refused.
    server.json(
        "GET",
        &format!("{BASE}/beta/cognition/token"),
        200,
        json!({ "Data": { "endPointUrl": "evil.example/x", "azureToken": "az", "identifier": "ident" } }),
    );
    let err = format!("{:#}", b.cognition_token("voice").await.unwrap_err());
    assert!(err.contains("isn't one of Microsoft's"), "{err}");

    // An empty field is malformed.
    server.json(
        "GET",
        &format!("{BASE}/beta/cognition/token"),
        200,
        json!({ "Data": { "endPointUrl": "westus.api.cognitive.microsoft.com/x", "azureToken": "", "identifier": "ident" } }),
    );
    let err = format!("{:#}", b.cognition_token("voice").await.unwrap_err());
    assert!(err.contains("malformed cognition token"), "{err}");

    // No Data at all.
    server.json(
        "GET",
        &format!("{BASE}/beta/cognition/token"),
        200,
        json!({}),
    );
    let err = format!("{:#}", b.cognition_token("voice").await.unwrap_err());
    assert!(err.contains("cognition token"), "{err}");
}

#[tokio::test]
async fn the_face_profile_goes_as_bson_and_created_counts() {
    let server = MockServer::start();
    let client = server.sign_in();
    let b = service(&client);
    let path = format!("{BASE}/beta/me/face/enroll/mandatory/signatures");
    server.sequence(
        "POST",
        &path,
        vec![
            Reply::status(201),
            Reply::status(200),
            Reply::text(400, "bad photo"),
        ],
    );
    let photos = vec![(
        vec![0xFF, 0xD8, 0xFF],
        json!({ "Type": "Face", "Version": "4", "Data": "sig", "HeadPose": "Center" }),
    )];
    b.store_face(&photos).await.unwrap();
    b.store_face(&photos).await.unwrap();
    let err = format!("{:#}", b.store_face(&photos).await.unwrap_err());
    assert!(err.contains("storing the face profile: HTTP 400"), "{err}");
    assert!(err.contains("bad photo"), "{err}");
    let sent = server.requests_to(&path);
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].header("content-type"), Some("application/bson"));
    assert_eq!(
        sent[0].body,
        face_store_body(&photos, &app_enrolled_from()).unwrap()
    );
    let body = &sent[0].body;
    assert_eq!(
        i32::from_le_bytes(body[..4].try_into().unwrap()) as usize,
        body.len()
    );
    assert!(body.windows(2).any(|w| w == b"V1"));
    assert!(body.windows(3).any(|w| w == b"sig"));
}

#[tokio::test]
async fn the_voice_profile_goes_as_json_and_names_the_services_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    let b = service(&client);
    let path = format!("{BASE}/v2/voice/enroll");
    server.sequence(
        "POST",
        &path,
        vec![
            Reply::json(200, json!({})),
            Reply::json(400, json!({ "ErrorCode": "AudioTooShort" })),
            Reply::text(503, "busy"),
            // Only 200 is success for the voice profile.
            Reply::status(201),
        ],
    );
    let wav = wav_16k(&[1, 2, 3]);
    let sig = json!({ "Version": "v4_5", "Data": "spk", "PNSData": "pns" });
    b.store_voice("en-us", &wav, &sig).await.unwrap();
    let sent = server.requests_to(&path);
    let body = sent[0].json();
    assert_eq!(body["Locale"], "en-us");
    assert_eq!(
        body["RawData"],
        base64::engine::general_purpose::STANDARD.encode(&wav)
    );
    assert_eq!(body["Metadata"]["ConsentTextVersion"], "V1");
    assert_eq!(body["Metadata"]["AppEnrolledFrom"], app_enrolled_from());
    assert_eq!(body["RockfallSignature"]["Data"], "spk");
    assert_eq!(body["VoiceIsolationSignature"]["Data"], "pns");
    assert_eq!(
        sent[0].header("content-type"),
        Some("application/json;charset=UTF-8")
    );

    let e = b.store_voice("en-us", &wav, &sig).await.unwrap_err();
    assert_eq!(e.to_string(), "AudioTooShort");
    let e = b.store_voice("en-us", &wav, &sig).await.unwrap_err();
    assert!(e.to_string().starts_with("HTTP 503"), "{e}");
    let e = b.store_voice("en-us", &wav, &sig).await.unwrap_err();
    assert!(e.to_string().starts_with("HTTP 201"), "{e}");
}

#[tokio::test]
async fn passive_consent_reads_from_the_middle_tier() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server, "mt-token");
    let path = format!(
        "{MT}/beta/users/getUserBiometricSettings/tenant/{}/user/{}",
        crate::test_support::TENANT,
        crate::test_support::ME_OID
    );
    server.sequence(
        "GET",
        &path,
        vec![
            Reply::json(
                200,
                json!({ "isPassiveVoiceEnrollmentConsented": true, "isPassiveFaceEnrollmentConsented": false }),
            ),
            // Nothing stored yet.
            Reply::status(204),
            Reply::status(201),
            Reply::status(500),
        ],
    );
    assert_eq!(
        passive(&client).await.unwrap(),
        Passive {
            voice: true,
            face: false
        }
    );
    assert_eq!(passive(&client).await.unwrap(), Passive::default());
    assert_eq!(passive(&client).await.unwrap(), Passive::default());
    assert!(passive(&client).await.is_err());
    let sent = server.requests_to(&path);
    assert_eq!(sent.len(), 4);
    assert!(
        sent[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
}

#[tokio::test]
async fn passive_voice_consents_then_saves_and_opting_out_removes_the_profile() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server, "mt-token");
    let b = service(&client);
    let upsert = format!(
        "{MT}/beta/users/upsertUserBiometricSettings/tenant/{}/user/{}",
        crate::test_support::TENANT,
        crate::test_support::ME_OID
    );
    let consent = format!("{BASE}/v3/passive/consent/enroll");
    server.json("PUT", &consent, 200, json!({}));
    server.json("PUT", &upsert, 200, json!({}));
    server.json("DELETE", &format!("{BASE}/unenroll"), 200, json!({}));

    b.set_passive_voice(&client, true).await.unwrap();
    let c = server.requests_to(&consent);
    assert_eq!(c.len(), 1);
    assert_eq!(
        c[0].json(),
        json!({ "ConsentTextVersion": "1", "AppEnrolledFrom": "Desktop" })
    );
    assert_eq!(c[0].header("authorization"), Some("Bearer bio-token"));
    let u = server.requests_to(&upsert);
    assert_eq!(u[0].json()["isPassiveVoiceEnrollmentConsented"], true);
    assert_eq!(u[0].json()["passiveEnrollmentConsentTextVersion"], 1);

    b.set_passive_voice(&client, false).await.unwrap();
    let u = server.requests_to(&upsert);
    assert_eq!(u.len(), 2);
    assert_eq!(u[1].json()["isPassiveVoiceEnrollmentConsented"], false);
    assert_eq!(server.requests_to(&format!("{BASE}/unenroll")).len(), 1);
    // Opting out doesn't consent again.
    assert_eq!(server.requests_to(&consent).len(), 1);

    // A refused consent stops before the setting is saved.
    server.on("PUT", &consent, |_| Reply::status(403));
    let err = format!(
        "{:#}",
        b.set_passive_voice(&client, true).await.unwrap_err()
    );
    assert!(err.contains("consent: HTTP 403"), "{err}");
    assert_eq!(server.requests_to(&upsert).len(), 2);

    // A refused setting is an error and keeps the profile.
    server.on("PUT", &upsert, |_| Reply::status(500));
    assert!(b.set_passive_voice(&client, false).await.is_err());
    assert_eq!(server.requests_to(&format!("{BASE}/unenroll")).len(), 1);
}

#[tokio::test]
async fn export_downloads_the_zip() {
    let server = MockServer::start();
    let client = server.sign_in();
    let b = service(&client);
    server.on("GET", &format!("{BASE}/data/v3/export/voice"), |_| {
        Reply::bytes(200, "application/zip", b"PK\x03\x04zip".to_vec())
    });
    server.on("GET", &format!("{BASE}/data/v3/export/face"), |_| {
        Reply::status(404)
    });
    assert_eq!(b.export("voice").await.unwrap(), b"PK\x03\x04zip");
    let sent = server.requests_to(&format!("{BASE}/data/v3/export/voice"));
    assert_eq!(sent[0].header("accept"), Some("application/zip"));
    let err = format!("{:#}", b.export("face").await.unwrap_err());
    assert!(err.contains("export: HTTP 404"), "{err}");
}

#[tokio::test]
async fn a_photo_goes_to_the_signature_service_with_its_token() {
    let server = MockServer::start();
    let client = server.sign_in();
    let token = CognitionToken {
        endpoint: "westus.api.cognitive.microsoft.com/face/v1.0/signature".into(),
        azure_token: "azure-secret".into(),
        identifier: "ident-tenant".into(),
    };
    let url = "https://westus.api.cognitive.microsoft.com/face/v1.0/signature";
    server.sequence(
        "POST",
        url,
        vec![
            Reply::json(
                200,
                json!({ "PerUserFaceSignatureBatchResponse": [{ "Responses": [{ "Result": "Success", "Signature": { "Version": "4", "Data": "d" } }] }] }),
            ),
            // The service refuses a photo with 400 and its reason.
            Reply::json(
                400,
                json!({ "PerUserFaceSignatureBatchResponse": [{ "Responses": [{ "Result": "Fail", "ErrorDetails": "NoFaces" }] }] }),
            ),
            Reply::text(401, "expired"),
            Reply::text(200, "not json"),
        ],
    );
    let jpeg = [0xFF, 0xD8, 9];
    let ok = face_signature(
        client.http(),
        &token,
        &jpeg,
        HeadPose::Left,
        "oid-1",
        Some("4"),
    )
    .await
    .unwrap();
    assert_eq!(
        ok,
        FaceOutcome::Signed(json!({ "Version": "4", "Data": "d" }))
    );
    let sent = server.requests_to(url);
    assert_eq!(sent[0].header("authorization"), Some("Bearer azure-secret"));
    assert_eq!(sent[0].header("content-type"), Some("application/bson"));
    assert_eq!(
        sent[0].body,
        face_signature_body(&jpeg, HeadPose::Left, "oid-1", "ident-tenant", Some("4")).unwrap()
    );
    assert!(sent[0].body.windows(4).any(|w| w == b"Left"));
    assert!(sent[0].body.windows(7).any(|w| w == b"Version"));

    let refused = face_signature(client.http(), &token, &jpeg, HeadPose::Right, "o", None)
        .await
        .unwrap();
    assert_eq!(refused, FaceOutcome::Refused("NoFaces".into()));
    let err = face_signature(client.http(), &token, &jpeg, HeadPose::Center, "o", None)
        .await
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("face signature: HTTP 401"),
        "{err:#}"
    );
    let err = face_signature(client.http(), &token, &jpeg, HeadPose::Center, "o", None)
        .await
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("face signature reply"),
        "{err:#}"
    );
}

#[test]
fn bson_carries_every_value_kind() {
    let v = json!({ "s": "x", "i": 7, "big": 5_000_000_000_i64, "f": 1.5, "b": true, "n": null, "a": [1], "d": { "k": "v" } });
    let b = Bson::from_json(&v);
    let Bson::Doc(fields) = &b else {
        panic!("{b:?}")
    };
    let get = |k: &str| fields.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    assert_eq!(get("s"), Some(Bson::Str("x".into())));
    assert_eq!(get("i"), Some(Bson::Int(7)));
    assert_eq!(get("big"), Some(Bson::Int(5_000_000_000)));
    assert_eq!(get("f"), Some(Bson::Double(1.5)));
    assert_eq!(get("b"), Some(Bson::Bool(true)));
    assert_eq!(get("n"), Some(Bson::Null));
    assert_eq!(get("a"), Some(Bson::Array(vec![Bson::Int(1)])));
    assert_eq!(
        get("d"),
        Some(Bson::Doc(vec![("k".into(), Bson::Str("v".into()))]))
    );

    // Each kind's type byte and encoding.
    let one = |v: Bson| Bson::Doc(vec![("k".into(), v)]).to_bytes();
    assert_eq!(
        one(Bson::Int(7)),
        b"\x0c\x00\x00\x00\x10k\x00\x07\x00\x00\x00\x00"
    );
    let big = one(Bson::Int(5_000_000_000));
    assert_eq!(big[4], 0x12);
    assert_eq!(&big[7..15], &5_000_000_000_i64.to_le_bytes());
    let f = one(Bson::Double(1.5));
    assert_eq!(f[4], 0x01);
    assert_eq!(&f[7..15], &1.5f64.to_le_bytes());
    assert_eq!(one(Bson::Bool(true))[4..8], [0x08, b'k', 0, 1]);
    assert_eq!(one(Bson::Null), b"\x08\x00\x00\x00\x0ak\x00\x00");
    let arr = one(Bson::Array(vec![Bson::Str("a".into())]));
    assert_eq!(arr[4], 0x04);
    // The array is a document keyed "0".
    assert!(arr.windows(3).any(|w| w == [0x02, b'0', 0]));
    let doc = one(Bson::Doc(vec![]));
    assert_eq!(doc[4], 0x03);
    // A value that isn't a document is an empty document.
    assert_eq!(Bson::Str("x".into()).to_bytes(), b"\x05\x00\x00\x00\x00");
}

#[test]
fn voice_outcomes_without_a_reason_and_other_errors() {
    assert_eq!(
        voice_outcome(&json!({ "Result": "Fail" }), 25.0),
        VoiceOutcome::Refused("UnspecifiedFailure".into())
    );
    assert_eq!(
        voice_outcome(
            &json!({ "Result": "Fail", "Error": "BadAudioQuality" }),
            25.0
        ),
        VoiceOutcome::Refused("BadAudioQuality".into())
    );
    // A success without a signature isn't one.
    assert_eq!(
        voice_outcome(&json!({ "Result": "Success" }), 25.0),
        VoiceOutcome::Refused("UnspecifiedFailure".into())
    );
    // No rate in the details.
    assert_eq!(
        voice_outcome(
            &json!({ "Result": "Fail", "Error": "NotEnoughWords" }),
            25.0
        ),
        VoiceOutcome::Refused("NotEnoughWords".into())
    );
}

#[test]
fn speech_messages_and_link_encoding() {
    let h = speech_headers("speech.config", "RID", Some("application/json"));
    assert!(h.starts_with("Path: speech.config\r\nX-RequestId: RID\r\nX-Timestamp: "));
    assert!(h.ends_with("Content-Type: application/json\r\n"), "{h}");
    assert!(!speech_headers("audio", "R", None).contains("Content-Type"));
    let m = speech_binary("audio", "R", Some("audio/x-wav"), b"RIFF");
    let n = u16::from_be_bytes([m[0], m[1]]) as usize;
    assert!(
        std::str::from_utf8(&m[2..2 + n])
            .unwrap()
            .contains("audio/x-wav")
    );
    assert_eq!(&m[2 + n..], b"RIFF");
    assert_eq!(
        urlencode("Bearer a+b/c=d~e_f.g-h"),
        "Bearer%20a%2Bb%2Fc%3Dd~e_f.g-h"
    );
    assert_eq!(urlencode("é"), "%C3%A9");
    assert_eq!(HeadPose::Center.wire(), "Center");
    assert_eq!(HeadPose::Right.wire(), "Right");
}
