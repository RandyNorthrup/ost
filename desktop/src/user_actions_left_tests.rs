// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the next start does with the actions an earlier run left
//! (TASK-1204): two starts in a row are the store opened, an action kept,
//! the store dropped and opened again from the same file; the requests are
//! counted on a stand-in for the chat service that keeps its messages.

use super::*;
use std::collections::VecDeque;
use std::sync::Arc;
use teams_cli::api::messages::read_message;
use teams_cli::test_support::{MockServer, Reply, Request, TENANT, signed_in_config};

const HOUR: i64 = 3_600_000;

#[derive(Default)]
struct Kept {
    /// The messages, by id, as the service gives them.
    messages: HashMap<String, serde_json::Value>,
    /// What changed a message or was refused, in order: "<id> <what>".
    writes: Vec<String>,
    /// The answers to the next reads and writes, in place of doing them.
    no_read: VecDeque<Reply>,
    no_write: VecDeque<Reply>,
    /// What somebody else does to a message right after each next read of it.
    after_reads: VecDeque<fn(&mut serde_json::Value)>,
    /// The next write is done, and answered with a 500.
    lost: bool,
    /// Done as the next write comes in, before its answer.
    meanwhile: Option<fn()>,
    /// Somebody else's edit lands right after the next edit of ours.
    stranger: bool,
    /// Edit times of its own clock, not the request's.
    stamps: bool,
}

/// The chat service with its messages.
struct Service {
    server: MockServer,
    kept: Arc<Mutex<Kept>>,
}

impl Service {
    /// Signed in, with a message of ours for each of `ids`.
    fn start(ids: &[&str]) -> Self {
        CLOCK_MOVED.store(0, Ordering::SeqCst);
        // (Emoticons another test's service didn't take.)
        RECENT.lock().clear();
        let server = MockServer::start();
        let client = server.sign_in();
        let me = client.self_mri().unwrap();
        let kept = Arc::new(Mutex::new(Kept::default()));
        for id in ids {
            let m = serde_json::json!({
                "id": id,
                "conversationid": CHAT,
                "messagetype": "RichText/Html",
                "from": format!("https://x/v1/users/ME/contacts/{me}"),
                "content": "<p>the old words</p>",
                "properties": { "edittime": 1_000 },
            });
            kept.lock().unwrap().messages.insert(id.to_string(), m);
        }
        for method in ["GET", "PUT", "DELETE"] {
            let (kept, me) = (kept.clone(), me.clone());
            server.on(method, CONVERSATIONS, move |r| answer(&kept, &me, r));
        }
        Self { server, kept }
    }

    fn change(&self, f: impl FnOnce(&mut Kept)) {
        f(&mut self.kept.lock().unwrap());
    }

    fn writes(&self) -> Vec<String> {
        self.kept.lock().unwrap().writes.clone()
    }

    /// Message `id` edited elsewhere.
    fn edited_elsewhere(&self, id: &str) {
        self.change(|k| newer(k.messages.get_mut(id).unwrap()));
    }

    async fn read(&self, id: &str) -> MessageView {
        let client = crate::backend::cancel_client(&me().unwrap()).await.unwrap();
        read_message(&client, CHAT, id).await.unwrap()
    }

    fn another_account(&self) {
        let mut b = signed_in_config();
        b.set_identity(teams_cli::identity::AccountIdentity::work(
            "99999999-8888-7777-6666-555555555555",
            Some(TENANT.into()),
            Some("Other User".into()),
            Some("other.user@example.test".into()),
        ));
        self.server.sign_in_with(b);
        self.server.sign_out();
    }

    /// Nobody is signed in (a refused sign-in).
    fn refused(&self) {
        self.server.sign_in_with(Default::default());
        self.server.sign_out();
    }
}

