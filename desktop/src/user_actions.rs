// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A person's own chat-service actions while they wait (TASK-1179). An
//! action made while the chat service holds calls (a 429) waits the hold
//! out, as Teams' chat transport does (`user_action::run`); meanwhile it's
//! kept here, in memory and in the profile's state folder (owner-only),
//! with the account it was made in. So whatever ends OST before it goes (a
//! quit, a signal, a log-out, a crash) leaves a note of it, and the next
//! start of that account says once what wasn't saved, with the chats to
//! open: nothing is lost without a word. An edit keeps what its box held,
//! and an edit that wasn't saved (or may not have been) comes back at that
//! start as its message's edit draft, so what was typed isn't lost.
//!
//! An action is kept from its press, in memory on the Qt thread, and on
//! disk from its worker (a synced write is never the Qt thread's). The
//! actions on one target (a message, or a chat's own) go one after the
//! other in the order they were pressed: an edit pressed after another
//! lands after it, whatever the hold did to their tries.
//!
//! The note claims no more than is known: an action whose request went
//! out and got no answer may have been saved, so the next start reads the
//! message first where it can ([`Settled`]): already as wanted, the entry
//! goes without a word; not, "weren't saved"; can't tell, "may not have
//! been saved". One never sent is "not saved" without a read.
//!
//! A sign-out forgets them, in memory and on disk ([`forget`]), and a
//! worker still on its way can't write the file again: Teams' sign-out
//! question said the offline data goes, and nothing more is said, as in
//! Teams. Another account's sign-in forgets them too and restarts OST,
//! which can't ask: the next start says how many of the account before's
//! changes weren't saved, in plain words and a count only: never the
//! account's address, chats or words, since whoever starts OST next may be
//! someone else (as the sign-out notices of account_files, shown at the
//! next start of any profile). A refused sign-in of the same account isn't a
//! sign-out: the file stays, and the note shows once that account is back.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use teams_cli::api::messages::{
    EditExtras, MessageView, OutMention, Quote, edited_print, shown_print,
};

/// What a waiting action does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    Reaction,
    Edit,
    Delete,
    Undelete,
    Pin,
    Unpin,
    MarkUnread,
    MarkRead,
    RemovePreview,
    Save,
    Follow,
    Rename,
    Mute,
    Hide,
    Leave,
    ClearHistory,
    AddMembers,
    RemoveMember,
    Forward,
    AnswerRequest,
}

/// One action still waiting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Waiting {
    pub kind: Kind,
    /// The chat it was made in, and its name as shown then.
    pub chat: String,
    pub chat_name: String,
    /// The message it was made on ("" for a chat's own action).
    #[serde(default)]
    pub message: String,
    /// A reaction's key, and whether it was added (else removed).
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub on: bool,
    /// When it was pressed (ms since the epoch, this PC's clock). A request
    /// that carries a time (a history removed up to then, a chat hidden or
    /// marked unread then, history shared from then) carries this one at
    /// every try, never the try's own (Codex on #1155); nothing is judged
    /// by it.
    pub at_ms: i64,
    /// The account it was made in (lowercased MRI).
    pub account: String,
    /// A try's request went out (it may have been saved without an
    /// answer).
    #[serde(default)]
    pub sent: bool,
    /// An edit: what its box held, back as its edit draft at the next
    /// start when it wasn't saved (or may not have been).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<crate::edit_drafts::EditBack>,
    /// An edit: the message's edit time when it was made, by the
    /// service's clock (None: the message wasn't at hand).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_time_was: Option<i64>,
    /// An edit: the print of all the view shows of the message once this
    /// edit is saved (`edited_print`; None: it can't be told before it's
    /// sent, as with a file added).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    /// An edit: another edit of the same message was waiting, or on its
    /// way, at the press: that one can have changed the edit time.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub after_edit: bool,
}

/// An edit as it's pressed: what its box held, and what it sends (as
/// [`edited_print`] takes it).
pub(crate) struct Edit<'a> {
    pub back: crate::edit_drafts::EditBack,
    pub content: &'a str,
    pub quote: Option<&'a Quote>,
    /// None: a plain edit, which keeps the message's quote and people.
    pub mentions: Option<&'a [OutMention]>,
    pub extras: &'a EditExtras,
}

