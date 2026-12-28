// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Emoticons against the local test servers: the roamed reaction
//! settings, the catalogue's cache and the pictures kept on disk.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const PROPS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/properties";

/// A fresh folder under the system's temporary one, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ost-0531-emoticons-{tag}-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn reaction_settings_roam_as_user_properties() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("PUT", PROPS, |_| Reply::status(200));
    server.json("GET", PROPS, 200, json!({"recentReactions": "[\"like\"]"}));

    add_recent_reactions(&client, &["fire"]).await.unwrap();
    set_default_reactions(
        &client,
        &["like".to_string(), "yes".to_string(), "heart".to_string()],
    )
    .await
    .unwrap();
    set_skin_tone(&client, 9).await.unwrap();

    let mut sent = server.requests_to(PROPS);
    sent.retain(|r| r.method == "PUT");
    assert_eq!(sent.len(), 3);
    assert!(
        sent.iter()
            .all(|r| r.method == "PUT"
                && r.header("authentication") == Some("skypetoken=test-skype"))
    );
    assert_eq!(sent[0].query("name").as_deref(), Some("recentReactions"));
    assert_eq!(
        sent[0].json(),
        json!({"recentReactions": "[\"fire\",\"like\"]"})
    );
    // The client's ids go as the service's keys.
    assert_eq!(
        sent[1].query("name").as_deref(),
        Some("defaultMessageReactions")
    );
    assert_eq!(
        sent[1].json(),
        json!({"defaultMessageReactions": "[\"likeWithFaceMSER\",\"like\",\"heart\"]"})
    );
    // A tone past the last is the last, sent as text.
    assert_eq!(
        sent[2].query("name").as_deref(),
        Some("preferredSkinToneIndex")
    );
    assert_eq!(sent[2].json(), json!({"preferredSkinToneIndex": "5"}));

    server.on("PUT", PROPS, |_| Reply::status(500));
    assert!(set_skin_tone(&client, 1).await.is_err());
    assert!(add_recent_reactions(&client, &["fire"]).await.is_err());
    assert!(set_default_reactions(&client, &[]).await.is_err());
}

#[tokio::test]
async fn reaction_prefs_come_from_the_properties_or_teams_defaults() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        PROPS,
        200,
        json!({
            "recentReactions": "[\"fire\",\"cool\"]",
            "defaultMessageReactions": "[\"like\",\"likeWithFaceMSER\",\"starMSER\"]",
            "preferredSkinToneIndex": 3
        }),
    );
    let p = reaction_prefs(&client).await;
    assert_eq!(p.recent, ["fire", "cool"]);
    assert_eq!(p.tone, 3);
    // Like takes the tone; the service keys become the client's ids.
    assert_eq!(p.quick, ["yes-tone3", "like", "star"]);
    let sent = server.requests_to(PROPS);
    assert_eq!(sent[0].method, "GET");
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );

    // Unreadable: Teams' defaults.
    server.json("GET", PROPS, 500, json!({}));
    let p = reaction_prefs(&client).await;
    assert_eq!(p.tone, 0);
    assert_eq!(p.recent.len(), DEFAULT_RECENT_REACTIONS.len());
    assert_eq!(p.quick, ["yes", "heart", "laugh", "surprised"]);

    // Empty lists and an impossible tone count as unset.
    let p = ReactionPrefs::from_properties(&json!({
        "recentReactions": "[]", "defaultMessageReactions": "not json",
        "preferredSkinToneIndex": "7"
    }));
    assert_eq!(
        (p.recent.len(), p.tone),
        (DEFAULT_RECENT_REACTIONS.len(), 0)
    );
}

