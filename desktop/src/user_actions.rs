// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A person's own chat-service actions while they wait (TASK-1179). An
//! action made while the chat service holds calls (a 429) waits the hold
//! out, as Teams' chat transport does (`user_action::run`); meanwhile it's
//! kept here, in memory and in the profile's state folder (owner-only),
//! with the account it was made in. So whatever ends OST before it goes (a
//! quit, a signal, a log-out, a crash) leaves it there for the next start
//! of that account.
//!
//! That start sends a kept edit, delete, undelete or reaction after all, as
//! Teams' Offline Actions Manager does (TASK-1204; [`run_left`]): per
//! message in the order they were pressed, before anything pressed on it
//! since ([`send_left`]). Its message is read first ([`judge`]): as the
//! action wants it already, nothing is sent; changed or deleted elsewhere
//! since the press, by the edit time the service gives, the action is
//! dropped, never written over newer text. A message that can't be read
//! leaves the action waiting. It gets no more tries [`KEPT_FOR_MS`] after
//! its press (the one thing judged by this PC's clock, `at_ms`; a clock set
//! back starts them again), nor after [`MAX_TRIES`] tries that failed.
//! What is dropped is said, its row says so in Teams' words, and an edit's
//! text comes back as its message's edit draft: nothing is lost without a
//! word.
//!
//! The other kinds (a pin, a rename, a forward, a member change …), and an
//! edit with a file still to upload, are only told at that start: sent a
//! day later they would surprise, or can't be sent at all.
//!
//! The cancels of scheduled messages ([`scheduled_cancels`], TASK-1178) are
//! kept in the same file and go through the same rules for the account,
//! the wait and the stop ([`run_cancel`]); they have no 48 h, as a message
//! not cancelled goes out: its own time ends them. Unsent messages stay in
//! the outbox (`api::outbox`): they have files, clips and pictures of their
//! own to keep and upload, a row in the chat before the service knows them,
//! which fails there and has its Retry and Delete, and an order per chat,
//! not per message. Here an entry is a change to a message the service has,
//! judged by reading it, which an unsent message can't be.
//!
//! [`scheduled_cancels`]: crate::scheduled_cancels
//!
//! An action is kept from its press, in memory on the Qt thread, and on
//! disk from its worker (a synced write is never the Qt thread's). The
//! actions on one target (a message, or a chat's own) go one after the
//! other in the order they were pressed: an edit pressed after another
//! lands after it, whatever the hold did to their tries.
//!
//! What is told claims no more than is known: an action whose request went
//! out and got no answer may have been saved, so its message is read first
//! where it can be ([`Settled`]): already as wanted, the entry goes without
//! a word; not, "weren't saved"; can't tell, "may not have been saved". One
//! never sent is "not saved" without a read.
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
//! sign-out: the file stays, and its actions go once that account is back.

use crate::scheduled_cancels::Pending;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use teams_cli::api::client::{HttpError, TeamsClient, chat_gate, user_action};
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
    /// every try, never the try's own (Codex on #1155). Only the 48 h an
    /// action is kept for are counted from it.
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
    /// An edit, a delete or an undelete: the message's edit time when it was
    /// made, by the service's clock (None: the message wasn't at hand); once
    /// an edit of ours pressed before it went, the time that one left
    /// ([`left_by_ours`]).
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
    /// An edit: its request, for the next start (None: a file of it is
    /// still to be uploaded, or an earlier version kept it: only told then).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<EditRequest>,
    /// A reaction: the skin tone of the same emoticon it replaces, taken off
    /// first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    /// The requests of it that failed at a next start, over all of them.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tries: u32,
    /// When its 48 h began, if not at `at_ms`: a start found this PC's clock
    /// before the press.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_ms: Option<i64>,
    /// It gets no more tries, and what is known of it: kept only until it's
    /// told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Settled>,
    /// When its last request failed, in this run ([`resting`]).
    #[serde(skip)]
    pub failed_ms: Option<i64>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// How an edit is sent: which of the engine's three edit calls.
#[derive(Clone, Copy)]
pub(crate) enum Way<'a> {
    /// `edit_message`, with the text as typed.
    Plain(&'a str),
    /// `edit_message_html`.
    Rich,
    /// `edit_message_with`.
    With,
}

/// An edit's request as built at its press, so the next start sends what
/// Done would have sent (TASK-1204): of this module's own shape, as the
/// engine's types can't be read back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EditRequest {
    Plain {
        text: String,
    },
    Rich {
        content: String,
        quote: Option<Quote>,
        people: Vec<Person>,
        /// None: `edit_message_html`; else what `edit_message_with` adds.
        extras: Option<Box<Extras>>,
    },
}

/// A person, team, channel or tag an edit mentions (`OutMention`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Person {
    itemid: usize,
    mri: String,
    mention_type: String,
    display_name: String,
    #[serde(default)]
    app_id: String,
}

/// `EditExtras` less its added files: an edit with one is not kept to be
/// sent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Extras {
    importance: Option<String>,
    removed_files: Vec<String>,
    loop_component: Option<teams_cli::api::outbox::LoopEmbed>,
    ams_references: Vec<String>,
    removed_loops: Vec<String>,
    removed_clips: Vec<String>,
    subject: Option<String>,
    reply_permission: Option<String>,
    post: bool,
    cross_channels: Option<Vec<String>>,
    team_id: String,
}

/// The kinds of mention an edit's text can hold (`teams_html_with_media`'s).
const MENTION_TYPES: [&str; 6] = ["person", "team", "channel", "tag", "bot", "share-contact"];

impl Person {
    fn of(m: &OutMention) -> Option<Self> {
        MENTION_TYPES.contains(&m.mention_type).then(|| Self {
            itemid: m.itemid,
            mri: m.mri.clone(),
            mention_type: m.mention_type.to_string(),
            display_name: m.display_name.clone(),
            app_id: m.app_id.clone(),
        })
    }

    fn mention(&self) -> anyhow::Result<OutMention> {
        let mention_type = MENTION_TYPES
            .into_iter()
            .find(|t| *t == self.mention_type)
            .ok_or_else(|| anyhow::anyhow!("a kept mention of an unknown kind"))?;
        Ok(OutMention {
            kind: "http://schema.skype.com/Mention",
            itemid: self.itemid,
            mri: self.mri.clone(),
            mention_type,
            display_name: self.display_name.clone(),
            app_id: self.app_id.clone(),
        })
    }
}

