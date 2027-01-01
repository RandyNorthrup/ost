// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The About dialog's requests against the local test server: the middle
//! tier's definitions, entitlements and catalog, AppSuggestions' ratings,
//! usage and reviews, and sharing an app.

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};
use serde_json::json;

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const SUGGESTIONS: &str = "https://amer.appsuggestions.teams.microsoft.com";

/// The test account with AppSuggestions in its region (as `/api`, the way
/// the region's GTM names it).
fn sign_in(server: &MockServer) -> TeamsClient {
    let mut c = signed_in_config();
    c.set_region_gtms(json!({
        "chatService": "https://amer.ng.msg.teams.microsoft.com",
        "middleTier": MT,
        "appsSuggestionService": format!("{SUGGESTIONS}/api/"),
    }));
    server.mint_tokens();
    server.sign_in_with(c)
}

fn bearer(req: &crate::test_support::Request) -> bool {
    req.header("authorization")
        .is_some_and(|h| h.starts_with("Bearer ") && h.len() > 7)
}

/// A definition as the middle tier sends it, trimmed.
fn def(id: &str, name: &str) -> serde_json::Value {
    json!({
        "id": id, "name": name, "developerName": "Contoso",
        "largeImageUrl": format!("https://res.cdn.office.net/{id}.png"),
        "shortDescription": format!("{name} in short"),
        "longDescription": format!("All about {name}"),
        "manifestVersion": "1.17",
        "categories": ["Productivity"],
        "staticTabs": [{"entityId": "home", "scopes": ["Personal"]}],
        "configurableTabs": [{"configurationUrl": format!("https://{id}.example/config"), "scopes": ["team"]}],
    })
}

#[tokio::test]
async fn entitlements_ask_for_your_pinned_apps_and_read_every_list() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}/beta/users/apps/aggregatedEntitlements");
    server.json(
        "POST",
        &url,
        200,
        json!({"value": {"userEntitlements": {
            "personal": [{"id": "APP-ONE", "state": "Installed"}, {"state": "Installed"}],
            "pinned": [{"id": "app-two"}],
            "other": "not a list",
        }}}),
    );
    let got = entitlements(&client).await.unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got["app-one"], "Installed");
    assert_eq!(got["app-two"], "");
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].query("appbarview").as_deref(), Some("userpinned"));
    assert_eq!(sent[0].json(), json!([]));
    assert!(bearer(&sent[0]));

    // No entitlements in the answer: none.
    server.json("POST", &url, 200, json!({"value": {}}));
    assert!(entitlements(&client).await.unwrap().is_empty());
    // A refusal is an error.
    server.json("POST", &url, 503, json!({}));
    assert!(entitlements(&client).await.is_err());
}

#[tokio::test]
async fn without_a_middle_tier_nothing_is_asked() {
    let server = MockServer::start();
    let mut c = signed_in_config();
    c.set_region_gtms(json!({"chatService": "https://amer.ng.msg.teams.microsoft.com"}));
    let client = server.sign_in_with(c);
    let e = entitlements(&client).await.unwrap_err();
    assert!(e.to_string().contains("middle-tier"), "{e}");
    assert!(definitions(&client, &["a".into()]).await.is_err());
    assert!(definition(&client, "a").await.is_err());
    assert!(catalog(&client).await.is_err());
    // Nor without AppSuggestions.
    let e = reviews(&client, "a", ReviewSort::MostRecent, 5, None)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("suggestions"), "{e}");
    assert!(post_review(&client, "a", 5, "", "", true).await.is_err());
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn definitions_are_asked_in_one_batch() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}/beta/users/apps/batchedDefinitions");
    server.json(
        "POST",
        &url,
        200,
        json!({"value": [def("d-1", "One"), def("d-2", "Two")]}),
    );
    let ids = vec!["d-1".to_string(), "d-2".to_string()];
    let got = definitions(&client, &ids).await.unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got[1]["name"], "Two");
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].json(), json!(["d-1", "d-2"]));
    assert!(bearer(&sent[0]));

    // The bare list (no `value`) reads the same.
    server.json("POST", &url, 200, json!([def("d-3", "Three")]));
    assert_eq!(definitions(&client, &ids).await.unwrap()[0]["id"], "d-3");
    let one = definition(&client, "d-3").await.unwrap();
    assert_eq!(one["name"], "Three");
    assert_eq!(server.requests_to(&url)[2].json(), json!(["d-3"]));

    // Something that isn't a list: none, and no single definition.
    server.json("POST", &url, 200, json!({"value": {"x": 1}}));
    assert!(definitions(&client, &ids).await.unwrap().is_empty());
    server.json("POST", &url, 200, json!({"value": []}));
    let e = definition(&client, "gone").await.unwrap_err();
    assert_eq!(e.to_string(), "The app isn't available");
    server.json("POST", &url, 500, json!({}));
    assert!(definitions(&client, &ids).await.is_err());
}