#[test]
fn names_characters_and_sizes_are_teams() {
    let c = Catalog::from_json(
        br#"{"categories":[{"id":"c","title":"T","emoticons":[
            {"id":"heart","description":"Heart","unicode":"<3"},
            {"id":"cool","description":"Cool","unicode":"B)","diverse":false},
            {"id":"wave","description":"Wave","unicode":"o/","diverse":true}]}]}"#,
    )
    .unwrap();
    assert_eq!(c.categories[0].emoticons.len(), 3);
    assert_eq!(c.unicode("heart"), "<3");
    assert_eq!(c.unicode("wave-tone2"), "o/");
    assert_eq!(c.unicode("missing"), "");
    for (key, name) in [
        ("yes", "Like"),
        ("heart", "Heart"),
        ("laugh", "Laugh"),
        ("surprised", "Surprised"),
        ("sad", "Sad"),
        ("angry", "Angry"),
        ("cool", "Cool"),
        ("unknownthing", "unknownthing"),
    ] {
        assert_eq!(c.reaction_name(key), name, "{key}");
    }
    // No etag: no version query.
    assert_eq!(
        c.image_url("cool", 20, false).unwrap(),
        format!("{STATICS}{ASSET_PATH}/cool/default/20_f.png")
    );
    assert_eq!(with_tone(Some(&c), "cool", 2), "cool");
    assert_eq!(with_tone(Some(&c), "wave", 9), "wave-tone5");
    assert_eq!(with_tone(None, "wave", 2), "wave");
    assert_eq!(quick_with_tone(&["like".to_string()], 0), ["yes"]);
    assert!(Catalog::from_json(b"{}").is_err());
    // A long key, or one with spaces, has no tone.
    assert_eq!(parse_key("a b-tone2"), ("a b-tone2".into(), 0));
    assert_eq!(parse_key("-tone2"), ("-tone2".into(), 0));
    assert_eq!(parse_key(&"x".repeat(41)).1, 0);
    assert_eq!(server_key("star"), "starMSER");
    assert_eq!(client_key("starMSER"), "star");
    assert_eq!(client_key("likeWithFaceMSER"), "like");
    for (named, hidpi, size) in [
        ("extra-large", false, 100),
        ("large", false, 50),
        ("large", true, 100),
        ("medium-large", false, 40),
        ("medium-large", true, 100),
        ("extra-small", false, 16),
        ("extra-small", true, 20),
        ("small", true, 50),
    ] {
        assert_eq!(asset_size(named, hidpi), size, "{named} {hidpi}");
    }
}

#[test]
fn refused_pictures_are_described_without_their_bytes() {
    assert_eq!(picture_ext(b"BM\0\0", false).unwrap(), "bmp");
    let why = |b: &[u8]| picture_ext(b, false).unwrap_err().to_string();
    assert!(why(b"").contains("(empty)"));
    assert!(why(b"<svg/>").contains("(SVG)"));
    assert!(why(b"  <html>").contains("(markup)"));
    assert!(why(b"\0\0\0\x18ftypavif....").contains("(ISO media (AVIF/HEIC))"));
    assert!(why(b"\x01\x02\x03").contains("(unknown)"));
    assert!(!microsoft_static("not a url"));
    assert!(!microsoft_static("https://127.0.0.1/x.svg"));
}

/// A catalogue of one emoticon called `name`.
fn catalog_named(name: &str) -> Vec<u8> {
    json!({"categories": [{"id": "people", "title": "T",
        "emoticons": [{"id": "smile", "description": name}]}]})
    .to_string()
    .into_bytes()
}

fn catalog_path(dir: &TempDir, name: &str) -> PathBuf {
    dir.0.join(format!("emoticons-{ASSET_VERSION}-{name}.json"))
}

#[tokio::test]
async fn the_catalogue_is_read_from_its_cache_file() {
    let dir = TempDir::new("catalog");
    // (The tests' language is English.)
    std::fs::write(catalog_path(&dir, "en-us"), catalog_named("Smile")).unwrap();
    let c = load_catalog(&dir.0).await.unwrap();
    assert_eq!(c.categories[0].title, "T");
    assert_eq!(c.get("smile").unwrap().description, "Smile");
}

/// What Teams' server says to a language it wasn't given a catalogue for.
const MISSING: &str = "HTTP/1.1 404 Not Found\r\ncontent-length: 0";
const AT_FAULT: &str = "HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0";
/// (No answer at all.)
const OFFLINE: &str = "";