impl Waiting {
    pub(crate) fn new(kind: Kind, chat: &str, chat_name: &str, account: &str) -> Self {
        Self {
            kind,
            chat: chat.to_string(),
            chat_name: chat_name.to_string(),
            message: String::new(),
            key: String::new(),
            on: false,
            at_ms: teams_cli::clock::now_ms(),
            account: account.to_string(),
            sent: false,
            back: None,
            edit_time_was: None,
            print: None,
            after_edit: false,
        }
    }

    /// … an edit of `before`, the message as it is at the press (None: not
    /// at hand), by the account `me` (its MRI): what its box held, the
    /// message's edit time as the service gave it, and its print once the
    /// edit is saved.
    pub(crate) fn edit(mut self, e: &Edit<'_>, before: Option<&MessageView>, me: &str) -> Self {
        self.back = Some(e.back.clone());
        self.edit_time_was = before.map(|m| m.edit_time);
        self.print =
            before.and_then(|m| edited_print(m, e.content, e.quote, e.mentions, e.extras, me));
        self
    }

    /// … on a message.
    pub(crate) fn on_message(mut self, message: &str) -> Self {
        self.message = message.to_string();
        self
    }

    /// … a reaction's key, added or removed.
    pub(crate) fn reaction(mut self, key: &str, on: bool) -> Self {
        self.key = key.to_string();
        self.on = on;
        self
    }
}

/// A target's place in line: the actions on one message (or a chat's own,
/// message "") go one after the other, in the order they were pressed.
#[derive(Default)]
struct Line {
    /// The next ticket to give.
    next: u64,
    /// The ticket whose turn it is.
    serving: u64,
    /// Tickets done (or let go) before their turn came.
    done: BTreeSet<u64>,
}

type Target = (String, String);

fn lines() -> std::sync::MutexGuard<'static, HashMap<Target, Line>> {
    static LINES: OnceLock<Mutex<HashMap<Target, Line>>> = OnceLock::new();
    LINES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn turned() -> &'static tokio::sync::Notify {
    static TURNED: OnceLock<tokio::sync::Notify> = OnceLock::new();
    TURNED.get_or_init(tokio::sync::Notify::new)
}

/// An action's ticket for its target, taken at its press; its turn comes
/// once every ticket before it is done, and it's done when dropped (its
/// run ended, or it never ran). An action's `act` must never press, or
/// wait for, another action on the same target: it would wait for itself
/// for ever. None does: each only calls the chat service (TASK-1179).
pub(crate) struct Turn {
    target: Target,
    ticket: u64,
}

impl Turn {
    fn take(chat: &str, message: &str) -> Self {
        let target = (chat.to_string(), message.to_string());
        let mut l = lines();
        let line = l.entry(target.clone()).or_default();
        let ticket = line.next;
        line.next += 1;
        Self { target, ticket }
    }

    /// Whether every action pressed on its target before it is done.
    fn now(&self) -> bool {
        lines()
            .get(&self.target)
            .is_none_or(|l| l.serving == self.ticket)
    }

    async fn come(&self) {
        loop {
            let mut turned = std::pin::pin!(turned().notified());
            turned.as_mut().enable();
            if self.now() {
                return;
            }
            turned.await;
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        {
            let mut l = lines();
            if let Some(line) = l.get_mut(&self.target) {
                line.done.insert(self.ticket);
                while line.done.remove(&line.serving) {
                    line.serving += 1;
                }
                if line.serving == line.next {
                    l.remove(&self.target);
                }
            }
        }
        turned().notify_waiters();
    }
}

/// An action as pressed: kept in memory from the press, with its place in
/// its target's line; nothing (no account signed in then) fails as "Not
/// signed in.".
pub(crate) struct Pressed {
    kept: Option<(Token, Turn)>,
    at_ms: i64,
}

impl Pressed {
    /// When it was pressed, as its entry keeps it ([`Waiting::at_ms`]): the
    /// time its requests carry, however long they wait.
    pub(crate) fn at_ms(&self) -> i64 {
        self.at_ms
    }