#[tokio::test]
async fn reviews_are_asked_as_teams_asks_and_read_with_their_authors() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let list = format!("{SUGGESTIONS}/odata/v1/apps/app%2F1/reviews");
    let next = format!("{SUGGESTIONS}/odata/v1/apps/app%2F1/reviews?$skiptoken=2");
    server.json(
        "GET",
        &list,
        200,
        json!({
            "@odata.count": 3,
            "@odata.nextLink": next,
            "value": [
                {"id": "r1", "title": "Mine", "content": "Good", "rating": 4,
                 "author": {"me": true, "name": "Test User"}, "updatedAt": "2020-01-01T00:00:00Z"},
                {"id": "r2", "rating": 9, "anonymous": true, "author": {"name": "Hidden"},
                 "developerReply": {"content": "Thanks"}},
                {"id": "r3", "rating": 2, "author": {"name": "Ada"}, "updatedAt": "not a date"},
            ],
        }),
    );
    let page = reviews(&client, "app/1", ReviewSort::LowestRating, 5, None)
        .await
        .unwrap();
    assert_eq!(page.count, 3);
    assert_eq!(page.next, next);
    let authors: Vec<&str> = page.reviews.iter().map(|r| r.author.as_str()).collect();
    assert_eq!(authors, ["You", "Anonymous", "Ada"]);
    assert_eq!(page.reviews[0].title, "Mine");
    assert!(page.reviews[0].when.ends_with("years ago"));
    assert_eq!(page.reviews[1].rating, 5);
    assert_eq!(page.reviews[1].developer_reply, "Thanks");
    assert_eq!(page.reviews[2].when, "");

    let sent = server.requests_to(&list);
    assert_eq!(sent.len(), 1);
    let q = &sent[0];
    assert_eq!(q.query("$filter").as_deref(), Some(DEFAULT_REVIEWS_FILTER));
    assert_eq!(
        q.query("$orderby").as_deref(),
        Some("rating asc, content desc")
    );
    assert_eq!(q.query("$count").as_deref(), Some("true"));
    assert_eq!(q.header("prefer"), Some("odata.maxpagesize=5"));
    assert_eq!(q.header("x-client-ui-language"), Some("en-us"));
    assert!(
        q.header("clientinfo")
            .is_some_and(|c| c.starts_with("os=linux; ") && c.contains("utcOffset="))
    );
    assert!(bearer(q));

    // The next page is asked at its link as given.
    server.json("GET", &next, 200, json!({"value": []}));
    let more = reviews(&client, "app/1", ReviewSort::MostRecent, 10, Some(&next))
        .await
        .unwrap();
    assert!(more.reviews.is_empty() && more.next.is_empty() && more.count == 0);
    assert_eq!(server.requests_to(&next).len(), 1);
    // A link somewhere else is refused without a request.
    let e = reviews(
        &client,
        "app/1",
        ReviewSort::MostRecent,
        10,
        Some("https://elsewhere.example/odata"),
    )
    .await
    .unwrap_err();
    assert_eq!(e.to_string(), "Unexpected reviews link");
    assert_eq!(
        server
            .requests()
            .iter()
            .filter(|r| r.method == "GET")
            .count(),
        2
    );
}