impl Extras {
    /// None: a file is still to be uploaded.
    fn of(x: &EditExtras) -> Option<Self> {
        // (Every field by name: a new one must be kept too.)
        let EditExtras {
            importance,
            removed_files,
            added_files,
            loop_component,
            ams_references,
            removed_loops,
            removed_clips,
            subject,
            reply_permission,
            post,
            cross_channels,
            team_id,
        } = x.clone();
        added_files.is_empty().then_some(Self {
            importance,
            removed_files,
            loop_component,
            ams_references,
            removed_loops,
            removed_clips,
            subject,
            reply_permission,
            post,
            cross_channels,
            team_id,
        })
    }

    fn extras(&self) -> EditExtras {
        let x = self.clone();
        EditExtras {
            importance: x.importance,
            removed_files: x.removed_files,
            added_files: Vec::new(),
            loop_component: x.loop_component,
            ams_references: x.ams_references,
            removed_loops: x.removed_loops,
            removed_clips: x.removed_clips,
            subject: x.subject,
            reply_permission: x.reply_permission,
            post: x.post,
            cross_channels: x.cross_channels,
            team_id: x.team_id,
        }
    }
}

impl EditRequest {
    fn of(e: &Edit<'_>) -> Option<Self> {
        let extras = match e.way {
            Way::Plain(text) => return Some(Self::Plain { text: text.into() }),
            Way::Rich => None,
            Way::With => Some(Box::new(Extras::of(e.extras)?)),
        };
        Some(Self::Rich {
            content: e.content.into(),
            quote: e.quote.cloned(),
            people: e
                .mentions
                .unwrap_or_default()
                .iter()
                .map(Person::of)
                .collect::<Option<_>>()?,
            extras,
        })
    }

    /// Only if the message is still as it was at its edit time `as_of`.
    /// False: it isn't, and nothing was written.
    async fn send(
        &self,
        client: &TeamsClient,
        chat: &str,
        message: &str,
        as_of: i64,
    ) -> anyhow::Result<bool> {
        use teams_cli::api::messages::{EditTo, edit_message_as_of};
        let (content, quote, people, extras) = match self {
            Self::Plain { text } => {
                return edit_message_as_of(client, chat, message, EditTo::Plain(text), as_of).await;
            }
            Self::Rich {
                content,
                quote,
                people,
                extras,
            } => (content, quote.as_ref(), people, extras),
        };
        let people = people
            .iter()
            .map(Person::mention)
            .collect::<anyhow::Result<Vec<_>>>()?;
        let extras = extras.as_ref().map(|x| x.extras());
        let edit = EditTo::Rich {
            content,
            quote,
            mentions: Some(&people),
            extras: extras.as_ref(),
        };
        edit_message_as_of(client, chat, message, edit, as_of).await
    }
}