fn answer(kept: &Mutex<Kept>, me: &str, r: &Request) -> Reply {
    let mut k = kept.lock().unwrap();
    let path = r.path();
    let id = path
        .split("/messages/")
        .nth(1)
        .and_then(|p| p.split('/').next())
        .unwrap_or_default()
        .to_string();
    if r.method == "GET" {
        if let Some(no) = k.no_read.pop_front() {
            return no;
        }
        let after = k.after_reads.pop_front();
        let Some(m) = k.messages.get_mut(&id) else {
            return Reply::status(404);
        };
        let now = Reply::json(200, m.clone());
        if let Some(change) = after {
            change(m);
        }
        return now;
    }
    let name = r.query("name").unwrap_or_default();
    let what = match (r.method.as_str(), name.as_str()) {
        ("PUT", "emotions") => format!("+{}", r.json()["emotions"]["key"].as_str().unwrap()),
        ("DELETE", "emotions") => format!("-{}", r.json()["emotions"]["key"].as_str().unwrap()),
        ("DELETE", "deletetime") => "undelete".into(),
        ("DELETE", _) => "delete".into(),
        _ => r.json()["content"].as_str().unwrap().to_string(),
    };
    if let Some(f) = k.meanwhile.take() {
        f();
    }
    k.writes.push(format!("{id} {what}"));
    if let Some(no) = k.no_write.pop_front() {
        return no;
    }
    let (stamps, lost) = (k.stamps, std::mem::take(&mut k.lost));
    let stranger = std::mem::take(&mut k.stranger);
    let Some(m) = k.messages.get_mut(&id) else {
        return Reply::status(404);
    };
    match (r.method.as_str(), name.as_str()) {
        ("DELETE", "deletetime") => {
            m["properties"]
                .as_object_mut()
                .unwrap()
                .remove("deletetime");
        }
        (method, "emotions") => {
            let key = r.json()["emotions"]["key"].clone();
            let mut all = m["properties"]["emotions"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            all.retain(|e| e["key"] != key);
            if method == "PUT" {
                all.push(serde_json::json!({ "key": key, "users": [{ "mri": me, "time": 1 }] }));
            }
            m["properties"]["emotions"] = all.into();
        }
        ("DELETE", _) => m["properties"]["deletetime"] = "1797000009000".into(),
        _ => {
            let from = m["from"].take();
            *m = r.json();
            m["from"] = from;
            if stamps {
                m["properties"]["edittime"] = 5_000.into();
            }
            if stranger {
                m["content"] = "<p>newer words</p>".into();
                m["properties"]["edittime"] = 9_000.into();
            }
        }
    }
    Reply::status(if lost { 500 } else { 200 })
}

/// Somebody else's edit of `m`.
fn newer(m: &mut serde_json::Value) {
    m["content"] = "<p>newer words</p>".into();
    m["properties"]["edittime"] = 9_000.into();
}

/// The entry of `kind` on `id`, pressed while the message reads `before`.
fn pressed_on(kind: Kind, id: &str, before: &MessageView) -> Waiting {
    kept(kind).on_message(id).of_message(Some(before))
}

/// An edit of `id` to `html`, as Done in the edit box keeps it.
fn edit_of(id: &str, before: &MessageView, html: &str) -> Waiting {
    let e = Edit {
        way: Way::Rich,
        back: crate::edit_drafts::EditBack {
            html: html.into(),
            ..Default::default()
        },
        content: html,
        quote: None,
        mentions: Some(&[]),
        extras: &EditExtras::default(),
    };
    let w = kept(Kind::Edit).on_message(id);
    w.edit(&e, Some(before), &me().unwrap())
}

/// Kept by a run that ends while they wait: a new process with that run's
/// file alone.
fn quit_with(path: &std::path::Path, all: Vec<Waiting>) {
    reset_for_test(Some(path.to_path_buf()));
    for w in all {
        persist(begin(w));
    }
    reset_for_test(Some(path.to_path_buf()));
}

/// One start's round for the account signed in now: what it said, and
/// whether something still waits.
async fn round() -> (Vec<String>, bool) {
    let said = Mutex::new(Vec::new());
    let more = send_and_tell(&me().unwrap(), &|line| said.lock().unwrap().push(line)).await;
    (said.into_inner().unwrap(), more)
}

fn done_with(path: &std::path::Path) {
    CLOCK_MOVED.store(0, Ordering::SeqCst);
    reset_for_test(None);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// Two starts in a row: each of the four kinds an earlier run left is sent
// at the next start, one request (a tone it replaces is taken off first),
// nothing said, no edit draft, and the start after that sends nothing.
#[tokio::test]
async fn a_kept_action_is_sent_once_at_the_next_start() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012041";
    for (what, then) in [
        ("edit", vec!["<p>the new words</p>"]),
        ("delete", vec!["delete"]),
        ("undelete", vec!["undelete"]),
        // (The service's own key for a like.)
        ("react", vec!["+likeWithFaceMSER"]),
        ("unreact", vec!["-heart"]),
        ("another tone", vec!["-yes-tone1", "+yes-tone3"]),
        ("a tone gone since", vec!["+yes-tone3"]),
    ] {
        let service = Service::start(&[id]);
        let user = serde_json::json!([{ "mri": service.server.sign_in().self_mri(), "time": 1 }]);
        service.change(|k| {
            let props = &mut k.messages.get_mut(id).unwrap()["properties"];
            match what {
                "undelete" => props["deletetime"] = "1797000009000".into(),
                "unreact" => {
                    props["emotions"] = serde_json::json!([{ "key": "heart", "users": user }]);
                }
                "another tone" => {
                    props["emotions"] = serde_json::json!([{ "key": "yes-tone1", "users": user }]);
                }
                _ => {}
            }
        });
        let before = service.read(id).await;
        let reaction = |key, on| kept(Kind::Reaction).on_message(id).reaction(key, on);
        let w = match what {
            "edit" => edit_of(id, &before, "<p>the new words</p>"),
            "delete" => pressed_on(Kind::Delete, id, &before),
            "undelete" => pressed_on(Kind::Undelete, id, &before),
            "react" => reaction("like", true),
            "unreact" => reaction("heart", false),
            _ => reaction("yes-tone3", true).replacing(Some("yes-tone1".into())),
        };
        quit_with(&path, vec![w]);
        assert!(service.writes().is_empty(), "{what}: nothing yet");
        assert_eq!(round().await, (vec![], false), "{what}");
        let wrote: Vec<String> = then.iter().map(|t| format!("{id} {t}")).collect();
        assert_eq!(service.writes(), wrote, "{what}");
        assert!(!path.exists(), "{what}: gone from the file");
        assert_eq!(crate::edit_drafts::draft(CHAT, id), None, "{what}");
        // The start after it.
        reset_for_test(Some(path.clone()));
        assert!(!any_left(), "{what}");
        assert_eq!(round().await, (vec![], false), "{what}");
        assert_eq!(service.writes(), wrote, "{what}: once");
    }
    done_with(&path);
}

// A run quit while its edit waits a hold out (its first request got a 429):
// the next start sends it, one request more, and says nothing.
#[tokio::test]
async fn an_edit_cut_off_in_a_hold_goes_at_the_next_start() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012042";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    reset_for_test(Some(path.clone()));
    service.change(|k| {
        k.no_write
            .push_back(Reply::status(429).header("Retry-After", "1"))
    });
    let html = "<p>the new words</p>";
    let waits = tokio::sync::Notify::new();
    let p = press(Some(edit_of(id, &before, html)));
    let run = run_telling(
        p,
        || waits.notify_one(),
        |c| async move {
            teams_cli::api::messages::edit_message_html(&c, CHAT, id, html, None, Some(&[])).await
        },
    );
    tokio::select! {
        r = run => panic!("ended: {r:?}"),
        () = waits.notified() => {}
    }
    reset_for_test(Some(path.clone()));
    assert_eq!(still_waiting(CHAT), [id], "its row says it waits");
    assert_eq!(round().await, (vec![], false));
    assert_eq!(
        service.writes(),
        [format!("{id} {html}"), format!("{id} {html}")]
    );
    assert_eq!(service.read(id).await.text, "the new words");
    assert!(still_waiting(CHAT).is_empty());
    open_gate().await;
    done_with(&path);
}