#[tokio::test]
async fn an_app_without_reviews_has_an_empty_page_and_errors_are_errors() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let none = format!("{SUGGESTIONS}/odata/v1/apps/none/reviews");
    server.on("GET", &none, |_| Reply::status(404));
    let page = reviews(&client, "none", ReviewSort::HighestRating, 1, None)
        .await
        .unwrap();
    assert_eq!(page, ReviewPage::default());
    let sent = server.requests_to(&none);
    assert_eq!(
        sent[0].query("$orderby").as_deref(),
        Some("rating desc, content desc")
    );
    server.on(
        "GET",
        &format!("{SUGGESTIONS}/odata/v1/apps/busy/reviews"),
        |_| Reply::status(429).header("retry-after", "0"),
    );
    assert!(
        reviews(&client, "busy", ReviewSort::MostRecent, 1, None)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn details_bring_the_services_together() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let mut d = def("DET-1", "Details app");
    d["supportedLanguages"] = json!(["fr", "en-us"]);
    d["version"] = json!("2.0.1");
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        200,
        json!({"value": [d]}),
    );
    server.json(
        "GET",
        &format!("{SUGGESTIONS}/api/v2/apps/ratings"),
        200,
        json!([
            {"id": "det-1", "average": 4.25, "count": 1500,
             "breakdown": {"fiveStars": 1000, "fourStars": 300, "threeStars": 100, "twoStars": 50, "oneStar": 50}},
            {"id": "other", "average": 1.0, "count": 1},
            {"average": 3.0},
        ]),
    );
    server.json(
        "GET",
        &format!("{SUGGESTIONS}/odata/v1/apps/DET-1?$expand=usage"),
        200,
        json!({"usage": {"installCount": 2_500_000}}),
    );
    server.json(
        "GET",
        &format!("{SUGGESTIONS}/odata/v1/apps/DET-1/reviews"),
        200,
        json!({"@odata.count": 42, "value": [{"id": "r", "rating": 5}]}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"a": [{"id": "Det-1", "state": "InstalledAndFavorited"}]}}}),
    );
    let got = details(&client, "DET-1").await.unwrap();
    assert_eq!(got.id, "DET-1");
    assert_eq!(got.name, "Details app");
    assert_eq!(got.version, "2.0.1");
    assert_eq!(got.installs, 2_500_000);
    assert_eq!(got.installs_text, "2.5M");
    assert_eq!(got.reviews_count, 42);
    assert_eq!(got.rating.average, "4.3");
    assert_eq!(got.rating.count_text, "1.5K");
    assert_eq!(got.rating.stars, [1000, 300, 100, 50, 50]);
    assert!(got.installed);
    assert_eq!(got.config_url, "https://DET-1.example/config");
    assert_eq!(got.language_first, "English (United States)");
    assert_eq!(got.languages, ["Français", "English (United States)"]);
    assert_eq!(
        got.share_link,
        "https://teams.microsoft.com/l/app/DET-1?source=app-header-share-entrypoint"
    );
    // Reviews were asked for one, to count them.
    let r = server.requests_to(&format!("{SUGGESTIONS}/odata/v1/apps/DET-1/reviews"));
    assert_eq!(r[0].header("prefer"), Some("odata.maxpagesize=1"));
    // The ratings list is kept for the session: asked once.
    let again = details(&client, "DET-1").await.unwrap();
    assert_eq!(again.rating, got.rating);
    assert_eq!(
        server
            .requests_to(&format!("{SUGGESTIONS}/api/v2/apps/ratings"))
            .len(),
        1
    );
}

#[tokio::test]
async fn details_open_even_when_the_side_services_fail() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let mut d = def("side-1", "Side");
    d["state"] = json!("Installed");
    let defs = format!("{MT}/beta/users/apps/batchedDefinitions");
    server.json("POST", &defs, 200, json!([d]));
    // Ratings, usage and reviews: 404 (nothing); entitlements: 500.
    server.on("GET", SUGGESTIONS, |_| Reply::status(404));
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        500,
        json!({}),
    );
    let got = details(&client, "side-1").await.unwrap();
    assert_eq!(got.installs, 0);
    assert_eq!(got.reviews_count, 0);
    assert_eq!(got.rating.average, "");
    assert_eq!(got.rating.count, 0);
    // No entitlement: the definition's own state counts.
    assert!(got.installed);

    // Without the definition there are no details.
    server.json("POST", &defs, 200, json!({"value": []}));
    assert!(details(&client, "side-1").await.is_err());
}

/// The middle tier's catalog in two pages.
fn catalog_pages(server: &MockServer) {
    server.on(
        "GET",
        &format!("{MT}/beta/users/apps/definitionsv2"),
        |req| match req.header("x-ms-continuation") {
            None => Reply::json(
                200,
                json!({"value": {
                    "appDefinitions": [
                        {"id": "cat-a", "name": "Alpha", "bots": [{"id": "28:BOT-A"}], "largeImageUrl": "https://res.cdn.office.net/a.png",
                         "categories": ["Productivity"], "developerName": "Contoso", "devicePermissions": ["media"]},
                        {"id": "cat-b", "name": "Beta", "bots": [{"botId": "bot-b"}], "largeImageUrl": "file:///b.png",
                         "categories": ["Productivity"], "developerName": "Fabrikam", "shortDescription": "B"},
                    ],
                    "continuationToken": "page-2",
                }}),
            ),
            Some("page-2") => Reply::json(
                200,
                json!({"value": {
                    "appDefinitions": [{"id": "cat-c", "name": "Gamma", "categories": ["Productivity"],
                        "developerName": "Northwind", "devicePermissions": ["geolocation", "unknown"]}],
                    "continuationToken": "",
                }}),
            ),
            Some(other) => Reply::text(400, &format!("unexpected continuation {other}")),
        },
    );
}