    /// The account it was pressed in; None for one that can't run.
    pub(crate) fn account(&self) -> Option<String> {
        account_of(self.kept.as_ref()?.0)
    }
}

impl Drop for Pressed {
    /// Never run (its task failed before it, or was dropped): it leaves
    /// memory, and its turn passes on. (No synced write here: a file that
    /// holds it already is written again by the next save, and a next start
    /// would only find it never sent.)
    fn drop(&mut self) {
        if let Some((token, _turn)) = self.kept.take() {
            let mut s = lock();
            s.waiting.retain(|(id, _)| *id != token.0);
        }
    }
}

/// Keep `w` from its press (memory only: on the Qt thread), in line for
/// its target. None: nobody was signed in when it was made.
pub(crate) fn press(w: Option<Waiting>) -> Pressed {
    Pressed {
        at_ms: w
            .as_ref()
            .map_or_else(teams_cli::clock::now_ms, |w| w.at_ms),
        kept: w.map(|w| {
            let turn = Turn::take(&w.chat, &w.message);
            (begin(w), turn)
        }),
    }
}

/// An action made while nobody is signed in: a plain failure, so the
/// caller's own failure path runs (never [`user_action::Stopped`], which
/// callers read as another account's).
///
/// [`user_action::Stopped`]: teams_cli::api::client::user_action::Stopped
fn not_signed_in() -> anyhow::Error {
    anyhow::anyhow!("Not signed in.")
}

/// Run a person's own action on the chat service (TASK-1179) as Teams'
/// chat transport does: after the actions pressed before it on its
/// target, through a hold, and again after a 429 (`user_action::run`),
/// kept meanwhile. Each try goes with the sign-in as it is then, and only
/// while it is the action's account (`cancel_client`); the wait ends when
/// another account (or none) is signed in. Stopped so, or failed with its
/// account no longer signed in, the action stays kept for its account's
/// next start (a refused sign-in of the same account); a sign-out has
/// already forgotten it. Any other end, gone through or failed for good,
/// forgets it.
pub(crate) async fn run_as<T, F, Fut>(p: Pressed, act: F) -> anyhow::Result<T>
where
    F: Fn(teams_cli::api::client::TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    go(p, || {}, None, act).await
}

/// Whether `e` is the chat service's hold (a 429, or the gate's refusal
/// that stands for one).
fn held(e: &anyhow::Error) -> bool {
    e.chain()
        .find_map(|c| c.downcast_ref::<teams_cli::api::client::HttpError>())
        .is_some_and(|h| h.status == 429)
}

/// [`run_as`], calling `waits` when the action starts waiting (a hold
/// before its first try, or a 429 back), as many times as that happens: a
/// message's edit or delete says so on the message (Teams' Retrying).
pub(crate) async fn run_telling<T, F, Fut>(
    p: Pressed,
    waits: impl Fn(),
    act: F,
) -> anyhow::Result<T>
where
    F: Fn(teams_cli::api::client::TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    go(p, waits, None, act).await
}

/// [`run_as`] that also holds `one` while it goes (the service takes one
/// change to a message's reactions at a time).
pub(crate) async fn run_one_at_a_time<T, F, Fut>(
    p: Pressed,
    one: &tokio::sync::Mutex<()>,
    act: F,
) -> anyhow::Result<T>
where
    F: Fn(teams_cli::api::client::TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    go(p, || {}, Some(one), act).await
}

/// The emoticons you reacted with on their way into Recent, which roams as
/// one list ([`add_recent_reactions`]). A reaction can go after one pressed
/// later (it waits its turn on its message), and saving its emoticon can
/// fail: so each is kept from its press until it is in the list. A save puts
/// in every one still missing, and those pressed after it once more, in the
/// order of the presses: none is left out, and the last one pressed is in
/// front (TASK-1179; Codex on #1155).
///
/// [`add_recent_reactions`]: teams_cli::api::emoticons::add_recent_reactions
pub(crate) struct RecentWrites {
    presses: Mutex<Vec<RecentPress>>,
    /// One save at a time.
    turn: tokio::sync::Mutex<()>,
}

struct RecentPress {
    n: u64,
    key: String,
    stage: RecentStage,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RecentStage {
    /// Its reaction hasn't gone yet.
    Open,
    /// Its reaction went in this sign-in's session; not in the list yet.
    Missing(u64),
    /// In the list; kept while an earlier press isn't.
    Saved(u64),
}

/// One press's place in [`RecentWrites`]. Let go of before [`Self::save`]
/// (its reaction failed, or never went): nothing goes into the list.
pub(crate) struct Recent<'a> {
    list: &'a RecentWrites,
    n: u64,
}

impl RecentWrites {
    pub(crate) const fn new() -> Self {
        Self {
            presses: Mutex::new(Vec::new()),
            turn: tokio::sync::Mutex::const_new(()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<RecentPress>> {
        self.presses.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `key` pressed, after all pressed so far.
    pub(crate) fn press(&self, key: &str) -> Recent<'_> {
        static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = LAST.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.lock().push(RecentPress {
            n,
            key: key.to_string(),
            stage: RecentStage::Open,
        });
        Recent { list: self, n }
    }

    /// Change the presses `which` names to `stage`; those in the list that
    /// no earlier press waits before are let go of.
    fn set(&self, which: impl Fn(&RecentPress) -> bool, stage: RecentStage) {
        let mut all = self.lock();
        for p in all.iter_mut().filter(|p| which(p)) {
            p.stage = stage;
        }
        Self::tidy(&mut all);
    }

    fn tidy(all: &mut Vec<RecentPress>) {
        let done = all
            .iter()
            .take_while(|p| matches!(p.stage, RecentStage::Saved(_)))
            .count();
        all.drain(..done);
    }

    /// What a save in `session` puts in: the first one missing and all that
    /// went after it, in the order of the presses, with their numbers.
    /// Another sign-in's are forgotten, never put into this one's list.
    fn missing(&self, session: u64) -> (Vec<u64>, Vec<String>) {
        use RecentStage::{Missing, Open, Saved};
        let mut all = self.lock();
        all.retain(|p| match p.stage {
            Open => true,
            Missing(s) | Saved(s) => s == session,
        });
        Self::tidy(&mut all);
        all.iter()
            .skip_while(|p| !matches!(p.stage, Missing(_)))
            .filter(|p| p.stage != Open)
            .map(|p| (p.n, p.key.clone()))
            .unzip()
    }
}

impl Recent<'_> {
    /// Its reaction went, with `client`: its emoticon goes into the list
    /// the service has now, through a hold and again after a 429, once more
    /// after any other failure. One that still isn't saved goes in with the
    /// next press's. Each try makes its own client, after the waits: the
    /// token of `client` can have lapsed in them (Codex on #1155).
    pub(crate) async fn save(
        self,
        client: &teams_cli::api::client::TeamsClient,
    ) -> anyhow::Result<()> {
        use teams_cli::api::{client::user_action, emoticons::add_recent_reactions};
        let session = client.session();
        let account = client.self_mri().unwrap_or_default();
        self.list
            .set(|p| p.n == self.n, RecentStage::Missing(session));
        let _turn = self.list.turn.lock().await;
        // (Only which hold to wait out first: a try renewed into another
        // region meets that one's as a 429, and waits it out.)
        let url = client.chat_service_url().to_string();
        let still = || teams_cli::auth::session() == session;
        let mut again = true;
        loop {
            let (list, account) = (self.list, &account);
            let saved = user_action::run(&url, still, |_| async move {
                let (put_in, keys) = list.missing(session);
                // (None: a save before this one had it already.)
                if keys.is_empty() {
                    return Ok(());
                }
                let client = crate::backend::cancel_client(account).await?;
                // (Signed in anew since: that sign-in's list isn't ours.)
                if client.session() != session {
                    return Err(user_action::Stopped.into());
                }
                add_recent_reactions(&client, &keys).await?;
                list.set(|p| put_in.contains(&p.n), RecentStage::Saved(session));
                Ok(())
            })
            .await;
            match saved {
                Err(e) if again && still() && !held(&e) => again = false,
                done => return done,
            }
        }
    }
}

impl Drop for Recent<'_> {
    fn drop(&mut self) {
        let mut all = self.list.lock();
        all.retain(|p| p.n != self.n || p.stage != RecentStage::Open);
        RecentWrites::tidy(&mut all);
    }
}

/// Whether `account` is the one signed in now.
fn signed_in(account: &str) -> bool {
    crate::backend::signed_in_account()
        .is_some_and(|me| crate::scheduled_cancels::same_account(&me, account))
}

/// The sign-in session what an ended action hands back belongs to (an
/// edit's text, for its box): the one now while `account` is still signed
/// in, as a renewal during the wait moves the session, else `was`, the
/// action's own, which counts as gone. (The session is read first: if the
/// account goes in between, that one counts as gone too.)
pub(crate) fn session_of(account: &str, was: u64) -> u64 {
    let now = teams_cli::auth::session();
    if signed_in(account) { now } else { was }
}

async fn go<T, F, Fut>(
    p: Pressed,
    waits: impl Fn(),
    one: Option<&tokio::sync::Mutex<()>>,
    act: F,
) -> anyhow::Result<T>
where
    F: Fn(teams_cli::api::client::TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    use teams_cli::api::client::{chat_gate, user_action};
    let mut p = p;
    let Some((token, turn)) = p.kept.take() else {
        return Err(not_signed_in());
    };
    // (A sign-out between the press and now forgot it: nothing to do.)
    let Some(account) = account_of(token) else {
        return Err(user_action::Stopped.into());
    };
    let session = teams_cli::auth::session();
    let still = || teams_cli::auth::session() == session || signed_in(&account);
    let result = async {
        // Its turn now (nothing before it on its target, the one at a
        // time free) or not: one that waits is on disk before it does.
        let mut mine = one.and_then(|m| m.try_lock().ok());
        let at_once = turn.now() && (one.is_none() || mine.is_some());
        if !at_once {
            // (Never held while it waits its turn: the one before it on
            // its target needs it to go.)
            mine = None;
            persist(token);
        }
        // (Its client is there at once unless the tokens lapsed: then it
        // waits for their renewal, and OST can quit in that. On disk before
        // it waits; Codex on #1155.)
        let made = crate::backend::cancel_client(&account);
        tokio::pin!(made);
        let first = tokio::select! {
            biased;
            first = &mut made => first,
            () = std::future::ready(()), if at_once => {
                persist(token);
                made.await
            }
        }?;
        let url = first.chat_service_url().to_string();
        if at_once {
            if chat_gate::remaining(&url).is_zero() {
                // (Going at once: one write, already as sent; its end
                // removes it.)
                mark_sent(token);
            } else {
                persist(token);
            }
        }
        turn.come().await;
        if let (Some(m), None) = (one, &mine) {
            mine = Some(m.lock().await);
        }
        let _mine = mine;
        let hold = !chat_gate::remaining(&url).is_zero();
        if hold {
            waits();
        }
        // (A first try that waited makes its client then, as every later
        // one does: the token of the one made before the wait can have
        // lapsed; Codex on #1155.)
        let first = Mutex::new((at_once && !hold).then_some(first));
        user_action::run(&url, still, |_| {
            let ready = first.lock().unwrap_or_else(|e| e.into_inner()).take();
            let (account, act, waits) = (&account, &act, &waits);
            async move {
                let client = match ready {
                    Some(c) => c,
                    None => crate::backend::cancel_client(account).await?,
                };
                mark_sent(token);
                let r = act(client).await;
                if r.as_ref().err().is_some_and(held) {
                    waits();
                }
                r
            }
        })
        .await
    }
    .await
    .map_err(|e| {
        // (Failed with its account no longer signed in, as when a try's
        // own renewal is refused: stopped too, whatever the error says.
        // An edit's text can't go back in its box then; Codex on #1155.)
        if user_action::stopped(&e) || signed_in(&account) {
            e
        } else {
            tracing::info!("a person's action ended with its sign-in");
            user_action::Stopped.into()
        }
    });
    if result.as_ref().err().is_some_and(user_action::stopped) {
        // (Stopped by another sign-in: on disk for its own account's
        // next start, even one stopped before it had to wait.)
        persist(token);
    } else {
        end(token);
    }
    // (Its turn passes on now: the next on its target goes after it.)
    drop(turn);
    result
}

/// A person's own action `kind` in `chat` (on `message`) as pressed by the
/// account signed in now, where no chat name is at hand (Quick views'
/// own); nobody signed in: it fails as "Not signed in.".
pub(crate) fn mine(kind: Kind, chat: &str, message: &str) -> Pressed {
    open(crate::backend::user_actions_file());
    press(me().map(|account| Waiting::new(kind, chat, "", &account).on_message(message)))
}

/// The account signed in now (its MRI, lowercased), as an action is kept
/// by it; None while none is, or while another one's sign-in is stored
/// than the window's: an action pressed here is never kept as the other's
/// (TASK-1205).
pub(crate) fn me() -> Option<String> {
    let c = teams_cli::config::Config::of_window().ok()?;
    Some(c.self_mri().filter(|m| !m.is_empty())?.to_ascii_lowercase())
}

/// A waiting action's handle: its place in the store. One a [`forget`]
/// let go of finds nothing any more, so a worker still holding it changes
/// nothing, in memory or on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token(u64);

#[derive(Default)]
struct Store {
    path: Option<PathBuf>,
    loaded: bool,
    next: u64,
    /// The waiting ones, by token id.
    waiting: Vec<(u64, Waiting)>,
    /// What an earlier run left (read at open), until taken.
    left: Vec<Waiting>,
    /// Entries this version can't read (a newer one's kind): kept as they
    /// are, never dropped unsaid.
    unread: Vec<serde_json::Value>,
    /// The sign-in session whose reading of the left ones is under way
    /// (one at a time: a second refresh starts no second).
    telling: Option<u64>,
}

fn store() -> &'static Mutex<Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE.get_or_init(Default::default)
}

fn lock() -> std::sync::MutexGuard<'static, Store> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

/// Where this profile's waiting actions are kept (`None`: memory only).
/// Read once: what's there was left by a run that ended before it went.
pub(crate) fn open(path: Option<PathBuf>) {
    let mut s = lock();
    if s.loaded {
        return;
    }
    s.loaded = true;
    // (Entry by entry: one this version can't read stays as it is.)
    let all: Vec<serde_json::Value> = path
        .as_deref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    for v in all {
        match serde_json::from_value::<Waiting>(v.clone()) {
            Ok(w) => s.left.push(w),
            // (Not the error: it can quote an edit's text.)
            Err(_) => {
                tracing::warn!("a waiting action this version can't read is kept");
                s.unread.push(v);
            }
        }
    }
    s.path = path;
}

/// Whether an earlier run left anything (read at open): nothing, nothing
/// to read or say.
pub(crate) fn any_left() -> bool {
    !lock().left.is_empty()
}

/// Synced writes and removals of the file so far (a measure, TASK-1179).
#[cfg(test)]
static DISK_OPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn save(s: &Store) {
    let Some(path) = &s.path else { return };
    #[cfg(test)]
    DISK_OPS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let all: Vec<serde_json::Value> = s
        .left
        .iter()
        .chain(s.waiting.iter().map(|(_, w)| w))
        .filter_map(|w| serde_json::to_value(w).ok())
        .chain(s.unread.iter().cloned())
        .collect();
    let saved = if all.is_empty() {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        serde_json::to_vec(&all)
            .map_err(std::io::Error::other)
            .and_then(|b| teams_cli::private_fs::write_private(path, &b))
    };
    if let Err(e) = saved {
        tracing::warn!("waiting actions not saved: {e}");
    }
}

/// An action is pressed: kept in memory until [`end`] (on disk once its
/// worker [`persist`]s it or marks it sent: never a synced write here, on
/// the Qt thread). An edit notes whether another of its message is still
/// here.
pub(crate) fn begin(mut w: Waiting) -> Token {
    let mut s = lock();
    w.after_edit = w.kind == Kind::Edit
        && s.waiting
            .iter()
            .any(|(_, o)| o.kind == Kind::Edit && o.chat == w.chat && o.message == w.message);
    s.next += 1;
    let token = Token(s.next);
    s.waiting.push((token.0, w));
    token
}

/// The action waits (its turn, or a hold): on disk as it is, from the
/// worker.
pub(crate) fn persist(token: Token) {
    let s = lock();
    if s.waiting.iter().any(|(id, _)| *id == token.0) {
        save(&s);
    }
}

/// The account the action was made in (None after a [`forget`]).
fn account_of(token: Token) -> Option<String> {
    lock()
        .waiting
        .iter()
        .find(|(id, _)| *id == token.0)
        .map(|(_, w)| w.account.clone())
}

/// A try's request is going out: from now on the action may be saved
/// without an answer.
pub(crate) fn mark_sent(token: Token) {
    let mut s = lock();
    let Some((_, w)) = s.waiting.iter_mut().find(|(id, _)| *id == token.0) else {
        return;
    };
    if !w.sent {
        w.sent = true;
        save(&s);
    }
}

/// The action went, failed for good, or its wait was ended: no longer
/// kept. What it was (None after a [`forget`]: nothing to say any more).
pub(crate) fn end(token: Token) -> Option<Waiting> {
    let mut s = lock();
    let i = s.waiting.iter().position(|(id, _)| *id == token.0)?;
    let (_, w) = s.waiting.remove(i);
    save(&s);
    Some(w)
}

/// What an earlier run left for `account`, to read and tell in sign-in
/// `session`: a copy. They stay, in memory and on disk, until [`told`]
/// says them, so a run that ends while they're read loses nothing; the
/// rest stays for its own account's start. None for none, or while this
/// session's reading is under way. Memory only: no write.
pub(crate) fn to_tell(account: &str, session: u64) -> Option<Vec<Waiting>> {
    let mut s = lock();
    if s.telling == Some(session) {
        return None;
    }
    let mine: Vec<Waiting> = s
        .left
        .iter()
        .filter(|w| crate::scheduled_cancels::same_account(account, &w.account))
        .cloned()
        .collect();
    if mine.is_empty() {
        return None;
    }
    s.telling = Some(session);
    Some(mine)
}

/// The actions waiting now.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn waiting() -> Vec<Waiting> {
    lock().waiting.iter().map(|(_, w)| w.clone()).collect()
}

