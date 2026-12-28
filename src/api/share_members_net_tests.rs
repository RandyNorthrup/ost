// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat's or channel's members who can't open a shared file, and Give
//! access, against the test server.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply};

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com/v1/threads/";
const BATCH: &str = "https://graph.microsoft.com/v1.0/$batch";

fn oid(n: usize) -> String {
    format!("0a0a0000-0000-4000-8000-{n:012}")
}

fn item(host: &str) -> ItemRef {
    ItemRef {
        site: format!("https://{host}/personal/a_b_com"),
        list: "{0A1B2C3D-0000-4000-8000-00000000000B}".into(),
        item: "{0A1B2C3D-0000-4000-8000-00000000000A}".into(),
    }
}

fn check_url(host: &str) -> String {
    format!(
        "https://{host}/personal/a_b_com/_api/web/lists/getbyid(@a1)/GetItemByUniqueId(@a2)/CheckPermissions"
    )
}

fn invite_url(host: &str) -> String {
    format!(
        "https://{host}/personal/a_b_com/_api/v2.0/sites/root/items/0a1b2c3d-0000-4000-8000-00000000000a/driveItem/invite"
    )
}

/// You, `n` people and a bot in `thread`.
fn roster(server: &MockServer, path: &str, n: usize) {
    let mut members = vec![
        json!({ "id": format!("8:orgid:{ME_OID}") }),
        json!({ "id": "28:0b0b0000-0000-4000-8000-000000000001" }),
    ];
    members.extend((0..n).map(|i| json!({ "id": format!("8:orgid:{}", oid(i)) })));
    server.json(
        "GET",
        &format!("{CHAT}{path}"),
        200,
        json!({ "members": members }),
    );
}

/// Graph's `$batch`: person n is `p<n>@x.test`; `guest` is one, and `gone`
/// isn't in the directory any more.
fn directory(server: &MockServer, guest: usize, gone: usize) {
    server.on("POST", BATCH, move |req| {
        let responses: Vec<Value> = req.json()["requests"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let url = r["url"].as_str().unwrap();
                let id = url.split(['/', '?']).nth(2).unwrap();
                let n: usize = id.rsplit('-').next().unwrap().parse().unwrap();
                if n == gone {
                    return json!({ "id": r["id"], "status": 404, "body": {} });
                }
                let upn = if n == guest {
                    format!("P{n}_out.test#EXT#@x.test")
                } else {
                    format!("P{n}@x.test")
                };
                json!({ "id": r["id"], "status": 200, "body": { "userPrincipalName": upn } })
            })
            .collect();
        Reply::json(200, json!({ "responses": responses }))
    });
}

/// SharePoint's CheckPermissions: everyone asked about can open the file
/// but `shut`.
fn permissions(server: &MockServer, host: &str, shut: &'static [&'static str]) {
    server.on("POST", &check_url(host), move |req| {
        let results: Vec<Value> = req.json()["recipients"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let who = r["email"].as_str().unwrap();
                let ok = !shut.contains(&who.rsplit('|').next().unwrap());
                json!({ "inputEntity": who, "hasAccess": ok })
            })
            .collect();
        Reply::json(
            200,
            json!({ "d": { "CheckPermissions": { "results": results } } }),
        )
    });
}

const NOBODY: usize = usize::MAX;

#[tokio::test]
async fn a_chat_whose_members_all_have_access_names_nobody() {
    let host = "ostd-members-all.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    roster(&server, "", 2);
    directory(&server, NOBODY, NOBODY);
    permissions(&server, host, &[]);
    let chat = Roster::Chat("19:members-all@thread.v2".into());
    let got = check(&client, &item(host), &chat).await.unwrap();
    assert_eq!(got, MembersAccess::default());
    // Both were asked about, in one request; you and the bot weren't.
    let asked = server.requests_to(&check_url(host));
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].json(),
        json!({ "recipients": [
            { "email": "i:0#.f|membership|p0@x.test" },
            { "email": "i:0#.f|membership|p1@x.test" },
        ] })
    );
}

#[tokio::test]
async fn members_without_access_are_named_but_nobody_the_directory_lost() {
    let host = "ostd-members-some.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    roster(&server, "", 4);
    // Person 3 left the organization.
    directory(&server, 2, 3);
    permissions(&server, host, &["p1@x.test", "p2_out.test#ext#@x.test"]);
    let chat = Roster::Chat("19:members-some@thread.v2".into());
    let got = check(&client, &item(host), &chat).await.unwrap();
    assert_eq!(
        got,
        MembersAccess {
            no_access: vec![
                ShutOut {
                    oid: oid(1),
                    guest: false
                },
                ShutOut {
                    oid: oid(2),
                    guest: true
                },
            ],
            limit: 0,
        }
    );
}

#[tokio::test]
async fn a_big_chat_is_asked_about_up_to_the_limit_thirty_at_a_time() {
    let host = "ostd-members-big.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    roster(&server, "", 130);
    directory(&server, NOBODY, NOBODY);
    // (The 121st is past the limit: never asked about.)
    permissions(&server, host, &["p99@x.test", "p120@x.test"]);
    let chat = Roster::Chat("19:members-big@thread.v2".into());
    let got = check(&client, &item(host), &chat).await.unwrap();
    assert_eq!(got.limit, 100);
    assert_eq!(
        got.no_access,
        [ShutOut {
            oid: oid(99),
            guest: false
        }]
    );
    let mut sizes: Vec<usize> = server
        .requests_to(&check_url(host))
        .iter()
        .map(|r| r.json()["recipients"].as_array().unwrap().len())
        .collect();
    sizes.sort_unstable();
    assert_eq!(sizes, [10, 30, 30, 30]);
}