#[tokio::test]
async fn the_catalog_follows_continuations_and_is_kept() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    let url = format!("{MT}/beta/users/apps/definitionsv2");
    let all = catalog(&client).await.unwrap();
    let ids: Vec<&str> = all.iter().filter_map(|d| d["id"].as_str()).collect();
    assert_eq!(ids, ["cat-a", "cat-b", "cat-c"]);
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].header("x-ms-continuation"), None);
    assert_eq!(sent[1].header("x-ms-continuation"), Some("page-2"));
    assert!(bearer(&sent[1]));
    // Kept: the next ask sends nothing.
    assert_eq!(catalog(&client).await.unwrap().len(), 3);
    assert_eq!(server.requests_to(&url).len(), 2);
}

#[tokio::test]
async fn a_catalog_error_is_not_kept() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/definitionsv2"),
        500,
        json!({}),
    );
    assert!(catalog(&client).await.is_err());
    // The bot's app can't be found then.
    assert_eq!(app_for_bot(&client, "28:bot-a").await, None);
    catalog_pages(&server);
    assert_eq!(catalog(&client).await.unwrap().len(), 3);
    assert_eq!(
        app_for_bot(&client, "28:bot-a")
            .await
            .map(|a| a.0)
            .as_deref(),
        Some("cat-a")
    );
}

#[tokio::test]
async fn a_bot_belongs_to_its_catalog_app() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    assert_eq!(
        app_for_bot(&client, "28:bot-a").await,
        Some((
            "cat-a".into(),
            "Alpha".into(),
            "https://res.cdn.office.net/a.png".into()
        ))
    );
    // A bare id, any case; an icon that isn't https is left out.
    assert_eq!(
        app_for_bot(&client, "BOT-B").await,
        Some(("cat-b".into(), "Beta".into(), String::new()))
    );
    assert_eq!(app_for_bot(&client, "28:nobody").await, None);
}

/// A chat's bots' pictures are asked for at once as it opens: one
/// download of the catalog serves them all, and later ones send nothing
/// (TASK-0575: each used to download and keep a copy of its own).
#[tokio::test]
async fn bots_asked_at_once_share_one_catalog_download() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    let url = format!("{MT}/beta/users/apps/definitionsv2");
    let (a, b, c) = tokio::join!(
        app_for_bot(&client, "28:bot-a"),
        app_for_bot(&client, "28:bot-b"),
        app_for_bot(&client, "28:nobody"),
    );
    assert_eq!(a.map(|a| a.0).as_deref(), Some("cat-a"));
    assert_eq!(b.map(|b| b.1).as_deref(), Some("Beta"));
    assert_eq!(c, None);
    assert_eq!(server.requests_to(&url).len(), 2, "two pages, once");
    assert_eq!(
        app_for_bot(&client, "bot-a").await.map(|a| a.0).as_deref(),
        Some("cat-a")
    );
    assert_eq!(server.requests_to(&url).len(), 2);
    // The store's callers at once share one download too.
    let (x, y) = tokio::join!(catalog(&client), catalog(&client));
    assert_eq!((x.unwrap().len(), y.unwrap().len()), (3, 3));
    assert_eq!(server.requests_to(&url).len(), 4);
}

/// The first definition that lists a bot is its app, as a search of the
/// catalog finds it.
#[tokio::test]
async fn a_bot_listed_twice_belongs_to_the_first_app() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/definitionsv2"),
        200,
        json!({"value": {"appDefinitions": [
            {"id": "no-bots", "name": "Tab only"},
            {"id": "first", "name": "First", "bots": [{"id": "28:twice"}], "largeImageUrl": 7},
            {"id": "second", "name": "Second", "bots": [{"botId": "TWICE"}]},
        ]}}),
    );
    assert_eq!(
        app_for_bot(&client, "28:twice").await,
        Some(("first".into(), "First".into(), String::new()))
    );
}

#[tokio::test]
async fn more_like_this_ranks_by_suggestions() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    let url = format!("{SUGGESTIONS}/api/v1/users/apps/suggestions");
    server.json(
        "POST",
        &url,
        200,
        json!({"value": [{"teamsAppId": "cat-c"}, {"other": 1}, {"teamsAppId": "cat-b"}]}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {}}}),
    );
    let got = similar(&client, "cat-a").await.unwrap();
    let names: Vec<&str> = got.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Gamma", "Beta"]);
    assert_eq!(got[1].short, "B");
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].json(), json!([]));
    assert!(sent[0].header("clientinfo").is_some());
    assert!(bearer(&sent[0]));

    // An app outside the catalog: its own definition; ranking failing
    // leaves the catalog order.
    let defs = format!("{MT}/beta/users/apps/batchedDefinitions");
    server.json(
        "POST",
        &defs,
        200,
        json!({"value": [{"id": "outside", "name": "Outside", "categories": ["Microsoft", "Productivity"]}]}),
    );
    server.json("POST", &url, 500, json!({}));
    let got = similar(&client, "outside").await.unwrap();
    let names: Vec<&str> = got.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Beta", "Gamma"]);
    assert_eq!(server.requests_to(&defs)[0].json(), json!(["outside"]));
}

