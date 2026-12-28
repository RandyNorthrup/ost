// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat opened while the chat service holds calls (TASK-1029): it loads
//! by itself when the hold ends, once, and only while it is the open chat
//! under the same sign-in. The loads run against the engine's local test
//! server; the clock stands still but for the steps a test takes.

use super::super::{RowNow, load_messages, messages_loads};
use super::*;
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use teams_cli::api::client::chat_gate;
use teams_cli::test_support::{MockServer, Reply};
use tokio::sync::mpsc;

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";

thread_local! {
    /// The sign-in now, of this test alone.
    static SESSION: Cell<u64> = const { Cell::new(1) };
}

fn session() -> u64 {
    SESSION.with(Cell::get)
}

fn page(chat: &str) -> String {
    let seg = api::path_segment(chat);
    format!("{CHAT_SVC}/v1/users/ME/conversations/{seg}/messages")
}

/// What the window's thread is handed back.
enum Event {
    Loaded(String, u64, anyhow::Result<()>),
    RetryDue(String, u64, u64),
}

/// The window's part of a chat's loads, as ChatBackend has it (its QObject
/// needs a Qt event loop): `select_chat`, `start_messages_load_as` and
/// `schedule_messages_retry` over the same state and decisions.
struct Window {
    server: MockServer,
    rust: ChatRust,
    queue: mpsc::UnboundedSender<Event>,
    events: mpsc::UnboundedReceiver<Event>,
    /// The chats whose messages were shown, in order.
    shown: Vec<String>,
    /// Retries whose time came.
    retries: usize,
    /// What a load on its way since the last visit may have missed.
    missed: bool,
    /// The loads' and retries' tasks, ended with the window.
    tasks: std::cell::RefCell<Vec<tokio::task::JoinHandle<()>>>,
    /// While it runs the paused clock never moves by itself (a request on
    /// its way would jump to its timeout).
    _still: std::sync::mpsc::Sender<()>,
}

impl Window {
    fn new() -> Self {
        let server = MockServer::start();
        server.sign_in();
        let (still, held) = std::sync::mpsc::channel::<()>();
        tokio::task::spawn_blocking(move || held.recv());
        let (queue, events) = mpsc::unbounded_channel();
        Self {
            server,
            rust: ChatRust::default(),
            queue,
            events,
            shown: Vec::new(),
            retries: 0,
            missed: false,
            tasks: Default::default(),
            _still: still,
        }
    }

    /// `chat`'s page answered with each of `replies` in turn.
    fn answers(&self, chat: &str, replies: Vec<Reply>) {
        self.server.sequence("GET", &page(chat), replies);
    }

    /// The chat service holds calls for `secs` from now.
    fn hold(&self, secs: u64) {
        chat_gate::note(CHAT_SVC, 429, Some(std::time::Duration::from_secs(secs)));
    }

    /// How often `chat`'s page was asked for.
    fn asked(&self, chat: &str) -> usize {
        self.server.requests_to(&page(chat)).len()
    }

    fn loads(&self, chat: &str) -> bool {
        self.rust.messages_loads.runs(chat, session())
    }

    fn select(&mut self, chat: &str) {
        let missed = self.missed;
        let start =
            self.rust
                .messages_loads
                .open(chat, session(), messages_loads::Mark::default(), |_| missed);
        self.rust.messages_loading = !chat.is_empty();
        self.rust.select_for_tests(chat);
        self.rust.messages_failures = 0;
        self.rust.drop_messages_retry();
        if let Some(start) = start {
            self.run(chat.to_string(), start);
        }
    }

    /// The open chat asked for again (a push, its retry, one more after a
    /// load).
    fn reload(&mut self) {
        let chat = self.rust.current_chat_id.to_string();
        let mark = messages_loads::Mark::default();
        let start = self.rust.messages_loads.again(&chat, session(), true, mark);
        if let Some(start) = start {
            self.rust.drop_messages_retry();
            self.rust.messages_loading = true;
            self.run(chat, start);
        }
    }