// What the next start sends of an edit is what Done sent, for each of the
// three edit calls: the text, quote, people and the edit box's extras.
#[tokio::test]
async fn a_kept_edits_request_is_the_one_done_would_have_sent() {
    use teams_cli::api::messages::{edit_message, edit_message_html, edit_message_with};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012043";
    let quote = Quote {
        message_id: "1797000000000".into(),
        sender_mri: "8:orgid:ann".into(),
        sender_name: "Ann".into(),
        preview: "the quoted words".into(),
    };
    let (html, people) = teams_cli::api::messages::teams_html_with_media(
        "<p>hi <a href=\"mention:8:orgid:ann#p1\">Ann</a> and \
         <a href=\"mention-tag:tag1#p2\">Tag</a></p>",
        &[],
    );
    assert_eq!(people.len(), 2, "{people:?}");
    let extras = EditExtras {
        importance: Some("high".into()),
        subject: Some("Plans".into()),
        removed_files: vec!["https://x/a.txt".into()],
        ams_references: vec!["0-clip".into()],
        ..Default::default()
    };
    let text = "two\nlines & <b>not bold</b>";
    let plain = teams_cli::api::messages::plain_content(text);
    for way in ["plain", "rich", "with"] {
        let mut bodies = Vec::new();
        for later in [false, true] {
            let service = Service::start(&[id]);
            let before = service.read(id).await;
            if later {
                let e = Edit {
                    way: match way {
                        "plain" => Way::Plain(text),
                        "rich" => Way::Rich,
                        _ => Way::With,
                    },
                    back: box_held(),
                    content: if way == "plain" { &plain } else { &html },
                    quote: (way != "plain").then_some(&quote),
                    mentions: (way != "plain").then_some(&people[..]),
                    extras: if way == "with" {
                        &extras
                    } else {
                        &EditExtras::default()
                    },
                };
                let w = kept(Kind::Edit).on_message(id);
                quit_with(&path, vec![w.edit(&e, Some(&before), &me().unwrap())]);
                assert_eq!(round().await, (vec![], false), "{way}");
            } else {
                let c = crate::backend::cancel_client(&me().unwrap()).await.unwrap();
                match way {
                    "plain" => edit_message(&c, CHAT, id, text).await,
                    "rich" => {
                        edit_message_html(&c, CHAT, id, &html, Some(&quote), Some(&people)).await
                    }
                    _ => {
                        let q = Some(&quote);
                        edit_message_with(&c, CHAT, id, &html, q, Some(&people), &extras).await
                    }
                }
                .unwrap();
            }
            let sent = server_writes(&service);
            assert_eq!(sent.len(), 1, "{way}: {sent:?}");
            bodies.push(sent[0].clone());
        }
        assert_eq!(bodies[0], bodies[1], "{way}");
    }
    done_with(&path);
}

/// The bodies of the requests that changed something, less their own time.
fn server_writes(service: &Service) -> Vec<serde_json::Value> {
    let all = service.server.requests_to(CONVERSATIONS);
    let writes = all.iter().filter(|r| r.method != "GET");
    writes
        .map(|r| {
            let mut b = r.json();
            b["properties"]["edittime"] = 0.into();
            b
        })
        .collect()
}

// Another account signs in between the two starts: nothing of the first
// one's is sent, shown or named, only counted when its state goes. Not
// forgotten (a refused sign-in, the same account back), it goes then, once.
#[tokio::test]
async fn another_account_in_between_sends_nothing_of_the_first_ones() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012044";
    for back in [false, true] {
        let service = Service::start(&[id]);
        let before = service.read(id).await;
        let first = me().unwrap();
        quit_with(&path, vec![pressed_on(Kind::Delete, id, &before)]);
        if back {
            // (Refused: nobody is signed in at this start.)
            service.refused();
            assert!(!send_and_tell(&first, &|l| panic!("said {l}")).await);
        } else {
            service.another_account();
            assert_eq!(round().await, (vec![], false));
            assert!(!send_and_tell(&first, &|l| panic!("said {l}")).await);
        }
        assert!(still_waiting(CHAT).is_empty(), "nothing shown of it");
        assert!(service.writes().is_empty(), "{:?}", service.writes());
        assert_eq!(on_disk(&path).len(), 1);
        if !back {
            // (forget_another_accounts_state's step.)
            assert_eq!(ended(&forget()), Some(1), "counted");
            assert!(!path.exists());
        }
        service.server.sign_in();
        reset_for_test(Some(path.clone()));
        assert_eq!(round().await, (vec![], false));
        let then = back.then(|| format!("{id} delete"));
        assert_eq!(service.writes(), Vec::from_iter(then));
        // (And again the same account.)
        reset_for_test(Some(path.clone()));
        assert_eq!(round().await, (vec![], false));
        assert_eq!(service.writes().len(), usize::from(back));
    }
    done_with(&path);
}