#[tokio::test]
async fn sharing_posts_the_note_link_and_card_to_the_chat() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19%3Achat%40thread.v2/messages";
    server.json("POST", url, 201, json!({"OriginalArrivalTime": 1}));
    let rating = json!({"average": 5.0, "count": 1});
    let d = details_from(&def("share-1", "Sharer"), &rating, 0, 0, "en-us", None);
    share(
        &client,
        "19:chat@thread.v2",
        "Look <here>\n& there",
        &d,
        true,
    )
    .await
    .unwrap();
    let sent = server.requests_to(url);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
    let body = sent[0].json();
    let content = body["content"].as_str().unwrap();
    assert!(
        content.starts_with(
            "<p>Look &lt;here&gt;<br>&amp; there<br><br><a href=\"https://teams.microsoft.com/l/app/share-1?"
        ),
        "{content}"
    );
    assert!(content.contains("schema.skype.com/InputExtension"));
    assert_eq!(body["imdisplayname"], "Test User");
    let cards: serde_json::Value =
        serde_json::from_str(body["properties"]["cards"].as_str().unwrap()).unwrap();
    let items = &cards[0]["content"]["body"][0]["items"];
    assert_eq!(items[1]["text"], "Sharer in short");
    assert_eq!(items[2]["columns"][2]["items"][0]["text"], "(1 rating)");

    // Without the card: none in the message.
    share(&client, "19:chat@thread.v2", "", &d, false)
        .await
        .unwrap();
    let body = server.requests_to(url)[1].json();
    assert_eq!(body["properties"]["cards"], "[]");
    assert!(!body["content"].as_str().unwrap().contains("InputExtension"));

    // The chat service refusing it is an error.
    server.json("POST", url, 403, json!({}));
    assert!(
        share(&client, "19:chat@thread.v2", "x", &d, true)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn reviews_are_posted_and_reported_as_teams_sends_them() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{SUGGESTIONS}/odata/v1/apps/rev%3A1/reviews");
    server.on("POST", &url, |_| Reply::status(201));
    post_review(&client, "rev:1", 9, "  Great  ", "   ", false)
        .await
        .unwrap();
    post_review(&client, "rev:1", 0, "", " Fine ", true)
        .await
        .unwrap();
    let sent = server.requests_to(&url);
    assert_eq!(
        sent[0].json(),
        json!({"rating": 5, "anonymous": false, "title": "Great"})
    );
    assert_eq!(
        sent[1].json(),
        json!({"rating": 1, "anonymous": true, "content": "Fine"})
    );
    assert!(sent[0].header("clientinfo").is_some());
    assert!(bearer(&sent[0]));
    server.on("POST", &url, |_| Reply::status(400));
    assert!(
        post_review(&client, "rev:1", 3, "", "", true)
            .await
            .is_err()
    );

    let report = format!("{SUGGESTIONS}/odata/v1/apps/rev%3A1/reviews/r%2F2/reports");
    server.on("POST", &report, |_| Reply::status(204));
    report_review(&client, "rev:1", "r/2", "SpamAndAdvertising", "ads")
        .await
        .unwrap();
    let sent = server.requests_to(&report);
    assert_eq!(
        sent[0].json(),
        json!({"content": "ads", "reason": "SpamAndAdvertising"})
    );
    // An unknown reason is refused before anything is sent.
    let e = report_review(&client, "rev:1", "r/2", "Boring", "")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Unknown report reason");
    assert_eq!(server.requests_to(&report).len(), 1);
    server.on("POST", &report, |_| Reply::status(500));
    assert!(
        report_review(&client, "rev:1", "r/2", "Other", "")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn app_permissions_list_your_apps_that_ask_for_devices() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"p": [
            {"id": "CAT-A", "state": "Installed"},
            {"id": "cat-b", "state": "Installed"},
            {"id": "uploaded", "state": "Installed"},
        ]}}}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/teams/apps/aggregatedEntitlements"),
        200,
        json!({"value": {
            "teamsEntitlements": {"19:team@thread.tacv2": [{"id": "team-app", "state": "NotInstalled"}, {"id": "no-definition"}]},
            "definitions": {"team-app": {"id": "team-app", "name": "Zeta team app",
                "largeImageUrl": "https://res.cdn.office.net/z.png", "devicePermissions": ["notifications", "midi"]}},
        }}),
    );
    // An app of yours outside the catalog: its own definition.
    let defs = format!("{MT}/beta/users/apps/batchedDefinitions");
    server.on("POST", &defs, |req| match req.json()[0].as_str() {
        Some("uploaded") => Reply::json(
            200,
            json!({"value": [{"id": "uploaded", "name": "beta uploaded", "devicePermissions": ["OpenExternal"]}]}),
        ),
        _ => Reply::status(500),
    });
    let got = permission_apps(
        &client,
        &["19:team@thread.tacv2".to_string()],
        &["CHANGED-GONE".to_string(), "cat-c".to_string()],
    )
    .await
    .unwrap();
    let rows: Vec<(&str, &str)> = got
        .iter()
        .map(|a| (a.id.as_str(), a.name.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("cat-a", "Alpha"),
            ("uploaded", "beta uploaded"),
            ("cat-c", "Gamma"),
            ("team-app", "Zeta team app"),
        ]
    );
    assert_eq!(got[0].icon, "https://res.cdn.office.net/a.png");
    assert_eq!(got[2].permissions.len(), 1);
    assert_eq!(got[2].permissions[0].kind, "geolocation");
    assert_eq!(
        got[3]
            .permissions
            .iter()
            .map(|p| p.kind.as_str())
            .collect::<Vec<_>>(),
        ["notifications", "midi"]
    );
    assert_eq!(got[1].permissions[0].title, "External links");
    // Your teams were asked with their threads.
    let sent = server.requests_to(&format!("{MT}/beta/teams/apps/aggregatedEntitlements"));
    assert_eq!(sent[0].json(), json!(["19:team@thread.tacv2"]));
    // The app whose definition failed was asked for and left out.
    let asked: Vec<serde_json::Value> =
        server.requests_to(&defs).iter().map(|r| r.json()).collect();
    assert!(asked.contains(&json!(["changed-gone"])));
    // A team's app without a definition in its teams' answer isn't: Teams leaves it out.
    assert!(!asked.contains(&json!(["no-definition"])));
}

