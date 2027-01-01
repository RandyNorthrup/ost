// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The keep-alives and their timing on Tokio's paused clock, with requests
//! that only note when they went, and the leg's requests against the local
//! HTTPS test server.

use super::*;
use crate::calling::after_loss::{LOSS_TESTS, in_line, losses, note_loss};
use crate::calling::outgoing::test_call;
use crate::test_support::{MockServer, Reply};
use std::collections::VecDeque;

const EVERY: Duration = Duration::from_secs(100);

/// A request that notes when it went (seconds since the test began) and
/// where, takes a while, and is answered with the next of `replies` (a
/// status that failed; none left: taken).
#[derive(Clone)]
struct Noted {
    url: &'static str,
    began: Instant,
    takes: Duration,
    sent: Arc<Mutex<Vec<(u64, &'static str)>>>,
    out: Arc<Mutex<(u32, u32)>>,
    kept: Arc<Mutex<u32>>,
    /// Updates are lost while it's out.
    loses: bool,
    /// The answers to the timer's own, each with the losses before it went.
    told: Arc<Mutex<Vec<(Value, u64)>>>,
    replies: Arc<Mutex<VecDeque<u16>>>,
    key: CallKey,
    /// What there is to say, what this one says, and what was said when.
    news: Arc<Mutex<u32>>,
    says: u32,
    said: Arc<Mutex<Vec<(u64, u32)>>>,
}

impl Noted {
    fn new(replies: &[u16]) -> Self {
        Self {
            url: "https://a/",
            began: Instant::now(),
            takes: Duration::ZERO,
            sent: Default::default(),
            out: Default::default(),
            kept: Default::default(),
            loses: false,
            told: Default::default(),
            replies: Arc::new(Mutex::new(replies.iter().copied().collect())),
            key: CallKey::default(),
            news: Default::default(),
            says: 0,
            said: Default::default(),
        }
    }

    fn at(&self, url: &'static str) -> Self {
        Self {
            url,
            ..self.clone()
        }
    }

    fn times(&self) -> Vec<u64> {
        lock(&self.sent).iter().map(|(at, _)| *at).collect()
    }
}

impl Kept for Noted {
    fn url(&self) -> &str {
        self.url
    }

    fn every(&self) -> Duration {
        EVERY
    }

    fn key(&self) -> &CallKey {
        &self.key
    }

    async fn post(&self) -> Result<Value> {
        let now = self.began.elapsed().as_secs();
        lock(&self.sent).push((now, self.url));
        lock(&self.said).push((now, self.says));
        {
            let mut out = lock(&self.out);
            out.0 += 1;
            out.1 = out.1.max(out.0);
        }
        tokio::time::sleep(self.takes).await;
        if self.loses {
            note_loss();
        }
        lock(&self.out).0 -= 1;
        match lock(&self.replies).pop_front() {
            Some(s) => {
                let status = reqwest::StatusCode::from_u16(s).unwrap();
                Err(Refused::new(status, format!("HTTP {s}")).into())
            }
            None => Ok(json!({ "from": self.url })),
        }
    }

    fn stops(status: Option<u16>) -> bool {
        !may_pass(status)
    }

    fn refreshed(self) -> Self {
        let says = *lock(&self.news);
        Self { says, ..self }
    }