    fn run(&self, chat: String, start: messages_loads::Start) {
        let queue = self.queue.clone();
        let task = tokio::spawn(async move {
            let load = load_messages(chat.clone(), false, false, RowNow::default());
            let r = messages_loads::run(start.leave, session, load).await;
            let _ = queue.send(Event::Loaded(chat, start.number, r.map(|_| ())));
        });
        self.tasks.borrow_mut().push(task);
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::RetryDue(chat, seq, asked) => {
                self.retries += 1;
                if messages_retry_due(&self.rust, &chat, seq, asked, session()) {
                    self.reload();
                }
            }
            Event::Loaded(chat, number, result) => {
                let Some(done) = self.rust.messages_loads.done(number) else {
                    return;
                };
                self.rust.messages_loading = false;
                if self.rust.current_chat_id.to_string() != chat {
                    return;
                }
                match result {
                    _ if done.stale => {}
                    Ok(()) => {
                        self.shown.push(chat);
                        self.rust.messages_failures = 0;
                        self.rust.drop_messages_retry();
                    }
                    Err(e) => {
                        self.rust.messages_failures += 1;
                        if let Some(wait) = messages_retry_wait(&e, self.rust.messages_failures) {
                            self.retry_in(chat, wait);
                        }
                    }
                }
                if done.again || done.again_full {
                    self.reload();
                }
            }
        }
    }

    fn retry_in(&mut self, chat: String, wait: std::time::Duration) {
        let seq = self.rust.messages_retry_seq + 1;
        self.rust.messages_retry_seq = seq;
        let (queue, asked) = (self.queue.clone(), session());
        let task = tokio::spawn(async move {
            tokio::time::sleep(wait).await;
            let _ = queue.send(Event::RetryDue(chat, seq, asked));
        });
        self.tasks.borrow_mut().push(task);
    }

    /// As the app leaves an account: no chat open, another sign-in number.
    fn sign_out(&mut self) {
        SESSION.with(|s| s.set(s.get() + 1));
        self.rust.current_chat_id = QString::default();
    }

    /// Let everything that can go on without the clock do so.
    async fn settle(&mut self) {
        for _ in 0..200 {
            tokio::task::yield_now().await;
            while let Ok(e) = self.events.try_recv() {
                self.handle(e);
            }
        }
    }

    /// The clock moves `secs` on.
    async fn pass(&mut self, secs: u64) {
        self.settle().await;
        tokio::time::advance(std::time::Duration::from_secs(secs)).await;
        self.settle().await;
    }

    /// Wait for the test server's answers, the clock standing still, until
    /// `done`. (The minute only ends a test that would wait for ever.)
    async fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        let started = std::time::Instant::now();
        while !done(self) {
            assert!(started.elapsed().as_secs() < 60, "never: {what}");
            self.settle().await;
        }
    }
}

/// Its tasks end before its test server goes: one left over (a failed test's)
/// would ask the real service.
impl Drop for Window {
    fn drop(&mut self) {
        self.tasks.borrow().iter().for_each(|t| t.abort());
    }
}

fn throttled(secs: u64) -> Reply {
    Reply::json(429, json!({ "errorCode": 429 })).header("Retry-After", &secs.to_string())
}

fn fine() -> Reply {
    Reply::json(200, json!({ "messages": [], "_metadata": {} }))
}

/// A hold the load waits out itself (up to 30 s), and a longer one it is
/// refused in, asked again by the pane: nothing goes before the hold ends,
/// then the chat loads by itself, once.
#[tokio::test(start_paused = true)]
async fn throttled_then_fine_loads_by_itself_once() {
    for (hold, chat) in [
        (20, "19:held-short@thread.v2"),
        (60, "19:held-long@thread.v2"),
    ] {
        let mut w = Window::new();
        w.answers(chat, vec![fine()]);
        w.hold(hold);
        w.select(chat);
        w.pass(hold - 1).await;
        assert_eq!(w.asked(chat), 0, "{hold} s: asked during the hold");
        w.pass(4).await;
        w.until("shown", |w| !w.shown.is_empty()).await;
        assert_eq!(w.shown, [chat]);
        assert_eq!(w.asked(chat), 1, "{hold} s");
        // Nothing more is on its way.
        w.pass(3600).await;
        assert_eq!((w.asked(chat), w.loads(chat)), (1, false), "{hold} s");
    }
}