/// Teams takes the first hundred as they come and only then sorts them.
#[tokio::test]
async fn app_permissions_are_the_first_hundred_then_by_name() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {}}}),
    );
    // Named backwards: the hundred and first would be first by name.
    let ids: Vec<String> = (0..101).map(|n| format!("app-{n:03}")).collect();
    let definitions: serde_json::Map<String, serde_json::Value> = ids
        .iter()
        .enumerate()
        .map(|(n, id)| {
            let d = json!({"id": id, "name": format!("App {:03}", 100 - n), "devicePermissions": ["media"]});
            (id.clone(), d)
        })
        .collect();
    let entitled: Vec<_> = ids.iter().map(|id| json!({ "id": id })).collect();
    server.json(
        "POST",
        &format!("{MT}/beta/teams/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"teamsEntitlements": {"19:team@thread.tacv2": entitled}, "definitions": definitions}}),
    );
    let got = permission_apps(&client, &["19:team@thread.tacv2".to_string()], &[])
        .await
        .unwrap();
    assert_eq!(got.len(), 100);
    assert_eq!(got[0].name, "App 001");
    assert_eq!(got[99].name, "App 100");
}

/// Your own apps count in the order the middle tier lists them, each once.
#[tokio::test]
async fn app_permissions_take_your_apps_in_the_middle_tiers_order() {
    let server = MockServer::start();
    let client = sign_in(&server);
    catalog_pages(&server);
    // Listed backwards: the hundred and first has the first id.
    let ids: Vec<String> = (0..101).rev().map(|n| format!("app-{n:03}")).collect();
    let mut entitled: Vec<_> = ids.iter().map(|id| json!({ "id": id })).collect();
    entitled.insert(1, json!({"id": "APP-100"}));
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"p": entitled}}}),
    );
    let defs = format!("{MT}/beta/users/apps/batchedDefinitions");
    server.on("POST", &defs, |req| {
        let id = req.json()[0].clone();
        Reply::json(
            200,
            json!({"value": [{"id": id, "name": id, "devicePermissions": ["media"]}]}),
        )
    });
    let got = permission_apps(&client, &[], &[]).await.unwrap();
    assert_eq!(got.len(), 100);
    assert_eq!(got[0].id, "app-001");
    assert_eq!(got[99].id, "app-100");
    assert_eq!(server.requests_to(&defs).len(), 101);
}

#[tokio::test]
async fn app_permissions_need_the_catalog() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/definitionsv2"),
        401,
        json!({}),
    );
    assert!(permission_apps(&client, &[], &[]).await.is_err());
}

