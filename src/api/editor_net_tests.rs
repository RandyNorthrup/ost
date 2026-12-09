// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Editor session against a stand-in AugLoop (a local websocket server
//! on its own threads) and Editor's options against the test server
//! (TASK-0532): what the session sends for each compose box and setting,
//! the critiques and settings it reports, and how it reconnects.

use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::test_support::{MockServer, Reply};
use tokio_tungstenite::tungstenite;

/// A script line that makes the stand-in drop the connection.
const CLOSE: &str = "<close>";

type Script = dyn Fn(usize, &Value) -> Vec<String> + Send + Sync;

/// A stand-in for AugLoop: answers each JSON message with the script's
/// lines (given the connection's number, from 0) and keeps what came.
struct FakeAugLoop {
    url: String,
    seen: Arc<Mutex<Vec<(usize, Value)>>>,
    origins: Arc<Mutex<Vec<String>>>,
}

impl FakeAugLoop {
    fn start(script: impl Fn(usize, &Value) -> Vec<String> + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        // (A plain local socket: the scheme is put together here.)
        let url = format!("{}://{}/", "ws", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let origins = Arc::new(Mutex::new(Vec::new()));
        let script: Arc<Script> = Arc::new(script);
        let (seen2, origins2) = (seen.clone(), origins.clone());
        std::thread::spawn(move || {
            for (n, stream) in listener.incoming().enumerate() {
                let Ok(stream) = stream else { continue };
                let (seen, origins, script) = (seen2.clone(), origins2.clone(), script.clone());
                std::thread::spawn(move || serve(n, stream, &seen, &origins, script.as_ref()));
            }
        });
        Self { url, seen, origins }
    }

    /// The messages connection `conn` sent, in order.
    fn on(&self, conn: usize) -> Vec<Value> {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .filter(|(n, _)| *n == conn)
            .map(|(_, v)| v.clone())
            .collect()
    }

    fn connections(&self) -> usize {
        self.origins.lock().unwrap().len()
    }
}

fn serve(
    n: usize,
    stream: std::net::TcpStream,
    seen: &Mutex<Vec<(usize, Value)>>,
    origins: &Mutex<Vec<String>>,
    script: &Script,
) {
    use tungstenite::handshake::server::{ErrorResponse, Request, Response};
    let hdr = |req: &Request, resp: Response| {
        let origin = req
            .headers()
            .get("origin")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        origins.lock().unwrap().push(origin.to_string());
        Ok::<Response, ErrorResponse>(resp)
    };
    let Ok(mut ws) = tungstenite::accept_hdr(stream, hdr) else {
        return;
    };
    while let Ok(m) = ws.read() {
        let tungstenite::Message::Text(t) = m else {
            continue;
        };
        if t.as_str() == "~" {
            continue;
        }
        let v: Value = serde_json::from_str(t.as_str()).unwrap_or_default();
        seen.lock().unwrap().push((n, v.clone()));
        for line in script(n, &v) {
            if line == CLOSE || ws.send(tungstenite::Message::Text(line.into())).is_err() {
                return;
            }
        }
    }
}

/// Azure AD's token endpoint, minting "minted <resource>".
fn mint(server: &MockServer) {
    server.on("POST", "https://login.microsoftonline.com/", |req| {
        let scope = url::form_urlencoded::parse(&req.body)
            .find(|(k, _)| k == "scope")
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();
        let resource = scope.split_whitespace().next().unwrap_or_default();
        Reply::json(
            200,
            json!({"access_token": format!("minted {resource}"), "token_type": "Bearer", "expires_in": 3600}),
        )
    });
}

/// The events the session reported.
#[derive(Clone, Default)]
struct Events(Arc<Mutex<Vec<Event>>>);

impl Events {
    fn sink(&self) -> impl Fn(Event) + Send + Sync + 'static {
        let all = self.0.clone();
        move |e| all.lock().unwrap().push(e)
    }
    fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }
    /// The first critiques for `doc` reported at or after event `from`.
    fn critiques(&self, from: usize, doc: &str) -> Option<Vec<Critique>> {
        self.0.lock().unwrap()[from..].iter().find_map(|e| match e {
            Event::Critiques { doc: d, critiques } if d == doc => Some(critiques.clone()),
            _ => None,
        })
    }
    fn settings(&self) -> Option<ProofingSettings> {
        self.0.lock().unwrap().iter().find_map(|e| match e {
            Event::Settings(p) => Some(p.clone()),
            _ => None,
        })
    }
}