// Changed or deleted elsewhere since the press, or with no edit time kept to
// tell by: ours is dropped, nothing written, and said; its row says so, and
// an edit's words are its message's draft.
#[test]
fn what_changed_elsewhere_is_never_overwritten() {
    with_drafts(async {
        open_gate().await;
        let path = temp_path();
        for (n, (kind, how)) in [
            (Kind::Edit, "edited"),
            (Kind::Edit, "deleted"),
            (Kind::Edit, "gone"),
            (Kind::Edit, "no time"),
            (Kind::Delete, "edited"),
            (Kind::Delete, "no time"),
            (Kind::Undelete, "edited"),
            (Kind::Undelete, "gone"),
            (Kind::Reaction, "deleted"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = &format!("17970000121{n:02}");
            let service = Service::start(&[id]);
            let deleted = |k: &mut Kept| {
                let m = k.messages.get_mut(id.as_str()).unwrap();
                m["properties"]["deletetime"] = "1797000009000".into();
            };
            if kind == Kind::Undelete {
                service.change(deleted);
            }
            let before = service.read(id).await;
            let mut w = match kind {
                Kind::Edit => edit_of(id, &before, "<p>the new words</p>"),
                Kind::Reaction => kept(kind).on_message(id).reaction("fire", true),
                _ => pressed_on(kind, id, &before),
            };
            match how {
                "edited" => service.edited_elsewhere(id),
                "deleted" => service.change(deleted),
                "gone" => service.change(|k| k.messages.clear()),
                _ => w.edit_time_was = None,
            }
            quit_with(&path, vec![w]);
            let (said, more) = round().await;
            assert!(
                service.writes().is_empty(),
                "{kind:?} {how}: {:?}",
                service.writes()
            );
            assert_eq!(said.len(), 1, "{kind:?} {how}: {said:?}");
            assert!(!more);
            assert!(
                said[0].starts_with("These changes weren't saved: "),
                "{kind:?} {how}: {said:?}"
            );
            let draft = crate::edit_drafts::draft(CHAT, id).map(|b| b.html);
            let words = (kind == Kind::Edit).then(|| "<p>the new words</p>".to_string());
            assert_eq!(draft, words, "{kind:?} {how}");
            let row = match kind {
                Kind::Edit => serde_json::json!({ id.as_str(): "edit" }),
                Kind::Delete => serde_json::json!({ id.as_str(): "delete" }),
                _ => serde_json::json!({}),
            };
            assert_eq!(failed_json(), row.to_string(), "{kind:?} {how}");
            assert!(!path.exists(), "{kind:?} {how}: told once");
            // (Cancel beside a dropped delete takes it off, an edit's stays;
            // TASK-1253.)
            if kind == Kind::Edit || how == "no time" {
                forget_failed_delete(id);
                let row = if kind == Kind::Edit {
                    row
                } else {
                    serde_json::json!({})
                };
                assert_eq!(failed_json(), row.to_string(), "{kind:?} {how}: Cancel");
            }
            // (A new attempt takes the row's failure off.)
            end(begin(pressed_on(Kind::Delete, id, &before)));
            assert_eq!(failed_json(), "{}");
            crate::edit_drafts::drop_draft(CHAT, id);
        }
        done_with(&path);
    });
}

// Edited or deleted elsewhere between the read an edit is judged by and the
// one its request is built from: judged anew, so nothing is written and ours
// is dropped, by each of the three edit calls. One that reads differently
// each time waits, and that is no try.
#[test]
fn a_change_between_an_edits_two_reads_is_never_overwritten() {
    with_drafts(async {
        open_gate().await;
        let path = temp_path();
        let html = "<p>the new words</p>";
        let deleted: fn(&mut serde_json::Value) =
            |m| m["properties"]["deletetime"] = "1797000009000".into();
        let older: fn(&mut serde_json::Value) = |m| m["properties"]["edittime"] = 1_000.into();
        let mut ids = (12_200_i64..).map(|n| format!("17970000{n}"));
        for (way, name) in [
            (Way::Plain("the new words"), "plain"),
            (Way::Rich, "rich"),
            (Way::With, "with"),
        ] {
            for (how, then) in [
                ("edited", vec![newer as fn(&mut serde_json::Value)]),
                ("deleted", vec![deleted]),
                ("to and fro", vec![newer, older, newer, older]),
            ] {
                let id = &ids.next().unwrap();
                let service = Service::start(&[id]);
                let before = service.read(id).await;
                let e = Edit {
                    way,
                    back: crate::edit_drafts::EditBack {
                        html: html.into(),
                        ..Default::default()
                    },
                    content: html,
                    quote: None,
                    mentions: Some(&[]),
                    extras: &EditExtras::default(),
                };
                let w = kept(Kind::Edit).on_message(id);
                quit_with(&path, vec![w.edit(&e, Some(&before), &me().unwrap())]);
                service.change(|k| k.after_reads = then.into());
                let (said, more) = round().await;
                let wrote = service.writes();
                assert!(wrote.is_empty(), "{name} {how}: {wrote:?}");
                if how == "to and fro" {
                    assert!(more && said.is_empty(), "{name} {how}: {said:?}");
                    assert_eq!(on_disk(&path)[0].tries, 0, "{name} {how}");
                    // (It would go before the next one's.)
                    forget();
                    continue;
                }
                assert_eq!(said.len(), 1, "{name} {how}: {said:?}");
                assert!(
                    said[0].starts_with("These changes weren't saved: "),
                    "{name} {how}: {said:?}"
                );
                assert!(!more && !path.exists(), "{name} {how}");
                let row = serde_json::json!({ id.as_str(): "edit" });
                assert_eq!(failed_json(), row.to_string(), "{name} {how}");
                let draft = crate::edit_drafts::draft(CHAT, id).map(|b| b.html);
                assert_eq!(draft.as_deref(), Some(html), "{name} {how}");
                crate::edit_drafts::drop_draft(CHAT, id);
            }
        }
        done_with(&path);
    });
}

// Its request went out and got no answer: read first. Saved after all:
// nothing goes and nothing is said. Not: it goes. An edit whose message then
// reads differently may have been saved.
#[tokio::test]
async fn one_sent_without_an_answer_is_read_first() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012045";
    for (what, writes) in [("edit", 1), ("delete", 1), ("react", 1), ("not saved", 2)] {
        let service = Service::start(&[id]);
        let before = service.read(id).await;
        let w = match what {
            "delete" => pressed_on(Kind::Delete, id, &before),
            "react" => kept(Kind::Reaction).on_message(id).reaction("fire", true),
            _ => edit_of(id, &before, "<p>the new words</p>"),
        };
        service.change(|k| match what {
            "not saved" => k.no_write.push_back(Reply::status(500)),
            _ => k.lost = true,
        });
        quit_with(&path, vec![w]);
        assert_eq!(round().await, (vec![], true), "{what}: no answer yet");
        assert!(on_disk(&path)[0].sent, "{what}");
        reset_for_test(Some(path.clone()));
        assert_eq!(round().await, (vec![], false), "{what}");
        assert_eq!(service.writes().len(), writes, "{what}");
        assert!(!path.exists(), "{what}");
    }
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    let mut w = edit_of(id, &before, "<p>the new words</p>");
    w.sent = true;
    service.edited_elsewhere(id);
    quit_with(&path, vec![w]);
    let (said, _) = round().await;
    assert!(
        said[0].starts_with("These changes may not have been saved: your edit"),
        "{said:?}"
    );
    assert!(service.writes().is_empty());
    crate::edit_drafts::drop_draft(CHAT, id);
    done_with(&path);
}

// A message that can't be read (no answer from the service, no network)
// leaves its action waiting, at however many looks: nothing sent, nothing
// said, no try counted. Then it goes, once.
#[tokio::test]
async fn what_cant_be_read_keeps_waiting_and_counts_no_try() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012046";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    quit_with(&path, vec![edit_of(id, &before, "<p>the new words</p>")]);
    for n in 0..12 {
        let no = match n % 2 {
            0 => Reply::status(503),
            _ => Reply::hang_up(),
        };
        // (The HTTP client asks a dropped connection's again by itself.)
        service.change(|k| k.no_read = std::iter::repeat_n(no, 8).collect());
        assert_eq!(round().await, (vec![], true), "{n}");
        service.change(|k| k.no_read.clear());
    }
    let left = on_disk(&path);
    assert_eq!((left.len(), left[0].tries, left[0].sent), (1, 0, false));
    assert_eq!(still_waiting(CHAT), [id]);
    assert!(service.writes().is_empty());
    assert_eq!(round().await, (vec![], false));
    assert_eq!(service.writes().len(), 1);
    done_with(&path);
}

// 48 h after its press an action gets no more tries: dropped and said, an
// edit's words back. A minute before, it goes. One with a request that got
// no answer is read once more: saved, nothing is said.
#[test]
fn an_action_expires_after_48_hours() {
    with_drafts(async {
        open_gate().await;
        let path = temp_path();
        let id = "1797000012047";
        for (after, sent, writes, told) in [
            (48 * HOUR - 60_000, false, 1, false),
            (48 * HOUR + 60_000, false, 0, true),
            (48 * HOUR + 60_000, true, 0, false),
        ] {
            let service = Service::start(&[id]);
            let before = service.read(id).await;
            let mut w = edit_of(id, &before, "<p>the new words</p>");
            if sent {
                w.sent = true;
                service.change(|k| {
                    let m = k.messages.get_mut(id).unwrap();
                    m["content"] = "<p>the new words</p>".into();
                    m["properties"]["edittime"] = 9_000.into();
                });
            }
            quit_with(&path, vec![w]);
            CLOCK_MOVED.store(after, Ordering::SeqCst);
            let (said, more) = round().await;
            assert_eq!(service.writes().len(), writes, "{after} {sent}");
            assert!(!more);
            assert_eq!(!said.is_empty(), told, "{after} {sent}: {said:?}");
            let draft = crate::edit_drafts::draft(CHAT, id);
            assert_eq!(draft.is_some(), told, "{after} {sent}");
            assert!(!path.exists());
            crate::edit_drafts::drop_draft(CHAT, id);
        }
        done_with(&path);
    });
}