/// Another chat opened, or none, while it waits: it isn't asked for when
/// the hold ends.
#[tokio::test(start_paused = true)]
async fn a_chat_left_while_waiting_is_never_asked_for() {
    let (left, other) = ("19:held-left@thread.v2", "19:held-stay@thread.v2");
    for (hold, next) in [(20, other), (20, ""), (60, other), (60, "")] {
        let mut w = Window::new();
        w.answers(left, vec![fine()]);
        w.answers(other, vec![fine()]);
        w.hold(hold);
        w.select(left);
        w.pass(5).await;
        w.select(next);
        w.pass(hold).await;
        w.until("the wait over", |w| {
            !w.loads(left) && (next.is_empty() || w.shown == [other])
        })
        .await;
        assert_eq!(w.asked(left), 0, "{hold} s, then {next:?}");
        assert!(!w.rust.messages_loading, "nothing loads for the open chat");
    }
}

/// Signed out while it waits: nothing is asked under the sign-in that
/// ended. Another account signed in, the same chat opened in its window:
/// its own load, one, and never the first one's.
#[tokio::test(start_paused = true)]
async fn signed_out_while_waiting_nothing_is_asked() {
    let chat = "19:held-out@thread.v2";
    for hold in [20, 60] {
        for signs_in in [false, true] {
            let mut w = Window::new();
            w.answers(chat, vec![fine()]);
            w.hold(hold);
            w.select(chat);
            w.pass(5).await;
            let first = session();
            w.sign_out();
            if signs_in {
                w.select(chat);
                w.settle().await;
            }
            w.pass(hold).await;
            w.until("the waits over", |w| {
                !w.rust.messages_loads.runs(chat, first) && w.shown.len() == usize::from(signs_in)
            })
            .await;
            assert_eq!(
                w.asked(chat),
                usize::from(signs_in),
                "{hold} s, signed in again: {signs_in}"
            );
        }
    }
}

/// Forbidden and not found: waiting won't change them, so they're asked
/// once, also when that answer only came after a hold.
#[tokio::test(start_paused = true)]
async fn forbidden_and_not_found_are_never_asked_again() {
    for (status, chat) in [
        (403, "19:held-403@thread.v2"),
        (404, "19:held-404@thread.v2"),
    ] {
        for hold in [0, 20] {
            let mut w = Window::new();
            w.answers(chat, vec![Reply::json(status, json!({})), fine()]);
            if hold > 0 {
                w.hold(hold);
            }
            w.select(chat);
            w.pass(hold).await;
            w.until("refused", |w| w.rust.messages_failures == 1).await;
            assert_eq!(w.asked(chat), 1, "{status}");
            for _ in 0..60 {
                w.pass(60).await;
            }
            assert_eq!(
                (w.asked(chat), w.loads(chat), w.retries),
                (1, false, 0),
                "{status} asked again"
            );
        }
    }
}

/// Opened, left and opened again during one hold: one load, not one per
/// open, and the chat between isn't asked for.
#[tokio::test(start_paused = true)]
async fn opened_left_and_opened_again_in_one_hold_loads_once() {
    let (chat, other) = ("19:held-again@thread.v2", "19:held-between@thread.v2");
    for (hold, between) in [(20, other), (20, ""), (60, other)] {
        let mut w = Window::new();
        w.answers(chat, vec![fine()]);
        w.answers(other, vec![fine()]);
        w.hold(hold);
        w.select(chat);
        w.pass(4).await;
        w.select(between);
        w.pass(4).await;
        w.select(chat);
        assert!(w.rust.messages_loading, "the open chat loads");
        w.pass(hold - 6).await;
        w.until("shown, and nothing waits", |w| {
            !w.shown.is_empty() && !w.loads(chat) && !w.loads(other)
        })
        .await;
        w.pass(3600).await;
        assert_eq!(w.asked(chat), 1, "{hold} s, {between:?} between: loads");
        assert_eq!(w.asked(other), 0, "{hold} s: the chat between");
        assert_eq!(w.shown, [chat]);
    }
}

