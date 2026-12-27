// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;
use teams_cli::api::messages::Reaction;

fn temp_path() -> PathBuf {
    std::env::temp_dir()
        .join(format!(
            "ost-user-actions-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ))
        .join("user-actions.json")
}

fn edit(account: &str) -> Waiting {
    Waiting::new(Kind::Edit, "19:a@thread.v2", "Team A", account).on_message("1797000000001")
}

fn on_disk(path: &std::path::Path) -> Vec<Waiting> {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Run `test` with the store and the kept edit drafts to itself: another
/// test's sign-out empties them all.
fn with_drafts(test: impl std::future::Future<Output = ()>) {
    let _one = TEST_LOCK.blocking_lock();
    let _drafts = crate::edit_drafts::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test);
}

/// What a start of `account` takes: its left ones, read (no reads here)
/// and told at once, in this sign-in.
fn take_left(account: &str) -> Vec<Waiting> {
    let session = teams_cli::auth::session();
    let left = to_tell(account, session).unwrap_or_default();
    if !left.is_empty() {
        told(left.iter().cloned().map(|w| (w, None)).collect(), session);
    }
    left
}

// An action waiting is on disk (owner-only) with its account until it
// ends; what a run left is taken once by its own account's start, never
// by another's (TASK-1179).
#[test]
fn a_waiting_action_is_kept_until_it_ends_and_its_own_account_takes_it() {
    let _one = TEST_LOCK.blocking_lock();
    let path = temp_path();
    reset_for_test(Some(path.clone()));

    // Pressed: in memory at once, on disk once its worker keeps it there.
    let t = begin(edit("8:orgid:me"));
    assert!(!path.exists(), "no synced write at the press");
    assert_eq!(waiting().len(), 1);
    persist(t);
    let kept = on_disk(&path);
    assert_eq!(kept.len(), 1);
    assert_eq!(
        (
            kept[0].kind,
            kept[0].account.as_str(),
            kept[0].message.as_str()
        ),
        (Kind::Edit, "8:orgid:me", "1797000000001")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    // Its request goes out: marked, on disk too.
    assert!(!on_disk(&path)[0].sent);
    mark_sent(t);
    assert!(on_disk(&path)[0].sent);

    // It went: nothing kept, the file gone.
    assert_eq!(end(t).map(|w| w.kind), Some(Kind::Edit));
    assert!(!path.exists());
    assert_eq!(end(t), None, "once");

    // A run ends while two wait (one per account): the next start of
    // each account takes its own, once; another account never sees it.
    begin(edit("8:orgid:me"));
    persist(begin(edit("8:orgid:other")));
    reset_for_test(Some(path.clone()));
    assert!(waiting().is_empty());
    let mine = take_left("8:orgid:ME");
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].account, "8:orgid:me");
    assert!(take_left("8:orgid:me").is_empty(), "once");
    assert_eq!(on_disk(&path).len(), 1, "the other account's stays");
    assert_eq!(take_left("8:orgid:other").len(), 1);
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// A refused sign-in of the same account forgets nothing: the file stays,
// and the same account back takes it once (TASK-1179, coordinator).
#[test]
fn the_same_account_back_after_a_refusal_takes_it_once() {
    let _one = TEST_LOCK.blocking_lock();
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    persist(begin(edit("8:orgid:me")));
    // (The refusal restarts OST into the sign-in page: a new process.)
    reset_for_test(Some(path.clone()));
    assert!(path.exists());
    assert!(take_left("8:orgid:other").is_empty());
    assert_eq!(take_left("8:orgid:me").len(), 1);
    assert!(take_left("8:orgid:me").is_empty());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// A sign-out forgets it all, the file too, and says what it ended; a
// worker still on its way can't write the file again (TASK-1179).
#[test]
fn a_sign_out_forgets_it_and_a_late_worker_cant_write_it_again() {
    let _one = TEST_LOCK.blocking_lock();
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let t = begin(edit("8:orgid:me"));
    let gone = forget();
    assert_eq!(gone.len(), 1);
    assert!(!path.exists());
    // The worker comes back after the sign-out: its handle is from before.
    mark_sent(t);
    assert!(!path.exists(), "mark_sent wrote it again");
    assert_eq!(end(t), None);
    assert!(!path.exists(), "end wrote it again");
    assert!(waiting().is_empty());
    // Another account's sign-in says it at the next start: how many, in
    // plain words; never whose, nor their chats or words (whoever starts
    // OST next may be someone else).
    assert_eq!(ended(&gone), Some(1));
    let line = ended_line(1);
    assert_eq!(
        line,
        "A change that was waiting wasn't saved: another account signed in."
    );
    assert_eq!(
        ended_line(3),
        "3 changes that were waiting weren't saved: another account signed in."
    );
    assert_eq!(ended(&[]), None);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// The next start claims no more than it knows: never sent, not saved;
// sent, judged by the message as read now; no read, may not have been
// (TASK-1179, coordinator).
#[test]
fn a_left_action_is_judged_by_its_message_when_it_was_sent() {
    let mut w = edit("8:orgid:me");
    assert_eq!(settled(&w, None), Settled::NotSaved, "never sent");
    assert!(!readable(&w));
    w.sent = true;
    assert!(readable(&w));
    assert_eq!(settled(&w, None), Settled::Unknown);
    // (An edit's own judging: an_edit_is_judged_by_the_services_clock.)
    let m = shown("<p>the new words</p>", 4_000);
    assert_eq!(
        settled(&w, Some(&m)),
        Settled::Unknown,
        "its message wasn't at hand: nothing to tell it by"
    );

    let mut d =
        Waiting::new(Kind::Delete, "19:a@thread.v2", "Team A", "8:orgid:me").on_message("1");
    d.sent = true;
    let mut m = MessageView::default();
    assert_eq!(settled(&d, Some(&m)), Settled::NotSaved);
    m.deleted = true;
    assert_eq!(settled(&d, Some(&m)), Settled::Saved);

    let mut r = Waiting::new(Kind::Reaction, "19:a@thread.v2", "Team A", "8:orgid:me")
        .on_message("1")
        .reaction("like", true);
    r.sent = true;
    let mut m = MessageView::default();
    assert_eq!(settled(&r, Some(&m)), Settled::NotSaved);
    m.reactions.push(Reaction {
        key: "like".into(),
        mine: true,
        my_key: "like".into(),
        ..Default::default()
    });
    assert_eq!(settled(&r, Some(&m)), Settled::Saved);
    r.on = false;
    assert_eq!(settled(&r, Some(&m)), Settled::NotSaved, "still there");
    // The same emoticon in another skin tone is an earlier press's: this
    // one isn't there.
    r.on = true;
    m.reactions[0].my_key = "like-tone3".into();
    assert_eq!(settled(&r, Some(&m)), Settled::NotSaved, "another tone");
    r.key = "like-tone3".into();
    assert_eq!(settled(&r, Some(&m)), Settled::Saved, "its own tone");

    // A kind with no read: may not have been, once sent.
    let mut p = Waiting::new(Kind::Pin, "19:a@thread.v2", "Team A", "8:orgid:me").on_message("1");
    assert_eq!(settled(&p, None), Settled::NotSaved);
    p.sent = true;
    assert!(!readable(&p));
    assert_eq!(settled(&p, Some(&MessageView::default())), Settled::Unknown);

    // The line says which is which.
    let line = note_line(&[d.clone()], &[p.clone()]);
    assert!(
        line.starts_with("These changes weren't saved: a delete (Team A)"),
        "{line}"
    );
    assert!(
        line.contains("These changes may not have been saved: a pin (Team A)"),
        "{line}"
    );
    assert_eq!(note_line(&[], &[]), "");
}

/// A message as a read gives it: its `html`, last edited at `edit_time`
/// (0: never).
fn shown(html: &str, edit_time: i64) -> MessageView {
    MessageView {
        edited: edit_time > 0,
        edit_time,
        html: html.into(),
        ..Default::default()
    }
}

/// An edit to `html` pressed while the message's edit time was `was`.
fn edit_to(html: &str, was: i64) -> Waiting {
    Waiting {
        back: Some(box_held()),
        edit_time_was: Some(was),
        print: Some(shown_print(&shown(html, 0))),
        ..edit("8:orgid:me")
    }
}

/// The signed-in test account's waiting `kind` in chat "19:a@thread.v2".
fn kept(kind: Kind) -> Waiting {
    let account = me().expect("signed in");
    Waiting::new(kind, "19:a@thread.v2", "Team A", &account).on_message("1798000011790")
}

const CONVERSATIONS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/";
/// The chat service's own paths: your conversations, and a chat's
/// properties under /v1/threads (Rename).
const CHAT_SERVICE: &str = "https://amer.ng.msg.teams.microsoft.com/v1/";

/// The requests that changed something (a GET only reads).
fn writes(server: &teams_cli::test_support::MockServer) -> usize {
    server
        .requests_to(CHAT_SERVICE)
        .iter()
        .filter(|r| r.method != "GET")
        .count()
}

/// The chat service's hold a test left, waited out and opened for the
/// next.
async fn open_gate() {
    use teams_cli::api::client::chat_gate;
    let url = format!("{CONVERSATIONS}19:a@thread.v2");
    tokio::time::sleep(chat_gate::remaining(&url)).await;
    chat_gate::note(&url, 200, None);
}

/// A post's edit in the other channels it's in goes to the teams service.
const CSA: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/";
/// The message the actions below are made on.
const ID: &str = "1798000011790";

type Act = fn(
    teams_cli::api::client::TeamsClient,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<()>>>>;

/// Something a person does: the call its press makes, and what that sends
/// to the service once each, in order (CHAT and ID: the chat and the
/// message).
struct Made {
    kind: Kind,
    what: &'static str,
    act: Act,
    sends: &'static [&'static str],
}

/// Every kind of action, each of the ways it's called.
fn every_action() -> Vec<Made> {
    use teams_cli::api::messages as m;
    use teams_cli::api::msgactions::{self as a, HorizonChange, RequestAnswer, SharedHistory};
    use teams_cli::api::url_preview::{UrlPreview, remove_from_message};
    macro_rules! made {
        ($kind:ident, $what:literal, |$c:ident| $call:expr, $sends:expr) => {
            Made {
                kind: Kind::$kind,
                what: $what,
                act: |$c| Box::pin(async move { $call.await.map(|_| ()) }),
                sends: &$sends,
            }
        };
    }
    vec![
        made!(
            Edit,
            "a plain edit",
            |c| m::edit_message(&c, CHAT, ID, "the new words"),
            ["PUT users/ME/conversations/CHAT/messages/ID"]
        ),
        made!(
            Edit,
            "an edit from the box",
            |c| m::edit_message_html(&c, CHAT, ID, "<p>the new words</p>", None, Some(&[])),
            ["PUT users/ME/conversations/CHAT/messages/ID"]
        ),
        made!(
            Edit,
            "an edit with extras",
            |c| m::edit_message_with(
                &c,
                CHAT,
                ID,
                "<p>the new words</p>",
                None,
                Some(&[]),
                &EditExtras {
                    importance: Some("high".into()),
                    ..Default::default()
                }
            ),
            ["PUT users/ME/conversations/CHAT/messages/ID"]
        ),
        made!(
            Edit,
            "a post's edit, in another channel too",
            |c| m::edit_message_with(
                &c,
                CHAT,
                ID,
                "<p>the new words</p>",
                None,
                Some(&[]),
                &EditExtras {
                    cross_channels: Some(vec!["19:b@thread.tacv2".into()]),
                    team_id: "TEAM".into(),
                    ..Default::default()
                }
            ),
            ["POST teams/TEAM/channels/CHAT/posts/ID/crosspost"]
        ),
        made!(
            Delete,
            "a delete",
            |c| m::delete_message(&c, CHAT, ID),
            ["DELETE users/ME/conversations/CHAT/messages/ID?behavior=softDelete"]
        ),
        made!(
            Undelete,
            "an undone delete",
            |c| m::undelete_message(&c, CHAT, ID),
            ["DELETE users/ME/conversations/CHAT/messages/ID/properties?name=deletetime"]
        ),
        made!(
            Reaction,
            "a reaction",
            |c| m::set_reaction(&c, CHAT, ID, "like", true),
            ["PUT users/ME/conversations/CHAT/messages/ID/properties?name=emotions"]
        ),
        made!(
            Reaction,
            "a reaction taken back",
            |c| m::set_reaction(&c, CHAT, ID, "like", false),
            ["DELETE users/ME/conversations/CHAT/messages/ID/properties?name=emotions"]
        ),
        made!(
            Pin,
            "a pin",
            |c| a::set_pinned(&c, CHAT, ID, true),
            ["PUT threads/CHAT/properties?name=pinnedItems"]
        ),
        made!(
            Unpin,
            "an unpin",
            |c| a::set_pinned(&c, CHAT, ID, false),
            ["PUT threads/CHAT/properties?name=pinnedItems"]
        ),
        made!(
            MarkUnread,
            "a message marked unread",
            |c| a::mark_unread(&c, CHAT, 1_000, "7", 2_000),
            ["PUT users/ME/conversations/CHAT/properties?name=consumptionHorizonBookmark"]
        ),
        made!(
            MarkUnread,
            "a thread marked unread",
            |c| a::set_thread_horizon(&c, CHAT, ID, HorizonChange::UnreadFrom(1_000)),
            ["PUT users/ME/conversations/CHAT/rcmetadata/ID"]
        ),
        made!(
            MarkRead,
            "a thread marked read",
            |c| a::set_thread_horizon(&c, CHAT, ID, HorizonChange::ReadTo(1_000)),
            ["PUT users/ME/conversations/CHAT/rcmetadata/ID"]
        ),
        made!(
            RemovePreview,
            "a link's preview removed",
            |c| remove_from_message(&c, CHAT, ID, &UrlPreview::default()),
            ["PUT users/ME/conversations/CHAT/messages/ID/properties?name=links"]
        ),
        made!(
            Save,
            "a message saved",
            |c| a::set_saved(&c, CHAT, "", ID, true),
            ["PUT users/ME/conversations/CHAT/rcmetadata/ID"]
        ),
        made!(
            Follow,
            "a thread followed",
            |c| a::set_following(&c, CHAT, ID, true),
            [
                "PUT users/ME/conversations/CHAT/rcmetadata/ID",
                "PUT users/ME/conversations/CHAT/messages/ID/properties?name=emotions",
            ]
        ),
        made!(
            Rename,
            "a chat's name",
            |c| a::set_chat_topic(&c, CHAT, "Plans"),
            ["PUT threads/CHAT/properties?name=topic"]
        ),
        made!(
            Mute,
            "a chat muted",
            |c| a::set_chat_muted(&c, CHAT, true),
            ["PUT users/ME/conversations/CHAT/properties?name=alerts"]
        ),
        made!(
            Hide,
            "a chat hidden",
            |c| a::set_chat_hidden(&c, CHAT, true, 2_000),
            [
                "PUT users/ME/conversations/CHAT/properties?name=unpinnedTime",
                "PUT users/ME/conversations/CHAT/properties?name=historyHiddenTime",
            ]
        ),
        made!(
            Leave,
            "a chat left",
            |c| a::leave_chat(&c, CHAT, "8:orgid:me"),
            ["DELETE threads/CHAT/members/8%3Aorgid%3Ame"]
        ),
        made!(
            ClearHistory,
            "a chat's history removed",
            |c| a::clear_chat_history(&c, CHAT, 2_000),
            ["PUT users/ME/conversations/CHAT/properties?name=clearHistoryTime"]
        ),
        made!(
            AddMembers,
            "people added",
            |c| a::add_chat_members(
                &c,
                CHAT,
                &["8:orgid:ann".to_string()],
                SharedHistory::None,
                2_000
            ),
            ["PUT threads/CHAT/members"]
        ),
        made!(
            RemoveMember,
            "somebody removed",
            |c| a::remove_chat_member(&c, CHAT, "8:orgid:ann"),
            ["DELETE threads/CHAT/members/8%3Aorgid%3Aann"]
        ),
        made!(
            Forward,
            "a message forwarded",
            |c| a::forward(&c, CHAT, &[ID.to_string()], "19:b@thread.v2", ""),
            ["POST users/ME/conversations/CHAT/messages/forward"]
        ),
        // (A personal account's: a work account's goes to the middle tier,
        // which has no hold.)
        made!(
            AnswerRequest,
            "a group's request accepted",
            |c| a::answer_chat_request(&c, CHAT, "8:live:.cid.ann", RequestAnswer::Accept),
            ["PUT threads/CHAT/members/8:live:.cid.me"]
        ),
    ]
}

/// The wait a 429 asks for below: longer than Teams' own before a first
/// retry (1 s), so that it shows which was kept.
const ASKED: std::time::Duration = std::time::Duration::from_secs(3);

/// A 429 that asks for it.
fn throttled() -> teams_cli::test_support::Reply {
    teams_cli::test_support::Reply::status(429).header("Retry-After", "3")
}

/// A hold's wait, which takes no real time: tokio's clock (the wait's and
/// the gate's) runs ahead by itself from when it starts to the next try.
#[derive(Default)]
struct Hold(Mutex<Option<tokio::time::Instant>>);

impl Hold {
    fn starts(&self) {
        *self.0.lock().unwrap() = Some(tokio::time::Instant::now());
        tokio::time::pause();
    }

    /// How long it was (None: no wait before this try).
    fn ends(&self) -> Option<std::time::Duration> {
        let since = self.0.lock().unwrap().take()?;
        let waited = since.elapsed();
        tokio::time::resume();
        Some(waited)
    }
}

/// The test account of an action: a personal one for a request's answer.
fn account_for(kind: Kind) -> teams_cli::config::Config {
    use teams_cli::identity::{AccountIdentity, AccountKind};
    let mut c = teams_cli::test_support::signed_in_config();
    if kind == Kind::AnswerRequest {
        c.set_identity(AccountIdentity {
            kind: AccountKind::Personal,
            mri: "8:live:.cid.me".into(),
            object_id: "00000000-0000-0000-0000-000000000abc".into(),
            tenant_id: None,
            display_name: Some("Pat".into()),
            upn: Some("pat@example.test".into()),
        });
        c.tenant_id = None;
    }
    c
}

/// What changed something at the services (a GET only reads), as
/// [`Made::sends`] has it.
fn sent(server: &teams_cli::test_support::MockServer) -> Vec<String> {
    let requests = server.requests();
    let to = |r: &teams_cli::test_support::Request| {
        let path = [CHAT_SERVICE, CSA]
            .iter()
            .find_map(|s| r.url.strip_prefix(s))?;
        let path = path
            .replace("19%3Aa%40thread.v2", "CHAT")
            .replace(CHAT, "CHAT");
        Some(format!("{} {}", r.method, path.replace(ID, "ID")))
    };
    requests
        .iter()
        .filter(|r| r.method != "GET")
        .filter_map(to)
        .collect()
}

/// What an action sends, from what it sends once each.
type Sends = fn(&[&'static str]) -> Vec<&'static str>;

/// Every action, made once through the waiting run against a service that
/// gives `answer`. `expect`: what it sends, from what it sends once each
/// (None: not looked at, a dropped connection's can be asked again by the
/// HTTP client itself); the tries are counted either way.
async fn each_kind(
    answer: impl Fn() -> Vec<teams_cli::test_support::Reply>,
    expect_ok: bool,
    expect_tries: usize,
    expect: Option<Sends>,
) {
    use teams_cli::test_support::MockServer;
    for made in every_action() {
        let (kind, act) = (made.kind, made.act);
        let what = format!("{kind:?}, {}", made.what);
        let server = MockServer::start();
        server.sign_in_with(account_for(kind));
        server.mint_tokens();
        for method in ["PUT", "POST", "DELETE", "PATCH"] {
            server.sequence(method, CHAT_SERVICE, answer());
            server.sequence(method, CSA, answer());
        }
        // (An edit reads its message first, a pin the chat's pinned list:
        // GET /v1/threads/<id>.)
        server.json(
            "GET",
            CHAT_SERVICE,
            200,
            serde_json::json!({
                "id": ID,
                "conversationid": CHAT,
                "messagetype": "RichText/Html",
                "content": "<p>the old words</p>",
                "properties": {},
            }),
        );
        let path = temp_path();
        reset_for_test(Some(path.clone()));
        let tries = std::sync::atomic::AtomicUsize::new(0);
        let waits = std::sync::atomic::AtomicUsize::new(0);
        let hold = Hold::default();
        let r = run_telling(
            press(Some(kept(kind))),
            || {
                waits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                hold.starts();
            },
            |c| {
                tries.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if let Some(waited) = hold.ends() {
                    assert!(waited >= ASKED, "{what}: again after {waited:?}");
                }
                act(c)
            },
        )
        .await;
        assert_eq!(r.is_ok(), expect_ok, "{what}: {r:?}");
        assert_eq!(tries.into_inner(), expect_tries, "{what}: {r:?}");
        // (Told it waits once per hold: Teams' Retrying on an edit or a
        // delete.)
        assert_eq!(waits.into_inner(), expect_tries - 1, "{what}: waits told");
        if let Some(expect) = expect {
            assert_eq!(sent(&server), expect(made.sends), "{what}: {r:?}");
        }
        assert!(waiting().is_empty() && !path.exists(), "{what}: still kept");
        open_gate().await;
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}

// Each kind of action has its own run below (criterion 4 of TASK-1179): a
// new one can't be left out.
#[test]
fn every_kind_of_action_is_tried() {
    let kinds = item(
        include_str!("user_actions.rs"),
        "pub(crate) enum Kind {",
        "\n}\n",
    );
    let named: std::collections::BTreeSet<&str> = kinds
        .lines()
        .skip(1)
        .filter_map(|l| l.trim().strip_suffix(','))
        .collect();
    let tried: Vec<String> = every_action()
        .iter()
        .map(|m| format!("{:?}", m.kind))
        .collect();
    let tried: std::collections::BTreeSet<&str> = tried.iter().map(String::as_str).collect();
    assert_eq!(named.len(), 20, "{named:?}");
    assert_eq!(tried, named);
}

// A person's action through the service's 429 goes again after the wait it
// asks for, and goes through: the refused request once more, and each of
// its requests taken once; kept meanwhile, forgotten once it has. A post's
// edit in other channels too: its error had left out the wait asked for
// (TASK-1179).
#[tokio::test]
async fn each_kind_waits_out_a_429_and_goes_through() {
    use teams_cli::test_support::Reply;
    let _one = TEST_LOCK.lock().await;
    each_kind(
        || vec![throttled(), Reply::status(200)],
        true,
        2,
        Some(|sends| [&sends[..1], sends].concat()),
    )
    .await;
}

// A message forwarded to people picked by name waits out a hold too: the
// chat they share is found although its members couldn't be read at first,
// and no second group is made with them; where there is none, one group is
// made, however many tries the forward takes (TASK-1179).
#[tokio::test]
async fn a_forward_to_people_makes_no_second_group() {
    use teams_cli::test_support::{ME_OID, MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let (ann, ben) = (
        "00000000-0000-0000-0000-00000000000a",
        "00000000-0000-0000-0000-00000000000b",
    );
    let targets = [ann, ben].map(|o| serde_json::json!({ "kind": "person", "oid": o }));
    let of = |oids: &[&str]| {
        let ids = oids.iter().map(|o| format!("8:orgid:{o}"));
        let members: Vec<_> = ids.map(|id| serde_json::json!({ "id": id })).collect();
        Reply::json(200, serde_json::json!({ "members": members }))
    };
    let made = || Reply::json(201, serde_json::json!({ "id": "19:new@thread.v2" }));
    // (What each case reads of its one group chat, the answers to making
    // another, where the message goes, and what the service gets. The first
    // hold is a short one: a call waits out its last two seconds and goes,
    // as making a group did after the read it had refused.)
    let forward = "POST users/ME/conversations/CHAT/messages/forward";
    for (what, members, another, to, sends) in [
        (
            "their group, its members held at first",
            vec![
                Reply::status(429).header("Retry-After", "1"),
                of(&[ME_OID, ann, ben]),
            ],
            vec![made()],
            "19:theirs@thread.v2",
            vec![forward, forward],
        ),
        (
            "no group of theirs, the new one held at first",
            vec![of(&[ME_OID, ann])],
            vec![throttled(), made()],
            "19:new@thread.v2",
            vec!["POST threads", "POST threads", forward, forward],
        ),
    ] {
        let server = MockServer::start();
        server.sign_in();
        server.sequence("GET", &format!("{CHAT_SERVICE}threads/"), members);
        server.sequence("POST", &format!("{CHAT_SERVICE}threads"), another);
        let taken = Reply::json(200, serde_json::json!([]));
        server.sequence(
            "POST",
            &format!("{CHAT_SERVICE}users/ME/conversations/"),
            vec![throttled(), taken],
        );
        let path = temp_path();
        reset_for_test(Some(path.clone()));
        let groups = ["19:theirs@thread.v2".to_string()];
        let picked = tokio::sync::OnceCell::new();
        let hold = Hold::default();
        let r = run_telling(
            press(Some(kept(Kind::Forward))),
            || hold.starts(),
            |c| {
                hold.ends();
                let (targets, groups, picked) = (&targets, &groups, &picked);
                async move {
                    let ids = [ID.to_string()];
                    crate::backend::forward_picked(&c, CHAT, &ids, targets, groups, picked, "")
                        .await
                }
            },
        )
        .await;
        assert!(r.is_ok(), "{what}: {r:?}");
        assert_eq!(sent(&server), sends, "{what}");
        for f in server.requests_to(&format!("{CHAT_SERVICE}users/ME/conversations/")) {
            assert_eq!(f.json()["targetThreadIds"][0], to, "{what}");
        }
        open_gate().await;
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}

// A 500 or a dropped connection isn't a hold: one request, the error back,
// nothing kept (TASK-1179).
#[tokio::test]
async fn a_failure_that_isnt_a_hold_is_one_request() {
    use teams_cli::test_support::Reply;
    let _one = TEST_LOCK.lock().await;
    each_kind(
        || vec![Reply::status(500)],
        false,
        1,
        Some(|sends| sends[..1].to_vec()),
    )
    .await;
    each_kind(|| vec![Reply::hang_up()], false, 1, None).await;
}

// While it waits, the action is on disk, marked sent once its first try
// went: a quit then leaves its note for the next start (TASK-1179).
#[tokio::test]
async fn a_waiting_action_is_on_disk_while_it_waits() {
    use teams_cli::api;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    let server = MockServer::start();
    server.sign_in();
    server.sequence(
        "DELETE",
        CONVERSATIONS,
        vec![
            Reply::status(429).header("Retry-After", "2"),
            Reply::status(200),
        ],
    );
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let seen = std::sync::Mutex::new(Vec::new());
    let r = run_as(press(Some(kept(Kind::Delete))), |c| {
        let seen = &seen;
        let path = &path;
        async move {
            seen.lock().unwrap().push(on_disk(path));
            api::messages::delete_message(&c, "19:a@thread.v2", "1798000011790").await
        }
    })
    .await;
    assert!(r.is_ok(), "{r:?}");
    let seen = seen.into_inner().unwrap();
    assert_eq!(seen.len(), 2, "two tries");
    assert!(seen.iter().all(|k| k.len() == 1 && k[0].sent), "{seen:?}");
    assert!(!path.exists());
    open_gate().await;
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// Another account signed in while it waits: the try after the wait sends
// nothing with that account's sign-in, and the stopped wait doesn't end its
// entry, so the switch's forget counts it into the notice; then the file
// goes (TASK-1179).
#[tokio::test]
async fn another_accounts_sign_in_stops_it_and_the_switch_counts_it() {
    use teams_cli::api;
    use teams_cli::api::client::{chat_gate, user_action};
    use teams_cli::identity::AccountIdentity;
    use teams_cli::test_support::{MockServer, Reply, TENANT, signed_in_config};
    let _one = TEST_LOCK.lock().await;
    let server = MockServer::start();
    server.sign_in();
    server.on("DELETE", CONVERSATIONS, |_| Reply::status(200));
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let w = kept(Kind::Delete);
    let url = format!("{CONVERSATIONS}19:a@thread.v2");
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(2)));
    let mut b = signed_in_config();
    b.set_identity(AccountIdentity::work(
        "99999999-8888-7777-6666-555555555555",
        Some(TENANT.into()),
        Some("Other User".into()),
        Some("other.user@example.test".into()),
    ));
    let other = server.sign_in_with(b);
    drop(other);
    let r = run_as(press(Some(w)), |c| async move {
        api::messages::delete_message(&c, "19:a@thread.v2", "1798000011790").await
    })
    .await;
    assert!(r.as_ref().err().is_some_and(user_action::stopped), "{r:?}");
    assert_eq!(writes(&server), 0, "nothing sent with the other sign-in");
    assert_eq!(on_disk(&path).len(), 1, "left for the switch to count");
    let gone = forget();
    assert_eq!(ended(&gone), Some(1), "counted into the notice");
    assert!(!path.exists(), "the file goes with the switch");
    open_gate().await;
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// Another account's sign-in is stored than the one the window was loaded
/// for (OST restarts for it): an action pressed here is kept by nobody, and
/// never told the other account as its own (TASK-1205).
#[tokio::test]
async fn an_action_pressed_beside_another_accounts_sign_in_isnt_the_others() {
    use teams_cli::auth::pin;
    use teams_cli::identity::AccountIdentity;
    use teams_cli::test_support::{ME_OID, MockServer, signed_in_config};
    let server = MockServer::start();
    server.sign_in();
    let mine = me().expect("signed in");
    assert!(pin::load_begins(Some(ME_OID), teams_cli::auth::sign_in()));
    assert_eq!(me(), Some(mine), "the window's own");
    let mut b = signed_in_config();
    let other = "99999999-8888-7777-6666-555555555555";
    b.set_identity(AccountIdentity::work(other, None, None, None));
    let _other = server.sign_in_with(b);
    assert_eq!(me(), None, "the other's");
    pin::forget_for_tests();
}

/// `src` from `start` to the end of its item (the next "\n}\n" or, for a
/// method, "\n    }\n").
fn item<'a>(src: &'a str, start: &str, end: &str) -> &'a str {
    let at = src.find(start).unwrap_or_else(|| panic!("no {start}"));
    &src[at..at
        + src[at..]
            .find(end)
            .unwrap_or_else(|| panic!("no end of {start}"))]
}

/// The end of `text`: its last `n` bytes, less a character they'd cut.
fn tail(text: &str, n: usize) -> &str {
    let from = text.len().saturating_sub(n);
    let whole = (from..=text.len()).find(|i| text.is_char_boundary(*i));
    &text[whole.unwrap_or(from)..]
}

// Where the store is wired (TASK-1179): its file is one of the profile's
// state files (gone at sign-out, at teams-cli logout and with a removed
// profile); a sign-out forgets it beside the kept cancels; another
// account's sign-in reads it before its file goes and keeps the notice; a
// start (and a sign-in) of an account says what it left, once.
#[test]
fn the_store_goes_with_the_accounts_state() {
    let backend = include_str!("backend.rs");
    assert!(
        backend.contains("pub(crate) const USER_ACTIONS_STEM: StateFile = StateFile::UserActions;")
    );
    assert!(teams_cli::profile_state::File::UserActions.removed_at_sign_out());
    // (The one list of what goes with an account, for both: TASK-0967.)
    let held = item(backend, "fn forget_what_is_held(", "\n}\n");
    let cancels = held.find("crate::scheduled_cancels::clear();").unwrap();
    let mine = held
        .find("let ended = crate::user_actions::forget();")
        .expect(held);
    assert!(cancels < mine && held.ends_with("    ended"), "{held}");
    let out = item(
        backend,
        "pub(crate) fn forget_signed_out_account_state(",
        "\n}\n",
    );
    assert!(out.contains("forget_what_is_held(outbox());"), "{out}");
    let other = item(
        backend,
        "pub(crate) fn forget_another_accounts_state(",
        "\n}\n",
    );
    let open = other
        .find("crate::user_actions::open(state_file(USER_ACTIONS_STEM));")
        .expect(other);
    assert!(
        open < other.find("forget_another_accounts_files_in(").unwrap(),
        "{other}"
    );
    assert!(
        other.contains("let ended = forget_what_is_held(outbox());")
            && other.contains("keep_ended_actions_notice(&ended);"),
        "{other}"
    );
    // (Taken from the list, never from a second forget after it: that one
    // finds nothing left, and the notice would count none.)
    assert!(!other.contains("user_actions::forget("), "{other}");
    let qobject = include_str!("backend_qobject.rs");
    assert_eq!(
        qobject
            .matches("show_sign_out_notices();\n                        // (This account's changes an earlier run left\n                        // waiting, TASK-1179.)\n                        tell_left_actions();")
            .count(),
        2,
        "both sign-in completions"
    );
    let load = qobject.find("LoadBegins::Restart").unwrap();
    assert!(qobject[load..].find("tell_left_actions();").unwrap() < 600);
}

// Every one of a person's own actions in the chat goes through the waiting
// run, with its kept entry (TASK-1179).
#[test]
fn a_persons_actions_wait_out_a_hold() {
    let chat = include_str!("backend_chat.rs");
    for call in [
        "api::messages::delete_message(&client",
        "api::messages::undelete_message(&client",
        "api::messages::edit_message(&client",
        "api::messages::edit_message_html(",
        "api::messages::edit_message_with(",
        "api::messages::set_reaction(&client",
        "api::msgactions::set_saved(&client, conv",
        "api::msgactions::set_saved(&client, chat_id",
        "api::msgactions::set_following(&client, &chat",
        "api::msgactions::set_thread_horizon(&client",
        "api::msgactions::add_chat_members(&client, chat_id, mris, history, at",
        "api::msgactions::remove_chat_member(&client",
        "api::msgactions::set_chat_muted(&client",
        "api::msgactions::set_chat_topic(&client",
        "api::msgactions::answer_chat_request(&client",
        "api::msgactions::mark_unread(&client, chat_id, arrival, cmid, at",
        "api::msgactions::set_pinned(&client",
        "api::msgactions::set_chat_hidden(&client, id, hidden, at",
        "api::msgactions::clear_chat_history(&client, id, at",
        "api::msgactions::leave_chat(&client",
        "api::url_preview::remove_from_message(&client",
        "forward_picked(&client",
        "api::msgactions::set_saved(&client, thread",
        "api::msgactions::set_following(&client, thread",
    ] {
        let mut seen = 0;
        for (at, _) in chat.match_indices(call) {
            seen += 1;
            let before = tail(&chat[..at], 4000);
            // (The nearest of the three: another action's may stand before it.)
            let run = [
                "crate::user_actions::run",
                "self.message_action",
                "this.message_action",
            ]
            .into_iter()
            .filter_map(|r| before.rfind(r))
            .max();
            let spawn = before.rfind("runtime().spawn(");
            assert!(
                run.is_some_and(|r| spawn.is_none_or(|s| r > s)),
                "{call} isn't in a waiting run:\n{}",
                tail(before, 600)
            );
        }
        assert!(seen > 0, "no {call}");
    }
    // (The four that carry a time: the press's, as its entry keeps it.)
    for (what, kind) in [
        ("add_chat_members", "AddMembers"),
        ("mark_message_unread", "MarkUnread"),
        ("set_chat_hidden", "Hide"),
        ("remove_chat_history", "ClearHistory"),
    ] {
        let f = item(chat, &format!("    pub fn {what}("), "\n    }\n");
        let press = f
            .find(&format!(
                "self.waiting_action(crate::user_actions::Kind::{kind},"
            ))
            .expect(f);
        let at = f.find("let at = waiting.at_ms();").expect(f);
        assert!(
            press < at && at < f.find("runtime().spawn(").expect(f),
            "{f}"
        );
        assert!(!f.contains("now_ms()"), "{f}");
    }
    // A removed history: pressed first of all, and what is kept of the chat
    // goes up to that time; the chat, open again since, is read again.
    let f = item(chat, "    pub fn remove_chat_history(", "\n    }\n");
    assert!(
        f.find("waiting.at_ms()") < f.find(".chat_removed("),
        "the time is the press's: {f}"
    );
    assert!(f.contains("forget_removed_history(&id, at);"), "{f}");
    assert!(
        f.contains("Ok(()) => this.as_mut().reload_where(&id),"),
        "{f}"
    );
}

// A request that carries a time carries its press's at every try, however
// long it waits: a chat hidden, a message marked unread, and people added
// with the past days' history (TASK-1179; Codex on #1155, on a removed
// history: a_message_that_comes_while_a_removal_waits_stays).
#[tokio::test]
async fn every_try_carries_the_time_of_the_press() {
    use teams_cli::api::msgactions;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    for kind in [Kind::Hide, Kind::MarkUnread, Kind::AddMembers] {
        let server = MockServer::start();
        server.sign_in();
        server.sequence(
            "PUT",
            CHAT_SERVICE,
            vec![
                Reply::status(429).header("Retry-After", "1"),
                Reply::status(200),
            ],
        );
        let path = temp_path();
        reset_for_test(Some(path.clone()));
        let pressed = press(Some(kept(kind)));
        let at = pressed.at_ms();
        assert_eq!(waiting()[0].at_ms, at, "{kind:?}: kept with its entry");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        let on_file = std::sync::Mutex::new(Vec::new());
        let r = run_as(pressed, |c| {
            on_file
                .lock()
                .unwrap()
                .extend(on_disk(&path).iter().map(|w| w.at_ms));
            async move {
                match kind {
                    Kind::Hide => msgactions::set_chat_hidden(&c, CHAT, true, at).await,
                    Kind::MarkUnread => msgactions::mark_unread(&c, CHAT, 1_000, "7", at).await,
                    _ => {
                        let days = msgactions::SharedHistory::Days(1);
                        let who = ["8:orgid:ann".to_string()];
                        msgactions::add_chat_members(&c, CHAT, &who, days, at).await
                    }
                }
            }
        })
        .await;
        assert!(r.is_ok(), "{kind:?}: {r:?}");
        assert_eq!(on_file.into_inner().unwrap(), [at, at], "{kind:?}: on disk");
        let times: Vec<String> = server
            .requests_to(CHAT_SERVICE)
            .iter()
            .map(|r| {
                let b = r.json();
                match kind {
                    Kind::Hide => b["unpinnedTime"]
                        .as_i64()
                        .map(|t| t.to_string())
                        .or_else(|| b["historyHiddenTime"].as_str().map(str::to_string)),
                    Kind::MarkUnread => b["consumptionHorizonBookmark"]
                        .as_str()
                        .and_then(|v| v.split(';').nth(1))
                        .map(str::to_string),
                    _ => b["members"][0]["shareHistoryTime"]
                        .as_i64()
                        .map(|t| (t + 86_400_000).to_string()),
                }
                .unwrap_or_else(|| panic!("{kind:?}: no time in {b}"))
            })
            .collect();
        // (A hide is two writes; its first is the one that went twice.)
        assert_eq!(times.len(), if kind == Kind::Hide { 3 } else { 2 });
        assert!(
            times.iter().all(|t| *t == at.to_string()),
            "{kind:?}: {times:?}, pressed {at}"
        );
        open_gate().await;
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}

const CHAT: &str = "19:a@thread.v2";
const MESSAGE: &str = "1797000000001";

/// What an edit's box held, as an edit keeps it for the next start.
fn box_held() -> crate::edit_drafts::EditBack {
    crate::edit_drafts::EditBack {
        html: "the new <b>words</b>".into(),
        media: "[]".into(),
        importance: "high".into(),
        extras: "{\"importance\":\"high\"}".into(),
        ..Default::default()
    }
}

// An edit left waiting (OST quit during a hold) comes back at the next
// start as its message's edit draft, from the file alone, and the note
// says it's back in its box; saved after all, nothing comes back. Read in
// a sign-in that has ended since: nothing kept, nothing said, and it's
// left for its account's next start (TASK-1179, coordinator).
#[test]
fn an_edit_left_waiting_comes_back_as_its_draft() {
    let _one = TEST_LOCK.blocking_lock();
    let _drafts = crate::edit_drafts::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    mark_sent(begin(edit_to("<p>the new words</p>", 1_000)));
    // (The process ends here: the next one has the file alone.)
    reset_for_test(Some(path.clone()));
    crate::edit_drafts::drop_draft(CHAT, MESSAGE);
    let session = teams_cli::auth::session();
    let left = to_tell("8:orgid:me", session).expect("left");
    assert_eq!(left.len(), 1);
    // Its edit time unchanged at the service: not saved.
    let m = shown("<p>the old words</p>", 1_000);
    // Read in a sign-in that has ended since: nothing at all.
    let line = told(
        vec![(left[0].clone(), Some(m.clone()))],
        session.wrapping_add(1),
    );
    assert_eq!(line, "", "nothing said in another sign-in");
    assert_eq!(crate::edit_drafts::draft(CHAT, MESSAGE), None);
    assert_eq!(on_disk(&path), left, "left for its account's next start");
    // That next start, in its own sign-in: back, said, and gone.
    reset_for_test(Some(path.clone()));
    let left = to_tell("8:orgid:me", session).expect("still left");
    let line = told(vec![(left[0].clone(), Some(m.clone()))], session);
    assert_eq!(
        crate::edit_drafts::draft(CHAT, MESSAGE),
        Some(box_held()),
        "the edit's text came back as its draft"
    );
    assert!(
        line.starts_with("These changes weren't saved: your edit (Team A)"),
        "{line}"
    );
    assert!(
        line.ends_with("Your edit is back in its edit box."),
        "{line}"
    );
    assert!(!path.exists(), "told: gone from the file");
    assert_eq!(to_tell("8:orgid:me", session), None, "once");
    // Saved after all: nothing comes back, nothing said.
    crate::edit_drafts::drop_draft(CHAT, MESSAGE);
    let m = shown("<p>the new words</p>", 2_000);
    assert_eq!(told(vec![(left[0].clone(), Some(m))], session), "");
    assert_eq!(crate::edit_drafts::draft(CHAT, MESSAGE), None);
    // Edited since to another text: can't tell; back too.
    let m = shown("<p>other words</p>", 2_000);
    let line = told(vec![(left[0].clone(), Some(m))], session);
    assert!(
        line.contains("may not have been saved: your edit (Team A)"),
        "{line}"
    );
    assert_eq!(crate::edit_drafts::draft(CHAT, MESSAGE), Some(box_held()));
    crate::edit_drafts::drop_draft(CHAT, MESSAGE);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// What an earlier run left stays on disk while its messages are read: a
// run that ends between the reading and the telling loses nothing, and
// the next start finds it again; one reading at a time (TASK-1179,
// coordinator).
#[test]
fn left_ones_stay_until_they_are_told() {
    let _one = TEST_LOCK.blocking_lock();
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    persist(begin(edit("8:orgid:me")));
    persist(begin(edit("8:orgid:other")));
    reset_for_test(Some(path.clone()));
    let session = teams_cli::auth::session();
    let left = to_tell("8:orgid:me", session).expect("left");
    assert_eq!(left.len(), 1);
    assert_eq!(
        to_tell("8:orgid:me", session),
        None,
        "one reading at a time"
    );
    assert_eq!(on_disk(&path).len(), 2, "on disk while it's read");
    // (The process ends while its message is read.)
    reset_for_test(Some(path.clone()));
    assert_eq!(
        to_tell("8:orgid:me", session),
        Some(left.clone()),
        "the next start still finds it"
    );
    assert_eq!(
        told(left.into_iter().map(|w| (w, None)).collect(), session),
        "These changes weren't saved: your edit (Team A)"
    );
    let kept = on_disk(&path);
    assert_eq!(kept.len(), 1, "the other account's stays");
    assert_eq!(kept[0].account, "8:orgid:other");
    assert_eq!(to_tell("8:orgid:me", session), None, "told once");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// An edit is judged by the service's own clock, never this PC's: the
// message's edit time as it was at the press, unchanged, wasn't saved;
// changed, and the message as the edit leaves it in all the view shows, was;
// changed to anything else, or with another edit of it under way at the
// press, can't be told (TASK-1179, coordinator; Codex on #1155).
#[test]
fn an_edit_is_judged_by_the_services_clock() {
    let mut w = edit_to("<p>the <b>new</b> words</p>", 1_000);
    w.sent = true;
    // This PC's clock is two minutes ahead of the service's.
    w.at_ms = 1_000 + 2 * 60_000;
    let as_sent = |edit_time| shown("<p>the <b>new</b> words</p>", edit_time);
    assert_eq!(
        settled(&w, Some(&as_sent(4_000))),
        Settled::Saved,
        "saved by the service's clock"
    );
    assert_eq!(
        settled(&w, Some(&as_sent(1_000))),
        Settled::NotSaved,
        "unchanged"
    );
    assert_eq!(
        settled(&w, Some(&shown("<p>the new words</p>", 4_000))),
        Settled::Unknown,
        "the same words, not its formatting"
    );
    // Another edit of the message was under way at the press.
    w.after_edit = true;
    assert_eq!(settled(&w, Some(&as_sent(4_000))), Settled::Unknown);
    assert_eq!(settled(&w, Some(&as_sent(1_000))), Settled::NotSaved);
    w.after_edit = false;
    // What it leaves couldn't be told before it went (a file added).
    w.print = None;
    assert_eq!(settled(&w, Some(&as_sent(4_000))), Settled::Unknown);
    // Never edited before: still never edited, not saved.
    w.edit_time_was = Some(0);
    assert_eq!(settled(&w, Some(&as_sent(0))), Settled::NotSaved);
}

/// The service takes the edit `r`: its body is the message now, still its
/// sender's.
fn save_edit(stored: &Mutex<serde_json::Value>, r: &teams_cli::test_support::Request) {
    let mut m = stored.lock().unwrap();
    let from = m["from"].take();
    *m = r.json();
    m["from"] = from;
}

// Two edits of one message pressed in a row, the second only in its
// formatting: the first is saved, the second gets a 429 and OST quits. The
// message's edit time has changed and its words are the second's, by the
// first's doing: the second is kept with the time the first left, so it
// isn't taken for saved, nor the first for somebody else's, and the next
// start sends it (TASK-1204). Had the run ended before that time was known,
// each of the two things that tell is enough alone (TASK-1179; Codex on
// #1155).
#[test]
fn a_second_edit_isnt_taken_for_saved_by_the_first() {
    with_drafts(async {
        use teams_cli::api;
        use teams_cli::test_support::{MockServer, Reply};
        let server = MockServer::start();
        let client = server.sign_in();
        let me = client.self_mri().unwrap();
        let stored = std::sync::Arc::new(Mutex::new(serde_json::json!({
            "id": MESSAGE,
            "conversationid": CHAT,
            "messagetype": "RichText/Html",
            "from": format!("https://x/v1/users/ME/contacts/{me}"),
            "content": "<p>the old words</p>",
            "properties": {},
        })));
        let read = stored.clone();
        server.on("GET", CHAT_SERVICE, move |_| {
            Reply::json(200, read.lock().unwrap().clone())
        });
        // (The first edit's request is taken; the one after it is throttled.)
        let (kept, puts) = (stored.clone(), std::sync::atomic::AtomicUsize::new(0));
        server.on("PUT", CHAT_SERVICE, move |r| {
            if puts.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1 {
                return Reply::status(429).header("Retry-After", "1");
            }
            save_edit(&kept, r);
            Reply::status(200)
        });
        let path = temp_path();
        reset_for_test(Some(path.clone()));
        let before = api::messages::read_message(&client, CHAT, MESSAGE)
            .await
            .unwrap();
        let extras = api::messages::EditExtras::default();
        let pressed = |html: &'static str| {
            let e = Edit {
                way: Way::Rich,
                back: crate::edit_drafts::EditBack {
                    html: html.into(),
                    ..Default::default()
                },
                content: html,
                quote: None,
                mentions: Some(&[]),
                extras: &extras,
            };
            let account = super::me().unwrap();
            press(Some(
                Waiting::new(Kind::Edit, CHAT, "Team A", &account)
                    .on_message(MESSAGE)
                    .edit(&e, Some(&before), &me),
            ))
        };
        let (plain, bold) = ("<p>the new words</p>", "<p>the <b>new</b> words</p>");
        let send = |html: &'static str| {
            move |c: teams_cli::api::client::TeamsClient| async move {
                api::messages::edit_message_html(&c, CHAT, MESSAGE, html, None, Some(&[])).await
            }
        };
        let (out, waits) = (tokio::sync::Notify::new(), tokio::sync::Notify::new());
        let first = pressed(plain);
        let both = async {
            tokio::join!(
                run_as(first, |c| {
                    out.notify_one();
                    send(plain)(c)
                }),
                async {
                    // (The first's request is on its way: this one can't take
                    // its place, TASK-1204.)
                    out.notified().await;
                    let second = pressed(bold);
                    assert!(waiting()[1].after_edit);
                    run_telling(second, || waits.notify_one(), send(bold)).await
                }
            )
        };
        // (OST quits while the second waits to go again.)
        tokio::select! {
            r = both => panic!("both ended: {r:?}"),
            () = waits.notified() => {}
        }
        reset_for_test(Some(path.clone()));
        let left = on_disk(&path);
        assert_eq!(left.len(), 1, "the first is saved: {left:?}");
        let w = left[0].clone();
        assert!(w.sent && !w.after_edit, "{w:?}");

        open_gate().await;
        let m = api::messages::read_message(&client, CHAT, MESSAGE)
            .await
            .unwrap();
        assert_eq!(m.text, api::strip_html(bold), "its words are the second's");
        assert!(m.edited && m.edit_time != before.edit_time, "{m:?}");
        assert_eq!(
            w.edit_time_was,
            Some(m.edit_time),
            "the time the first left"
        );
        assert_eq!(settled(&w, Some(&m)), Settled::NotSaved);
        // As kept until the first's time was known.
        let early = Waiting {
            after_edit: true,
            edit_time_was: Some(before.edit_time),
            ..w.clone()
        };
        assert_eq!(settled(&early, Some(&m)), Settled::Unknown);
        // By the formatting alone, with no other edit known of.
        let alone = Waiting {
            after_edit: false,
            ..early.clone()
        };
        assert_eq!(settled(&alone, Some(&m)), Settled::Unknown, "not bold");
        // By the other edit alone, should the message look the same.
        let same = Waiting {
            print: Some(shown_print(&m)),
            ..early.clone()
        };
        assert_eq!(settled(&same, Some(&m)), Settled::Unknown, "either's doing");

        // Kept so, it's dropped at the next start, and what was typed is back;
        // kept with the time, it's sent.
        let puts = || writes(&server);
        let before = puts();
        for (left, sent) in [(early, 0), (w, 1)] {
            crate::edit_drafts::drop_draft(CHAT, MESSAGE);
            reset_for_test(None);
            forget();
            std::fs::write(&path, serde_json::to_vec(&[left]).unwrap()).unwrap();
            reset_for_test(Some(path.clone()));
            let said = Mutex::new(String::new());
            let me = super::me().unwrap();
            send_and_tell(&me, &|line| *said.lock().unwrap() = line).await;
            assert_eq!(puts() - before, sent);
            let said = said.into_inner().unwrap();
            assert_eq!(
                said.contains("may not have been saved: your edit (Team A)"),
                sent == 0,
                "{said}"
            );
            assert_eq!(
                crate::edit_drafts::draft(CHAT, MESSAGE).map(|d| d.html),
                (sent == 0).then(|| bold.to_string()),
                "what was typed is back"
            );
        }
        let m = api::messages::read_message(&client, CHAT, MESSAGE)
            .await
            .unwrap();
        assert!(m.html.contains("<b>new</b>"), "{}", m.html);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    });
}

// Nobody signed in when it was pressed: a plain failure ("Not signed
// in."), never the stop that callers read as another account's, so each
// caller's own failure path runs; the two that used to return early run it
// too (TASK-1179, coordinator).
#[tokio::test]
async fn no_account_is_a_plain_failure() {
    use teams_cli::api::client::user_action;
    let _one = TEST_LOCK.lock().await;
    reset_for_test(None);
    let tried = std::sync::atomic::AtomicBool::new(false);
    let r = run_as(press(None), |_c| {
        tried.store(true, std::sync::atomic::Ordering::SeqCst);
        async move { anyhow::Ok(()) }
    })
    .await;
    let e = r.expect_err("nobody signed in");
    assert!(
        !user_action::stopped(&e),
        "a plain failure, not a stop: {e}"
    );
    assert_eq!(e.to_string(), "Not signed in.");
    assert!(!tried.into_inner());
    assert!(waiting().is_empty());
    let chat = include_str!("backend_chat.rs");
    assert!(
        !chat.contains("let Some(waiting) ="),
        "an early return while nobody is signed in"
    );
    let delete = item(chat, "pub fn delete_message(", "\n    }\n");
    assert!(
        delete.contains("let waiting = self.waiting_action(crate::user_actions::Kind::Delete"),
        "{delete}"
    );
    let kept = item(chat, "pub(super) fn message_action_kept<F>(", "\n    }\n");
    assert!(
        kept.contains("crate::user_actions::press(self.waiting_of(kind, &chat_id, message_id)"),
        "{kept}"
    );
}

// An action is kept from its press, in memory (the Qt thread's: no synced
// write), and on disk from its worker before it waits its turn: a second
// reaction pressed while the first goes is in the file, so a quit then
// leaves its note (TASK-1179, coordinator).
#[tokio::test]
async fn a_press_is_kept_before_its_turn() {
    use teams_cli::api;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    server.sign_in();
    server.on("PUT", CHAT_SERVICE, |_| Reply::status(200));
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let first = press(Some(kept(Kind::Reaction)));
    let second = press(Some(kept(Kind::Reaction).reaction("like", true)));
    assert_eq!(waiting().len(), 2, "both kept at the press");
    assert!(!path.exists(), "no synced write at the press");
    let went = std::sync::atomic::AtomicBool::new(false);
    let run = run_as(second, |c| {
        let went = &went;
        async move {
            went.store(true, std::sync::atomic::Ordering::SeqCst);
            api::messages::set_reaction(&c, CHAT, "1798000011790", "like", true).await
        }
    });
    let look = async {
        for _ in 0..200 {
            if on_disk(&path).len() == 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(on_disk(&path).len(), 2, "on disk before its turn");
        assert!(
            !went.load(std::sync::atomic::Ordering::SeqCst),
            "not before its turn"
        );
        // (The first never runs: its turn passes on, it leaves memory.)
        drop(first);
    };
    let (r, ()) = tokio::join!(run, look);
    assert!(r.is_ok(), "{r:?}");
    assert!(went.into_inner());
    assert!(waiting().is_empty() && !path.exists());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// A first try that waited, for its turn or a hold, goes with the sign-in as
// it is then: a token renewed during the wait is the one sent, not the one
// read before it (TASK-1179; Codex on #1155).
#[tokio::test]
async fn a_first_try_after_a_wait_takes_the_sign_in_as_it_is_then() {
    use teams_cli::api;
    use teams_cli::api::client::chat_gate;
    use teams_cli::test_support::{MockServer, Reply, signed_in_config};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    server.on("DELETE", CONVERSATIONS, |_| Reply::status(200));
    let path = temp_path();
    for wait in ["turn", "hold"] {
        server.sign_in();
        reset_for_test(Some(path.clone()));
        let before = (wait == "turn").then(|| press(Some(kept(Kind::Delete))));
        let pressed = press(Some(kept(Kind::Delete)));
        if wait == "hold" {
            chat_gate::note(
                &format!("{CONVERSATIONS}{CHAT}"),
                429,
                Some(std::time::Duration::from_secs(1)),
            );
        }
        let run = run_as(pressed, |c| async move {
            api::messages::delete_message(&c, CHAT, "1798000011790").await
        });
        let renew = async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            assert_eq!(
                writes(&server),
                usize::from(wait == "hold"),
                "{wait}: not yet"
            );
            let mut renewed = signed_in_config();
            renewed.set_skype_token(format!("renewed-{wait}"), Some(3600));
            server.sign_in_with(renewed);
            // (The one before it never runs: its turn passes on.)
            drop(before);
        };
        let (r, ()) = tokio::join!(run, renew);
        assert!(r.is_ok(), "{wait}: {r:?}");
        let sent = server.requests_to(CONVERSATIONS);
        assert_eq!(
            sent.last().and_then(|r| r.header("authentication")),
            Some(format!("skypetoken=renewed-{wait}").as_str()),
            "{wait}"
        );
    }
    open_gate().await;
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// Your recent reactions as the service keeps them, "like" at first: a write
/// changes what the next read gives. The first `refused` writes are
/// answered with `status` (429: a second's wait) and change nothing.
struct RecentAtService {
    list: std::sync::Arc<Mutex<Vec<String>>>,
    refused: std::sync::Arc<Mutex<(u32, u16)>>,
}

impl RecentAtService {
    fn on(server: &teams_cli::test_support::MockServer) -> Self {
        use teams_cli::test_support::Reply;
        const PROPS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/properties";
        let list = std::sync::Arc::new(Mutex::new(vec!["like".to_string()]));
        let refused = std::sync::Arc::new(Mutex::new((0, 500)));
        let (read, written, no) = (list.clone(), list.clone(), refused.clone());
        server.on("GET", PROPS, move |_| {
            let now = serde_json::to_string(&*read.lock().unwrap()).unwrap();
            Reply::json(200, serde_json::json!({ "recentReactions": now }))
        });
        server.on("PUT", PROPS, move |r| {
            let mut no = no.lock().unwrap();
            if no.0 > 0 {
                no.0 -= 1;
                let reply = Reply::json(no.1, serde_json::json!({}));
                return match no.1 {
                    429 => reply.header("retry-after", "1"),
                    _ => reply,
                };
            }
            *written.lock().unwrap() =
                serde_json::from_str(r.json()["recentReactions"].as_str().unwrap()).unwrap();
            Reply::json(200, serde_json::json!({}))
        });
        Self { list, refused }
    }

    fn list(&self) -> Vec<String> {
        self.list.lock().unwrap().clone()
    }

    fn refuse(&self, times: u32, status: u16) {
        *self.refused.lock().unwrap() = (times, status);
    }
}

// Every emoticon you react with ends up in Recent, in the order of the
// presses: also one whose reaction waited, and so was saved after one
// pressed later (TASK-1179, with TASK-0883's list; coordinator).
#[tokio::test]
async fn every_emoticon_pressed_gets_into_recent_in_the_order_of_the_presses() {
    use teams_cli::api;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    server.sign_in();
    server.on("PUT", CONVERSATIONS, |_| Reply::status(200));
    let service = RecentAtService::on(&server);
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let (recent, one) = (RecentWrites::new(), tokio::sync::Mutex::new(()));
    // A press as toggle_reaction has it: its place in Recent, the reaction
    // through its wait, then the list.
    let react = |message: &'static str, key: &'static str| {
        let place = recent.press(key);
        let w = kept(Kind::Reaction).on_message(message).reaction(key, true);
        let (p, one) = (press(Some(w)), &one);
        async move {
            let act = |c: teams_cli::api::client::TeamsClient| async move {
                api::messages::set_reaction(&c, CHAT, message, key, true).await?;
                anyhow::Ok(c)
            };
            let client = run_one_at_a_time(p, one, act).await?;
            place.save(&client).await
        }
    };
    // (An action pressed before the first one holds its message.)
    let before = press(Some(kept(Kind::Edit)));
    let first = react("1798000011790", "fire");
    let second = react("1798000011791", "heart");
    let rest = async {
        let second = second.await;
        assert!(second.is_ok(), "{second:?}");
        assert_eq!(service.list(), ["heart", "like"], "the first one waits");
        drop(before);
    };
    let (first, ()) = tokio::join!(first, rest);
    assert!(first.is_ok(), "{first:?}");
    assert_eq!(service.list(), ["heart", "fire", "like"]);
    // Nothing is kept once all are in.
    assert!(recent.lock().is_empty());
    // The reaction's own way: the press, the answer shown, then the list.
    let src = include_str!("backend_chat.rs");
    let toggle = item(src, "pub fn toggle_reaction(", "\n    }\n");
    let at = |t: &str| toggle.find(t).unwrap_or_else(|| panic!("no {t}"));
    assert!(at("RECENT.press(&key)") < at("crate::user_actions::press("));
    assert!(at("reload_where(&changed)") < at("recent.save(&client).await"));
    assert!(!src.contains("add_recent_reactions("), "only through save");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// A save of Recent that fails is made once more, one that is throttled
// waits; what still isn't in goes with the next press's, in its place. A
// reaction that never went leaves nothing, and another sign-in's emoticon
// never gets into this one's list (TASK-1179).
#[tokio::test]
async fn a_recent_emoticon_not_saved_goes_with_the_next() {
    use teams_cli::test_support::MockServer;
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    let client = server.sign_in();
    let service = RecentAtService::on(&server);
    let recent = RecentWrites::new();
    // The earlier press's save comes last, and fails once.
    for (status, a, b) in [(500, "fire", "heart"), (429, "rock", "party")] {
        let before = service.list();
        let (first, second) = (recent.press(a), recent.press(b));
        second.save(&client).await.unwrap();
        service.refuse(1, status);
        let r = first.save(&client).await;
        assert!(r.is_ok(), "{status}: {r:?}");
        assert_eq!(service.list()[..2], [b, a], "{status}");
        assert_eq!(service.list()[2..], before, "{status}");
    }
    open_gate().await;
    // Not saved at all: the next press's takes it along, behind its own.
    let (first, second) = (recent.press("think"), recent.press("giggle"));
    service.refuse(2, 500);
    assert!(first.save(&client).await.is_err());
    assert_eq!(service.list()[0], "party", "nothing written");
    second.save(&client).await.unwrap();
    assert_eq!(service.list()[..3], ["giggle", "think", "party"]);
    // One whose reaction failed isn't in; one pressed twice stands where it
    // was pressed last, though the first of the two is saved after it.
    let failed = recent.press("cool");
    let (once, other, twice) = (
        recent.press("rofl"),
        recent.press("whew"),
        recent.press("rofl"),
    );
    drop(failed);
    twice.save(&client).await.unwrap();
    other.save(&client).await.unwrap();
    once.save(&client).await.unwrap();
    assert_eq!(service.list()[..3], ["rofl", "whew", "giggle"]);
    assert!(recent.lock().is_empty());
    // Two reactions went while another save was under way: one write has
    // both.
    let (first, second) = (recent.press("relieved"), recent.press("unamused"));
    let puts = || {
        let all = server.requests_to(CHAT_SERVICE);
        all.iter().filter(|r| r.method == "PUT").count()
    };
    let before = puts();
    let under_way = recent.turn.lock().await;
    let (a, b, ()) = tokio::join!(first.save(&client), second.save(&client), async {
        drop(under_way);
    });
    assert!(a.is_ok() && b.is_ok(), "{a:?} {b:?}");
    assert_eq!(service.list()[..3], ["unamused", "relieved", "rofl"]);
    assert_eq!(puts() - before, 1);
    // What the sign-in before this one couldn't save is forgotten.
    let (old, new) = (recent.press("highfive"), recent.press("stareyes"));
    let now = client.session();
    recent.set(|p| p.n == old.n, RecentStage::Missing(now.wrapping_sub(1)));
    new.save(&client).await.unwrap();
    assert_eq!(service.list()[..2], ["stareyes", "unamused"]);
    assert!(recent.lock().is_empty());
}

// A try can fail because its account's sign-in ended (its own renewal
// refused, or the tokens gone when it makes its client): the action is
// stopped, not failed, and stays on disk with what an edit's box held for
// the same account's next start. (The sign-in as a refusal leaves it; the
// session, which this process's tests share, stays, so it's the try that
// meets it and never the wait.) A failure with the account still signed in
// is one, and forgets it (TASK-1179; Codex on #1155).
#[tokio::test]
async fn an_action_that_fails_with_its_sign_in_gone_stays_for_the_next_start() {
    use teams_cli::api;
    use teams_cli::api::client::{chat_gate, user_action};
    use teams_cli::config::Config;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    server.on("DELETE", CONVERSATIONS, |_| Reply::status(403));
    let path = temp_path();
    let an_edit = || {
        let mut w = kept(Kind::Edit);
        w.back = Some(box_held());
        w
    };
    let act = |c: api::client::TeamsClient| async move {
        api::messages::delete_message(&c, CHAT, "1798000011790").await
    };
    for wait in ["none", "turn", "hold"] {
        server.sign_in();
        let me = super::me().unwrap();
        reset_for_test(Some(path.clone()));
        let before = (wait == "turn").then(|| press(Some(an_edit())));
        let pressed = press(Some(an_edit()));
        match wait {
            "none" => drop(server.sign_in_with(Config::default())),
            "hold" => chat_gate::note(
                &format!("{CONVERSATIONS}{CHAT}"),
                429,
                Some(std::time::Duration::from_secs(1)),
            ),
            _ => {}
        }
        let run = run_as(pressed, act);
        let refusal = async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            server.sign_in_with(Config::default());
            // (The one before it never runs: its turn passes on.)
            drop(before);
        };
        let (r, ()) = tokio::join!(run, refusal);
        let e = r.expect_err(wait);
        assert!(user_action::stopped(&e), "{wait}: {e:#}");
        assert_eq!(writes(&server), 0, "{wait}");
        // (The refusal restarts OST into the sign-in page: a new process.)
        reset_for_test(Some(path.clone()));
        let left = take_left(&me);
        assert_eq!(left.len(), 1, "{wait}: not kept");
        assert!(!left[0].sent, "{wait}");
        assert_eq!(
            left[0].back.as_ref().map(|b| b.html.as_str()),
            Some(box_held().html.as_str()),
            "{wait}"
        );
        open_gate().await;
    }
    server.sign_in();
    reset_for_test(Some(path.clone()));
    let e = run_as(press(Some(an_edit())), act).await.unwrap_err();
    assert!(!user_action::stopped(&e), "{e:#}");
    assert_eq!(writes(&server), 1);
    assert!(waiting().is_empty() && !path.exists());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// An action that goes at once can still wait for its client, when the
// tokens lapsed and are renewed first: it's on disk by then, so a quit in
// that wait leaves it for the next start. The renewal can't be had here, so
// the action fails and is forgotten (TASK-1179; Codex on #1155).
#[tokio::test]
async fn an_action_is_on_disk_before_it_waits_for_its_tokens() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use teams_cli::api;
    use teams_cli::api::client::user_action;
    use teams_cli::test_support::{MockServer, Reply, signed_in_config};
    const RENEWAL: &str = "https://login.microsoftonline.com/";
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    let looked = std::sync::Arc::new(AtomicBool::new(false));
    let go_on = looked.clone();
    server.on("POST", RENEWAL, move |_| {
        for _ in 0..500 {
            if go_on.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        Reply::hang_up()
    });
    let mut lapsed = signed_in_config();
    lapsed.set_skype_token("lapsed".into(), Some(1));
    server.sign_in_with(lapsed);
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    let mut w = kept(Kind::Edit);
    w.back = Some(box_held());
    let run = run_as(press(Some(w)), |c| async move {
        api::messages::delete_message(&c, CHAT, "1798000011790").await
    });
    let look = async {
        for _ in 0..200 {
            if !server.requests_to(RENEWAL).is_empty() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        let there = (server.requests_to(RENEWAL).len(), on_disk(&path));
        looked.store(true, Ordering::SeqCst);
        there
    };
    let (r, (renewals, there)) = tokio::join!(run, look);
    assert_eq!(renewals, 1, "the renewal was under way");
    assert_eq!(there.len(), 1, "on disk while it waits for its tokens");
    assert!(!there[0].sent);
    assert_eq!(
        there[0].back.as_ref().map(|b| b.html.as_str()),
        Some(box_held().html.as_str())
    );
    let e = r.unwrap_err();
    assert!(!user_action::stopped(&e), "still signed in: {e:#}");
    assert_eq!(writes(&server), 0);
    assert!(waiting().is_empty() && !path.exists());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// The next start reads an earlier run's edits while the person already
// works: a message edited in this run meanwhile, refused or saved, doesn't
// get the older text over it, and the note doesn't say it's back
// (TASK-1179; Codex on #1155).
#[test]
fn an_edit_of_this_run_goes_before_what_an_earlier_one_left() {
    let _one = TEST_LOCK.blocking_lock();
    let _drafts = crate::edit_drafts::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let path = temp_path();
    let session = teams_cli::auth::session();
    for (id, refused) in [("1797000000004", true), ("1797000000005", false)] {
        reset_for_test(Some(path.clone()));
        mark_sent(begin(edit_to("<p>the new words</p>", 1_000).on_message(id)));
        reset_for_test(Some(path.clone()));
        let left = to_tell("8:orgid:me", session).expect("left");
        // (Its message is being read; this run's edit ends before that.)
        let mut newer = box_held();
        newer.html = "newer words".into();
        newer.session = session;
        let result = match refused {
            true => Err(anyhow::anyhow!("refused")),
            false => Ok(()),
        };
        assert_eq!(
            crate::edit_drafts::settle(CHAT, id, newer.clone(), &result),
            refused
        );
        let m = shown("<p>the old words</p>", 1_000);
        let line = told(vec![(left[0].clone(), Some(m))], session);
        assert_eq!(
            crate::edit_drafts::draft(CHAT, id).map(|b| b.html),
            refused.then_some(newer.html),
            "refused: {refused}"
        );
        assert_eq!(
            line, "These changes weren't saved: your edit (Team A)",
            "refused: {refused}"
        );
        assert!(!path.exists(), "told: gone from the file");
        crate::edit_drafts::drop_draft(CHAT, id);
    }
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// An edit that fails for good after a renewal moved the sign-in session
// still gives its text back to its box: it's the same account's. Another
// account's session, or nobody's, never takes it (TASK-1179).
#[test]
fn an_edits_text_comes_back_after_a_renewal_moved_the_session() {
    use teams_cli::config::Config;
    use teams_cli::test_support::MockServer;
    let _one = TEST_LOCK.blocking_lock();
    let _drafts = crate::edit_drafts::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let server = MockServer::start();
    server.sign_in();
    let me = super::me().unwrap();
    let now = teams_cli::auth::session();
    let was = now.wrapping_sub(1);
    // (A message of its own: one edited in this run takes no earlier text.)
    let id = "1797000000003";
    let back = |account: &str| {
        crate::edit_drafts::drop_draft(CHAT, id);
        let mut b = box_held();
        b.session = session_of(account, was);
        let tell = crate::edit_drafts::settle(CHAT, id, b, &Err(anyhow::anyhow!("refused")));
        assert_eq!(
            crate::edit_drafts::draft(CHAT, id).is_some(),
            tell,
            "the text is back exactly when it's told"
        );
        tell
    };
    assert_eq!(session_of(&me, was), now);
    assert!(back(&me), "the same account, renewed");
    assert_eq!(session_of("8:orgid:other", was), was);
    assert!(!back("8:orgid:other"));
    server.sign_in_with(Config::default());
    assert_eq!(session_of(&me, was), was);
    assert!(!back(&me), "nobody signed in");
    crate::edit_drafts::drop_draft(CHAT, id);
    // An edit's caller goes by it, before its text goes back.
    let chat = include_str!("backend_chat.rs");
    let run = item(chat, "pub(super) fn message_action_kept<F>(", "\n    }\n");
    let at = |s: &str| run.find(s).unwrap_or_else(|| panic!("no {s} in:\n{run}"));
    assert!(at("let account = waiting.account();") < at("runtime().spawn("));
    assert!(
        at("b.session = crate::user_actions::session_of(account, b.session);")
            < at("crate::edit_drafts::settle(")
    );
}

// A save of Recent that waited, for its turn or a hold, goes with the
// sign-in as it is then: the token its reaction went with can have lapsed.
// Another account signed in by then gets nothing in its list (TASK-1179;
// Codex on #1155).
#[tokio::test]
async fn a_recent_save_after_a_wait_takes_the_sign_in_as_it_is_then() {
    use teams_cli::api::client::{chat_gate, user_action};
    use teams_cli::identity::AccountIdentity;
    use teams_cli::test_support::{MockServer, TENANT, signed_in_config};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    let service = RecentAtService::on(&server);
    let recent = RecentWrites::new();
    let with_token = |token: String, seconds| {
        let mut c = signed_in_config();
        c.set_skype_token(token, Some(seconds));
        server.sign_in_with(c)
    };
    for (wait, key) in [("turn", "fire"), ("hold", "heart")] {
        let client = with_token(format!("lapsed-{wait}"), 1);
        let turn = match wait {
            "turn" => Some(recent.turn.lock().await),
            _ => {
                let second = std::time::Duration::from_secs(1);
                chat_gate::note(CHAT_SERVICE, 429, Some(second));
                None
            }
        };
        let renew = async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            assert_ne!(service.list()[0], key, "{wait}: not yet");
            with_token(format!("renewed-{wait}"), 3600);
            drop(turn);
        };
        let (r, ()) = tokio::join!(recent.press(key).save(&client), renew);
        assert!(r.is_ok(), "{wait}: {r:?}");
        assert_eq!(service.list()[0], key, "{wait}");
        let sent = server.requests_to(CHAT_SERVICE);
        assert_eq!(
            sent.last().and_then(|r| r.header("authentication")),
            Some(format!("skypetoken=renewed-{wait}").as_str()),
            "{wait}"
        );
    }
    open_gate().await;
    let (client, before) = (server.sign_in(), server.requests_to(CHAT_SERVICE).len());
    let mut b = signed_in_config();
    b.set_identity(AccountIdentity::work(
        "99999999-8888-7777-6666-555555555555",
        Some(TENANT.into()),
        Some("Other User".into()),
        Some("other.user@example.test".into()),
    ));
    server.sign_in_with(b);
    let r = recent.press("party").save(&client).await;
    assert!(r.is_err_and(|e| user_action::stopped(&e)));
    assert_eq!(server.requests_to(CHAT_SERVICE).len(), before);
}

// Two actions on one message go in the order they were pressed, whatever
// the service does with their tries: an edit pressed after another lands
// after it, even when the first's request is the slower (TASK-1179,
// coordinator).
#[tokio::test]
async fn the_last_press_wins() {
    use teams_cli::api;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    server.sign_in();
    server.on("PUT", CHAT_SERVICE, |_| Reply::status(200));
    let path = temp_path();
    // (An edit reads the message first.)
    server.json("GET", CHAT_SERVICE, 200, serde_json::json!({}));
    reset_for_test(Some(path.clone()));
    let a = press(Some(kept(Kind::Edit)));
    let b = press(Some(kept(Kind::Edit)));
    let first = run_as(a, |c| async move {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        api::messages::edit_message(&c, CHAT, "1798000011790", "the first words").await
    });
    let second = run_as(b, |c| async move {
        api::messages::edit_message(&c, CHAT, "1798000011790", "the second words").await
    });
    let (ra, rb) = tokio::join!(first, second);
    assert!(ra.is_ok() && rb.is_ok(), "{ra:?} {rb:?}");
    let bodies: Vec<String> = server
        .requests_to(CHAT_SERVICE)
        .iter()
        .filter(|r| r.method == "PUT")
        .map(|r| String::from_utf8_lossy(&r.body).to_string())
        .collect();
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert!(
        bodies[0].contains("the first words") && bodies[1].contains("the second words"),
        "the last press wins: {bodies:?}"
    );
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// An action that goes at once (its turn, no hold) costs two synced file
// operations, written once as sent and removed at its end, not three
// (TASK-1179, coordinator: measured over ten reactions; it was 30).
#[tokio::test]
async fn ten_reactions_without_a_hold_take_two_disk_operations_each() {
    use teams_cli::api;
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    server.sign_in();
    server.on("PUT", CHAT_SERVICE, |_| Reply::status(200));
    let path = temp_path();
    reset_for_test(Some(path.clone()));
    DISK_OPS.store(0, std::sync::atomic::Ordering::SeqCst);
    let started = std::time::Instant::now();
    for i in 0..10 {
        let message = format!("17980000118{i:02}");
        let w = kept(Kind::Reaction)
            .on_message(&message)
            .reaction("like", true);
        let r = run_as(press(Some(w)), |c| {
            let message = &message;
            async move { api::messages::set_reaction(&c, CHAT, message, "like", true).await }
        })
        .await;
        assert!(r.is_ok(), "{r:?}");
    }
    let ops = DISK_OPS.load(std::sync::atomic::Ordering::SeqCst);
    eprintln!(
        "ten reactions: {ops} disk operations, {:?}",
        started.elapsed()
    );
    assert_eq!(ops, 20);
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// The file is read entry by entry: one this version can't read (a newer
// one's kind) is kept as it is and never drops the rest (TASK-1179,
// coordinator).
#[test]
fn an_entry_this_version_cant_read_drops_nothing() {
    let _one = TEST_LOCK.blocking_lock();
    let path = temp_path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let known = serde_json::to_value(edit("8:orgid:me")).unwrap();
    let mut newer = known.clone();
    newer["kind"] = serde_json::json!("vote_in_a_poll");
    std::fs::write(&path, serde_json::to_vec(&vec![known, newer]).unwrap()).unwrap();
    reset_for_test(Some(path.clone()));
    assert!(any_left());
    assert_eq!(take_left("8:orgid:me").len(), 1, "the one it can read");
    let raw: Vec<serde_json::Value> =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(raw.len(), 1, "the other stays as it was: {raw:?}");
    assert_eq!(raw[0]["kind"], "vote_in_a_poll");
    forget();
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// The note names five of each list, then how many more (TASK-1179,
// coordinator).
#[test]
fn the_note_names_five_then_counts() {
    let d = Waiting::new(Kind::Delete, CHAT, "Team A", "8:orgid:me").on_message("1");
    let line = note_line(&vec![d; 7], &[]);
    assert_eq!(line.matches("a delete (Team A)").count(), 5, "{line}");
    assert!(line.ends_with("a delete (Team A) and 2 more"), "{line}");
}

// At every refresh, nothing left reads nothing more (not even the config),
// and one worker goes at a time; nothing is written on the Qt thread (the
// file is opened there, all else is the worker's); what isn't sent is told
// after its reading, and its toast only while its account is signed in
// (TASK-1179, coordinator; TASK-1204).
#[test]
fn telling_reads_nothing_when_nothing_is_left() {
    let backend = include_str!("backend.rs");
    let f = item(backend, "pub(crate) fn tell_left_actions()", "\n}\n");
    let at = |s: &str| f.find(s).unwrap_or_else(|| panic!("{s} in {f}"));
    assert!(at("crate::user_actions::any_left()") < at("crate::user_actions::me()"));
    assert!(at("crate::user_actions::me()") < at("crate::user_actions::start(&me)"));
    assert!(at("crate::user_actions::start(&me)") < at("runtime().spawn("));
    assert!(at("runtime().spawn(") < at("crate::user_actions::run_left("));
    for write in ["flush(", "persist(", "send_and_tell("] {
        assert!(!f.contains(write), "{write} on the Qt thread: {f}");
    }
    let own = include_str!("user_actions.rs");
    let tell = item(own, "async fn tell(", "\n}\n");
    assert!(tell.find("read_message(").unwrap() < tell.find("told(read, session)").unwrap());
    let toast = &f[at("qt.queue(")..];
    let checked = toast.find("signed_in_account().as_deref() != Some(me.as_str())");
    assert!(
        checked.is_some_and(|c| toast.find("toast_for(").is_some_and(|t| c < t)),
        "the toast checks the sign-in again: {toast}"
    );
    assert!(!f.contains("take_left("), "{f}");
}

// An edit is judged by the view's own reading of what it sent: a mention
// with a custom emoji, an emoticon, a link, a list, a quote, inline code and
// a code block, and a plain edit with lines, each go through the real edit
// call; the service gives the PUT's own content back, and the read is
// Saved, and no other of them is. The three edit presses keep their print
// so (TASK-1179, coordinator).
#[tokio::test]
async fn an_edit_read_back_as_sent_is_saved() {
    use teams_cli::api;
    use teams_cli::api::messages::{ComposeMedia, Quote};
    use teams_cli::test_support::{MockServer, Reply};
    let _one = TEST_LOCK.lock().await;
    open_gate().await;
    let server = MockServer::start();
    let client = server.sign_in();
    let me = client.self_mri().unwrap();
    let stored = std::sync::Arc::new(Mutex::new(serde_json::json!({
        "id": MESSAGE,
        "conversationid": CHAT,
        "messagetype": "RichText/Html",
        "from": format!("https://x/v1/users/ME/contacts/{me}"),
        "content": "<p>the old words</p>",
        "properties": {},
    })));
    let read = stored.clone();
    server.on("GET", CHAT_SERVICE, move |_| {
        Reply::json(200, read.lock().unwrap().clone())
    });
    let kept = stored.clone();
    server.on("PUT", CHAT_SERVICE, move |r| {
        save_edit(&kept, r);
        Reply::status(200)
    });
    let media = |kind: &str, id: &str, title: &str, unicode: &str, src: &str| ComposeMedia {
        kind: kind.into(),
        id: id.into(),
        title: title.into(),
        unicode: unicode.into(),
        src: src.into(),
        url: format!("{src}/views/imgt2_anim"),
        ..Default::default()
    };
    let party = media(
        "custom",
        "party;doc-1",
        "party",
        "",
        "https://e/custom/party.png",
    );
    let smile = media(
        "emoji",
        "smile",
        "Smile",
        "\u{1f642}",
        "https://e/smile.png",
    );
    let quote = Quote {
        message_id: "1797000000000".into(),
        sender_mri: "8:orgid:ann".into(),
        sender_name: "Ann".into(),
        preview: "the quoted words".into(),
    };
    let boxes = [
        (
            "a mention and a custom emoji",
            "<p>hi <a href=\"mention:8:orgid:ann#p1\">Ann</a>&nbsp;<img src=\"https://e/custom/party.png\" width=\"20\" height=\"20\"> now</p>",
            None,
        ),
        (
            "an emoticon",
            "<p>so glad <img src=\"https://e/smile.png\" width=\"20\" height=\"20\"> today</p>",
            None,
        ),
        (
            "a link",
            "<p>see <a href=\"https://example.com/a?b=1&amp;c=2\">the page</a> &amp; more</p>",
            None,
        ),
        (
            "a list",
            "<ul><li><p>one</p></li><li><p>two</p></li></ul><ol><li><p>three</p></li></ol>",
            None,
        ),
        (
            "a quote",
            "<p>my answer</p><blockquote><p>quoted line</p></blockquote>",
            Some(&quote),
        ),
        (
            "code",
            "<p>run <code>cargo test</code></p><p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"codeBlockEditor-1\">&nbsp;</p><pre class=\"language-rust\" itemid=\"codeBlockEditor-1\"><code>fn main() {\n    let x = 1 &lt; 2;\n}</code></pre>",
            None,
        ),
    ];
    // The edit of the message as it is now, its request sent.
    let pressed = |before: &MessageView,
                   content: &str,
                   quote: Option<&Quote>,
                   mentions: Option<&[OutMention]>,
                   extras: &EditExtras| {
        let e = Edit {
            way: Way::Rich,
            back: box_held(),
            content,
            quote,
            mentions,
            extras,
        };
        let mut w = edit("8:orgid:me").edit(&e, Some(before), &me);
        w.sent = true;
        w
    };
    let none = EditExtras::default();
    let mut left: Vec<Waiting> = Vec::new();
    let mut before = api::messages::read_message(&client, CHAT, MESSAGE)
        .await
        .unwrap();
    for (what, editor, quote) in boxes {
        let (html, mentions) =
            api::messages::teams_html_with_media(editor, &[party.clone(), smile.clone()]);
        let w = pressed(&before, &html, quote, Some(&mentions), &none);
        api::messages::edit_message_html(&client, CHAT, MESSAGE, &html, quote, Some(&mentions))
            .await
            .unwrap();
        let m = api::messages::read_message(&client, CHAT, MESSAGE)
            .await
            .unwrap();
        assert_eq!(settled(&w, Some(&m)), Settled::Saved, "{what}: {w:?} {m:?}");
        for other in &left {
            assert_ne!(
                settled(other, Some(&m)),
                Settled::Saved,
                "{what}: {other:?}"
            );
        }
        left.push(w);
        before = m;
        // (The next one's edit time is another: the clock's ms.)
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    }
    // The plain edit (of the one with a quote, which it keeps), and the edit
    // box's own call (with its extras).
    api::messages::edit_message_html(
        &client,
        CHAT,
        MESSAGE,
        "<p>mine</p>",
        Some(&quote),
        Some(&[]),
    )
    .await
    .unwrap();
    before = api::messages::read_message(&client, CHAT, MESSAGE)
        .await
        .unwrap();
    assert!(before.quote.is_some());
    tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    let text = "two\nlines & <b>not bold</b>";
    let w = pressed(
        &before,
        &api::messages::plain_content(text),
        None,
        None,
        &none,
    );
    api::messages::edit_message(&client, CHAT, MESSAGE, text)
        .await
        .unwrap();
    let m = api::messages::read_message(&client, CHAT, MESSAGE)
        .await
        .unwrap();
    assert_eq!(settled(&w, Some(&m)), Settled::Saved, "plain: {w:?} {m:?}");
    assert!(m.quote.is_some(), "kept");
    tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    let (html, mentions) = api::messages::teams_html_with_media(
        "<p>with <a href=\"mention:8:orgid:ann#p1\">Ann</a> and <img src=\"https://e/smile.png\"></p>",
        std::slice::from_ref(&smile),
    );
    let extras = EditExtras {
        importance: Some("high".into()),
        ..Default::default()
    };
    let w = pressed(&m, &html, None, Some(&mentions), &extras);
    api::messages::edit_message_with(
        &client,
        CHAT,
        MESSAGE,
        &html,
        None,
        Some(&mentions),
        &extras,
    )
    .await
    .unwrap();
    let m = api::messages::read_message(&client, CHAT, MESSAGE)
        .await
        .unwrap();
    assert_eq!(
        settled(&w, Some(&m)),
        Settled::Saved,
        "with extras: {w:?} {m:?}"
    );
    // The three edit presses keep what they send so.
    let chat = include_str!("backend_chat.rs");
    for (edit, quote, mentions, extras) in [
        (
            "edit_message",
            "quote: None",
            "mentions: None",
            "extras: &Default::default()",
        ),
        (
            "edit_message_rich",
            "quote: its_quote.as_ref()",
            "mentions: Some(&people)",
            "extras: &Default::default()",
        ),
        (
            "edit_message_with",
            "quote: its_quote.as_ref()",
            "mentions: Some(&people)",
            "extras: &changes",
        ),
    ] {
        let f = item(chat, &format!("    pub fn {edit}("), "\n    }\n");
        let e = item(f, "Some(crate::user_actions::Edit {", "}),");
        for part in [quote, mentions, extras] {
            assert!(e.contains(part), "{edit}: {part}: {e}");
        }
    }
    let with = item(chat, "    pub fn edit_message_with(", "\n    }\n");
    assert!(
        with.contains("added_files: lines.iter().map(|l| json!(l)).collect(),"),
        "a file still to upload counts as added: {with}"
    );
}

// What the next start sends of it (TASK-1204).
#[path = "user_actions_left_tests.rs"]
mod left;