/// An edit as it's pressed: what its box held, and what it sends (as
/// [`edited_print`] takes it).
pub(crate) struct Edit<'a> {
    pub way: Way<'a>,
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
            request: None,
            replaces: None,
            tries: 0,
            since_ms: None,
            dropped: None,
            failed_ms: None,
        }
    }

    /// … an edit of `before`, the message as it is at the press (None: not
    /// at hand), by the account `me` (its MRI): what its box held, the
    /// message's edit time as the service gave it, and its print once the
    /// edit is saved.
    pub(crate) fn edit(mut self, e: &Edit<'_>, before: Option<&MessageView>, me: &str) -> Self {
        self.back = Some(e.back.clone());
        self.request = EditRequest::of(e);
        self.edit_time_was = before.map(|m| m.edit_time);
        self.print =
            before.and_then(|m| edited_print(m, e.content, e.quote, e.mentions, e.extras, me));
        self
    }

    /// … a delete or an undelete of `before`, the message as it is at the
    /// press (None: not at hand).
    pub(crate) fn of_message(mut self, before: Option<&MessageView>) -> Self {
        self.edit_time_was = before.map(|m| m.edit_time);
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

    /// … a reaction that replaces our other skin tone `old` of its emoticon.
    pub(crate) fn replacing(mut self, old: Option<String>) -> Self {
        self.replaces = old;
        self
    }

    /// Whether the next start sends it; else it's told there.
    fn sendable(&self) -> bool {
        self.dropped.is_none()
            && !self.message.is_empty()
            && match self.kind {
                Kind::Edit => self.request.is_some(),
                Kind::Delete | Kind::Undelete | Kind::Reaction => true,
                _ => false,
            }
    }

    /// Whether it changes the message itself: an edit, a delete, an undelete.
    fn on_text(&self) -> bool {
        matches!(self.kind, Kind::Edit | Kind::Delete | Kind::Undelete)
    }

    fn target(&self) -> Target {
        (self.chat.clone(), self.message.clone())
    }

    fn at(&self, chat: &str, message: &str) -> bool {
        self.chat == chat && self.message == message
    }

    fn of_account(&self, account: &str) -> bool {
        crate::scheduled_cancels::same_account(account, &self.account)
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
    pub(crate) fn take(chat: &str, message: &str) -> Self {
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

    pub(crate) async fn come(&self) {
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
            s.replaced.remove(&token.0);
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
    F: Fn(TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    go(p, || {}, None, act).await
}

/// Whether `e` is the chat service's hold (a 429, or the gate's refusal
/// that stands for one).
fn held(e: &anyhow::Error) -> bool {
    status(e) == Some(429)
}

/// The service's error answer in `e`, if it's one.
fn status(e: &anyhow::Error) -> Option<u16> {
    e.chain()
        .find_map(|c| c.downcast_ref::<HttpError>())
        .map(|h| h.status)
}

/// An edit's wait ended because a later edit of its message took its place
/// (Teams: the waiting one takes the new text, one request): it was never
/// sent, and what the later one comes to is all there is to say.
#[derive(Debug)]
pub(crate) struct Replaced;

impl std::fmt::Display for Replaced {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("replaced by a later edit")
    }
}

impl std::error::Error for Replaced {}

/// Whether `e` is [`Replaced`].
pub(crate) fn replaced(e: &anyhow::Error) -> bool {
    e.downcast_ref::<Replaced>().is_some()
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
    F: Fn(TeamsClient) -> Fut,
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
    F: Fn(TeamsClient) -> Fut,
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
pub(crate) static RECENT: RecentWrites = RecentWrites::new();

/// One reaction write at a time: the service rejects concurrent changes to a
/// message's emotions.
pub(crate) static REACTIONS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A quick reaction from a notification: `key` (the picker's) put on the
/// message, in its turn with the window's reactions (TASK-1394).
pub(crate) async fn banner_reaction(
    p: Pressed,
    chat: &str,
    message: &str,
    key: &str,
) -> anyhow::Result<()> {
    use teams_cli::api::{emoticons::server_key, messages::set_reaction};
    run_one_at_a_time(p, &REACTIONS, |client| async move {
        set_reaction(&client, chat, message, server_key(key), true).await
    })
    .await
}

/// [`RECENT`]'s.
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

/// Whether what `account` waits for may still go: in the sign-in session
/// this is asked in first, or in a later one of the same account's (its
/// sign-in renewed). Another account's, or nobody's, ends the wait.
pub(crate) fn still_in(account: &str) -> impl Fn() -> bool + '_ {
    let session = teams_cli::auth::session();
    move || teams_cli::auth::session() == session || signed_in(account)
}

/// What an end with `account` no longer signed in is, as when a try's own
/// renewal is refused: stopped, whatever its error says, so it stays kept.
/// (An edit's text can't go back in its box then; Codex on #1155.)
fn as_stopped(account: &str, e: anyhow::Error) -> anyhow::Error {
    if user_action::stopped(&e) || signed_in(account) {
        e
    } else {
        tracing::info!("a person's action ended with its sign-in");
        user_action::Stopped.into()
    }
}

/// Send a scheduled message's cancel kept in this store
/// ([`crate::scheduled_cancels`]) as the actions go: on disk before it waits
/// for anything, only while its account is signed in, each try with a client
/// of its own (`send`'s own `cancel_client`), and kept when it's stopped. Any
/// other end takes it out of the store.
pub(crate) async fn run_cancel<T, F, Fut>(account: &str, id: &str, send: F) -> anyhow::Result<T>
where
    F: FnOnce(TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    flush();
    let sent = async { send(crate::backend::cancel_client(account).await?).await };
    let result = sent.await.map_err(|e| as_stopped(account, e));
    if !result.as_ref().err().is_some_and(user_action::stopped) {
        drop_cancel(id);
        flush();
    }
    result
}

async fn go<T, F, Fut>(
    p: Pressed,
    waits: impl Fn(),
    one: Option<&tokio::sync::Mutex<()>>,
    act: F,
) -> anyhow::Result<T>
where
    F: Fn(TeamsClient) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    let mut p = p;
    let Some((token, turn)) = p.kept.take() else {
        return Err(not_signed_in());
    };
    // (Replaced by a later edit before it began; or a sign-out between the
    // press and now forgot it: nothing to do.)
    let Some(account) = account_of(token) else {
        return Err(gone(token));
    };
    let in_account = still_in(&account);
    let still = || in_account() && here(token);
    let result = async {
        // Its turn now (nothing before it on its target, the one at a
        // time free) or not: one that waits is on disk before it does.
        let mut mine = one.and_then(|m| m.try_lock().ok());
        let at_once = turn.now()
            && next_left(&account, &turn.target).is_none()
            && (one.is_none() || mine.is_some());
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
        // (What an earlier run left on this message was pressed before it:
        // that goes first, and while that can't, this can't either.)
        send_left(&account, &turn.target, true).await?;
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
                // (From here a later edit can't take its place.)
                let Some(_out) = Out::go(token) else {
                    return Err(user_action::Stopped.into());
                };
                let from = now_ms();
                let r = act(client).await;
                if r.is_ok() {
                    left_by_ours(token, account, from, now_ms()).await;
                }
                if r.as_ref().err().is_some_and(held) {
                    waits();
                }
                r
            }
        })
        .await
    }
    .await
    .map_err(|e| as_stopped(&account, e));
    let result = match result {
        Err(e) if user_action::stopped(&e) && !here(token) => Err(gone(token)),
        r => r,
    };
    if result.as_ref().err().is_some_and(user_action::stopped) {
        // (Stopped by another sign-in: on disk for its own account's
        // next start, even one stopped before it had to wait.)
        leave(token);
    } else {
        end(token);
    }
    // (Its turn passes on now: the next on its target goes after it.)
    drop(turn);
    result
}

/// How long after its press an action is still sent (Teams: 48 h).
pub(crate) const KEPT_FOR_MS: i64 = 48 * 60 * 60 * 1000;
/// The failed tries after which it gets no more (Teams' maximum). As Teams
/// counts them: one try is one run of the action, with the transport's own
/// repeats after a 429 in it (docs/spec/send-pipeline.md, Replay limits).
pub(crate) const MAX_TRIES: u32 = 10;

/// This PC's clock, which a test can move.
fn now_ms() -> i64 {
    #[cfg(test)]
    let moved = CLOCK_MOVED.load(Ordering::SeqCst);
    #[cfg(not(test))]
    let moved = 0;
    teams_cli::clock::now_ms() + moved
}

#[cfg(test)]
static CLOCK_MOVED: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// How long an action whose `tries`th request just failed rests: a minute,
/// doubling up to an hour. So refreshes in a row don't use its tries up.
fn rest_ms(tries: u32) -> i64 {
    (60_000_i64 << tries.saturating_sub(1).min(6)).min(3_600_000)
}

/// Whether `w` rests after a failed request. (A clock set back ends it.)
fn resting(w: &Waiting) -> bool {
    w.failed_ms
        .is_some_and(|at| (0..rest_ms(w.tries)).contains(&(now_ms() - at)))
}

/// What to do with a kept action, by its message as read now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Judged {
    /// The message is as the action wants it: nothing to send.
    Done,
    /// It's as it was at the press: the action goes.
    Send,
    /// Changed or deleted elsewhere since: the action is dropped.
    Changed,
}