// A clock set back between two starts neither ends an action nor keeps it
// for good: its 48 h begin at the start that finds it so.
#[tokio::test]
async fn a_clock_set_back_begins_the_48_hours_again() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012048";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    // (Pressed while the clock was a year ahead.)
    let mut w = pressed_on(Kind::Delete, id, &before);
    let year = 365 * 24 * HOUR;
    w.at_ms += year;
    let at = w.at_ms;
    quit_with(&path, vec![w]);
    service.change(|k| k.no_read.push_back(Reply::status(503)));
    assert_eq!(round().await, (vec![], true), "still waits");
    let left = &on_disk(&path)[0];
    assert_eq!(left.at_ms, at, "the press's own time stays");
    let since = left.since_ms;
    assert!(since.is_some_and(|s| s < at - year / 2), "{since:?}");
    reset_for_test(Some(path.clone()));
    CLOCK_MOVED.store(49 * HOUR, Ordering::SeqCst);
    let (said, more) = round().await;
    assert!(!more && said.len() == 1, "{said:?}");
    assert!(service.writes().is_empty());
    done_with(&path);
}

// Tries that fail are counted over all starts and the tenth is the last;
// in between the action rests, so looks in a row don't use its tries up.
#[tokio::test]
async fn the_tenth_failure_is_the_last() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012049";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    service.change(|k| k.no_write = std::iter::repeat_n(Reply::status(500), 30).collect());
    quit_with(&path, vec![pressed_on(Kind::Delete, id, &before)]);
    for n in 1..=10_usize {
        let (said, more) = round().await;
        assert_eq!(service.writes().len(), n);
        if n == 10 {
            assert!(!more);
            assert_eq!(
                said,
                ["These changes may not have been saved: a delete (Team A)"]
            );
            break;
        }
        assert_eq!((said, more), (vec![], true), "{n}");
        assert_eq!(on_disk(&path)[0].tries as usize, n);
        // At once again: it rests.
        assert_eq!(round().await, (vec![], true), "{n}");
        assert_eq!(service.writes().len(), n, "no try at once again");
        if n % 2 == 0 {
            // The next start tries at once.
            reset_for_test(Some(path.clone()));
        } else {
            CLOCK_MOVED.fetch_add(HOUR, Ordering::SeqCst);
        }
    }
    assert!(!path.exists());
    // (A run that ended before it told the tenth: no eleventh.)
    let mut w = pressed_on(Kind::Delete, id, &before);
    (w.tries, w.sent) = (10, true);
    quit_with(&path, vec![w]);
    assert_eq!(round().await.0.len(), 1);
    assert_eq!(service.writes().len(), 10);
    done_with(&path);
}

// One refused for good is dropped and said, and only that one: what was
// pressed after it on its message goes.
#[tokio::test]
async fn one_refused_for_good_is_dropped_and_the_next_goes() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012050";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    service.change(|k| k.no_write.push_back(Reply::status(403)));
    quit_with(
        &path,
        vec![
            edit_of(id, &before, "<p>the new words</p>"),
            kept(Kind::Reaction).on_message(id).reaction("fire", true),
        ],
    );
    let (said, more) = round().await;
    assert!(!more);
    assert_eq!(
        said,
        ["These changes weren't saved: your edit (Team A) Your edit is back in its edit box."]
    );
    assert_eq!(
        service.writes(),
        [format!("{id} <p>the new words</p>"), format!("{id} +fire")]
    );
    crate::edit_drafts::drop_draft(CHAT, id);
    done_with(&path);
}

// A delete of a message that's gone by now can overwrite nothing: the service
// says so (404), and nothing is said.
#[tokio::test]
async fn a_delete_of_a_message_already_gone_is_done() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012061";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    service.change(|k| k.messages.clear());
    quit_with(&path, vec![pressed_on(Kind::Delete, id, &before)]);
    assert_eq!(round().await, (vec![], false));
    assert_eq!(service.writes(), [format!("{id} delete")]);
    assert_eq!(failed_json(), "{}");
    assert!(!path.exists());
    done_with(&path);
}

// An edit pressed while another of its message still waits takes its place:
// one request, with the new text, and the first one's run says it was
// replaced (its caller then does nothing).
#[tokio::test]
async fn an_edit_takes_a_waiting_edits_place() {
    use teams_cli::api::messages::edit_message_html;
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012051";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    let (first, second) = ("<p>the first words</p>", "<p>the second words</p>");
    let edit = |html: &'static str| {
        move |c: TeamsClient| async move { edit_message_html(&c, CHAT, id, html, None, Some(&[])).await }
    };
    // In one run, the first waiting for its hold.
    reset_for_test(Some(path.clone()));
    let url = format!("{CONVERSATIONS}{CHAT}");
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(1)));
    let waits = tokio::sync::Notify::new();
    let a = press(Some(edit_of(id, &before, first)));
    let (a, b) = tokio::join!(run_telling(a, || waits.notify_one(), edit(first)), async {
        waits.notified().await;
        run_as(press(Some(edit_of(id, &before, second))), edit(second)).await
    });
    assert!(a.as_ref().is_err_and(replaced), "{a:?}");
    assert!(b.is_ok(), "{b:?}");
    assert_eq!(service.writes(), [format!("{id} {second}")]);
    assert!(waiting().is_empty() && !path.exists());
    open_gate().await;
    // Over two starts, and pressed onto what an earlier run left.
    for later in [false, true] {
        let service = Service::start(&[id]);
        let before = service.read(id).await;
        let (a, b) = (edit_of(id, &before, first), edit_of(id, &before, second));
        if later {
            quit_with(&path, vec![a]);
            let r = run_as(press(Some(b)), edit(second)).await;
            assert!(r.is_ok(), "{r:?}");
        } else {
            quit_with(&path, vec![a, b]);
        }
        assert_eq!(round().await, (vec![], false), "{later}");
        assert_eq!(service.writes(), [format!("{id} {second}")], "{later}");
        assert_eq!(crate::edit_drafts::draft(CHAT, id), None);
    }
    // Its caller goes by it before anything else is done with the answer.
    let chat = include_str!("backend_chat.rs");
    let run = item(chat, "pub(super) fn message_action_kept<F>(", "\n    }\n");
    let at = |s: &str| run.find(s).unwrap_or_else(|| panic!("no {s} in:\n{run}"));
    assert!(at("crate::user_actions::replaced") < at("mark_retrying(&changed"));
    done_with(&path);
}