    fn kept_alive(&self, answer: Value, asked: u64) {
        *lock(&self.kept) += 1;
        lock(&self.told).push((answer, asked));
    }
}

/// When the next keep-alive goes, once they were started: for the tests of
/// the calls that start them.
impl<R: Kept> Keeping<R> {
    fn next(&self) -> Option<Instant> {
        lock(&self.keeper.now).due.filter(|_| self.task.is_some())
    }
}

impl Leg {
    pub(crate) fn next_keep_alive(&self) -> Option<Instant> {
        self.keeping.next()
    }
}

impl Conversation {
    pub(crate) fn next_keep_alive(&self) -> Option<Instant> {
        self.keeping.next()
    }
}

impl JoinedLinks {
    pub(crate) fn next_keep_alive(&self) -> Option<Instant> {
        self.conversation.next_keep_alive()
    }
}

/// A call that keeps `r` alive from now on.
fn keeping(r: &Noted) -> Keeping<Noted> {
    let mut k = Keeping::default();
    k.keeper.keep(r.clone());
    k.start(Instant::now());
    k
}

async fn secs(s: u64) {
    tokio::time::sleep(Duration::from_secs(s)).await;
}

#[test]
fn the_periods_are_teams() {
    // 0.9 x callKeepAliveInterval; 45 s when the service says nothing.
    assert_eq!(leg_period(Some(600)), Duration::from_secs(540));
    assert_eq!(leg_period(Some(1800)), Duration::from_secs(1620));
    assert_eq!(leg_period(None), Duration::from_millis(40_500));
    // Never a storm, and never past what a timer takes.
    assert_eq!(leg_period(Some(0)), Duration::from_millis(13_500));
    assert_eq!(leg_period(Some(u64::MAX)), Duration::from_secs(77_760));
    // 2700 s less 10 to 20 whole percent.
    assert_eq!(conversation_period(10), Duration::from_secs(2430));
    assert_eq!(conversation_period(13), Duration::from_secs(2349));
    assert_eq!(conversation_period(20), Duration::from_secs(2160));
    let all: BTreeSet<u64> = (0..=255).map(jitter_percent).collect();
    assert_eq!(all, (10..=20).collect());
    // Picked once per call: a call's own stays.
    let c = Conversation::default();
    assert!((2160..=2430).contains(&c.every.as_secs()));
}

#[test]
fn a_failure_passes_or_is_for_good() {
    for s in [None, Some(401), Some(408), Some(429), Some(500), Some(503)] {
        assert!(may_pass(s), "{s:?}");
        assert!(!leg_gone(s), "{s:?}");
    }
    for s in [400, 403, 404, 410] {
        assert!(!may_pass(Some(s)), "{s}");
    }
    assert!(leg_gone(Some(404)) && leg_gone(Some(410)) && !leg_gone(Some(403)));
}

#[test]
fn the_interval_is_read_from_the_message_or_its_part() {
    let own = json!({ "callKeepAliveInterval": 60, "links": {} });
    assert_eq!(keep_alive_interval(&own), Some(60));
    let part = json!({ "debugContent": {}, "callAcceptance": { "callKeepAliveInterval": 90 } });
    assert_eq!(keep_alive_interval(&part), Some(90));
    assert_eq!(keep_alive_interval(&json!({ "links": {} })), None);
    assert_eq!(keep_alive_interval(&Value::Null), None);
}

#[tokio::test(start_paused = true)]
async fn each_answer_starts_the_time_anew() {
    let mut r = Noted::new(&[]);
    r.takes = Duration::from_secs(7);
    let k = keeping(&r);
    secs(250).await;
    // The second counts from the first's answer, not from its start.
    assert_eq!(r.times(), [100, 207]);
    assert_eq!(*lock(&r.kept), 2);
    // Another request's answer (a move to a new address) counts too.
    k.keeper.send(&r).await.unwrap();
    secs(101).await;
    assert_eq!(r.times(), [100, 207, 250, 357]);
    // (That one isn't the timer's.)
    secs(10).await;
    assert_eq!(*lock(&r.kept), 3);
}

/// What a keep-alive says is made up as it goes, not when the call got its
/// link or the last one was answered.
#[tokio::test(start_paused = true)]
async fn a_keep_alive_says_what_there_is_to_say_as_it_goes() {
    let r = Noted::new(&[503]);
    let k = keeping(&r);
    secs(50).await;
    *lock(&r.news) = 1;
    secs(60).await;
    *lock(&r.news) = 2;
    // Another request says its own.
    k.keeper.send(&r).await.unwrap();
    secs(40).await;
    *lock(&r.news) = 0;
    secs(100).await;
    assert_eq!(*lock(&r.said), [(100, 1), (110, 0), (210, 0)]);
    *lock(&r.news) = 3;
    secs(61).await;
    assert_eq!(lock(&r.said).last(), Some(&(310, 3)));
}

#[tokio::test(start_paused = true)]
async fn a_failure_that_may_pass_is_tried_at_the_next_time_and_one_for_good_stops() {
    let r = Noted::new(&[503, 429, 401, 403]);
    let k = keeping(&r);
    secs(1000).await;
    assert_eq!(r.times(), [100, 200, 300, 400]);
    // The link was dropped: nothing goes there any more, the same one given
    // again included.
    k.keeper.keep(r.clone());
    assert!(k.keeper.send(&r).await.is_err());
    secs(300).await;
    assert_eq!(r.times().len(), 4);
    // A new link (let in from the lobby, moved to another leg) is kept.
    k.keeper.keep(r.at("https://b/"));
    secs(150).await;
    assert_eq!(lock(&r.sent).last(), Some(&(1400, "https://b/")));
}

#[tokio::test(start_paused = true)]
async fn an_answer_from_the_link_before_says_nothing_of_the_new_one() {
    let mut r = Noted::new(&[404]);
    r.takes = Duration::from_secs(20);
    let k = keeping(&r);
    secs(110).await;
    // Out to a/ as the call moves to b/; a/ then says it's gone.
    k.keeper.keep(r.at("https://b/"));
    secs(120).await;
    assert_eq!(*lock(&r.sent), [(100, "https://a/"), (210, "https://b/")]);
    // And a request made for a/ isn't sent any more.
    assert!(k.keeper.send(&r).await.is_err());
    assert_eq!(r.times().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn an_overdue_keep_alive_goes_once() {
    let r = Noted::new(&[]);
    let _k = keeping(&r);
    tokio::task::yield_now().await;
    // The laptop slept through ten of them.
    tokio::time::advance(EVERY * 10).await;
    secs(50).await;
    assert_eq!(r.times(), [1000]);
    secs(51).await;
    assert_eq!(r.times(), [1000, 1100]);
}

#[tokio::test(start_paused = true)]
async fn never_two_at_once() {
    let mut r = Noted::new(&[]);
    r.takes = Duration::from_secs(30);
    let k = keeping(&r);
    secs(110).await;
    // A move while the keep-alive is out waits for its answer.
    k.keeper.send(&r).await.unwrap();
    assert_eq!(r.times(), [100, 130]);
    // The keep-alive that comes due while a move is out isn't sent after it:
    // the move's answer started the time anew.
    secs(90).await;
    r.takes = Duration::from_secs(30);
    k.keeper.send(&r).await.unwrap();
    secs(99).await;
    assert_eq!(r.times(), [100, 130, 250]);
    assert_eq!(lock(&r.out).1, 1);
}

/// A question on how the meeting stands waits for its turn as long as the
/// request before it takes, and has its whole time to be answered then: a
/// question never sent must never count as "asked, no answer". One that
/// went and isn't answered in time does (TASK-1221).
#[tokio::test(start_paused = true)]
async fn a_question_never_sent_never_counts_as_asked_without_an_answer() {
    let limit = Some(Duration::from_secs(20));
    let slow = Noted {
        takes: Duration::from_secs(90),
        ..Noted::new(&[])
    };
    let k = keeping(&slow);
    let before = {
        let (keeper, r) = (k.keeper.clone(), slow.clone());
        tokio::spawn(async move { keeper.send(&r).await })
    };
    secs(1).await;
    let question = Noted {
        takes: Duration::from_secs(5),
        ..slow.clone()
    };
    // (Said once it isn't out in time, and only then.)
    let late = Mutex::new(0);
    let (went, by) = (Went::default(), Instant::now() + Duration::from_secs(60));
    let asked = k.keeper.send_within(&question, limit, &went);
    let answer = in_line(&went, by, asked, async {
        assert!(!went.get() && slow.times() == [0], "still in line");
        *lock(&late) += 1;
    })
    .await;
    assert!(answer.is_ok(), "{answer:?}");
    assert!(went.get());
    assert_eq!(*lock(&late), 1);
    assert!(before.await.unwrap().is_ok());
    assert_eq!(slow.times(), [0, 90]);
    let unanswered = Noted {
        takes: Duration::from_secs(21),
        ..slow.clone()
    };
    let (went, by) = (Went::default(), Instant::now() + Duration::from_secs(10));
    let asked = k.keeper.send_within(&unanswered, limit, &went);
    let e = in_line(&went, by, asked, async { *lock(&late) += 1 })
        .await
        .expect_err("it takes longer than that");
    assert_eq!(*lock(&late), 1, "it had gone");
    assert_eq!(e.to_string(), "no answer in time");
    assert_eq!(slow.times(), [0, 90, 95]);
}

/// What a keep-alive is answered counts from when it went: updates lost
/// while it's out may be newer than the answer. One that failed says
/// nothing (TASK-1221).
#[tokio::test(start_paused = true)]
async fn a_keep_alives_answer_is_told_with_the_losses_before_it_went() {
    let _one = LOSS_TESTS.lock().await;
    let r = Noted {
        loses: true,
        ..Noted::new(&[503])
    };
    let before = losses();
    let _k = keeping(&r);
    secs(101).await;
    assert_eq!((r.times(), lock(&r.told).len()), (vec![100], 0));
    secs(100).await;
    assert_eq!(r.times(), [100, 200]);
    assert_eq!(
        *lock(&r.told),
        [(json!({ "from": "https://a/" }), before + 1)]
    );
    assert_eq!(losses(), before + 2);
}

#[tokio::test(start_paused = true)]
async fn nothing_goes_once_the_call_ended() {
    let mut r = Noted::new(&[]);
    r.takes = Duration::from_secs(30);
    let k = keeping(&r);
    secs(110).await;
    // One is out, a move waits behind it, and the call is hung up.
    let (keeper, waiting) = (k.keeper.clone(), r.clone());
    let moved = tokio::spawn(async move { keeper.send(&waiting).await });
    tokio::task::yield_now().await;
    let keeper = k.keeper.clone();
    k.end();
    let e = moved.await.unwrap().unwrap_err();
    assert!(e.to_string().contains("the call ended"), "{e}");
    secs(1000).await;
    assert_eq!(r.times(), [100]);
    // Nor is a link taken up that comes after the end.
    keeper.keep(r.at("https://b/"));
    assert!(keeper.request().is_none());
    // Dropped (the other side hung up) is ended too.
    let r = Noted::new(&[]);
    drop(keeping(&r));
    secs(1000).await;
    assert!(r.times().is_empty());
}

// --- The leg --------------------------------------------------------------

fn base(n: u32) -> Base {
    (format!("https://t/{n}/x1/"), format!("ep-{n}"))
}

#[test]
fn the_leg_is_told_once_per_address() {
    let mut at = LegAt {
        taken: base(1),
        asked: None,
    };
    assert!(!at.owes(&base(1), "a"));
    assert!(at.owes(&base(2), "a"));
    at.asked = Some((base(2), "a".into()));
    // Asked: not again, answered or not.
    assert!(!at.owes(&base(2), "a"));
    // The call moved to another leg before the old one took it.
    assert!(at.owes(&base(2), "b"));
    at.taken = base(2);
    assert!(!at.owes(&base(2), "b"));
    // The next address, and back to the first one.
    assert!(at.owes(&base(3), "b"));
    at.asked = Some((base(3), "b".into()));
    assert!(at.owes(&base(2), "b"));
}

fn keys(v: &Value) -> Vec<&str> {
    v.as_object().unwrap().keys().map(String::as_str).collect()
}

#[test]
fn only_the_callbacks_a_call_gave_are_given_again() {
    // A meeting's: its invitation's and its Trouter reply's.
    let b = Given::placed(false).body(&base(2));
    let mut links = keys(&b["callParticipantUpdate"]["links"]);
    links.sort();
    assert_eq!(
        links,
        [
            "acceptance",
            "balanceUpdate",
            "controlVideoStreaming",
            "csrcInfo",
            "dominantSpeakerInfo",
            "end",
            "mediaAnswer",
            "mediaRenegotiation",
            "progress",
            "redirection",
            "replacement",
            "retargetCompletion",
            "transfer",
        ]
    );
    assert_eq!(
        b["callParticipantUpdate"]["links"]["end"],
        trouter_callback(&base(2).0, "ep-2", "call/end/")
    );
    assert_eq!(
        keys(&b["callParticipantUpdate"]["clientContentForMediaController"]).len(),
        3
    );
    // An answered 1:1 call's: what it gave, a later hold's included, and
    // neither a conversation's, nor Teams' "call", nor one unknown.
    let given = Given::default();
    for p in [
        "call/end/",
        "call/transfer/",
        "call/updateMediaDescriptions/",
        "conversation/conversationEnd/",
        "call/nonsense/",
    ] {
        given.note(p);
    }
    let links = |g: &Given| {
        let b = g.body(&base(2));
        let mut k: Vec<String> = keys(&b["callParticipantUpdate"]["links"])
            .iter()
            .map(|k| k.to_string())
            .collect();
        k.sort();
        k
    };
    assert_eq!(links(&given), ["end", "transfer"]);
    given.note("call/holdCompletion/");
    assert_eq!(links(&given), ["end", "holdCompletion", "transfer"]);
    let b = given.body(&base(2));
    assert_eq!(
        b["callParticipantUpdate"]["clientContentForMediaController"],
        json!({})
    );
}

/// What `Given::placed` lists is what OST's requests really register.
#[tokio::test]
async fn a_placed_calls_callbacks_are_those_its_requests_gave() {
    let server = MockServer::start();
    let to = base(1);
    let params = crate::calling::signaling::ConversationCallParams {
        ic3_token: "ic3",
        trouter_surl: &to.0,
        caller_mri: "8:orgid:me",
        caller_display_name: "Test User",
        endpoint_id: &to.1,
        participant_id: "p",
        thread_id: "19:x@thread.v2",
        chain_id: "c",
        message_id: "m",
        caller_oid: "o",
        tenant_id: "t",
    };
    let http = crate::auth::token_hosts::http_client();
    server.json("POST", test_call::CONV, 200, json!({}));
    server.json("POST", test_call::LEG, 200, json!({}));
    let _ =
        crate::calling::signaling::create_1to1_call(&http, test_call::CONV, &params, "v=0").await;
    crate::calling::signaling::acknowledge_call_acceptance(&http, test_call::LEG, &params)
        .await
        .unwrap();
    let invited = server.requests_to(test_call::CONV)[0].json()["callInvitation"].clone();
    let acknowledged =
        server.requests_to(test_call::LEG)[0].json()["callAcceptanceAcknowledgement"].clone();
    let reply = crate::trouter::acceptance_ack_body(&to.0, &to.1);
    // Every `call/<key>/` URL in a request's `links` and media controller.
    let gave = |bodies: &[&Value]| -> BTreeSet<String> {
        bodies
            .iter()
            .flat_map(|b| ["links", "clientContentForMediaController"].map(|part| &b[part]))
            .filter_map(Value::as_object)
            .flat_map(|o| o.keys().cloned())
            .filter(|k| !["call", "updateMediaDescriptions"].contains(&k.as_str()))
            .collect()
    };
    let given = |acknowledged: bool| -> BTreeSet<String> {
        let g = Given::placed(acknowledged);
        let keys = lock(&g.0);
        keys.iter().map(|k| k.to_string()).collect()
    };
    let reply = &reply["callAcceptanceAcknowledgement"];
    assert_eq!(gave(&[&invited, reply]), given(false));
    assert_eq!(gave(&[&invited, reply, &acknowledged]), given(true));
}

fn test_leg(url: &str, interval: Option<u64>) -> Leg {
    let mut leg = Leg::new(base(1), Given::placed(false));
    let http = crate::auth::token_hosts::http_client();
    leg.at_link(url, interval, &http, &CallKey::for_tests("test-skype"));
    leg
}

/// The timer's own request, now (no wait on the clock).
async fn beat<R: Kept>(k: &Keeper<R>) {
    {
        let mut now = lock(&k.now);
        now.started = true;
        now.due = now.request.as_ref().map(|_| Instant::now());
    }
    k.beat().await;
}

#[tokio::test]
async fn keep_alives_use_the_stored_token_and_stop_once_the_leg_is_gone() {
    let server = MockServer::start();
    // The stored sign-in's Skype token is "test-skype"; the call started
    // with an older one, which keep-alives no longer send.
    server.sign_in();
    let url = test_call::leg("callLeg");
    server.sequence(
        "POST",
        &url,
        vec![
            Reply::json(200, json!({})),
            Reply::json(503, json!({})),
            Reply::json(404, json!({})),
        ],
    );
    let mut leg = Leg::default();
    let key = CallKey::of_store().with_own(crate::auth::StoredToken::new(
        "token-at-answer".into(),
        Some(3600),
    ));
    let http = crate::auth::token_hosts::http_client();
    leg.at_link(&url, Some(600), &http, &key);
    for _ in 0..5 {
        beat(&leg.keeping.keeper).await;
    }
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 3, "stopped by the 404");
    for r in &sent {
        assert_eq!(r.header("x-skypetoken"), Some("test-skype"));
        // Teams' ordinary one.
        assert_eq!(r.json(), json!({ "callParticipantUpdate": {} }));
    }
    // A leg that isn't a Teams service gets nothing.
    leg.at_link("https://evil.example/leg", None, &http, &key);
    beat(&leg.keeping.keeper).await;
    assert!(server.requests_to("https://evil.example/").is_empty());
}

#[tokio::test]
async fn a_leg_of_a_sign_in_that_is_gone_gets_no_other_accounts_token() {
    let server = MockServer::start();
    // Another account signed in, and the call's own token is over.
    server.sign_in();
    let url = test_call::leg("callLeg");
    let mut leg = Leg::default();
    let http = crate::auth::token_hosts::http_client();
    leg.at_link(&url, None, &http, &CallKey::new(None, None));
    beat(&leg.keeping.keeper).await;
    let update = leg.update_for(&base(2)).expect("an update");
    assert!(update.send().await.is_err());
    assert!(server.requests().is_empty());
    // (It may come back: the timer goes on.)
    assert!(leg.keeping.keeper.request().is_some());
}

#[tokio::test]
async fn a_401_renews_the_calls_own_sign_in() {
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let url = test_call::leg("callLeg");
    server.json("POST", &url, 401, json!({}));
    let leg = test_leg(&url, None);
    beat(&leg.keeping.keeper).await;
    let others = |s: &MockServer| {
        s.requests()
            .iter()
            .filter(|r| !r.url.starts_with(&url))
            .count()
    };
    let renewals = others(&server);
    assert!(renewals > 0, "nothing asked for a new token");
    // Another account's isn't the call's to renew.
    let mut other = Leg::default();
    let own = crate::auth::StoredToken::new("own".into(), Some(3600));
    let http = crate::auth::token_hosts::http_client();
    other.at_link(&url, None, &http, &CallKey::new(None, Some(own)));
    beat(&other.keeping.keeper).await;
    assert_eq!(server.requests_to(&url).len(), 2);
    assert_eq!(others(&server), renewals);
}

#[tokio::test]
async fn the_leg_takes_the_callbacks_at_a_new_address_once() {
    let server = MockServer::start();
    server.sign_in();
    let url = test_call::leg("callLeg");
    server.json("POST", &url, 200, json!({}));
    let mut leg = test_leg(&url, None);
    assert!(!leg.behind(&base(1)) && leg.update_for(&base(1)).is_none());
    assert!(leg.behind(&base(2)));
    let update = leg.update_for(&base(2)).expect("an update");
    assert!(!leg.behind(&base(2)) && leg.update_for(&base(2)).is_none());
    update.send().await.unwrap();
    assert_eq!(
        server.requests_to(&url)[0].json(),
        Given::placed(false).body(&base(2))
    );
    // The leg took it: the call's next leg isn't told again (the service
    // moved the call with its callbacks).
    let http = crate::auth::token_hosts::http_client();
    let key = CallKey::for_tests("test-skype");
    leg.at_link(&test_call::leg("callLeg2"), None, &http, &key);
    assert!(!leg.behind(&base(2)));
    // Moved while the next address is asked: the new leg is, not the old.
    let late = leg.update_for(&base(3)).expect("an update");
    leg.at_link(&test_call::leg("callLeg3"), None, &http, &key);
    assert!(late.send().await.is_err());
    assert!(server.requests_to(&test_call::leg("callLeg2")).is_empty());
    assert!(leg.behind(&base(3)));
    let update = leg.update_for(&base(3)).expect("an update");
    // The call ends first: nothing goes.
    leg.end();
    assert!(update.send().await.is_err());
    drop(leg);
    assert!(update.send().await.is_err());
    assert!(server.requests_to(&test_call::leg("callLeg3")).is_empty());
}

/// This thread's live push address, [`base`]'s; none again afterwards.
struct Live;

impl Live {
    fn at(n: u32) -> Self {
        let at = (format!("https://t/{n}/"), format!("ep-{n}"));
        crate::trouter::test_endpoint::set(Some(at));
        Self
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        crate::trouter::test_endpoint::set(None);
    }
}

/// The bodies the leg at `url` was sent.
fn sent_to(server: &MockServer, url: &str) -> Vec<Value> {
    server.requests_to(url).iter().map(|r| r.json()).collect()
}

/// Both tries of a move failed: the next keep-alives name the callbacks at
/// the new address until one is answered, and are empty again then.
#[tokio::test]
async fn a_leg_that_missed_a_new_address_is_told_with_its_keep_alive() {
    let server = MockServer::start();
    server.sign_in();
    let url = test_call::leg("callLeg");
    let replies = [503, 503, 503, 200, 200].map(|s| Reply::json(s, json!({})));
    server.sequence("POST", &url, replies.into());
    let leg = test_leg(&url, None);
    let _live = Live::at(2);
    let update = leg.update_for(&base(2)).expect("an update");
    assert!(update.send().await.is_err() && update.send().await.is_err());
    for _ in 0..3 {
        beat(&leg.keeping.keeper).await;
    }
    let told = Given::placed(false).body(&base(2));
    let empty = json!({ "callParticipantUpdate": {} });
    let sent = sent_to(&server, &url);
    assert_eq!(sent.len(), 5);
    assert_eq!(sent[2..4], [told.clone(), told], "the leg isn't told");
    assert_eq!(sent[4], empty, "it's told again");
    assert!(!leg.behind(&base(2)));
}

/// The call moved to another leg before the old one took the new address:
/// the new leg's keep-alive tells it, if nothing else did yet.
#[tokio::test]
async fn the_next_leg_is_told_what_the_last_one_missed() {
    let server = MockServer::start();
    server.sign_in();
    let (old, new) = (test_call::leg("callLeg"), test_call::leg("callLeg2"));
    server.json("POST", &old, 503, json!({}));
    server.json("POST", &new, 200, json!({}));
    let mut leg = test_leg(&old, None);
    let _live = Live::at(2);
    let update = leg.update_for(&base(2)).expect("an update");
    assert!(update.send().await.is_err());
    let http = crate::auth::token_hosts::http_client();
    leg.at_link(&new, None, &http, &CallKey::for_tests("test-skype"));
    beat(&leg.keeping.keeper).await;
    let told = Given::placed(false).body(&base(2));
    assert_eq!(sent_to(&server, &new), [told]);
    assert!(!leg.behind(&base(2)), "asked once more for nothing");
}

/// The address the leg missed is OST's no more, or there's none: the
/// keep-alive doesn't name it. Nor does anything go once the call ended.
#[tokio::test]
async fn a_missed_address_that_changed_again_is_never_named() {
    let server = MockServer::start();
    server.sign_in();
    let url = test_call::leg("callLeg");
    server.json("POST", &url, 503, json!({}));
    let leg = test_leg(&url, None);
    let live = Live::at(2);
    let update = leg.update_for(&base(2)).expect("an update");
    assert!(update.send().await.is_err());
    let empty = json!({ "callParticipantUpdate": {} });
    let last = || sent_to(&server, &url).pop().unwrap();
    drop(live);
    beat(&leg.keeping.keeper).await;
    assert_eq!(last(), empty, "with no push channel");
    // Another session, or this one's endpoint id changed.
    for (surl, epid) in [("https://t/3/", "ep-3"), ("https://t/2/", "ep-3")] {
        let at = (surl.to_string(), epid.to_string());
        crate::trouter::test_endpoint::set(Some(at));
        beat(&leg.keeping.keeper).await;
        assert_eq!(last(), empty, "OST isn't there any more ({surl} {epid})");
    }
    assert!(leg.behind(&base(3)));
    // Back there: it's still owed.
    let _live = Live::at(2);
    beat(&leg.keeping.keeper).await;
    assert_eq!(last(), Given::placed(false).body(&base(2)));
    let sent = server.requests_to(&url).len();
    assert_eq!(sent, 5);
    leg.end();
    beat(&leg.keeping.keeper).await;
    assert_eq!(server.requests_to(&url).len(), sent, "after the call's end");
}

#[tokio::test]
async fn a_leg_that_comes_later_is_told_then() {
    let _server = MockServer::start();
    let mut leg = Leg::new(base(1), Given::placed(false));
    // No callLeg link yet: nothing to ask, and nothing marked as asked.
    assert!(!leg.behind(&base(2)) && leg.update_for(&base(2)).is_none());
    let http = crate::auth::token_hosts::http_client();
    let key = CallKey::for_tests("test-skype");
    leg.at_link(&test_call::leg("callLeg"), Some(120), &http, &key);
    assert!(leg.behind(&base(2)));
    assert!(leg.update_for(&base(2)).is_some());
    // A later leg without an interval of its own keeps the one before.
    leg.at_link(&test_call::leg("callLeg2"), None, &http, &key);
    let kept = leg.keeping.keeper.request().unwrap();
    assert_eq!(kept.every, Duration::from_secs(108));
}

/// The hang-up of a leg at `url`, held by the server: the first channel hears
/// when it got there, the second has it answered.
pub(in crate::calling) fn held_hang_up(
    server: &MockServer,
    url: &str,
) -> (
    tokio::sync::mpsc::UnboundedReceiver<()>,
    std::sync::mpsc::Sender<()>,
) {
    let (there, arrived) = tokio::sync::mpsc::unbounded_channel();
    let (answer, told) = std::sync::mpsc::channel::<()>();
    let told = Mutex::new(told);
    server.on("DELETE", url, move |_| {
        let _ = there.send(());
        let _ = lock(&told).recv();
        Reply::json(200, json!({}))
    });
    (arrived, answer)
}

/// `what` within ten seconds, or the test fails naming what didn't come (it
/// would wait for ever for a hang-up that never went).
pub(in crate::calling) async fn within<T>(what: &str, f: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(10), f)
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for {what}"))
}

/// Not once the hang-up is on its way, before its answer comes too.
#[tokio::test]
async fn nothing_goes_while_the_hang_up_is_out() {
    let server = MockServer::start();
    server.sign_in();
    let url = test_call::leg("callLeg");
    server.json("POST", &url, 200, json!({}));
    let c = test_call::call();
    let update = c
        .leg_update_for("https://t/new/", "ep-2")
        .expect("an update");
    let (mut arrived, answer) = held_hang_up(&server, &url);
    let hung_up = tokio::spawn(c.hang_up());
    within("the hang-up at the server", arrived.recv())
        .await
        .expect("the hang-up");
    let sent = within("the update's refusal", update.send()).await;
    assert!(sent.is_err());
    answer.send(()).unwrap();
    let hung_up = within("the end of the hang-up", hung_up).await;
    hung_up.unwrap().unwrap();
    assert_eq!(server.requests_to(&url).len(), 1, "the hang-up alone");
}

// --- The conversation -----------------------------------------------------

/// The keep-alive is the whole UpdateConversationLinks (Teams 26334), at the
/// call's newest address, and the first answered there is noted as a move.
#[tokio::test]
async fn the_conversations_keep_alive_is_the_whole_request() {
    let server = MockServer::start();
    server.sign_in();
    let link = test_call::l("notificationLinks");
    server.sequence(
        "POST",
        &link,
        vec![
            Reply::json(503, json!({})),
            Reply::json(200, json!({ "roster": { "sequence": 1326 } })),
            Reply::json(200, json!({ "roster": { "sequence": 1326 } })),
        ],
    );
    // (The process's: other tests' calls may be told of there too.)
    let mut made_good = made_good();
    let mut told = || {
        std::iter::from_fn(|| made_good.try_recv().ok())
            .filter(|m| m.answer["roster"]["sequence"] == 1326)
            .map(|m| m.tag)
            .collect::<Vec<_>>()
    };
    let mut c = test_call::call();
    let session = "https://pub-ent-usea-02-t.trouter.teams.microsoft.com/v4/f/def/";
    let moved = c.links_update_for(session, "ep-2").expect("an update");
    // The move failed; the keep-alive takes the callbacks there.
    assert!(moved.send().await.is_err());
    assert_eq!(c.relinks(), 0);
    assert!(told().is_empty(), "a move that failed");
    let keeper = moved.keeper.upgrade().expect("the call's");
    beat(&keeper).await;
    assert_eq!(told(), [c.call_tag()], "nobody hears that it was made good");
    let sent = server.requests_to(&link);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].json(), *moved.body());
    assert!(sent[1].json()["links"]["conversationEnd"].is_string());
    assert_eq!(c.relinks(), 1);
    // The next one is no news.
    beat(&keeper).await;
    assert_eq!(server.requests_to(&link).len(), 3);
    assert!(told().is_empty(), "made good twice");
    // Refused for good: the link is dropped, and nothing goes there again.
    server.json("POST", &link, 404, json!({}));
    beat(&keeper).await;
    beat(&keeper).await;
    assert!(c.links_update_here().unwrap().send().await.is_err());
    assert_eq!(server.requests_to(&link).len(), 4);
    // Hanging up ends it (this call's leg answers).
    drop(keeper);
    server.json("DELETE", &test_call::leg("callLeg"), 200, json!({}));
    let mut c = test_call::call();
    let update = c.links_update_for(session, "ep-2").unwrap();
    let leg = c.leg_update_for(session, "ep-2").unwrap();
    c.hang_up().await.unwrap();
    assert!(update.send().await.is_err() && leg.send().await.is_err());
    assert_eq!(server.requests_to(&link).len(), 4);
}

