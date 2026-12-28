// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A channel post with files (TASK-1030): its body, and its one POST.

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";

/// A channel post with files is the outbox's body with the files' records
/// in it, and nothing else changed.
#[test]
fn a_post_carries_its_files_beside_its_fields() {
    let mut o = super::body_tests::chat_message();
    o.conversation_id = "19:0123456789abcdef0123456789abcdef@thread.tacv2".into();
    o.subject = "Plans".into();
    o.ams_references = vec!["0-wus-d1-pasted".into()];
    let mut without = post_body(&o);
    o.files = vec![
        json!({ "fileName": "p.png",
            "filePreview": { "previewUrl": "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" } }),
        json!({ "fileName": "a.txt" }),
    ];
    let with = post_body(&o);
    assert_eq!(
        with["properties"]["files"],
        serde_json::to_string(&o.files).unwrap()
    );
    without["properties"]["files"] = with["properties"]["files"].clone();
    without["amsreferences"] = json!(["0-wus-d1-pasted", "0-wus-d1-abc"]);
    assert_eq!(with, without);
}

/// Posted once: a refusal is an error with its status, never retried; an
/// account that didn't write it sends nothing.
#[tokio::test]
async fn a_post_with_files_goes_once() {
    use crate::api::client::HttpError;
    const CSA: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/crossposts";
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let mut o = super::body_tests::chat_message();
    o.conversation_id = "19:0123456789abcdef0123456789abcdef@thread.tacv2".into();
    o.sender_mri = String::new();
    let messages = format!("{CHAT}/v1/users/ME/conversations/");
    let status = |e: anyhow::Error| {
        e.chain()
            .find_map(|c| c.downcast_ref::<HttpError>())
            .map(|h| h.status)
    };
    for code in [429, 503] {
        server.json("POST", &messages, code, json!({}));
        assert_eq!(
            status(post_once(&client, &o).await.unwrap_err()),
            Some(code)
        );
        server.json("POST", CSA, code, json!({}));
        let mut c = o.clone();
        c.cross_post_channels = vec!["19:other@thread.tacv2".into()];
        assert_eq!(
            status(post_once(&client, &c).await.unwrap_err()),
            Some(code)
        );
    }
    assert_eq!(server.requests_to(&messages).len(), 2);
    assert_eq!(server.requests_to(CSA).len(), 2);
    o.sender_mri = "8:orgid:00000000-0000-0000-0000-00000000000b".into();
    assert!(post_once(&client, &o).await.is_err());
    assert_eq!(server.requests_to(&messages).len(), 2, "not the writer's");
}

/// An announcement lists every picture it uses, its banner's after the
/// pasted ones and the files' previews, each once (TASK-1330): with files
/// and without, posted now and scheduled.
#[tokio::test]
async fn a_banners_picture_joins_the_posts_others() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let messages = format!("{CHAT}/v1/users/ME/conversations/");
    let drafts = format!("{CHAT}/v1/users/ME/drafts");
    server.json("POST", &messages, 201, json!({}));
    server.json("POST", &drafts, 201, json!({}));
    let mut o = super::body_tests::chat_message();
    o.conversation_id = "19:0123456789abcdef0123456789abcdef@thread.tacv2".into();
    o.sender_mri = String::new();
    o.banner_theme = Some("0".into());
    o.banner_image = Some(BannerImage {
        path: "/tmp/banner.png".into(),
        width: 1200,
        height: 300,
        id: "0-wus-d1-banner".into(),
        src: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-banner/views/imgpsh_fullsize".into(),
    });
    let file = json!({ "fileName": "p.png",
        "filePreview": { "previewUrl": "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" } });
    let pasted = ["0-wus-d1-one", "0-wus-d1-two"];
    let cases = [
        (&pasted[..0], false, json!(["0-wus-d1-banner"])),
        (
            &pasted[..],
            false,
            json!(["0-wus-d1-one", "0-wus-d1-two", "0-wus-d1-banner"]),
        ),
        (
            &pasted[..],
            true,
            json!([
                "0-wus-d1-one",
                "0-wus-d1-two",
                "0-wus-d1-abc",
                "0-wus-d1-banner"
            ]),
        ),
    ];
    for (pictures, files, all) in cases {
        o.ams_references = pictures.iter().map(|p| p.to_string()).collect();
        o.files = if files {
            vec![file.clone()]
        } else {
            Vec::new()
        };
        post_once(&client, &o).await.unwrap();
        let posted = server.requests_to(&messages).pop().unwrap().json();
        assert_eq!(posted["amsreferences"], all, "posted, files {files}");
        super::super::scheduled::schedule(&client, TeamsClient::new, &o, 4_000_000_000_000)
            .await
            .unwrap();
        let later = server.requests_to(&drafts).pop().unwrap().json();
        assert_eq!(
            later["message"]["amsreferences"], all,
            "scheduled, files {files}"
        );
    }
    // Its reference there already: not twice.
    o.ams_references.push("0-wus-d1-banner".into());
    assert_eq!(
        post_body(&o)["amsreferences"],
        json!([
            "0-wus-d1-one",
            "0-wus-d1-two",
            "0-wus-d1-banner",
            "0-wus-d1-abc"
        ])
    );
}

/// An announcement's banner stands beside the post's other cards: a Loop
/// component and an app's card for a link stay, each with its place in the
/// text (TASK-1330).
#[test]
fn a_banners_card_joins_the_posts_others() {
    let ids = |o: &Outgoing| -> Vec<String> {
        let cards = post_body(o)["properties"]["cards"].clone();
        let cards: Vec<serde_json::Value> = serde_json::from_str(cards.as_str().unwrap()).unwrap();
        cards
            .iter()
            .map(|c| c["appId"].as_str().unwrap().to_string())
            .collect()
    };
    let mut o = super::body_tests::chat_message();
    o.conversation_id = "19:0123456789abcdef0123456789abcdef@thread.tacv2".into();
    o.banner_theme = Some("0".into());
    assert_eq!(ids(&o), ["announcement-card"]);

    o.loop_component = Some(LoopEmbed {
        component_url: "https://contoso.sharepoint.com/x.loop".into(),
        card_client_id: "card-1".into(),
    });
    assert_eq!(ids(&o), ["FluidEmbedCard", "announcement-card"]);
    let b = post_body(&o);
    assert_eq!(b["postType"], "Announcement");
    assert!(b["content"].as_str().unwrap().contains("itemid=\"card-1\""));

    o.loop_component = None;
    let card = super::super::link_unfurl::AppCard {
        app_id: "an-app".into(),
        content: json!({ "title": "A link" }),
        ..Default::default()
    };
    o.app_card = Some((card, "app-preview-card-1".into()));
    assert_eq!(ids(&o), ["an-app", "announcement-card"]);
    o.banner_theme = None;
    assert_eq!(ids(&o), ["an-app"]);
}