// An edit whose request is on its way isn't replaced, nor one with a file
// still to upload, nor an earlier run's sent without an answer (it's read
// first): both go, in order.
#[test]
fn an_edit_on_its_way_isnt_replaced() {
    let _one = TEST_LOCK.blocking_lock();
    let server = MockServer::start();
    server.sign_in();
    reset_for_test(None);
    let m = shown("<p>the old words</p>", 1_000);
    let id = "1797000012052";
    let first = begin(edit_of(id, &m, "<p>one</p>"));
    let out = Out::go(first).expect("still here");
    begin(edit_of(id, &m, "<p>two</p>"));
    assert_eq!(waiting().len(), 2);
    drop(out);
    // The third takes the second's place alone.
    begin(edit_of(id, &m, "<p>three</p>"));
    let texts: Vec<_> = waiting()
        .iter()
        .map(|w| w.back.clone().unwrap().html)
        .collect();
    assert_eq!(texts, ["<p>one</p>", "<p>three</p>"]);
    reset_for_test(None);
    let files = EditExtras {
        added_files: vec!["file:///a".into()],
        ..Default::default()
    };
    let e = Edit {
        way: Way::With,
        back: box_held(),
        content: "<p>with a file</p>",
        quote: None,
        mentions: Some(&[]),
        extras: &files,
    };
    let w = kept(Kind::Edit)
        .on_message(id)
        .edit(&e, Some(&m), "8:orgid:me");
    assert_eq!(w.request, None, "its file isn't up yet");
    begin(w);
    begin(edit_of(id, &m, "<p>two</p>"));
    assert_eq!(waiting().len(), 2, "its file would be lost");
    let path = temp_path();
    for sent in [false, true] {
        let mut w = edit_of(id, &m, "<p>one</p>");
        w.sent = sent;
        quit_with(&path, vec![w]);
        begin(edit_of(id, &m, "<p>two</p>"));
        assert_eq!(any_left(), sent, "sent without an answer: {sent}");
    }
    done_with(&path);
}

// An edit, a delete and an undelete never overtake each other: a delete after
// an edit and an edit after an undelete both go, in order; a reaction after
// an edit is a request of its own.
#[tokio::test]
async fn different_kinds_on_a_message_all_go_in_order() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012053";
    let html = "<p>the new words</p>";
    for (kinds, then) in [
        (vec![Kind::Edit, Kind::Delete], vec![html, "delete"]),
        (vec![Kind::Undelete, Kind::Edit], vec!["undelete", html]),
        (vec![Kind::Edit, Kind::Reaction], vec![html, "+fire"]),
        (
            vec![Kind::Edit, Kind::Delete, Kind::Undelete, Kind::Edit],
            vec![html, "delete", "undelete", "<p>again</p>"],
        ),
    ] {
        // (Also when the service stamps the edit time by its own clock.)
        for stamps in [false, true] {
            let service = Service::start(&[id]);
            service.change(|k| {
                k.stamps = stamps;
                if kinds[0] == Kind::Undelete {
                    let m = k.messages.get_mut(id).unwrap();
                    m["properties"]["deletetime"] = "1797000009000".into();
                }
            });
            let before = service.read(id).await;
            let all = kinds.iter().enumerate().map(|(n, kind)| match kind {
                Kind::Edit if n == 3 => edit_of(id, &before, "<p>again</p>"),
                Kind::Edit => edit_of(id, &before, html),
                Kind::Reaction => kept(*kind).on_message(id).reaction("fire", true),
                _ => pressed_on(*kind, id, &before),
            });
            quit_with(&path, all.collect());
            assert_eq!(on_disk(&path).len(), kinds.len());
            assert_eq!(round().await, (vec![], false), "{kinds:?}");
            let wrote: Vec<String> = then.iter().map(|t| format!("{id} {t}")).collect();
            assert_eq!(service.writes(), wrote, "{kinds:?}");
        }
    }
    done_with(&path);
}

// A delete pressed after an edit of ours compares with the edit time that
// edit left: in the run that sends the edit, and at the next start when that
// run ends before the delete goes. Somebody else's edit after ours still
// drops it, also one that comes before ours is read back.
#[tokio::test]
async fn our_own_edit_isnt_taken_for_somebody_elses() {
    use teams_cli::api::messages::edit_message_html;
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012054";
    let html = "<p>the new words</p>";
    for elsewhere in ["no", "later", "at once"] {
        let service = Service::start(&[id]);
        let before = service.read(id).await;
        reset_for_test(Some(path.clone()));
        let edit = press(Some(edit_of(id, &before, html)));
        let delete = press(Some(pressed_on(Kind::Delete, id, &before)));
        assert!(waiting()[1].after_edit);
        service.change(|k| k.stranger = elsewhere == "at once");
        let r = run_as(edit, |c| async move {
            edit_message_html(&c, CHAT, id, html, None, Some(&[])).await
        })
        .await;
        assert!(r.is_ok(), "{r:?}");
        // (The run ends here: the delete is on disk with the time.)
        let now = service.read(id).await.edit_time;
        assert_ne!(now, before.edit_time);
        let ours = (elsewhere != "at once").then_some(now);
        assert_eq!(on_disk(&path)[0].edit_time_was, ours, "{elsewhere}");
        drop(delete);
        if elsewhere == "later" {
            service.edited_elsewhere(id);
        }
        reset_for_test(Some(path.clone()));
        let (said, _) = round().await;
        let deletes = service
            .writes()
            .iter()
            .filter(|w| w.ends_with("delete"))
            .count();
        assert_eq!(
            (deletes, said.len()),
            if elsewhere == "no" { (1, 0) } else { (0, 1) },
            "{elsewhere}: {said:?}"
        );
    }
    done_with(&path);
}

// An action pressed on a message an earlier run left one on goes after it,
// also when it's pressed before the start's round comes to it; while the
// kept one can't go, the new one doesn't either, and fails.
#[tokio::test]
async fn a_new_press_goes_after_what_was_left_on_its_message() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012055";
    let service = Service::start(&[id]);
    let off = |c: TeamsClient| async move {
        teams_cli::api::messages::set_reaction(&c, CHAT, id, "fire", false).await
    };
    let reaction = |on| kept(Kind::Reaction).on_message(id).reaction("fire", on);
    quit_with(&path, vec![reaction(true)]);
    service.change(|k| k.no_read.push_back(Reply::status(503)));
    let r = run_one_at_a_time(press(Some(reaction(false))), &REACTIONS, off).await;
    assert!(r.is_err(), "it would overtake the kept one");
    assert!(service.writes().is_empty(), "{:?}", service.writes());
    assert_eq!(on_disk(&path).len(), 1, "the kept one stays");
    let new = run_one_at_a_time(press(Some(reaction(false))), &REACTIONS, off);
    let (r, _) = tokio::join!(new, round());
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(
        service.writes(),
        [format!("{id} +fire"), format!("{id} -fire")]
    );
    assert!(!path.exists());
    done_with(&path);
}