/// The hold extended by a second 429 as it ends: waited out too, then the
/// chat loads.
#[tokio::test(start_paused = true)]
async fn a_hold_extended_by_a_second_429_is_waited_out_too() {
    for (hold, chat) in [
        (20, "19:held-more@thread.v2"),
        (60, "19:held-most@thread.v2"),
    ] {
        let mut w = Window::new();
        w.answers(chat, vec![throttled(hold), fine()]);
        w.hold(hold);
        w.select(chat);
        w.pass(hold + 2).await;
        // (Refused in the longer one, its load ends: the retry's wait begins
        // then, not when the 429 came.)
        let refused = if hold > 30 { 2 } else { 0 };
        w.until("the second 429", |w| {
            w.asked(chat) == 1
                && !chat_gate::remaining(CHAT_SVC).is_zero()
                && w.rust.messages_failures == refused
        })
        .await;
        w.pass(hold - 1).await;
        assert_eq!(w.asked(chat), 1, "{hold} s: asked in the second hold");
        assert!(w.shown.is_empty());
        w.pass(4).await;
        w.until("shown", |w| !w.shown.is_empty()).await;
        w.pass(3600).await;
        assert_eq!((w.asked(chat), w.loads(chat)), (2, false), "{hold} s");
    }
}

/// Answers `chat`'s page only when told to; how many were on their way at
/// once, at most.
fn answers_when_told(
    w: &Window,
    chat: &str,
) -> (std::sync::mpsc::Sender<Reply>, std::sync::Arc<AtomicUsize>) {
    let (tell, told) = std::sync::mpsc::channel::<Reply>();
    let told = std::sync::Mutex::new(told);
    let (now, most) = (
        AtomicUsize::new(0),
        std::sync::Arc::new(AtomicUsize::new(0)),
    );
    let seen = most.clone();
    w.server.on("GET", &page(chat), move |_| {
        let n = now.fetch_add(1, Ordering::SeqCst) + 1;
        seen.fetch_max(n, Ordering::SeqCst);
        let reply = told.lock().unwrap().recv().unwrap_or_else(|_| fine());
        now.fetch_sub(1, Ordering::SeqCst);
        reply
    });
    (tell, most)
}

/// Without a hold too: a chat opened again while the request of its last
/// visit is on its way is served by it, and read once more only when
/// something came meanwhile that it may miss; after it, never beside it.
#[tokio::test(start_paused = true)]
async fn opened_again_with_its_request_on_its_way_never_loads_twice_at_once() {
    let (chat, other) = ("19:way-again@thread.v2", "19:way-between@thread.v2");
    for missed in [false, true] {
        let mut w = Window::new();
        w.answers(other, vec![fine()]);
        let (tell, most) = answers_when_told(&w, chat);
        w.select(chat);
        w.until("asked", |w| w.asked(chat) == 1).await;
        w.select(other);
        w.until("the other", |w| w.shown == [other]).await;
        w.missed = missed;
        w.select(chat);
        w.settle().await;
        assert_eq!(w.shown, [other]);
        tell.send(fine()).unwrap();
        tell.send(fine()).unwrap();
        w.until("loaded", |w| w.shown.len() > 1 && !w.loads(chat))
            .await;
        assert_eq!(w.asked(chat), 1 + usize::from(missed), "missed: {missed}");
        assert_eq!(most.load(Ordering::SeqCst), 1, "two at once");
    }
}

/// Asked for again (a burst of pushes) while its load runs: one more, after
/// it, never beside it.
#[tokio::test(start_paused = true)]
async fn a_push_during_the_load_reads_once_more_after_it() {
    let chat = "19:way-push@thread.v2";
    let mut w = Window::new();
    let (tell, most) = answers_when_told(&w, chat);
    w.select(chat);
    w.until("asked", |w| w.asked(chat) == 1).await;
    w.reload();
    w.reload();
    w.settle().await;
    tell.send(fine()).unwrap();
    tell.send(fine()).unwrap();
    // (A third request, which there mustn't be, is answered at once.)
    drop(tell);
    w.until("loaded", |w| !w.loads(chat)).await;
    assert_eq!(
        (w.asked(chat), most.load(Ordering::SeqCst), w.shown.len()),
        (2, 1, 2),
        "asked, at once, shown"
    );
}