#[test]
fn suggestions_base_drops_the_api_suffix() {
    let server = MockServer::start();
    let client = sign_in(&server);
    assert_eq!(suggestions_base(&client).unwrap(), SUGGESTIONS);
    let mut c = signed_in_config();
    c.set_region_gtms(json!({"appsSuggestionService": "https://teams.microsoft.com/svc/"}));
    let client = server.sign_in_with(c);
    assert_eq!(
        suggestions_base(&client).unwrap(),
        "https://teams.microsoft.com/svc"
    );
    // An endpoint off Teams' services isn't one (it would get the token).
    let mut c = signed_in_config();
    c.set_region_gtms(json!({"appsSuggestionService": "https://x.example/svc/"}));
    let client = server.sign_in_with(c);
    assert!(suggestions_base(&client).is_err());
    let mut c = signed_in_config();
    c.set_region_gtms(json!({"appsSuggestionService": "file:///x/api"}));
    let client = server.sign_in_with(c);
    assert!(suggestions_base(&client).is_err());
}

#[test]
fn client_info_names_teams_and_the_offset() {
    let info = client_info();
    assert!(info.starts_with("os=linux; osVer=1; proc=x86; lcid=en-us;"));
    let offset = info.rsplit("utcOffset=").next().unwrap();
    assert_eq!(offset.len(), 6, "{offset}");
    assert!(offset.starts_with(['+', '-']));
    assert_eq!(&offset[3..4], ":");
}

#[test]
fn pricing_works_in_and_scopes_read_as_teams() {
    let copilot = |class: &str| json!({"metaCapabilities": {"declarativeCopilots": [{}]}, "agentClassification": class});
    assert_eq!(pricing(&copilot("Consumption")).0, "Usage");
    assert_eq!(pricing(&copilot("Licensed")).2, "License required");
    assert_eq!(pricing(&copilot("")).0, "Free");
    assert_eq!(
        pricing(&json!({"subscriptionOffer": {"offerId": "o"}})).2,
        "Subscription plans available"
    );
    assert_eq!(
        pricing(&json!({"subscriptionOffer": {"offerId": ""}})).0,
        "Free"
    );
    assert_eq!(
        works_in(&json!({"supportedHubs": ["Teams", "outlook", "PowerPoint", "Mystery"]})),
        "Teams, Outlook, and Power Point"
    );
    assert_eq!(works_in(&json!({"supportedHubs": ["Mystery"]})), "Teams");
    let d = json!({
        "bots": [{"scopes": ["Personal"]}],
        "messageExtensions": [{"scopes": ["Team", "GroupChat"]}],
    });
    assert!(supports_scope("Personal", &d));
    assert!(supports_scope("GroupChat", &d));
    // Message extensions don't count in a team.
    assert!(!supports_scope("Team", &d));
    assert_eq!(ReviewSort::parse("highest"), ReviewSort::HighestRating);
    assert_eq!(ReviewSort::parse("lowest"), ReviewSort::LowestRating);
    assert_eq!(ReviewSort::parse("anything"), ReviewSort::MostRecent);
}

#[test]
fn capabilities_list_in_teams_order() {
    let d = json!({
        "metaCapabilities": {"copilotExtensions": {}},
        "bots": [{}], "extensions": [{}], "messageExtensions": [{}], "connectors": [{}],
        "staticTabs": [{"scopes": ["Personal", "Team"]}],
    });
    let titles: Vec<String> = capabilities(&d).into_iter().map(|c| c.title).collect();
    assert_eq!(
        titles,
        [
            "Agent",
            "Bot",
            "Mail and Calendar extensions",
            "Messaging",
            "Notifications",
            "Personal app",
            "Tab"
        ]
    );
    let tab_only = capabilities(&json!({"galleryTabs": [{}]}));
    assert_eq!(tab_only.len(), 1);
    assert_eq!(tab_only[0].icon, "tab-desktop-20");
    assert!(capabilities(&json!({"bots": []})).is_empty());
}