// A sign-out while a kept action's request is out: its answer writes nothing
// again, says nothing and sends nothing more.
#[tokio::test]
async fn a_sign_out_while_a_kept_request_is_out_ends_it_all() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012056";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    for refused in [false, true] {
        quit_with(
            &path,
            vec![
                pressed_on(Kind::Delete, id, &before),
                pressed_on(Kind::Undelete, id, &before),
            ],
        );
        service.change(|k| {
            k.writes.clear();
            k.messages.get_mut(id).unwrap()["properties"]
                .as_object_mut()
                .unwrap()
                .remove("deletetime");
            if refused {
                k.no_write.push_back(Reply::status(500));
            }
            k.meanwhile = Some(|| {
                forget();
            });
        });
        assert_eq!(round().await, (vec![], false));
        assert_eq!(service.writes(), [format!("{id} delete")]);
        assert!(!path.exists(), "written again");
        assert!(!any_left());
    }
    done_with(&path);
}

// The kinds that would surprise a day later, and an edit with a file still
// to upload, are told as before and never sent; with a hold on they're told
// before what is sent waits it out.
#[tokio::test]
async fn the_other_kinds_are_only_told() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012057";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    let mut with_file = edit_of(id, &before, "<p>with a file</p>");
    with_file.request = None;
    let mut all = vec![with_file];
    all.extend(
        [
            Kind::Pin,
            Kind::Rename,
            Kind::Forward,
            Kind::AddMembers,
            Kind::Leave,
        ]
        .map(kept),
    );
    all.push(kept(Kind::Reaction).on_message(id).reaction("fire", true));
    quit_with(&path, all);
    let url = format!("{CONVERSATIONS}{CHAT}");
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(1)));
    let sent_when_said = Mutex::new(Vec::new());
    let more = send_and_tell(&me().unwrap(), &|line| {
        sent_when_said
            .lock()
            .unwrap()
            .push((service.writes().len(), line));
    })
    .await;
    assert!(!more);
    let said = sent_when_said.into_inner().unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].0, 0, "told before the hold is over");
    assert!(
        said[0]
            .1
            .contains("your edit (Team A), a pin (Team A), a rename (Team A)")
            && said[0].1.ends_with("Your edit is back in its edit box."),
        "{said:?}"
    );
    assert_eq!(service.writes(), [format!("{id} +fire")], "only that");
    let requests = service.server.requests_to(CHAT_SERVICE);
    // (And its emoticon into Recent, your own list.)
    let others = requests
        .iter()
        .filter(|r| r.method != "GET" && !r.url.contains("/messages/"));
    assert!(
        others
            .clone()
            .all(|r| r.path().ends_with("/users/ME/properties")),
        "{:?}",
        others.map(|r| r.url.clone()).collect::<Vec<_>>()
    );
    crate::edit_drafts::drop_draft(CHAT, id);
    open_gate().await;
    done_with(&path);
}

// Once a kept reaction went, its emoticon goes into Recent as a pressed
// one's does; a removed one's doesn't.
#[tokio::test]
async fn a_kept_reactions_emoticon_goes_into_recent() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012058";
    let service = Service::start(&[id]);
    let recent = RecentAtService::on(&service.server);
    for (key, on, then) in [
        ("fire", true, vec!["fire", "like"]),
        ("fire", false, vec!["fire", "like"]),
    ] {
        quit_with(
            &path,
            vec![kept(Kind::Reaction).on_message(id).reaction(key, on)],
        );
        assert_eq!(round().await, (vec![], false));
        assert_eq!(recent.list(), then, "{on}");
    }
    assert_eq!(service.writes().len(), 2);
    done_with(&path);
}

// The one reaction write at a time holds for a kept one too.
#[tokio::test]
async fn a_kept_reaction_waits_for_the_reaction_on_its_way() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012059";
    let service = Service::start(&[id]);
    quit_with(
        &path,
        vec![kept(Kind::Reaction).on_message(id).reaction("fire", true)],
    );
    let under_way = REACTIONS.lock().await;
    let look = async {
        // (Read and judged: its request is next.)
        while !on_disk(&path).first().is_some_and(|w| w.sent) {
            tokio::task::yield_now().await;
        }
        // (Time enough for it to come in: five requests of others.)
        for _ in 0..5 {
            service.read(id).await;
        }
        assert!(service.writes().is_empty(), "beside the one under way");
        drop(under_way);
    };
    let (r, ()) = tokio::join!(round(), look);
    assert_eq!(r, (vec![], false));
    assert_eq!(service.writes(), [format!("{id} +fire")]);
    done_with(&path);
}

// A quick reaction from a notification takes its turn with the window's: it
// waits for the one on its way, and holds the next one up while it goes
// (TASK-1394).
#[tokio::test]
async fn a_banners_reaction_takes_its_turn_with_the_windows() {
    static HELD: AtomicBool = AtomicBool::new(false);
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let ids = ["1797000012062", "1797000012063"];
    let service = Service::start(&ids);
    reset_for_test(Some(path.clone()));
    let react = |id| {
        let w = kept(Kind::Reaction).on_message(id).reaction("fire", true);
        banner_reaction(press(Some(w)), CHAT, id, "fire")
    };
    let under_way = REACTIONS.lock().await;
    let look = async {
        // (Time enough for it to come in: five requests of others.)
        for _ in 0..5 {
            service.read(ids[0]).await;
        }
        assert!(service.writes().is_empty(), "beside the one under way");
        drop(under_way);
    };
    let (r, ()) = tokio::join!(react(ids[0]), look);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(service.writes(), [format!("{} +fire", ids[0])]);
    // The other way round: looked at as its request comes in.
    service.change(|k| {
        k.meanwhile = Some(|| HELD.store(REACTIONS.try_lock().is_err(), Ordering::SeqCst));
    });
    let r = react(ids[1]).await;
    assert!(r.is_ok(), "{r:?}");
    assert!(
        HELD.load(Ordering::SeqCst),
        "the window's could go beside it"
    );
    // The notification's button takes this way.
    let chat = include_str!("backend_chat.rs");
    let f = item(chat, "    pub fn banner_react(", "\n    }\n");
    assert!(f.contains("user_actions::banner_reaction(waiting,"), "{f}");
    done_with(&path);
}