/// Judge the kept action `w` by its message (`None`: the service has none
/// to show you: deleted for good, or you're no longer in the chat). By the
/// edit time the service gave at the press; none kept counts as changed.
pub(crate) fn judge(w: &Waiting, read: Option<&MessageView>) -> Judged {
    let Some(m) = read else {
        // (A delete can overwrite nothing: the service says whether there
        // was something to delete.)
        return match w.kind {
            Kind::Delete => Judged::Send,
            _ => Judged::Changed,
        };
    };
    let done = match w.kind {
        Kind::Delete => m.deleted,
        Kind::Undelete => !m.deleted,
        Kind::Edit => !m.deleted && w.print.as_ref().is_some_and(|p| *p == shown_print(m)),
        _ => !m.deleted && has_reaction(m, &w.key) == w.on,
    };
    let unchanged = match w.kind {
        Kind::Reaction => !m.deleted,
        // (An undelete's message is deleted: that's what it undoes.)
        Kind::Undelete => w.edit_time_was == Some(m.edit_time),
        _ => !m.deleted && w.edit_time_was == Some(m.edit_time),
    };
    match (done, unchanged) {
        (true, _) => Judged::Done,
        (_, true) => Judged::Send,
        _ => Judged::Changed,
    }
}

/// Whether your reaction `key` is on `m`: the exact key, its skin tone too
/// (an earlier press's other tone isn't this one).
fn has_reaction(m: &MessageView, key: &str) -> bool {
    m.reactions.iter().any(|r| r.mine && r.my_key == key)
}

/// Send a kept action's request, its message being `read` now. False: an
/// edit's message was changed after that read, and nothing was written.
async fn send(
    client: &TeamsClient,
    w: &Waiting,
    read: Option<&MessageView>,
) -> anyhow::Result<bool> {
    use teams_cli::api::{emoticons::server_key, messages};
    let (chat, message) = (w.chat.as_str(), w.message.as_str());
    match (&w.kind, &w.request, read) {
        (Kind::Edit, Some(request), Some(m)) => {
            return request.send(client, chat, message, m.edit_time).await;
        }
        (Kind::Delete, ..) => messages::delete_message(client, chat, message).await?,
        (Kind::Undelete, ..) => messages::undelete_message(client, chat, message).await?,
        (Kind::Reaction, ..) => {
            let _one = REACTIONS.lock().await;
            // (The tone it replaces, unless it's off by now.)
            if let Some(old) = &w.replaces
                && read.is_some_and(|m| has_reaction(m, old))
            {
                messages::set_reaction(client, chat, message, server_key(old), false).await?;
            }
            messages::set_reaction(client, chat, message, server_key(&w.key), w.on).await?;
        }
        _ => anyhow::bail!("not an action that is sent later"),
    }
    Ok(true)
}

/// What a kept action came to at one go of it.
enum Came {
    /// Its message is as it wants it: with the edit time read then, when
    /// nothing had to be sent.
    Saved(Option<i64>),
    /// Dropped, and what is known of it.
    Dropped(Settled),
}

/// One go of the kept action `w` (`token`), its turn on its message come:
/// read, judged and sent if it still applies, through a hold and again after
/// a 429 as a press goes ([`user_action::run`]). An error: it still waits.
async fn go_left(token: Token, w: &Waiting) -> anyhow::Result<Came> {
    let account = w.account.as_str();
    let in_account = still_in(account);
    let still = || in_account() && here(token);
    // (Ten: a run that ended before the tenth was told.)
    let over = || w.tries >= MAX_TRIES || expired(token);
    if !w.sent && over() {
        return Ok(Came::Dropped(Settled::NotSaved));
    }
    // (Whether the last try's request to change the message went out.)
    let wrote = AtomicBool::new(false);
    let url = crate::backend::cancel_client(account)
        .await?
        .chat_service_url()
        .to_string();
    let r = user_action::run(&url, still, |_| {
        let (wrote, over) = (&wrote, &over);
        async move {
            wrote.store(false, Ordering::SeqCst);
            let late = over();
            if late && !w.sent {
                return Ok(Came::Dropped(Settled::NotSaved));
            }
            let client = crate::backend::cancel_client(account).await?;
            // (Again when an edit's message changed between this read and the
            // one its request is built from: judged by how it is then.)
            for _ in 0..2 {
                let read =
                    teams_cli::api::messages::read_message_if_shown(&client, &w.chat, &w.message)
                        .await;
                if late {
                    // (No more tries: only whether its last one was saved.)
                    let read = read.ok().flatten();
                    return Ok(match settled(w, read.as_ref()) {
                        Settled::Saved => Came::Saved(read.map(|m| m.edit_time)),
                        known => Came::Dropped(known),
                    });
                }
                let read = read?;
                match judge(w, read.as_ref()) {
                    Judged::Done => return Ok(Came::Saved(read.map(|m| m.edit_time))),
                    Judged::Changed => {
                        return Ok(Came::Dropped(match w.kind {
                            // (Its request went out, and the message isn't as it
                            // leaves it in all the view shows: can't be told.)
                            Kind::Edit if w.sent && read.is_some() => Settled::Unknown,
                            _ => Settled::NotSaved,
                        }));
                    }
                    Judged::Send => {}
                }
                let Some(_out) = Out::go(token) else {
                    return Err(user_action::Stopped.into());
                };
                wrote.store(true, Ordering::SeqCst);
                let from = now_ms();
                if send(&client, w, read.as_ref()).await? {
                    left_by_ours(token, account, from, now_ms()).await;
                    return Ok(Came::Saved(None));
                }
                wrote.store(false, Ordering::SeqCst);
            }
            // (No try of its: it waits, as with one that can't be read.)
            anyhow::bail!("its message reads differently each time")
        }
    })
    .await;
    let e = match r.map_err(|e| as_stopped(account, e)) {
        Err(e) if !user_action::stopped(&e) && wrote.into_inner() => e,
        r => return r,
    };
    match status(&e) {
        // (Nothing there to delete any more.)
        Some(404 | 410) if w.kind == Kind::Delete => Ok(Came::Saved(None)),
        // (Refused for good: no other try changes that.)
        Some(s @ 400..=499) if !matches!(s, 401 | 408 | 429) => {
            Ok(Came::Dropped(Settled::NotSaved))
        }
        s if failed_again(token) >= MAX_TRIES => Ok(Came::Dropped(match s {
            Some(429) => Settled::NotSaved,
            _ => Settled::Unknown,
        })),
        _ => Err(e),
    }
}