/// A sign-out or another account's sign-in: everything forgotten, in
/// memory and on disk, so the waits' handles from before find nothing any
/// more. What was waiting, an earlier run's left ones first, to say so.
pub(crate) fn forget() -> Vec<Waiting> {
    let mut s = lock();
    let mut was = std::mem::take(&mut s.left);
    was.extend(s.waiting.drain(..).map(|(_, w)| w));
    s.unread.clear();
    s.telling = None;
    if let Some(path) = &s.path {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                tracing::warn!("waiting actions not removed: {e}");
            }
            _ => {}
        }
    }
    was
}

/// What a read of the message says about an action whose request may
/// have reached the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Settled {
    /// It's as the action wanted: saved after all.
    Saved,
    /// It isn't.
    NotSaved,
    /// Can't tell (no read for its kind, or the read failed).
    Unknown,
}

/// Judge one left action by its message as read now (`None`: no read).
pub(crate) fn settled(w: &Waiting, read: Option<&MessageView>) -> Settled {
    if !w.sent {
        return Settled::NotSaved;
    }
    let Some(m) = read else {
        return Settled::Unknown;
    };
    let yes = match w.kind {
        // By the service's own clock, never this PC's: its edit time as it
        // was at the press, unchanged, wasn't saved. Changed, it was only
        // when nothing else can have changed it: no other edit of the
        // message was under way, and the message reads as this edit leaves
        // it, not its words alone but its formatting, pictures, people,
        // quote and files too (its print; one can't always be told before
        // it's sent). Anything else can't be told, and the text comes back
        // (Codex on #1155).
        Kind::Edit => {
            let changed = w.edit_time_was.map(|was| m.edit_time != was);
            if changed == Some(false) {
                return Settled::NotSaved;
            }
            let as_sent = w.print.as_ref().is_some_and(|p| *p == shown_print(m));
            if m.edited && as_sent && !w.after_edit {
                return Settled::Saved;
            }
            return Settled::Unknown;
        }
        Kind::Delete => m.deleted,
        Kind::Undelete => !m.deleted,
        Kind::Reaction => {
            // (The exact key, its skin tone too: an earlier press's other
            // tone isn't this one.)
            let mine = m.reactions.iter().any(|r| r.mine && r.my_key == w.key);
            mine == w.on
        }
        _ => return Settled::Unknown,
    };
    if yes {
        Settled::Saved
    } else {
        Settled::NotSaved
    }
}