// One worker at a time: a refresh while it runs starts no second, it makes
// the first look again at once.
#[tokio::test]
async fn a_refresh_makes_the_worker_look_again() {
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let path = temp_path();
    let id = "1797000012060";
    let service = Service::start(&[id]);
    let before = service.read(id).await;
    quit_with(&path, vec![pressed_on(Kind::Delete, id, &before)]);
    let account = me().unwrap();
    service.change(|k| k.no_read.push_back(Reply::status(503)));
    assert!(start(&account));
    let run = run_left(account.clone(), |l| panic!("said {l}"));
    let refresh = async {
        while !service.kept.lock().unwrap().no_read.is_empty() {
            tokio::task::yield_now().await;
        }
        assert!(!start(&account), "a second worker");
    };
    // (Its own next look is a minute away.)
    let both = async { tokio::join!(run, refresh) };
    let r = tokio::time::timeout(std::time::Duration::from_secs(30), both).await;
    assert!(r.is_ok(), "it didn't look again");
    assert_eq!(service.writes(), [format!("{id} delete")]);
    assert!(start(&account), "it has ended");
    done_with(&path);
}

// The rows of a chat with an edit, a delete or an undelete still waiting say
// "Retrying..." again; a reaction's says nothing, nor another chat's.
#[test]
fn a_kept_edits_row_says_it_waits() {
    let _one = TEST_LOCK.blocking_lock();
    let server = MockServer::start();
    server.sign_in();
    let path = temp_path();
    let m = shown("<p>the old words</p>", 1_000);
    quit_with(
        &path,
        vec![
            edit_of("1", &m, "<p>new</p>"),
            pressed_on(Kind::Delete, "2", &m),
            kept(Kind::Reaction).on_message("3").reaction("fire", true),
            kept(Kind::Pin).on_message("4"),
        ],
    );
    let timeline = || {
        ["1", "2", "3", "4", "5"].map(|id| MessageView {
            id: id.into(),
            ..Default::default()
        })
    };
    let says = |chat: &str| {
        crate::backend::with_kept_actions(chat, timeline().to_vec())
            .into_iter()
            .filter(|m| m.send_state == "retrying" && m.send_note.starts_with("Retrying..."))
            .map(|m| m.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(says(CHAT), ["1", "2"]);
    assert!(says("19:b@thread.v2").is_empty());
    done_with(&path);
}

/// A scheduled message's cancel, kept by `account`.
fn cancel(id: &str, account: &str) -> Pending {
    Pending {
        id: id.into(),
        conversation: CHAT.into(),
        send_at_ms: 4_102_444_800_000,
        account: account.into(),
        row: serde_json::json!({ "id": id }),
        edit: None,
    }
}

// The cancels and the actions are in one file. An earlier version's file of
// cancels is taken over once, what it holds that can't be read kept as it
// is, and only goes when this one's is written; found again after that, it
// brings nothing back twice.
#[test]
fn an_earlier_versions_cancels_are_taken_over_once() {
    let _one = TEST_LOCK.blocking_lock();
    let path = temp_path();
    let old = path.with_file_name("scheduled-cancels.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut newer = serde_json::to_value(cancel("2", "8:orgid:me")).unwrap();
    newer["send_at_ms"] = "tomorrow".into();
    let list = serde_json::json!([cancel("1", "8:orgid:me"), newer]);
    std::fs::write(&old, list.to_string()).unwrap();
    let actions = serde_json::json!([edit("8:orgid:me")]);
    std::fs::write(&path, actions.to_string()).unwrap();
    let raw = || -> Vec<serde_json::Value> {
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap()
    };
    reset_for_test(Some(path.clone()));
    assert_eq!(cancels(), [cancel("1", "8:orgid:me")]);
    assert!(old.exists() && raw().len() == 1, "nothing written at open");
    assert!(any_left());
    flush();
    assert!(!old.exists(), "taken over");
    assert_eq!(raw().len(), 3, "{:?}", raw());
    assert!(
        raw()
            .iter()
            .any(|v| v["cancel"]["send_at_ms"] == "tomorrow")
    );
    // (The run ended between the two: both files are there.)
    std::fs::write(&old, list.to_string()).unwrap();
    for _ in 0..2 {
        reset_for_test(Some(path.clone()));
        assert_eq!(cancels().len(), 1, "once");
        flush();
        assert_eq!(raw().len(), 3, "{:?}", raw());
        assert!(!old.exists());
    }
    // Another profile's own file.
    let named = path.with_file_name("user-actions-two.json");
    assert_eq!(
        cancels_file(&named),
        Some(path.with_file_name("scheduled-cancels-two.json"))
    );
    // A sign-out before the first write: both go.
    std::fs::write(&old, list.to_string()).unwrap();
    reset_for_test(Some(path.clone()));
    forget();
    assert!(!old.exists() && !path.exists());
    assert!(cancels().is_empty());
    done_with(&path);
}

// A cancel goes through the same runner: on disk before its request, out of
// the store once answered; kept when its account is no longer signed in, and
// never sent with another's.
#[tokio::test]
async fn a_cancel_is_kept_until_it_is_answered() {
    let _one = TEST_LOCK.lock().await;
    let service = Service::start(&[]);
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let me = me().unwrap();
    let kept = || {
        std::fs::read_to_string(&path)
            .map(|t| t.matches("\"cancel_scheduled\"").count())
            .unwrap_or_default()
    };
    keep_cancel(cancel("1", &me));
    assert_eq!(kept(), 0, "no synced write at the press");
    let r = run_cancel(&me, "1", |_| async {
        assert_eq!(kept(), 1, "on disk before it goes");
        anyhow::Ok(())
    })
    .await;
    assert!(r.is_ok() && cancels().is_empty() && !path.exists());
    keep_cancel(cancel("1", &me));
    let r = run_cancel(&me, "1", |_| async {
        service.refused();
        anyhow::Result::<()>::Err(anyhow::anyhow!("401 Unauthorized"))
    })
    .await;
    assert!(r.is_err_and(|e| user_action::stopped(&e)));
    assert_eq!((cancels().len(), kept()), (1, 1), "left for its account");
    service.another_account();
    let sent = AtomicBool::new(false);
    let r = run_cancel(&me, "1", |_| async {
        sent.store(true, Ordering::SeqCst);
        anyhow::Ok(())
    })
    .await;
    assert!(r.is_err_and(|e| user_action::stopped(&e)));
    assert!(!sent.into_inner(), "sent with another account's sign-in");
    assert_eq!(kept(), 1);
    done_with(&path);
}