/// Teams' servers for one test: the name in the catalogue that `locale` got,
/// and what they were asked for. They have a catalogue for each of `has`; any
/// other is answered with `else_say`.
async fn catalog_from(
    dir: &TempDir,
    locale: &str,
    has: &'static [&'static str],
    else_say: &'static str,
) -> (Result<String>, Vec<String>) {
    use crate::net::mock::{client, serve};
    let refusing = serve(else_say, vec![], std::time::Duration::from_millis(1)).await;
    let asked = std::sync::Mutex::new(Vec::new());
    let out = load_catalog_with(&dir.0, locale, |url| {
        let folder = format!("{STATICS}{METADATA_PATH}{ASSET_VERSION}/");
        let name = url.strip_prefix(&folder).unwrap().to_string();
        asked.lock().unwrap().push(name.clone());
        let refusing = refusing.clone();
        async move {
            let name = name.strip_suffix(".json").unwrap();
            if has.contains(&name) {
                return Ok(catalog_named(name));
            }
            anyhow::ensure!(else_say != OFFLINE, "no network");
            fetch_capped(&client(), &format!("{refusing}{name}"), 100).await
        }
    })
    .await;
    let name = out.map(|c| c.get("smile").unwrap().description.clone());
    (name, asked.into_inner().unwrap())
}

#[tokio::test]
async fn the_catalogue_is_in_the_app_language_else_the_default_one() {
    // A language Teams has: its own, downloaded once.
    let dir = TempDir::new("catalog-de");
    let (name, asked) = catalog_from(&dir, "de-de", &["de-de", "default"], MISSING).await;
    assert_eq!(name.unwrap(), "de-de");
    assert_eq!(asked, ["de-de.json"]);
    let (name, asked) = catalog_from(&dir, "de-de", &[], OFFLINE).await;
    assert_eq!(name.unwrap(), "de-de");
    assert!(asked.is_empty(), "{asked:?}");
    // Another language never gets the one that is kept.
    let (name, asked) = catalog_from(&dir, "fr-fr", &["fr-fr"], MISSING).await;
    assert_eq!(name.unwrap(), "fr-fr");
    assert_eq!(asked, ["fr-fr.json"]);

    // A language without one: the default, which is then that language's,
    // without a network too.
    let dir = TempDir::new("catalog-ms");
    let (name, asked) = catalog_from(&dir, "ms-my", &["default"], MISSING).await;
    assert_eq!(name.unwrap(), "default");
    assert_eq!(asked, ["ms-my.json", "default.json"]);
    let (name, asked) = catalog_from(&dir, "ms-my", &[], OFFLINE).await;
    assert_eq!(name.unwrap(), "default");
    assert!(asked.is_empty(), "{asked:?}");
}

/// Offline, or with the server at fault: an error, and nothing is kept, so the
/// next name asked for tries again. The default catalogue kept for a language
/// without its own doesn't stand in either: the names would stay English until
/// the next start (Codex on #1280).
#[tokio::test]
async fn a_failed_catalogue_is_asked_for_again() {
    let dir = TempDir::new("catalog-again");
    let (name, _) = catalog_from(&dir, "ms-my", &["default"], MISSING).await;
    assert_eq!(name.unwrap(), "default");
    for down in [OFFLINE, AT_FAULT] {
        let (name, asked) = catalog_from(&dir, "de-de", &["default"], down).await;
        assert!(name.is_err(), "{down:?}");
        assert_eq!(asked, ["de-de.json"], "{down:?}");
        assert!(!catalog_path(&dir, "de-de").exists(), "{down:?}");
    }
    // Neither the language's nor the default one: nothing kept.
    let (name, asked) = catalog_from(&dir, "sq-al", &[], MISSING).await;
    assert!(name.is_err());
    assert_eq!(asked, ["sq-al.json", "default.json"]);
    assert!(!catalog_path(&dir, "sq-al").exists());
    let (name, _) = catalog_from(&dir, "de-de", &["de-de", "default"], MISSING).await;
    assert_eq!(name.unwrap(), "de-de");
}