/// Whether the next start can read this action's message to judge it.
pub(crate) fn readable(w: &Waiting) -> bool {
    w.sent
        && !w.message.is_empty()
        && matches!(
            w.kind,
            Kind::Edit | Kind::Delete | Kind::Undelete | Kind::Reaction
        )
}

/// What one action is, as the note names it.
fn named(w: &Waiting) -> String {
    let chat = if w.chat_name.is_empty() {
        crate::backend::tr("a chat")
    } else {
        w.chat_name.clone()
    };
    let what = match w.kind {
        Kind::Reaction => "a reaction",
        Kind::Edit => "your edit",
        Kind::Delete => "a delete",
        Kind::Undelete => "an undone delete",
        Kind::Pin => "a pin",
        Kind::Unpin => "an unpin",
        Kind::MarkUnread => "mark as unread",
        Kind::MarkRead => "mark as read",
        Kind::RemovePreview => "removing a link preview",
        Kind::Save => "a save",
        Kind::Follow => "a follow",
        Kind::Rename => "a rename",
        Kind::Mute => "a mute",
        Kind::Hide => "a hide",
        Kind::Leave => "leaving",
        Kind::ClearHistory => "clearing the history",
        Kind::AddMembers => "adding people",
        Kind::RemoveMember => "removing someone",
        Kind::Forward => "a forward",
        Kind::AnswerRequest => "an answer to a chat request",
    };
    format!("{} ({chat})", crate::backend::tr(what))
}