async fn until<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let end = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(t) = f() {
            return t;
        }
        assert!(
            std::time::Instant::now() < end,
            "timed out waiting for {what}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn kind(v: &Value) -> &str {
    v.pointer("/H_/T_")
        .and_then(Value::as_str)
        .unwrap_or_default()
}
fn op_kind(v: &Value) -> &str {
    v.pointer("/ops/0/H_/T_")
        .and_then(Value::as_str)
        .unwrap_or_default()
}
fn signal_kind(v: &Value) -> &str {
    v.pointer("/ops/0/items/0/body/H_/T_")
        .and_then(Value::as_str)
        .unwrap_or_default()
}
fn tile_added(v: &Value, content: &str) -> bool {
    op_kind(v) == "AugLoop_Core_AddOperation"
        && v.pointer("/ops/0/items/0/body/content")
            .and_then(Value::as_str)
            == Some(content)
}
fn find(msgs: &[Value], f: impl Fn(&Value) -> bool) -> Option<Value> {
    msgs.iter().find(|v| f(v)).cloned()
}

fn session_key() -> String {
    json!({"sessionKey": "k1"}).to_string()
}

fn settings_reply(languages: Value, dictionary: &[&str]) -> String {
    json!({"annotationType": "AugLoop_ProofingSettings_ProofingSettingsAnnotation", "ops": [{"items": [
        {"body": {"other": 1}},
        {"body": {"userDictionary": dictionary, "languageSettings": {"authoringLanguages": languages}}}]}]})
    .to_string()
}

const TEXT: &str = "Thsi is a tset ignoredword";
const TEXT2: &str = "This is a tset ignoredword";

fn critiques_for(tile: &str) -> String {
    json!({"annotationType": "AugLoop_Text_Critique", "messageId": "s1", "ops": [
        {"parentPath": ["session", "documentRoot", "g", tile], "H_": {"T_": "AugLoop_Core_AddOperation"}, "items": [
            {"id": "#A1", "body": {"categoryName": "Spelling", "context": "Thsi", "range": {"start": 0, "length": 4}, "language": "en-us",
                "suggestions": [{"text": "This", "suggestionActions": 5}, {"text": "Tshi"}]}},
            {"id": "#A2", "body": {"context": "tset", "range": {"start": 10, "length": 4}, "suggestions": [{"text": "test", "suggestionActions": 3}]}},
            {"id": "#A3", "body": {"context": "ignoredword", "range": {"start": 15, "length": 11}, "suggestions": []}},
            {"id": "#A4", "body": {"range": {"start": 0, "length": 1}}}]},
        {"parentPath": ["session", "documentRoot", "g", "someone-elses-tile"], "H_": {"T_": "AugLoop_Core_AddOperation"},
         "items": [{"id": "#B1", "body": {"context": "x", "range": {"start": 0, "length": 1}}}]}]})
    .to_string()
}