/// Send what an earlier run left of `account`'s on `target`, in the order it
/// was pressed, each after the one before it went or was dropped. By whoever
/// has the target's turn, so nothing else goes on it meanwhile. An error: one
/// still waits (it can't be read, or its request failed), and those after it.
/// `now`: also one that rests after a failed request.
async fn send_left(account: &str, target: &Target, now: bool) -> anyhow::Result<()> {
    while let Some((token, w)) = next_left(account, target) {
        if !now && resting(&w) {
            anyhow::bail!("its last request failed a moment ago");
        }
        // (Its place among the emoticons you used, as a press takes it.)
        let recent = (w.kind == Kind::Reaction && w.on).then(|| RECENT.press(&w.key));
        let came = match go_left(token, &w).await {
            Ok(came) => came,
            // (A later edit took its place, or a sign-out forgot it.)
            Err(e) if user_action::stopped(&e) && !here(token) => {
                gone(token);
                continue;
            }
            Err(e) => return Err(e),
        };
        tracing::info!(kind = ?w.kind, sent = matches!(came, Came::Saved(None)),
            dropped = matches!(came, Came::Dropped(_)), "a kept action settled");
        match came {
            Came::Saved(read) => {
                if let (Kind::Edit, Some(time)) = (w.kind, read) {
                    // (Saved by its earlier request: that left this time.)
                    set_base(token, Some(time));
                }
                end(token);
                if let Some(recent) = recent
                    && let Ok(client) = crate::backend::cancel_client(account).await
                    && let Err(e) = recent.save(&client).await
                {
                    tracing::warn!("recent reactions not saved: {e:#}");
                }
            }
            Came::Dropped(known) => drop_left(token, known),
        }
        if let Some(shown) = SHOWN.get() {
            shown(&w.chat);
        }
    }
    Ok(())
}

/// Called with the chat a kept action changed (or was dropped in), for its
/// view to follow (backend.rs).
pub(crate) static SHOWN: OnceLock<fn(&str)> = OnceLock::new();

/// What an earlier run left of `account`'s, once: each message's actions
/// sent ([`send_left`]), one message after the other, then what isn't sent
/// told with what was dropped, as one line (`say`). When a hold is on, what
/// isn't sent anyway is told first. Whether any still waits.
pub(crate) async fn send_and_tell(account: &str, say: &impl Fn(String)) -> bool {
    // (An earlier version's file taken over goes for good.)
    flush();
    // (Asked of the sign-in itself: this may begin after its end.)
    let still = || signed_in(account);
    if !still() {
        return false;
    }
    let held = match crate::backend::cancel_client(account).await {
        Ok(c) => !chat_gate::remaining(&c.chat_service_url()).is_zero(),
        Err(_) => false,
    };
    if held {
        tell(account, say).await;
    }
    for target in left_targets(account) {
        if !still() {
            return false;
        }
        let turn = Turn::take(&target.0, &target.1);
        turn.come().await;
        if let Err(e) = send_left(account, &target, false).await {
            // (Never the error's text: it can name a chat.)
            tracing::info!(status = ?status(&e), "a kept action still waits");
        }
    }
    if still() {
        tell(account, say).await;
    }
    still() && !left_targets(account).is_empty()
}

/// Read and tell `account`'s left actions that aren't sent (any more).
async fn tell(account: &str, say: &impl Fn(String)) {
    let session = teams_cli::auth::session();
    let Some(left) = to_tell(account, session) else {
        return;
    };
    let client = if left.iter().any(readable) {
        crate::backend::cancel_client(account).await.ok()
    } else {
        None
    };
    let mut read = Vec::new();
    for w in left {
        let m = match &client {
            Some(c) if readable(&w) => {
                teams_cli::api::messages::read_message(c, &w.chat, &w.message)
                    .await
                    .ok()
            }
            _ => None,
        };
        read.push((w, m));
    }
    let line = told(read, session);
    if !line.is_empty() {
        say(line);
    }
}

/// Send and tell what an earlier run left of `account`'s
/// ([`send_and_tell`]), and what then still waits (no network, a hold)
/// again: after a minute, then twice as long each time, up to a quarter of
/// an hour, or at once when asked to ([`start`] while this runs). Until
/// nothing is left or the account is signed out.
pub(crate) async fn run_left(account: String, say: impl Fn(String)) {
    let mut wait = 1;
    while send_and_tell(&account, &say).await {
        let rest = std::time::Duration::from_secs(60 * wait);
        if tokio::time::timeout(rest, again().notified())
            .await
            .is_err()
        {
            wait = (wait * 2).min(15);
        }
    }
    let mut s = lock();
    if s.sending.as_deref() == Some(&account) {
        s.sending = None;
    }
}

fn again() -> &'static tokio::sync::Notify {
    static AGAIN: OnceLock<tokio::sync::Notify> = OnceLock::new();
    AGAIN.get_or_init(tokio::sync::Notify::new)
}

/// Whether [`run_left`] is to be started for `account`: not while one runs,
/// which looks again at once instead. Memory only.
pub(crate) fn start(account: &str) -> bool {
    let mut s = lock();
    if s.sending.as_deref() == Some(account) {
        drop(s);
        again().notify_one();
        return false;
    }
    s.sending = Some(account.to_string());
    true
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

type Entry = (u64, Waiting);

#[derive(Default)]
struct Store {
    path: Option<PathBuf>,
    loaded: bool,
    next: u64,
    /// This run's, by token id, in the order of the presses.
    waiting: Vec<Entry>,
    /// What an earlier run left (read at open), and what a sign-in's end
    /// stopped in this one: sent or told by [`send_and_tell`]. Pressed
    /// before all in `waiting` on their messages; by token id too.
    left: Vec<Entry>,
    /// The cancels of scheduled messages (TASK-1178).
    cancels: Vec<Pending>,
    /// Entries this version can't read (a newer one's kind): kept as they
    /// are, never dropped unsaid.
    unread: Vec<serde_json::Value>,
    /// Those whose request is on its way now ([`Out`]).
    out: HashSet<u64>,
    /// Those a later edit took the place of, until their run ends.
    replaced: HashSet<u64>,
    /// The sign-in session whose reading of the left ones is under way
    /// (one at a time: a second refresh starts no second).
    telling: Option<u64>,
    /// The account whose [`run_left`] runs.
    sending: Option<String>,
    /// The messages whose kept edit or delete was dropped (chat, message),
    /// for their rows to say so; in memory only.
    failed: Vec<(Target, Kind)>,
    /// Changed since the file was written ([`flush`]).
    unsaved: bool,
    /// The file earlier versions kept the cancels in, taken over at open:
    /// removed once this store's own has them.
    taken_over: Option<PathBuf>,
}

impl Store {
    fn find(&mut self, token: Token) -> Option<&mut Waiting> {
        self.left
            .iter_mut()
            .chain(self.waiting.iter_mut())
            .find(|(id, _)| *id == token.0)
            .map(|(_, w)| w)
    }

    fn has(&self, token: Token) -> bool {
        self.entries().any(|(id, _)| *id == token.0)
    }

    fn take(&mut self, token: Token) -> Option<Waiting> {
        for list in [&mut self.left, &mut self.waiting] {
            if let Some(i) = list.iter().position(|(id, _)| *id == token.0) {
                return Some(list.remove(i).1);
            }
        }
        None
    }

    /// All of them, in the order of the presses on any one message.
    fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.left.iter().chain(&self.waiting)
    }

    /// `w` as the newest entry; its token.
    fn add(&mut self, w: Waiting, left: bool) -> Token {
        self.next += 1;
        let list = if left {
            &mut self.left
        } else {
            &mut self.waiting
        };
        list.push((self.next, w));
        Token(self.next)
    }
}