/// What the conversation answers to its keep-alive reaches the app, with
/// the call's tag: it says how the meeting stands as any other such answer
/// does (TASK-1221).
#[tokio::test]
async fn a_conversations_keep_alive_answer_reaches_the_app() {
    static TOLD: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());
    tell_keep_alive_answers_to(|tag, answer, _| lock(&TOLD).push((tag.to_string(), answer)));
    let server = MockServer::start();
    server.sign_in();
    let link = test_call::l("notificationLinks");
    // (Other tests' keep-alives are told too: this answer is this test's.)
    let says = json!({ "subject": "told-test", "meetingDetails": {
        "meetingCapability": { "maskIdentitiesForRole": "Attendee" } } });
    server.sequence(
        "POST",
        &link,
        vec![
            Reply::json(503, says.clone()),
            Reply::json(200, says.clone()),
        ],
    );
    let c = test_call::call();
    let update = c.links_update_here().expect("an update");
    let keeper = update.keeper.upgrade().expect("the call's");
    let told = || {
        let told = lock(&TOLD);
        told.iter()
            .filter(|(_, answer)| *answer == says)
            .map(|(tag, _)| tag.clone())
            .collect::<Vec<_>>()
    };
    beat(&keeper).await;
    assert!(told().is_empty(), "refused");
    beat(&keeper).await;
    assert_eq!(told(), [c.call_tag()]);
    assert_eq!(server.requests_to(&link).len(), 2);
}