#[tokio::test]
async fn a_session_checks_each_compose_box_and_writes_your_settings() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let fake = FakeAugLoop::start(|_, v| match kind(v) {
        "AugLoop_Session_Protocol_SessionInitMessage" => vec![
            "~".into(),
            json!({"H_": {"T_": "AugLoop_Session_Protocol_Notice"}}).to_string(),
            session_key(),
        ],
        "AugLoop_Session_Protocol_SyncMessage" if tile_added(v, &format!("{TEXT}\n")) => {
            vec![critiques_for(
                v["ops"][0]["items"][0]["id"].as_str().unwrap(),
            )]
        }
        "AugLoop_Session_Protocol_SyncMessage"
            if signal_kind(v) == "AugLoop_ProofingSettings_ReadSettingSignal" =>
        {
            vec![settings_reply(json!([]), &["OST"])]
        }
        _ => vec![],
    });
    test_url::set(Some(fake.url.clone()));
    let events = Events::default();
    let editor = Editor::start(&tokio::runtime::Handle::current(), "EN-US", events.sink());
    let overrides = vec![json!({"id": "d1cf9ade", "value": "0", "languageId": "en-us"})];

    // Before any text: kept for the session, nothing connects.
    editor.ignore_all("ignoredword");
    editor.set_overrides(overrides.clone());
    editor.set_text("blank", "   ");
    editor.close("nothing");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(fake.connections(), 0);

    editor.set_text("chat", TEXT);
    let first = until("the first critiques", || {
        events.critiques(0, "chat").filter(|c| !c.is_empty())
    })
    .await;
    assert_eq!(
        first
            .iter()
            .map(|c| (c.word.as_str(), c.start, c.length, c.autocorrect))
            .collect::<Vec<_>>(),
        [("Thsi", 0, 4, true), ("tset", 10, 4, false)],
        "in text order, the ignored word left out"
    );
    assert_eq!(first[0].suggestions, ["This", "Tshi"]);
    assert_eq!(
        (first[0].category.as_str(), first[0].language.as_str()),
        ("Spelling", "en-us")
    );
    assert_eq!(first[1].category, "Spelling");
    assert_eq!(
        until("the settings", || events.settings()).await,
        ProofingSettings {
            languages: vec![],
            dictionary: vec!["OST".into()]
        }
    );

    // The session's opening, as Teams': init, the settings annotation, the
    // document, the token, a settings read, critiques, then the box's tile.
    let m = fake.on(0);
    assert_eq!(
        fake.origins.lock().unwrap()[0],
        "https://teams.microsoft.com"
    );
    assert_eq!(kind(&m[0]), "AugLoop_Session_Protocol_SessionInitMessage");
    assert_eq!(m[0]["protocolVersion"], 2);
    assert_eq!(m[0]["clientMetadata"]["uiLanguage"], "en-us");
    assert_eq!(m[0]["clientMetadata"]["appName"], "Teams");
    assert_eq!(m[0]["messageId"], "c1");
    assert!(m[0]["cv"].as_str().unwrap().starts_with("ost"));
    assert_eq!(
        (kind(&m[1]), m[1]["annotationType"].as_str()),
        (
            "AugLoop_Session_Protocol_AnnotationActivationMessage",
            Some("AugLoop_ProofingSettings_ProofingSettingsAnnotation")
        )
    );
    assert!(m[1].get("config").is_none());
    assert_eq!(
        (m[2]["groupId"].as_str(), m[2]["seq"].as_u64()),
        (Some("Seed"), Some(0))
    );
    assert_eq!(
        kind(&m[3]),
        "AugLoop_Session_Protocol_TokenProvisionMessage"
    );
    assert_eq!(
        m[3]["authToken"],
        "minted https://augloop.office.com/v2/.default"
    );
    assert_eq!(
        signal_kind(&m[4]),
        "AugLoop_ProofingSettings_ReadSettingSignal"
    );
    assert!(m[4].get("seq").is_none());
    assert_eq!(m[5]["annotationType"], "AugLoop_Text_Critique");
    assert_eq!(m[5]["config"]["ProofingLanguages"], json!(["en-us"]));
    assert_eq!(
        m[5]["config"]["OverriddenCritiqueTypeOptions"],
        json!(overrides)
    );
    let critique_token = m[5]["token"].as_str().unwrap().to_string();
    assert!(tile_added(&m[6], &format!("{TEXT}\n")));
    assert_eq!(m[6]["seq"], 1);
    let group = m[6]["ops"][0]["parentPath"][2]
        .as_str()
        .unwrap()
        .to_string();
    let chat_tile = m[6]["ops"][0]["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        m[6]["ops"][0]["items"][0]["body"]["formattedRanges"],
        json!([{"start": 0, "length": TEXT.len() + 1, "languageId": "en-us"}])
    );
    // The answer that asked for one is acknowledged.
    let acked = until("the acknowledgement", || {
        find(&fake.on(0), |v| {
            kind(v) == "AugLoop_Session_Protocol_Response"
        })
    })
    .await;
    assert_eq!(acked["messageId"], "s1");

    // After a pause Teams asks for the last word too.
    let flush = until("the flush", || {
        find(&fake.on(0), |v| {
            v.pointer("/ops/0/items/0/body/userInfo/userType") == Some(&json!(1))
        })
    })
    .await;
    let body = &flush["ops"][0]["items"][0]["body"];
    assert_eq!(op_kind(&flush), "AugLoop_Core_DeltaUpdateOperation");
    assert_eq!(
        (
            &body["position"],
            &body["length"],
            &body["content"],
            &body["unit"],
            &body["deltaType"],
            &body["wordCount"]
        ),
        (
            &json!(TEXT.len()),
            &json!(0),
            &json!(""),
            &json!(3),
            &json!(2),
            // (Five words: "Thsi is a tset ignoredword".)
            &json!(5)
        )
    );
    assert_eq!(flush["ops"][0]["items"][0]["revId"], "1");
    assert_eq!(
        flush["ops"][0]["parentPath"],
        json!(["session", "documentRoot", group, chat_tile])
    );

    // An edit: what still fits shows at once, the change goes once typing
    // pauses.
    let n = events.len();
    editor.set_text("chat", TEXT2);
    let now = until("critiques after the edit", || events.critiques(n, "chat")).await;
    assert_eq!(
        now.iter().map(|c| c.word.as_str()).collect::<Vec<_>>(),
        ["tset"]
    );
    let delta = until("the edit's delta", || {
        find(&fake.on(0), |v| {
            v.pointer("/ops/0/items/0/body/userInfo/userType") == Some(&json!(0))
        })
    })
    .await;
    let body = &delta["ops"][0]["items"][0]["body"];
    assert_eq!(
        (
            &body["position"],
            &body["length"],
            &body["content"],
            &body["deltaType"]
        ),
        (&json!(2), &json!(2), &json!("is"), &json!(2))
    );
    assert_eq!(delta["ops"][0]["items"][0]["revId"], "2");

    // Add to dictionary: the word goes, and stops showing at once.
    let n = events.len();
    editor.add_to_dictionary("tset");
    assert_eq!(
        until("critiques after adding a word", || events
            .critiques(n, "chat"))
        .await,
        Vec::<Critique>::new()
    );
    let added = until("the add-word signal", || {
        find(&fake.on(0), |v| {
            signal_kind(v) == "AugLoop_ProofingSettings_AddToDictionarySignal"
        })
    })
    .await;
    assert_eq!(
        added["ops"][0]["items"][0]["body"]["wordsToAdd"],
        json!(["tset"])
    );

    // A second box gets its own tile.
    let n = events.len();
    editor.set_text("other", "Hello wrld");
    assert_eq!(
        until("the new box's critiques", || events.critiques(n, "other")).await,
        Vec::<Critique>::new()
    );
    let other = until("the second tile", || {
        find(&fake.on(0), |v| tile_added(v, "Hello wrld\n"))
    })
    .await;
    let other_tile = other["ops"][0]["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(other_tile, chat_tile);

    // Critique options update the critique annotation's config.
    let overrides2 = vec![json!({"id": "x", "value": "1", "languageId": "en-us"})];
    editor.set_overrides(overrides2.clone());
    let update = until("the config update", || {
        find(&fake.on(0), |v| {
            kind(v) == "AugLoop_Session_Protocol_AnnotationConfigUpdateMessage"
        })
    })
    .await;
    assert_eq!(update["token"], critique_token.as_str());
    assert_eq!(
        update["config"]["OverriddenCritiqueTypeOptions"],
        json!(overrides2)
    );
    assert_eq!(update["config"]["ProofingLanguages"], json!(["en-us"]));

    editor.read_settings();
    until("a second settings read", || {
        let reads = fake
            .on(0)
            .iter()
            .filter(|v| signal_kind(v) == "AugLoop_ProofingSettings_ReadSettingSignal")
            .count();
        (reads == 2).then_some(())
    })
    .await;

    editor.set_dictionary(vec!["OST".into(), "Contoso".into()]);
    let write = until("the dictionary write", || {
        find(&fake.on(0), |v| {
            v.pointer("/ops/0/items/0/body/settingValues/userDictionary")
                .is_some()
        })
    })
    .await;
    assert_eq!(
        signal_kind(&write),
        "AugLoop_ProofingSettings_WriteSettingSignal"
    );
    assert_eq!(
        write["ops"][0]["items"][0]["body"]["settingValues"]["userDictionary"],
        json!(["OST", "Contoso"])
    );

    // Closing a box removes its tile.
    editor.close("other");
    let removed = until("the tile's removal", || {
        find(&fake.on(0), |v| {
            op_kind(v) == "AugLoop_Core_DeleteOperation"
        })
    })
    .await;
    assert_eq!(removed["ops"][0]["items"][0]["id"], other_tile.as_str());
    assert_eq!(
        removed["ops"][0]["parentPath"],
        json!(["session", "documentRoot", group])
    );

    // Ignore all reports every open box again.
    let n = events.len();
    editor.ignore_all("zzz");
    until("critiques after ignore all", || events.critiques(n, "chat")).await;

    // New languages are written, then critiques move to a new session in
    // them.
    editor.set_languages(vec!["de-de".into()]);
    let langs = until("the languages write", || {
        find(&fake.on(0), |v| {
            v.pointer("/ops/0/items/0/body/settingValues/languageSettings")
                .is_some()
        })
    })
    .await;
    let german = supported_languages()
        .iter()
        .find(|l| l.0 == "de-de")
        .map(|l| l.2.clone())
        .unwrap();
    assert!(!german.is_empty());
    assert_eq!(
        langs["ops"][0]["items"][0]["body"]["settingValues"]["languageSettings"]["authoringLanguages"],
        json!([{"locale": "de-de", "displayName": german}])
    );
    let retile = until("the tile on the new session", || {
        find(&fake.on(1), |v| tile_added(v, &format!("{TEXT2}\n")))
    })
    .await;
    assert_eq!(
        retile["ops"][0]["items"][0]["body"]["formattedRanges"][0]["languageId"],
        "de-de"
    );
    let activation = find(&fake.on(1), |v| {
        v["annotationType"] == "AugLoop_Text_Critique"
    })
    .unwrap();
    assert_eq!(activation["config"]["ProofingLanguages"], json!(["de-de"]));
    assert_eq!(
        activation["config"]["OverriddenCritiqueTypeOptions"],
        json!(overrides2)
    );
    // The other box was closed: only the chat's tile comes back.
    assert!(find(&fake.on(1), |v| tile_added(v, "Hello wrld\n")).is_none());
    test_url::set(None);
}