#[tokio::test]
async fn emoticon_pictures_are_downloaded_once() {
    use crate::net::mock::{client, serve};
    let dir = TempDir::new("image");
    let base = serve(
        "HTTP/1.1 200 OK\r\ncontent-length: 4",
        vec![b"GIF8".to_vec()],
        std::time::Duration::from_millis(1),
    )
    .await;
    let url = format!("{base}smile/default/30_f.png?v=1");
    // The local server is plain http on loopback, which image_file's own
    // fetch refuses: the download goes through the plain helper.
    let http = client();
    let max = REMOTE_IMAGE_MAX_BYTES;
    let path = image_file_with(&url, &dir.0, fetch_capped(&http, &url, max))
        .await
        .unwrap();
    assert!(path.starts_with(dir.0.join("emoticons")));
    // Anything but a name character becomes "_".
    let name = path.file_name().unwrap().to_str().unwrap().to_string();
    assert!(name.ends_with("smile_default_30_f.png_v_1"), "{name}");
    assert_eq!(std::fs::read(&path).unwrap(), b"GIF8");
    // Kept: the next call doesn't download it again.
    std::fs::write(&path, b"kept").unwrap();
    assert_eq!(image_file(&url, &dir.0).await.unwrap(), path);
    assert_eq!(std::fs::read(&path).unwrap(), b"kept");

    // Addresses that name no file are refused.
    for bad in [format!("{STATICS}{ASSET_PATH}/"), "...".to_string()] {
        let e = image_file(&bad, &dir.0).await.unwrap_err();
        assert!(e.to_string().contains("Not an emoticon address"), "{e}");
    }

    // A server that refuses is an error, and nothing is kept.
    let refused = serve(
        "HTTP/1.1 404 Not Found\r\ncontent-length: 0",
        vec![],
        std::time::Duration::from_millis(1),
    )
    .await;
    let gone = format!("{refused}gone.png");
    assert!(
        image_file_with(&gone, &dir.0, fetch_capped(&http, &gone, max))
            .await
            .is_err()
    );
    // And image_file itself never fetches from loopback.
    assert!(
        image_file(&format!("{base}other.png"), &dir.0)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn card_pictures_from_teams_go_with_the_skype_token_and_are_kept() {
    let server = MockServer::start();
    let client = server.sign_in();
    let dir = TempDir::new("card");
    let png = b"\x89PNG\r\n\x1a\nbody".to_vec();
    let proxy = "https://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=https%3A%2F%2Fexample.com%2Fa.png";
    server.on(
        "GET",
        "https://us-prod.asyncgw.teams.microsoft.com/urlp/",
        move |_| Reply::bytes(200, "image/png", png.clone()),
    );
    // Teams' own services need you signed in.
    let e = remote_image_file(proxy, &dir.0, None, false)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("Not signed in"), "{e}");
    assert!(server.requests().is_empty());

    let path = remote_image_file(proxy, &dir.0, Some(&client), false)
        .await
        .unwrap();
    assert_eq!(path.extension().unwrap(), "png");
    assert!(path.starts_with(dir.0.join("card-images")));
    assert_eq!(std::fs::read(&path).unwrap(), b"\x89PNG\r\n\x1a\nbody");
    // Kept as OST's private data: the file 0600, its folder 0700.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
    }
    let sent = server.requests();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].header("authorization"),
        Some("skype_token test-skype")
    );
    // Kept: asked once.
    assert_eq!(
        remote_image_file(proxy, &dir.0, Some(&client), false)
            .await
            .unwrap(),
        path
    );
    assert_eq!(server.requests().len(), 1);

    // An SVG relayed by the proxy is refused unless the caller allows one.
    let svg_url = "https://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=b.svg";
    server.on(
        "GET",
        "https://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=b.svg",
        |_| Reply::bytes(200, "image/svg+xml", b"<svg xmlns='x'/>".to_vec()),
    );
    let e = remote_image_file(svg_url, &dir.0, Some(&client), false)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("SVG"), "{e:#}");
    assert!(format!("{e:#}").contains("us-prod.asyncgw.teams.microsoft.com"));
    let svg = remote_image_file(svg_url, &dir.0, Some(&client), true)
        .await
        .unwrap();
    assert_eq!(svg.extension().unwrap(), "svg");

    // The service's refusal is the error.
    server.on(
        "GET",
        "https://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=gone",
        |_| Reply::status(404),
    );
    assert!(
        remote_image_file(
            "https://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=gone",
            &dir.0,
            Some(&client),
            false
        )
        .await
        .is_err()
    );
}