#[tokio::test]
async fn a_channel_asks_its_roster_and_exactly_the_limit_is_not_too_big() {
    let host = "ostd-members-channel.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    roster(&server, "", 100);
    directory(&server, NOBODY, NOBODY);
    permissions(&server, host, &["p5@x.test"]);
    let team = Roster::Team("19:members-team@thread.tacv2".into());
    let got = check(&client, &item(host), &team).await.unwrap();
    assert_eq!(got.limit, 0);
    assert_eq!(got.no_access.len(), 1);
    let read = server.requests_to(CHAT);
    assert_eq!(read.len(), 1);
    assert!(read[0].path().ends_with("/members"), "{}", read[0].path());
}

#[tokio::test]
async fn a_check_that_fails_is_an_error_not_an_answer() {
    let host = "ostd-members-fail.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    roster(&server, "", 2);
    let chat = Roster::Chat("19:members-fail@thread.v2".into());
    // The directory answers for nobody.
    server.json("POST", BATCH, 500, json!({}));
    assert!(check(&client, &item(host), &chat).await.is_err());
    assert!(server.requests_to(&check_url(host)).is_empty());
    // SharePoint refuses.
    directory(&server, NOBODY, NOBODY);
    server.json("POST", &check_url(host), 403, json!({}));
    assert!(check(&client, &item(host), &chat).await.is_err());
    // A file with no SharePoint item: nothing to ask, nothing said.
    let before = server.requests().len();
    let none = check(&client, &ItemRef::default(), &chat).await.unwrap();
    assert_eq!(none, MembersAccess::default());
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn give_access_invites_the_members_and_a_refusal_is_an_error() {
    let host = "ostd-members-grant.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    server.mint_tokens();
    let people: Vec<ShutOut> = (0..2)
        .map(|n| ShutOut {
            oid: oid(n),
            guest: false,
        })
        .collect();
    server.json(
        "POST",
        &invite_url(host),
        200,
        json!({ "value": [{ "id": "1", "roles": ["read"] }, { "id": "2", "roles": ["read"] }] }),
    );
    grant(&item(host), &people).await.unwrap();
    let sent = server.requests_to(&invite_url(host));
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].json(),
        json!({
            "recipients": [{ "objectId": oid(0) }, { "objectId": oid(1) }],
            "roles": ["read"],
            "requireSignIn": true,
            "sendInvitation": false,
        })
    );
    // Only some got it.
    server.json(
        "POST",
        &invite_url(host),
        207,
        json!({ "value": [
            { "id": "1", "roles": ["read"] },
            { "failedRecipientResults": [{ "error": { "code": "accessDenied" } }] },
        ] }),
    );
    assert!(grant(&item(host), &people).await.is_err());
    // Nobody did.
    server.json("POST", &invite_url(host), 403, json!({}));
    assert!(grant(&item(host), &people).await.is_err());
    // Nobody to give it to, or no file: nothing is sent.
    let before = server.requests_to(&invite_url(host)).len();
    assert!(grant(&item(host), &[]).await.is_err());
    assert!(grant(&ItemRef::default(), &people).await.is_err());
    assert_eq!(server.requests_to(&invite_url(host)).len(), before);
}

/// SharePoint's refusal can name the file and people: whoever asked may read
/// it, the log gets its status and error code.
#[tokio::test]
async fn a_refusal_leaves_sharepoints_words_out_of_the_log() {
    let host = "ostd-members-words.sharepoint.com";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    roster(&server, "", 2);
    directory(&server, NOBODY, NOBODY);
    let chat = Roster::Chat("19:members-words@thread.v2".into());
    let words = "Avery Example may not open Quarter plan.docx";
    // (The REST method's answer, then the v2.x API's.)
    server.json(
        "POST",
        &check_url(host),
        403,
        json!({ "error": { "code": "-2147024891, System.UnauthorizedAccessException",
            "message": { "lang": "en-US", "value": words } } }),
    );
    server.json(
        "POST",
        &invite_url(host),
        403,
        json!({ "error": { "code": "accessDenied", "message": words } }),
    );
    let checked = check(&client, &item(host), &chat).await.unwrap_err();
    let person = ShutOut {
        oid: oid(0),
        guest: false,
    };
    let given = grant(&item(host), &[person]).await.unwrap_err();
    for (e, code) in [
        (
            checked,
            "SharePoint 403 Forbidden: -2147024891, System.UnauthorizedAccessException",
        ),
        (given, "SharePoint 403 Forbidden: accessDenied"),
    ] {
        assert!(format!("{e:#}").contains(words), "{e:#}");
        assert_eq!(crate::api::client::log_error(&e, 400), code);
        let detail = crate::api::client::error_detail(&e, 400);
        assert!(detail.ends_with(code), "{detail}");
        assert!(!detail.contains("Avery"), "{detail}");
    }
}

#[test]
fn a_grant_never_names_more_than_the_limit() {
    let many: Vec<ShutOut> = (0..150)
        .map(|n| ShutOut {
            oid: oid(n),
            guest: false,
        })
        .collect();
    let body = grant_body(&many);
    assert_eq!(body["recipients"].as_array().unwrap().len(), GRANT_LIMIT);
    assert_eq!(body["roles"], json!(["read"]));
    assert!(!granted(&json!({})), "an answer without entries");
}