/// How many actions a list of the note names, the rest counted.
const NAMED: usize = 5;

/// The note's line for the next start: what wasn't saved, then what may
/// not have been (empty for none); five of each named, then how many
/// more; an edit's text back in its box said so.
pub(crate) fn note_line(not_saved: &[Waiting], unknown: &[Waiting]) -> String {
    let list = |ws: &[Waiting]| {
        let mut l = ws
            .iter()
            .take(NAMED)
            .map(named)
            .collect::<Vec<_>>()
            .join(", ");
        if ws.len() > NAMED {
            l.push(' ');
            l.push_str(
                &crate::backend::tr("and %n more").replace("%n", &(ws.len() - NAMED).to_string()),
            );
        }
        l
    };
    let mut parts = Vec::new();
    if !not_saved.is_empty() {
        parts.push(format!(
            "{} {}",
            crate::backend::tr("These changes weren't saved:"),
            list(not_saved)
        ));
    }
    if !unknown.is_empty() {
        parts.push(format!(
            "{} {}",
            crate::backend::tr("These changes may not have been saved:"),
            list(unknown)
        ));
    }
    let back = not_saved
        .iter()
        .chain(unknown)
        .filter(|w| w.kind == Kind::Edit && w.back.is_some())
        .count();
    if back == 1 {
        parts.push(crate::backend::tr("Your edit is back in its edit box."));
    } else if back > 1 {
        parts.push(crate::backend::tr(
            "Your edits are back in their edit boxes.",
        ));
    }
    parts.join(" ")
}