#[tokio::test]
async fn a_session_reconnects_when_refused_dropped_or_given_your_languages() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let fake = FakeAugLoop::start(|n, v| match kind(v) {
        // The first session is refused.
        "AugLoop_Session_Protocol_SessionInitMessage" if n == 0 => {
            vec![json!({"H_": {"T_": "AugLoop_Session_Protocol_ErrorResponse"}}).to_string()]
        }
        "AugLoop_Session_Protocol_SessionInitMessage" => vec![session_key()],
        "AugLoop_Session_Protocol_SyncMessage"
            if signal_kind(v) == "AugLoop_ProofingSettings_ReadSettingSignal" =>
        {
            vec![settings_reply(json!([{"locale": "fr-FR"}, "it-IT"]), &[])]
        }
        // An empty box's tile drops the connection.
        "AugLoop_Session_Protocol_SyncMessage" if tile_added(v, "\n") => vec![CLOSE.into()],
        _ => vec![],
    });
    test_url::set(Some(fake.url.clone()));
    let events = Events::default();
    let editor = Editor::start(&tokio::runtime::Handle::current(), "en-us", events.sink());

    // Reading settings opens a session on its own; the refused one is
    // retried after a second.
    editor.read_settings();
    let got = until("your settings", || events.settings()).await;
    assert_eq!(got.languages, ["fr-fr", "it-it"]);
    assert_eq!(fake.on(0).len(), 1, "the refused session got only its init");
    let first = until("the second session's critique activation", || {
        find(&fake.on(1), |v| {
            v["annotationType"] == "AugLoop_Text_Critique"
        })
    })
    .await;
    assert_eq!(first["config"]["ProofingLanguages"], json!(["en-us"]));

    // Your languages arrived: the next session checks in them.
    editor.set_text("chat", "Bonjour");
    let tile = until("the tile in your language", || {
        (2..fake.connections())
            .find_map(|n| find(&fake.on(n), |v| tile_added(v, "Bonjour\n")).map(|v| (n, v)))
    })
    .await;
    let (conn, tile) = tile;
    assert_eq!(
        tile["ops"][0]["items"][0]["body"]["formattedRanges"][0]["languageId"],
        "fr-fr"
    );
    let activation = find(&fake.on(conn), |v| {
        v["annotationType"] == "AugLoop_Text_Critique"
    })
    .unwrap();
    assert_eq!(
        activation["config"]["ProofingLanguages"],
        json!(["fr-fr", "it-it"])
    );

    // The connection drops: a new session brings the box back, without
    // the empty one.
    editor.set_text("blank", "");
    let again = until("the tile after the drop", || {
        (conn + 1..fake.connections())
            .find_map(|n| find(&fake.on(n), |v| tile_added(v, "Bonjour\n")).map(|_| n))
    })
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let tiles = fake
        .on(again)
        .iter()
        .filter(|v| {
            op_kind(v) == "AugLoop_Core_AddOperation"
                && v.pointer("/ops/0/items/0/body/content").is_some()
        })
        .count();
    assert_eq!(tiles, 1);
    test_url::set(None);
}