/// A card's icon: its drawings fetched once, kept as OST's private data,
/// and only as a JSON object from Microsoft's static content.
#[tokio::test]
async fn a_cards_icon_is_fetched_once_and_only_from_microsoft() {
    // A card's text reaches the address as a name only.
    let url = fluent_icon_url("Settings").unwrap();
    assert_eq!(
        url,
        "https://res-1.cdn.office.net/assets/fluentui-react-icons/2.0.226/Settings/Settings.json"
    );
    assert_eq!(fluent_icon_url("../Set?t#i@n:g\\s/"), Some(url.clone()));
    assert_eq!(fluent_icon_url("//.."), None);
    assert_eq!(fluent_icon_url(""), None);

    let dir = TempDir::new("icon");
    let json = r#"{"regular":{"20":["M0 0h20v20z"]}}"#;
    let answer = |body: &str, at: Option<&str>| {
        let landed = at.map(|u| url::Url::parse(u).unwrap());
        std::future::ready(Ok((body.as_bytes().to_vec(), landed)))
    };
    // From somewhere else after a redirect, or not an icon's drawings.
    for (body, at) in [
        (json, Some("https://evil.example/Settings.json")),
        (json, None),
        ("<html></html>", Some(url.as_str())),
        ("[1]", Some(url.as_str())),
        ("", Some(url.as_str())),
    ] {
        let got = fluent_icon_with(&url, &dir.0, answer(body, at)).await;
        assert!(got.is_err(), "{body} {at:?}");
        assert_eq!(kept_fluent_icon(&url, &dir.0), None, "{body} {at:?}");
    }
    let got = fluent_icon_with(&url, &dir.0, answer(json, Some(&url))).await;
    assert_eq!(got.unwrap(), json);
    assert_eq!(kept_fluent_icon(&url, &dir.0).as_deref(), Some(json));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let kept = fluent_icon_path(&url, &dir.0);
        let mode = std::fs::metadata(kept).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    // Kept: not asked for again.
    let never = async { panic!("fetched again") };
    let again = fluent_icon_with(&url, &dir.0, never).await;
    assert_eq!(again.unwrap(), json);
}

/// A message box's pictures: Teams' own emoji and stickers, no other host
/// and no address Qt could read differently.
#[test]
fn a_boxs_pictures_come_from_teams_static_hosts() {
    for u in [
        "https://statics.teams.cdn.office.net/evergreen-assets/a/smile/default/20_f.png",
        "https://teams.public.onecdn.static.microsoft/evergreen-assets/b.png?v=5",
    ] {
        assert_eq!(box_picture_url(u).as_deref(), Some(u));
    }
    for u in [
        "http://statics.teams.cdn.office.net/a.png",
        "https://statics.teams.cdn.office.net:8443/a.png",
        "https://user:pw@statics.teams.cdn.office.net/a.png",
        "https://statics.teams.cdn.office.net.evil.example/a.png",
        "https://statics.teams.cdn.office.net\\@evil.example/a.png",
        "https://media0.giphy.com/media/a/giphy.gif",
        "https://evil.example/a.png",
        "https://127.0.0.1/a.png",
        "preconnect-https://statics.teams.cdn.office.net",
        "file:///etc/passwd",
        "",
    ] {
        assert_eq!(box_picture_url(u), None, "{u}");
    }
}