fn store() -> &'static Mutex<Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE.get_or_init(Default::default)
}

fn lock() -> std::sync::MutexGuard<'static, Store> {
    store().lock().unwrap_or_else(|e| e.into_inner())
}

/// A scheduled message's cancel in the file: beside the actions' entries,
/// told from them by its `kind`.
#[derive(Serialize, Deserialize)]
struct CancelEntry {
    kind: CancelKind,
    cancel: Pending,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CancelKind {
    CancelScheduled,
}

/// The entries of a file of the store's (or the cancels' earlier one);
/// None: it isn't there, or isn't such a list.
fn read_entries(path: &std::path::Path) -> Option<Vec<serde_json::Value>> {
    let bytes = std::fs::read(path).ok()?;
    let all = serde_json::from_slice(&bytes).ok();
    if all.is_none() {
        tracing::warn!("a file of waiting actions can't be read");
    }
    all
}

/// The file earlier versions kept this profile's cancels in, beside the
/// store's own `path`.
fn cancels_file(path: &std::path::Path) -> Option<PathBuf> {
    use crate::backend::{CANCELS_STEM, USER_ACTIONS_STEM};
    let rest = path
        .file_name()?
        .to_str()?
        .strip_prefix(USER_ACTIONS_STEM)?;
    Some(path.with_file_name(format!("{CANCELS_STEM}{rest}")))
}

/// Where this profile's waiting actions are kept (`None`: memory only).
/// Read once: what's there was left by a run that ended before it went. An
/// earlier version's file of cancels is taken over with it. Nothing is
/// written here (the Qt thread's): the next [`flush`] does.
pub(crate) fn open(path: Option<PathBuf>) {
    let mut s = lock();
    if s.loaded {
        return;
    }
    s.loaded = true;
    // (Entry by entry: one this version can't read stays as it is.)
    for v in path.as_deref().and_then(read_entries).unwrap_or_default() {
        if let Ok(c) = serde_json::from_value::<CancelEntry>(v.clone()) {
            s.cancels.push(c.cancel);
        } else if let Ok(w) = serde_json::from_value::<Waiting>(v.clone()) {
            s.add(w, true);
        } else {
            // (Not the error: it can quote an edit's text.)
            tracing::warn!("a waiting action this version can't read is kept");
            s.unread.push(v);
        }
    }
    if let Some(old) = path.as_deref().and_then(cancels_file)
        && let Some(all) = read_entries(&old)
    {
        for v in all {
            match serde_json::from_value::<Pending>(v.clone()) {
                // (Taken over before, the old file not yet gone then.)
                Ok(p) if s.cancels.iter().any(|q| q.id == p.id) => {}
                Ok(p) => s.cancels.push(p),
                Err(_) => {
                    tracing::warn!("a waiting cancel this version can't read is kept");
                    let v = serde_json::json!({ "kind": "cancel_scheduled", "cancel": v });
                    if !s.unread.contains(&v) {
                        s.unread.push(v);
                    }
                }
            }
        }
        s.taken_over = Some(old);
        s.unsaved = true;
    }
    s.path = path;
}

/// Whether anything is left to send or tell, or a file to take over:
/// nothing, nothing to read or say.
pub(crate) fn any_left() -> bool {
    let s = lock();
    !s.left.is_empty() || s.taken_over.is_some()
}

/// Synced writes and removals of the file so far (a measure, TASK-1179).
#[cfg(test)]
static DISK_OPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Remove `path`; not there is fine.
fn remove(path: &std::path::Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn save(s: &mut Store) {
    s.unsaved = false;
    let Some(path) = &s.path else { return };
    #[cfg(test)]
    DISK_OPS.fetch_add(1, Ordering::SeqCst);
    let cancels = s.cancels.iter().map(|c| {
        serde_json::to_value(CancelEntry {
            kind: CancelKind::CancelScheduled,
            cancel: c.clone(),
        })
    });
    let all: Vec<serde_json::Value> = s
        .entries()
        .map(|(_, w)| serde_json::to_value(w))
        .chain(cancels)
        .filter_map(Result::ok)
        .chain(s.unread.iter().cloned())
        .collect();
    let saved = if all.is_empty() {
        remove(path)
    } else {
        serde_json::to_vec(&all)
            .map_err(std::io::Error::other)
            .and_then(|b| teams_cli::private_fs::write_private(path, &b))
    };
    match saved {
        Err(e) => {
            tracing::warn!("waiting actions not saved: {e}");
            s.unsaved = true;
        }
        // (Only now is the earlier file's content safe here.)
        Ok(()) => {
            if let Some(old) = s.taken_over.take()
                && let Err(e) = remove(&old)
            {
                tracing::warn!("the earlier file of cancels not removed: {e}");
            }
        }
    }
}

/// Write what changed since the file was written. From a worker, never the
/// Qt thread.
pub(crate) fn flush() {
    let mut s = lock();
    if s.unsaved {
        save(&mut s);
    }
}

/// An action is pressed: kept in memory until [`end`] (on disk once its
/// worker [`persist`]s it or marks it sent: never a synced write here, on
/// the Qt thread). An edit takes the place of one of its message still
/// waiting (Teams: that one takes the new text), unless a delete or an
/// undelete was pressed in between; else it notes that another is still
/// here, as a delete does.
pub(crate) fn begin(mut w: Waiting) -> Token {
    let mut s = lock();
    let on_it = |o: &Waiting| o.at(&w.chat, &w.message) && o.of_account(&w.account);
    let last = s
        .entries()
        .filter(|(_, o)| on_it(o) && o.on_text() && o.dropped.is_none())
        .last()
        .map(|(id, _)| Token(*id));
    if w.kind == Kind::Edit
        && let Some(token) = last
        && !s.out.contains(&token.0)
    {
        let left = s.left.iter().any(|(id, _)| *id == token.0);
        // (Not one whose files are still to be uploaded: they'd be lost.
        // Nor an earlier run's sent without an answer: it's read first.)
        let takes = s
            .find(token)
            .is_some_and(|o| o.kind == Kind::Edit && o.request.is_some() && !(left && o.sent));
        if takes && let Some(before) = s.take(token) {
            w.edit_time_was = w.edit_time_was.max(before.edit_time_was);
            if !left {
                s.replaced.insert(token.0);
            }
        }
    }
    w.after_edit = w.on_text()
        && s.entries()
            .any(|(_, o)| o.kind == Kind::Edit && o.at(&w.chat, &w.message));
    if w.on_text() {
        // (A new attempt takes the row's failure off.)
        s.failed.retain(|((c, m), _)| !w.at(c, m));
    }
    s.add(w, false)
}

/// The action waits (its turn, or a hold): on disk as it is, from the
/// worker.
pub(crate) fn persist(token: Token) {
    let mut s = lock();
    if s.has(token) {
        save(&mut s);
    }
}

/// The account the action was made in (None after a [`forget`]).
fn account_of(token: Token) -> Option<String> {
    lock().find(token).map(|w| w.account.clone())
}

/// Whether the action is still kept.
fn here(token: Token) -> bool {
    lock().has(token)
}

/// What the run of an action no longer kept ends with: replaced by a later
/// edit, or forgotten by a sign-out.
fn gone(token: Token) -> anyhow::Error {
    if lock().replaced.remove(&token.0) {
        Replaced.into()
    } else {
        user_action::Stopped.into()
    }
}

/// A try's request is going out: from now on the action may be saved
/// without an answer.
pub(crate) fn mark_sent(token: Token) {
    let mut s = lock();
    let Some(w) = s.find(token) else {
        return;
    };
    if !w.sent {
        w.sent = true;
        save(&mut s);
    }
}

/// An action's request while it's on its way: marked sent, and no later
/// edit takes its place until it's answered.
struct Out(Token);

impl Out {
    /// None: the action is no longer kept, so nothing may go.
    fn go(token: Token) -> Option<Self> {
        let mut s = lock();
        if !s.has(token) {
            return None;
        }
        s.out.insert(token.0);
        drop(s);
        mark_sent(token);
        Some(Self(token))
    }
}

impl Drop for Out {
    fn drop(&mut self) {
        lock().out.remove(&self.0.0);
    }
}

/// The action went, failed for good, or its wait was ended: no longer
/// kept. What it was (None after a [`forget`]: nothing to say any more).
pub(crate) fn end(token: Token) -> Option<Waiting> {
    let mut s = lock();
    let w = s.take(token)?;
    save(&mut s);
    Some(w)
}

/// The action was stopped by its sign-in's end: left, on disk, for its
/// account's next one, before all that is pressed from now on.
fn leave(token: Token) {
    let mut s = lock();
    if let Some(i) = s.waiting.iter().position(|(id, _)| *id == token.0) {
        let w = s.waiting.remove(i);
        s.left.push(w);
        s.left.sort_by_key(|(id, _)| *id);
    }
    if s.has(token) {
        save(&mut s);
    }
}

/// A left action gets no more tries: kept until it's told.
fn drop_left(token: Token, known: Settled) {
    let mut s = lock();
    if let Some(w) = s.find(token) {
        w.dropped = Some(known);
        // (Only its telling is left of it.)
        w.request = None;
        save(&mut s);
    }
}

/// A left action's request failed once more: how many have.
fn failed_again(token: Token) -> u32 {
    let mut s = lock();
    let Some(w) = s.find(token) else {
        return 0;
    };
    w.tries += 1;
    w.failed_ms = Some(now_ms());
    let tries = w.tries;
    save(&mut s);
    tries
}

/// Whether the action's 48 h are over, by this PC's clock. Found before the
/// press, the clock was set back (or was ahead then): how long the action
/// has waited can't be told, and the 48 h begin now.
fn expired(token: Token) -> bool {
    let now = now_ms();
    let mut s = lock();
    let Some(w) = s.find(token) else {
        return false;
    };
    let waited = now - w.since_ms.unwrap_or(w.at_ms);
    if waited < 0 {
        w.since_ms = Some(now);
        save(&mut s);
        return false;
    }
    waited > KEPT_FOR_MS
}

/// Whether a later action that changes the message waits after `token`'s on
/// it.
fn followed(s: &Store, token: Token) -> bool {
    let Some((_, w)) = s.entries().find(|(id, _)| *id == token.0) else {
        return false;
    };
    s.entries()
        .any(|(id, o)| *id > token.0 && o.on_text() && o.at(&w.chat, &w.message))
}

/// The edit `token` left its message with the edit time `time`: what the
/// actions pressed after it on that message compare with, not the time at
/// their own press (else our own edit would count as somebody else's).
fn set_base(token: Token, time: Option<i64>) {
    let mut s = lock();
    if !followed(&s, token) {
        return;
    }
    let Some(target) = s.find(token).map(|w| w.target()) else {
        return;
    };
    let s = &mut *s;
    for (id, o) in s.left.iter_mut().chain(&mut s.waiting) {
        if *id > token.0 && o.on_text() && o.at(&target.0, &target.1) {
            o.edit_time_was = time;
            o.after_edit = false;
        }
    }
    s.unsaved = true;
}

/// The edit `token` just went (its request between `from` and `to` by this
/// PC's clock): if something waits after it on its message, the edit time it
/// left is read, for that to compare with. Only a time that is this edit's:
/// the one its request carried, or the message reads as it leaves it. Else
/// none, which counts as changed.
async fn left_by_ours(token: Token, account: &str, from: i64, to: i64) {
    let (w, waits) = {
        let mut s = lock();
        let waits = followed(&s, token);
        (s.find(token).cloned(), waits)
    };
    let Some(w) = w.filter(|w| waits && w.kind == Kind::Edit) else {
        return;
    };
    let read = async {
        let client = crate::backend::cancel_client(account).await?;
        teams_cli::api::messages::read_message(&client, &w.chat, &w.message).await
    };
    let ours = |m: &MessageView| {
        (from..=to).contains(&m.edit_time) || w.print.as_ref().is_some_and(|p| *p == shown_print(m))
    };
    let time = read.await.ok().filter(ours).map(|m| m.edit_time);
    set_base(token, time);
}

/// The first of `account`'s left actions on `target` that is still sent.
fn next_left(account: &str, target: &Target) -> Option<(Token, Waiting)> {
    lock()
        .left
        .iter()
        .find(|(_, w)| w.sendable() && w.at(&target.0, &target.1) && w.of_account(account))
        .map(|(id, w)| (Token(*id), w.clone()))
}

/// The messages `account`'s left actions that are still sent are on, the
/// first pressed first.
fn left_targets(account: &str) -> Vec<Target> {
    let mut all: Vec<Target> = Vec::new();
    for (_, w) in &lock().left {
        if w.sendable() && w.of_account(account) && !all.contains(&w.target()) {
            all.push(w.target());
        }
    }
    all
}

/// The messages of `chat` whose edit, delete or undelete an earlier run of
/// the account signed in now left and that still waits: their rows say
/// "Retrying...", as they did when it was pressed.
pub(crate) fn still_waiting(chat: &str) -> Vec<String> {
    let left: Vec<(String, String)> = lock()
        .left
        .iter()
        .filter(|(_, w)| w.chat == chat && w.on_text() && w.sendable())
        .map(|(_, w)| (w.message.clone(), w.account.clone()))
        .collect();
    // (The account is looked up only when something is left.)
    let Some(me) = (!left.is_empty()).then(me).flatten() else {
        return Vec::new();
    };
    left.into_iter()
        .filter(|(_, account)| crate::scheduled_cancels::same_account(&me, account))
        .map(|(message, _)| message)
        .collect()
}

/// The messages whose kept edit or delete was dropped, for their rows (JSON:
/// message id → "edit" or "delete"; "{}" for none).
pub(crate) fn failed_json() -> String {
    let failed: serde_json::Map<_, _> = lock()
        .failed
        .iter()
        // (Its kind's name for the QML, not a shown text.)
        .map(|((_, message), kind)| (message.clone(), serde_json::json!(kind)))
        .collect();
    serde_json::Value::Object(failed).to_string()
}

/// Cancel beside a kept delete that was dropped (TASK-1253): its row no
/// longer says so. An edit's stays.
pub(crate) fn forget_failed_delete(message: &str) {
    lock()
        .failed
        .retain(|((_, m), kind)| m != message || *kind != Kind::Delete);
}

/// Keep a scheduled message's cancel, in place of one of the same message
/// (memory only; [`flush`]).
pub(crate) fn keep_cancel(p: Pending) {
    let mut s = lock();
    s.cancels.retain(|q| q.id != p.id);
    s.cancels.push(p);
    s.unsaved = true;
}

/// The cancel of `id` is no longer kept (memory only; [`flush`]).
pub(crate) fn drop_cancel(id: &str) {
    let mut s = lock();
    let had = s.cancels.len();
    s.cancels.retain(|q| q.id != id);
    s.unsaved |= s.cancels.len() != had;
}

/// The cancels kept.
pub(crate) fn cancels() -> Vec<Pending> {
    lock().cancels.clone()
}

/// What an earlier run left for `account` that isn't sent (any more), to
/// read and tell in sign-in `session`: a copy. They stay, in memory and on
/// disk, until [`told`] says them, so a run that ends while they're read
/// loses nothing; the rest stays for its own account's start. None for none,
/// or while this session's reading is under way. Memory only: no write.
pub(crate) fn to_tell(account: &str, session: u64) -> Option<Vec<Waiting>> {
    let mut s = lock();
    if s.telling == Some(session) {
        return None;
    }
    let mine: Vec<Waiting> = s
        .left
        .iter()
        .filter(|(_, w)| w.of_account(account) && !w.sendable())
        .map(|(_, w)| w.clone())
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
/// more. The actions that were waiting, an earlier run's left ones first, to
/// say so.
pub(crate) fn forget() -> Vec<Waiting> {
    let mut s = lock();
    let was = s
        .left
        .iter()
        .chain(&s.waiting)
        .map(|(_, w)| w.clone())
        .collect();
    // (The ids go on: a handle from before is never a later entry's.)
    *s = Store {
        path: s.path.take(),
        taken_over: s.taken_over.take(),
        loaded: s.loaded,
        next: s.next,
        ..Store::default()
    };
    // (Nothing is left to keep: the file goes, an earlier one's too.)
    save(&mut s);
    was
}

/// What a read of the message says about an action whose request may
/// have reached the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Settled {
    /// It's as the action wanted: saved after all.
    Saved,
    /// It isn't.
    NotSaved,
    /// Can't tell (no read for its kind, or the read failed).
    Unknown,
}

/// Judge one left action by its message as read now (`None`: no read).
/// One that was to be sent was judged when it was dropped.
pub(crate) fn settled(w: &Waiting, read: Option<&MessageView>) -> Settled {
    if let Some(known) = w.dropped {
        return known;
    }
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
        Kind::Reaction => has_reaction(m, &w.key) == w.on,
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
        && w.dropped.is_none()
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
        let mut failed = Vec::new();
        for (w, read) in &left {
            let judged = settled(w, read.as_ref());
            if judged == Settled::Saved {
                continue;
            }
            // (An edit of the message made since, saved or refused, goes
            // before this one's text: not put back then, nor said so.)
            let mut w = w.clone();
            let had = w.back.is_some();
            w.back = w
                .back
                .take()
                .filter(|back| crate::edit_drafts::restore(&w.chat, &w.message, back.clone()));
            // (Its row says so too, in Teams' words: an edit or a delete
            // known not to be saved, and no newer edit in its place.)
            let newer = had && w.back.is_none();
            if judged == Settled::NotSaved && matches!(w.kind, Kind::Edit | Kind::Delete) && !newer
            {
                failed.push((w.target(), w.kind));
            }
            match judged {
                Settled::NotSaved => not_saved.push(w),
                _ => unknown.push(w),
            }
        }
        let mut s = lock();
        for (w, _) in &left {
            if let Some(i) = s.left.iter().position(|(_, l)| l == w) {
                s.left.remove(i);
            }
        }
        s.failed
            .retain(|(target, _)| failed.iter().all(|(t, _)| t != target));
        s.failed.append(&mut failed);
        save(&mut s);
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