/// The left actions ([`to_tell`]'s) with their messages as read now
/// (None: no read), told in one step, only in the sign-in `session` that
/// read them: an edit not saved, or maybe not, back as its message's edit
/// draft (unless this run edited the message meanwhile); they're gone
/// from the store and its file; the note's line. In
/// another session (signed out or in again since): nothing kept, nothing
/// said (""), and they're left for their account's next start.
pub(crate) fn told(left: Vec<(Waiting, Option<MessageView>)>, session: u64) -> String {
    let mut line = String::new();
    teams_cli::auth::save_in_session(session, || {
        let (mut not_saved, mut unknown) = (Vec::new(), Vec::new());
        for (w, read) in &left {
            let judged = settled(w, read.as_ref());
            if judged == Settled::Saved {
                continue;
            }
            // (An edit of the message made since, saved or refused, goes
            // before this one's text: not put back then, nor said so.)
            let mut w = w.clone();
            w.back = w
                .back
                .take()
                .filter(|back| crate::edit_drafts::restore(&w.chat, &w.message, back.clone()));
            match judged {
                Settled::NotSaved => not_saved.push(w),
                _ => unknown.push(w),
            }
        }
        let mut s = lock();
        for (w, _) in &left {
            if let Some(i) = s.left.iter().position(|l| l == w) {
                s.left.remove(i);
            }
        }
        save(&s);
        line = note_line(&not_saved, &unknown);
    });
    let mut s = lock();
    if s.telling == Some(session) {
        s.telling = None;
    }
    line
}

/// Another account's sign-in ended `ws` (the account before's): how many
/// (None for none); never whose, nor their chats or words.
pub(crate) fn ended(ws: &[Waiting]) -> Option<usize> {
    (!ws.is_empty()).then_some(ws.len())
}

/// [`ended`]'s word at the next start: a count in plain words, for
/// whoever is there.
pub(crate) fn ended_line(count: usize) -> String {
    let tr = crate::backend::tr;
    if count == 1 {
        tr("A change that was waiting wasn't saved: another account signed in.")
    } else {
        tr("%n changes that were waiting weren't saved: another account signed in.")
            .replace("%n", &count.to_string())
    }
}

/// The store is the process's own: one test at a time touches it.
// (A tokio mutex: the async tests hold it across their awaits; the plain ones
// take it with blocking_lock.)
#[cfg(test)]
pub(crate) static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) fn reset_for_test(path: Option<PathBuf>) {
    *lock() = Store::default();
    open(path);
}

#[cfg(test)]
#[path = "user_actions_tests.rs"]
mod tests;