#[tokio::test]
async fn editors_options_come_from_its_config_service() {
    let server = MockServer::start();
    let route = "https://editor.svc.cloud.microsoft/NLEditor/Config/V2";
    server.json(
        "POST",
        route,
        200,
        json!({"CritiqueCategoryInfoList": [{"Id": "AB-CD", "Name": "Grammar", "Priority": 1,
            "CritiqueTypeInfoList": [{"Id": "T1", "Name": "Passive voice", "IsBinaryCritiqueType": false, "DefaultCritiqueValue": 0, "CritiquePriority": 2}, {}]}, {}]}),
    );
    let http = crate::auth::token_hosts::http_client();
    let c = categories(&http, "de-de").await.unwrap();
    assert_eq!(c.len(), 2);
    assert_eq!(
        (c[0].id.as_str(), c[0].name.as_str(), c[0].priority),
        ("ab-cd", "Grammar", 1)
    );
    assert_eq!(
        c[0].critiques,
        [
            CritiqueType {
                id: "t1".into(),
                name: "Passive voice".into(),
                binary: false,
                default: 0,
                priority: 2
            },
            CritiqueType {
                id: String::new(),
                name: String::new(),
                binary: true,
                default: 1,
                priority: 0
            }
        ]
    );
    assert!(c[1].critiques.is_empty());
    let sent = &server.requests_to(route)[0].json();
    assert_eq!(sent["AppId"], "Teams_Win32");
    assert_eq!(sent["LanguageId"], "de-de");
    assert_eq!(sent["Descriptors"][0]["Value"], "Subscription");

    server.json("POST", route, 503, json!({}));
    assert!(categories(&http, "de-de").await.is_err());
}

#[test]
fn settings_and_critiques_ignore_what_isnt_theirs() {
    assert_eq!(settings_from(&json!({})), None);
    assert_eq!(
        settings_from(&json!({"ops": [{"items": [{"body": {}}]}]})),
        None
    );
    assert_eq!(
        settings_from(&json!({"ops": [{"items": [{"body": {"userDictionary": ["a", 1]}}]}]})),
        Some(ProofingSettings {
            languages: vec![],
            dictionary: vec!["a".into()]
        })
    );
    let mut docs = HashMap::new();
    assert!(apply_results(&json!({"ops": [{"parentPath": ["a"]}]}), &mut docs).is_empty());
    assert_eq!(word_count("  one two\nthree "), 3);
    assert_eq!(diff("same\n", "same\n"), (5, 0, String::new()));
    // A surrogate pair at the edge of the common part is never split.
    assert_eq!(diff("😀a\n", "😃a\n"), (0, 2, "😃".into()));
    assert!(now_ms() > 1_600_000_000_000);
    assert!(!iana_timezone().is_empty());
}