/// Another account signed in with the first one's request still on its way:
/// the same chat opened there has a load of its own.
#[tokio::test(start_paused = true)]
async fn another_sign_in_has_its_own_load() {
    let chat = "19:way-account@thread.v2";
    let mut w = Window::new();
    let (tell, _) = answers_when_told(&w, chat);
    w.select(chat);
    w.until("asked", |w| w.asked(chat) == 1).await;
    let first = session();
    w.sign_out();
    w.select(chat);
    tell.send(fine()).unwrap();
    w.until("the first one's done", |w| {
        !w.rust.messages_loads.runs(chat, first)
    })
    .await;
    assert!(w.shown.is_empty(), "shown under another sign-in");
    assert!(w.rust.messages_loading, "its own load goes on");
    tell.send(fine()).unwrap();
    w.until("its own", |w| w.shown == [chat]).await;
    assert_eq!(w.asked(chat), 2);
}

/// A push asks for the chat while its failed load's retry waits: that load
/// takes the retry's place, or the chat was read once more after it.
#[tokio::test(start_paused = true)]
async fn a_load_takes_the_waiting_retrys_place() {
    let chat = "19:way-retry@thread.v2";
    let mut w = Window::new();
    let (tell, most) = answers_when_told(&w, chat);
    w.select(chat);
    tell.send(Reply::json(503, json!({}))).unwrap();
    w.until("failed", |w| w.rust.messages_failures == 1).await;
    w.reload();
    w.until("asked", |w| w.asked(chat) == 2).await;
    w.pass(6).await;
    assert_eq!(w.retries, 1, "the retry's time came");
    tell.send(fine()).unwrap();
    tell.send(fine()).unwrap();
    w.until("loaded", |w| !w.shown.is_empty() && !w.loads(chat))
        .await;
    assert_eq!((w.asked(chat), w.shown.len()), (2, 1), "read once more");
    assert_eq!(most.load(Ordering::SeqCst), 1);
}

/// A load that gave up on one read makes no others: one whose delta read
/// did would go on to read the whole chat. Reads outside a chat's load
/// wait and ask as ever.
#[tokio::test(start_paused = true)]
async fn a_load_that_gave_up_reads_nothing_more() {
    let asked = Cell::new(0);
    let refused = || {
        asked.set(asked.get() + 1);
        async {
            let e = teams_cli::api::client::HttpError {
                status: 429,
                url: page("19:held-delta@thread.v2"),
                body: String::new(),
                retry_after: Some(std::time::Duration::from_secs(5)),
            };
            Err::<(), anyhow::Error>(e.into())
        }
    };
    let mut loads = messages_loads::Loads::default();
    let mark = messages_loads::Mark::default();
    let start = loads.open("19:held-delta@thread.v2", session(), mark, |_| false);
    assert!(loads.open("", session(), mark, |_| false).is_none());
    messages_loads::run(start.unwrap().leave, session, async {
        assert!(messages_loads::retry_throttled(refused).await.is_err());
        assert!(messages_loads::retry_throttled(refused).await.is_err());
        Ok(())
    })
    .await
    .unwrap();
    assert_eq!(asked.get(), 1, "asked on after it gave up");
    asked.set(0);
    assert!(messages_loads::retry_throttled(refused).await.is_err());
    assert_eq!(asked.get(), 4, "outside a load: three more times");
}

/// A load that panics ends as a failed one, its words not told: the chat is
/// asked for again, and opened again it loads. Unsaid, it stood in for every
/// later opening of its chat.
#[tokio::test(start_paused = true)]
async fn a_load_that_panics_is_done_too() {
    let (chat, mark) = ("19:held-panic@thread.v2", messages_loads::Mark::default());
    let mut w = Window::new();
    w.answers(chat, vec![fine()]);
    w.rust.select_for_tests(chat);
    let start = w
        .rust
        .messages_loads
        .open(chat, session(), mark, |_| false)
        .unwrap();
    async fn breaks() -> anyhow::Result<()> {
        panic!("cut in the middle of what Ann wrote")
    }
    let result = messages_loads::run(start.leave, session, breaks()).await;
    let error = format!("{:#}", result.as_ref().unwrap_err());
    assert_eq!(error, "This chat's messages can't be shown");
    w.handle(Event::Loaded(chat.to_string(), start.number, result));
    assert!(!w.loads(chat), "still in the list");
    assert_eq!(w.rust.messages_failures, 1);
    w.select("");
    w.select(chat);
    w.until("shown", |w| w.shown == [chat]).await;
    assert_eq!(w.asked(chat), 1);
}