#[test]
fn permission_keys_follow_the_apps_scopes() {
    let has = |keys: &[String], k: &str| keys.iter().any(|x| x == k);
    // A team-only bot.
    let team = permission_keys(&json!({"bots": [{"scopes": ["Team"]}], "isFullScreenApp": true}));
    assert!(has(
        &team,
        "extension_addAppDialogTeamAndChatAndMeetingPermission1"
    ));
    assert!(has(
        &team,
        "extension_addAppDialogTeamAndChatAndMeetingPermission2"
    ));
    assert!(has(&team, "app_details_full_screen_permission"));
    // A group-chat-only gallery tab.
    let chat = permission_keys(&json!({"galleryTabs": [{"scopes": ["GroupChat"]}]}));
    assert!(has(&chat, "app_details_chat_galleryTabs_bots_permission"));
    assert!(has(&chat, "app_details_identity_chat_permission"));
    assert!(!has(&chat, "app_details_chat_bots_permission"));
    // A declarative agent: no Teams keys, its RSC without teams access.
    let agent = permission_keys(&json!({
        "metaCapabilities": {"declarativeCopilots": [{}]},
        "webApplicationInfo": {"applicationPermissions": ["ChannelMessage.Read.Group", "", "TeamSettings.Read.Group", "TeamSettings.ReadWrite.Group"]},
    }));
    assert!(!agent.iter().any(|k| k.starts_with("app_details_basic")));
    assert!(!has(&agent, "app_details_permission_teams_access"));
    assert!(has(
        &agent,
        "app_details_permission_channelmessage_read_group"
    ));
    assert!(
        agent
            .iter()
            .any(|k| k.starts_with("app_details_permission_teamsettings_"))
    );
    // Device permissions count for apps without tabs; streaming meetings.
    let devices = permission_keys(&json!({
        "bots": [{"scopes": ["Personal"]}],
        "devicePermissions": ["Media", "Geolocation", "Notifications", "OpenExternal", "Midi", "Other"],
        "meetingExtensionDefinition": {"supportsStreaming": true},
    }));
    for k in [
        "extension_addAppDialogDeviceConsent",
        "extension_addAppDialogLocationConsent",
        "extension_addAppDialogNotificationsConsent",
        "extension_addAppDialogExternalLinkContent",
        "extension_addAppDialogMIDIContent",
        "app_details_permission_meeting_streaming_access",
    ] {
        assert!(has(&devices, k), "{k}");
    }
    let with_tab = permission_keys(
        &json!({"staticTabs": [{"scopes": ["Personal"]}], "devicePermissions": ["Media"]}),
    );
    assert!(!has(&with_tab, "extension_addAppDialogDeviceConsent"));
    // Keys are listed once.
    let mut seen = HashSet::new();
    assert!(devices.iter().all(|k| seen.insert(k)));
    // Every key lands in a column with a group.
    let groups = permissions(&devices);
    assert!(!groups.is_empty());
    assert!(
        groups
            .iter()
            .all(|c| c.groups.iter().all(|g| !g.items.is_empty()))
    );
}

#[test]
fn numbers_times_and_ratings_read_as_teams() {
    assert_eq!(compact(999), "999");
    assert_eq!(compact(999_949), "999.9K");
    assert_eq!(compact(1_000_000), "1M");
    assert_eq!(compact(3_250_000_000), "3.3B");
    let now = crate::clock::parse_instant("2026-11-09T10:00:00Z").unwrap();
    let at = |s: &str| crate::clock::parse_instant(s).unwrap();
    assert_eq!(
        relative_time(at("2026-11-09T09:59:30Z"), now),
        "30 seconds ago"
    );
    assert_eq!(
        relative_time(at("2026-11-09T07:00:00Z"), now),
        "3 hours ago"
    );
    assert_eq!(relative_time(at("2026-11-10T10:00:00Z"), now), "in 1 day");
    let r = rating_from(&json!({"average": 4.0, "count": 0}));
    assert_eq!(r.average, "");
    assert_eq!(r.count_text, "0");
    let r = rating_from(&json!({}));
    assert_eq!(r.stars, [0; 5]);
    let rv = review_from(
        &json!({"id": "x", "rating": 3, "author": {"name": ""}}),
        now,
    );
    assert_eq!(rv.author, "Anonymous");
    assert_eq!(rv.rating, 3);
    assert_eq!(languages(&[], "en-us"), (Vec::new(), String::new()));
    let (l, first) = languages(&["de".into(), "de-de".into(), "xx".into()], "en-us");
    assert_eq!(first, l[0]);
}

#[test]
fn the_share_card_falls_back_to_the_description() {
    let mut d = AppDetails {
        id: "x".into(),
        name: "X".into(),
        description: "Long words".into(),
        share_link: share_link("x"),
        ..Default::default()
    };
    let card = share_card(&d);
    let items = &card["body"][0]["items"];
    assert_eq!(items[1]["text"], "Long words");
    // No ratings: no stars row.
    assert_eq!(items.as_array().unwrap().len(), 2);
    d.rating = rating_from(&json!({"average": 3.0, "count": 27_800}));
    let card = share_card(&d);
    assert_eq!(
        card["body"][0]["items"][2]["columns"][2]["items"][0]["text"],
        "(27.8K ratings)"
    );
    assert_eq!(card["selectAction"]["url"], d.share_link);
}