/// Only the load a chat's opening began serves its next opening. One asked
/// for later in that visit (a push), or one that gave up while the chat was
/// left, has the last visit's read position: opened again, nothing it brings
/// is shown and the chat is read anew, after it and never beside it.
#[test]
fn an_earlier_visits_load_doesnt_stand_in_for_a_new_opening() {
    let (chat, other) = ("19:visit@thread.v2", "19:visit-between@thread.v2");
    let mark = messages_loads::Mark::default();
    let done = |again_full, stale| {
        Some(messages_loads::Done {
            again: false,
            again_full,
            stale,
        })
    };
    let nothing = |_| false;
    let mut loads = messages_loads::Loads::default();
    let opening = loads.open(chat, 1, mark, nothing).unwrap();
    loads.open(other, 1, mark, nothing).unwrap();
    assert!(loads.serves(chat, 1));
    assert!(!loads.serves(chat, 2), "another sign-in's");
    assert!(loads.open(chat, 1, mark, nothing).is_none());
    assert_eq!(loads.done(opening.number), done(false, false));

    // A push's, on its way when the chat is left and opened again, twice.
    let push = loads.again(chat, 1, false, mark).unwrap();
    for _ in 0..2 {
        loads.open("", 1, mark, nothing);
        assert!(!loads.serves(chat, 1));
        assert!(loads.open(chat, 1, mark, nothing).is_none(), "two at once");
    }
    assert_eq!(loads.done(push.number), done(true, true));

    // One that gave up before the chat was opened again.
    let opening = loads.open(chat, 1, mark, nothing).unwrap();
    loads.open("", 1, mark, nothing);
    assert!(!opening.leave.asks_again(1));
    assert!(!loads.serves(chat, 1));
    assert!(loads.open(chat, 1, mark, nothing).is_none());
    assert!(!opening.leave.asks_again(1), "nor does it ask again now");
    assert_eq!(loads.done(opening.number), done(true, true));

    // Another sign-in has its own, beside the last one's.
    let last = loads.open(chat, 1, mark, nothing).unwrap();
    let own = loads.open(chat, 2, mark, nothing).unwrap();
    assert_eq!(loads.done(last.number), None);
    assert_eq!(loads.done(own.number), done(false, false));
}

/// The chat backend's own part is the one tested here: every load it runs
/// was given by the loads' list, runs under its leave, and a load that
/// starts takes the waiting retry's place.
#[test]
fn the_backend_runs_only_the_loads_the_list_gives() {
    let src = include_str!("backend_chat.rs");
    let body = |f: &str| {
        let b = src
            .split(f)
            .nth(1)
            .and_then(|b| b.split("\n    }\n").next());
        b.unwrap_or_default().to_string()
    };
    assert_eq!(src.matches("= load_messages(").count(), 1);
    let run = body("fn start_messages_load_as(");
    assert!(run.contains("messages_loads::run(leave, teams_cli::auth::session, load)"));
    assert!(run.contains(".messages_loads.done(number)"));
    assert!(run.contains("_ if done.stale =>"));
    assert!(body("fn open_messages_load(").contains(".messages_loads.open("));
    let select = body("pub fn select_chat(");
    assert!(select.contains(".open_messages_load(chat_id.to_string());"));
    assert_eq!(select.matches("if !served {").count(), 2);
    assert!(select.contains(".serves(&chat_id.to_string(), teams_cli::auth::session())"));
    let again = body("fn ask_messages_load(");
    assert!(again.contains(".messages_loads.again("));
    assert!(again.contains(".cancel_messages_retry();"));
    assert_eq!(src.matches(".start_messages_load_as(").count(), 2);
}
