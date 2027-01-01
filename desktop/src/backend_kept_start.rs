// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! What a start shows before anything is read: the chat list (TASK-0491),
//! the Activity feed with its badge and the Quick views' counts (TASK-0909),
//! as last shown, kept in
//! one owner-only file (`chat-list.json` in the profile's config folder)
//! that names its account. Another account's file isn't shown, and a
//! sign-out removes it (`clear_stored_sign_in`).
//!
//! Kept items are shown, never announced: banners, sounds, the meeting
//! chat's wake-up and the missed count come only from items a read or a
//! push brings in ([`FeedSeen`]).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use serde_json::{Value, json};

use super::api::quick_views::{QuickItem, ReadOf, StreamRow};

/// A feed item's fields no view shows (the banner's own texts, the raw
/// template and context): not kept. What is kept is what Activity and
/// Mentions draw, and what opening an item needs.
pub(super) const FEED_NOT_KEPT: [&str; 6] = [
    "thread_type",
    "display_banner",
    "display_banner_v2",
    "template_params",
    "location",
    "activity_context",
];

/// The feed page as kept: its items (as fetched, without
/// [`FEED_NOT_KEPT`]) and the feed's read position.
pub(super) fn feed_for_keeping(items_json: &str, seen: u64) -> Option<Value> {
    let mut items: Vec<Value> = serde_json::from_str(items_json).ok()?;
    for i in items.iter_mut().filter_map(Value::as_object_mut) {
        for k in FEED_NOT_KEPT {
            i.remove(k);
        }
    }
    Some(json!({ "items": items, "seen": seen }))
}

/// The Activity badge: the items newer than the feed's read position (as
/// Teams counts what arrived since Activity was last opened). The same
/// count for a read page and a kept one.
pub(super) fn unread_of(ids: impl IntoIterator<Item = impl AsRef<str>>, seen: u64) -> i32 {
    ids.into_iter()
        .filter(|id| id.as_ref().parse::<u64>().is_ok_and(|id| id > seen))
        .count() as i32
}

/// The file's body for `me`. `masked`: what is in it is as the views
/// showed it, each meeting's chat as its meeting allows
/// ([`as_the_views_show`]); a file without it (an earlier build's, names in
/// the clear) is never shown, and the next write replaces it.
pub(super) fn body(me: &str, chats: &Value, feed: Option<&Value>) -> Value {
    let mut b = json!({ "me": me.to_ascii_lowercase(), "masked": true, "chats": chats });
    if let Some(f) = feed {
        b["feed"] = f.clone();
    }
    b
}

/// The kept body at `path`, when it is `me`'s and kept as the views
/// showed it (`masked`).
pub(super) fn read(path: &std::path::Path, me: &str) -> Option<Value> {
    let v: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let owner = v["me"].as_str()?;
    (!owner.is_empty() && owner.eq_ignore_ascii_case(me) && v["masked"] == true).then_some(v)
}

/// Whether thread `id` can be a meeting's, whose masking can hide its
/// people: a meeting's chat, or a channel (a channel meeting's).
fn maybe_a_meetings(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    id.starts_with("19:meeting_") || id.contains("@thread.tacv2") || id.contains("@thread.skype")
}

/// A list across chats (`json`: the chat list, the feed) with only the
/// entries whose chat (`chat_key`) can't be a meeting's: what is kept while
/// the account's masks aren't known. An entry without a chat goes too (it
/// can be a meeting's, and no masking can place it).
pub(super) fn without_meetings(json: &str, chat_key: &str) -> String {
    let Ok(mut list) = serde_json::from_str::<Vec<Value>>(json) else {
        return "[]".into();
    };
    list.retain(|e| {
        e[chat_key]
            .as_str()
            .is_some_and(|id| !id.is_empty() && !maybe_a_meetings(id))
    });
    serde_json::to_string(&list).unwrap_or_else(|_| "[]".into())
}

/// A list as a view showed it (`shown`, through its meeting's masking),
/// for keeping: as it is, or without any meeting's while the account's
/// masks aren't known (Codex security review on #976).
pub(super) fn kept_as_shown(shown: String, chat_key: &str) -> String {
    if super::identity_mask::known() {
        shown
    } else {
        without_meetings(&shown, chat_key)
    }
}

/// A list across chats (`json`) as the views show it, for keeping (the
/// feed's page: the list keeps what show_chats published).
pub(super) fn as_the_views_show(json: &str, chat_key: &str, sender_key: Option<&str>) -> String {
    kept_as_shown(
        super::identity_mask::scrub_by_chat(json, chat_key, sender_key),
        chat_key,
    )
}

/// The kept chat list (the published JSON), when there is one.
pub(super) fn chats_of(body: &Value) -> Option<String> {
    let chats = body["chats"].as_array()?;
    (!chats.is_empty()).then(|| serde_json::to_string(chats).ok())?
}

/// The kept feed: its items (JSON) and read position.
pub(super) fn feed_of(body: &Value) -> Option<(String, u64)> {
    let items = body.pointer("/feed/items")?.as_array()?;
    let seen = body.pointer("/feed/seen")?.as_u64()?;
    Some((serde_json::to_string(items).ok()?, seen))
}

/// The Quick views' counts as last shown, as the file keeps them: how many
/// saved messages, with the row the chat list had for them; followed threads
/// and the unread ones; unread mentions; reminders due. None: never read.
/// Numbers alone, nothing of what they count.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct Counts {
    #[serde(skip_serializing_if = "Option::is_none")]
    saved: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    saved_row: Option<StreamRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    followed: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    followed_unread: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mentions_unread: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reminders_due: Option<u16>,
}

fn count(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

/// The kept counts; none in an earlier build's file.
fn counts_of(body: &Value) -> Option<Counts> {
    serde_json::from_value(body.get("quick")?.clone()).ok()
}

/// A followed thread or a mention, for counting: its channel, if it's in
/// one, and whether it's unread.
#[derive(Debug, Clone, PartialEq)]
struct Place {
    channel: Option<String>,
    unread: bool,
}

fn places<'a>(items: impl IntoIterator<Item = &'a QuickItem>) -> Vec<Place> {
    items
        .into_iter()
        .map(|i| Place {
            channel: i.channel.then(|| i.thread_id.clone()),
            unread: i.unread,
        })
        .collect()
}

/// The ones the list counts, and how many of them are unread: one in a
/// channel only when `teams` (teamsJson) has the channel, or has no team
/// (ChatList's countFollowed, MentionsView's known). None while the teams
/// aren't read ("") and one is in a channel.
fn counted(places: &[Place], teams: &str) -> Option<(u16, u16)> {
    if teams.is_empty() && places.iter().any(|p| p.channel.is_some()) {
        return None;
    }
    let teams: Vec<Value> = serde_json::from_str(teams).unwrap_or_default();
    let known: HashSet<&str> = teams
        .iter()
        .flat_map(|t| t["channels"].as_array().into_iter().flatten())
        .filter_map(|c| c["id"].as_str())
        .collect();
    let shown = places.iter().filter(|p| {
        let channel = p.channel.as_deref();
        teams.is_empty() || channel.is_none_or(|c| known.contains(c))
    });
    let (all, unread) = shown.fold((0, 0), |(n, u), p| (n + 1, u + usize::from(p.unread)));
    Some((count(all), count(unread)))
}

/// The Quick views' counts of one account, and the reads they come from.
#[derive(Default)]
struct Quick {
    /// The account's MRI, lower case.
    me: String,
    counts: Counts,
    /// The read `counts.saved` comes from.
    saved: Option<ReadOf>,
    /// Read, and counted at each write (the teams come in after them).
    followed: Option<Vec<Place>>,
    mentions: Option<Vec<Place>>,
}

impl Quick {
    /// The last run's, from the file.
    fn kept(me: &str, counts: Counts) -> Self {
        Self {
            me: me.to_ascii_lowercase(),
            saved: Some(ReadOf::kept(SAVED, counts.saved_row.clone())),
            counts,
            ..Self::default()
        }
    }

    /// What to write, with the teams as they are now: a count that can't be
    /// told yet stays the one before.
    fn counts_now(&mut self, teams: &str) -> Counts {
        if let Some((n, unread)) = self.followed.as_ref().and_then(|p| counted(p, teams)) {
            self.counts.followed = Some(n);
            self.counts.followed_unread = Some(unread);
        }
        if let Some((_, unread)) = self.mentions.as_ref().and_then(|p| counted(p, teams)) {
            self.counts.mentions_unread = Some(unread);
        }
        self.counts.saved_row = self.saved.as_ref().and_then(|r| r.row().cloned());
        self.counts.clone()
    }
}

const SAVED: &str = "48:saved";

/// Write `body` at `path`, owner-only.
pub(super) fn write(path: &std::path::Path, body: &Value) {
    if let Err(e) = teams_cli::private_fs::write_private(path, body.to_string().as_bytes()) {
        tracing::debug!("start state not kept: {e}");
    }
}

/// What has been announced of the feed. The first read of a run announces
/// what came since it was asked for and nothing older (that was there), the
/// later ones what they bring that no read brought before. Kept items don't
/// count as read: a start shows them and announces nothing, and its first
/// read announces exactly what a start without them would.
#[derive(Default)]
pub(super) struct FeedSeen {
    read_once: bool,
    /// When a run's first read was asked for (ms): one that failed, or that
    /// a notification overtook, doesn't swallow what came after
    /// (TASK-1465).
    asked_at: Option<i64>,
    announced: HashSet<String>,
}

impl FeedSeen {
    /// A read is asked for at `now` (ms).
    pub(super) fn asked(&mut self, now: i64) {
        self.asked_at.get_or_insert(now);
    }

    /// The keys of a read's (or a push's read's) items to announce now;
    /// each comes with its item's time (ms; None: it names none).
    pub(super) fn read(&mut self, keys: &[(String, Option<i64>)]) -> Vec<String> {
        let first = !self.read_once;
        self.read_once = true;
        let since = self.asked_at;
        let came_since = |at: Option<i64>| at.zip(since).is_some_and(|(at, since)| at >= since);
        let fresh: Vec<String> = keys
            .iter()
            .filter(|(k, at)| !self.announced.contains(k) && (!first || came_since(*at)))
            .map(|(k, _)| k.clone())
            .collect();
        self.announced.extend(keys.iter().map(|(k, _)| k.clone()));
        fresh
    }

    /// Whether a read has come in this run (the feed shown isn't only the
    /// kept one).
    pub(super) fn has_read(&self) -> bool {
        self.read_once
    }
}

/// The notifications a push named that no read of the feed has brought
/// yet. A read that fails, or whose page lacks one of them, is made again
/// once, so that none is lost without a word (TASK-1465).
#[derive(Default)]
pub(super) struct FeedAwaited {
    /// Each item's id, and whether the feed was asked for it a second time.
    ids: HashMap<String, bool>,
    /// The last read failed, and was made again for it.
    failed: bool,
}

impl FeedAwaited {
    /// A push named these items.
    pub(super) fn pushed(&mut self, ids: Vec<String>) {
        if !ids.is_empty() {
            self.failed = false;
        }
        for id in ids {
            self.ids.entry(id).or_default();
        }
    }

    /// What a read that begins now has to bring.
    pub(super) fn waiting(&self) -> Vec<String> {
        self.ids.keys().cloned().collect()
    }

    /// The read that began with `waiting` ended with `page`'s items (None:
    /// it failed). Whether the feed is read again for what's missing.
    pub(super) fn read(&mut self, waiting: &[String], page: Option<&[String]>) -> bool {
        let Some(page) = page else {
            return !std::mem::replace(&mut self.failed, true);
        };
        self.failed = false;
        let mut again = false;
        for id in waiting {
            if page.contains(id) {
                self.ids.remove(id);
            } else if self.ids.get(id) == Some(&false) {
                self.ids.insert(id.clone(), true);
                again = true;
            } else if self.ids.remove(id).is_some() {
                tracing::warn!("activity: a pushed notification isn't in the feed");
            }
        }
        again
    }
}

/// The badge after a read: the items newer than its read position, or the
/// badge as it was when the position couldn't be read (not every item
/// counted as new).
pub(super) fn badge_after_read(ids: &[String], horizon: Option<u64>, before: i32) -> i32 {
    horizon.map_or(before, |seen| unread_of(ids, seen))
}

/// What the next write keeps, each piece with the sign-in session it was
/// read in (`teams_cli::auth::session`): a write keeps only the pieces of
/// the session it writes for, which `save_in_session` checks again, so
/// one account's feed never goes into another's file.
#[derive(Default)]
pub(super) struct Kept {
    chats: Option<(u64, Value)>,
    feed: Option<(u64, Value)>,
    /// The account the feed is of: the file's at a start, the reader's
    /// after a read (none: not told). It is never kept nor read for
    /// another, see [`Kept::drop_feed_not_of`].
    feed_account: Option<String>,
    /// The Quick views' counts, by their account alone: a renewed sign-in
    /// (a new session) of the same account reads none of them again.
    quick: Option<Quick>,
    /// When the last write was taken (seconds).
    at: Option<u64>,
    /// The session a write is waiting for.
    queued: Option<u64>,
}

/// Seconds between writes.
pub(super) const EVERY_S: u64 = 30;

impl Kept {
    pub(super) const fn new() -> Self {
        Self {
            chats: None,
            feed: None,
            feed_account: None,
            quick: None,
            at: None,
            queued: None,
        }
    }

    /// A write for `session`, unless one is waiting for it: after how many
    /// seconds (at most one write every [`EVERY_S`]).
    fn schedule(&mut self, session: u64, now: u64) -> Option<u64> {
        if self.queued == Some(session) {
            return None;
        }
        self.queued = Some(session);
        Some(self.at.map_or(0, |at| (at + EVERY_S).saturating_sub(now)))
    }

    /// The published chat list.
    pub(super) fn keep_chats(&mut self, session: u64, chats: Value, now: u64) -> Option<u64> {
        self.chats = Some((session, chats));
        self.schedule(session, now)
    }

    /// A read's position for `session`: its `horizon`, or the one kept
    /// when that is further (a read begun before Activity was opened comes
    /// back with the position from before); none when it couldn't be read.
    pub(super) fn seen_for(&self, session: u64, horizon: Option<u64>) -> Option<u64> {
        let h = horizon?;
        let kept = self
            .feed
            .as_ref()
            .filter(|(s, _)| *s == session)
            .and_then(|(_, f)| f["seen"].as_u64());
        Some(kept.map_or(h, |k| k.max(h)))
    }

    /// The feed's first page as read (`items_json`) and its read position;
    /// none without a known position (the one kept before stays).
    /// (The tests' reads, of no account told.)
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub(super) fn keep_feed(
        &mut self,
        session: u64,
        items_json: &str,
        horizon: Option<u64>,
        now: u64,
    ) -> Option<u64> {
        self.keep_feed_of(session, None, items_json, horizon, now)
    }

    /// [`Kept::keep_feed`], read for account `me`.
    fn keep_feed_of(
        &mut self,
        session: u64,
        me: Option<&str>,
        items_json: &str,
        horizon: Option<u64>,
        now: u64,
    ) -> Option<u64> {
        if let Some(me) = me {
            self.drop_feed_not_of(me);
        }
        let feed = feed_for_keeping(items_json, self.seen_for(session, horizon)?)?;
        self.feed = Some((session, feed));
        self.feed_account = me.map(str::to_ascii_lowercase);
        self.schedule(session, now)
    }

    /// A feed of another account than `me` goes: the start's, when the
    /// sign-in turned out to be another's in the same session. Its read
    /// position isn't `me`'s, nor written into `me`'s file.
    fn drop_feed_not_of(&mut self, me: &str) {
        if self
            .feed_account
            .as_deref()
            .is_some_and(|a| !a.eq_ignore_ascii_case(me))
        {
            self.feed = None;
            self.feed_account = None;
        }
    }

    /// The kept feed of `session`, to change in place.
    fn feed_mut(&mut self, session: u64) -> Option<&mut Value> {
        self.feed
            .as_mut()
            .filter(|(s, _)| *s == session)
            .map(|(_, f)| f)
    }

    /// Activity opened: read up to `seen` (the badge goes).
    pub(super) fn set_seen(&mut self, session: u64, seen: u64, now: u64) -> Option<u64> {
        if !self.raise_seen(session, seen) {
            return None;
        }
        self.schedule(session, now)
    }

    /// Activity opened before the account is known (the overview still
    /// loads): the read position moves here only. The account's next write
    /// (the overview's list) takes it; a write for another account drops
    /// it (Codex on #976).
    pub(super) fn hold_seen(&mut self, session: u64, seen: u64) {
        self.raise_seen(session, seen);
    }

    fn raise_seen(&mut self, session: u64, seen: u64) -> bool {
        let Some(feed) = self.feed_mut(session) else {
            return false;
        };
        if feed["seen"].as_u64().is_some_and(|s| s >= seen) {
            return false;
        }
        feed["seen"] = json!(seen);
        true
    }

    /// An item marked read or unread.
    pub(super) fn set_item_unread(
        &mut self,
        session: u64,
        id: &str,
        unread: bool,
        now: u64,
    ) -> Option<u64> {
        let item = self
            .feed_mut(session)?
            .get_mut("items")?
            .as_array_mut()?
            .iter_mut()
            .find(|i| i["id"].as_str() == Some(id))?;
        item["unread"] = json!(unread);
        self.schedule(session, now)
    }

    /// An item removed.
    pub(super) fn remove_item(&mut self, session: u64, id: &str, now: u64) -> Option<u64> {
        let items = self.feed_mut(session)?.get_mut("items")?.as_array_mut()?;
        let before = items.len();
        items.retain(|i| i["id"].as_str() != Some(id));
        if items.len() == before {
            return None;
        }
        self.schedule(session, now)
    }

    /// A start from the kept file `body`: the list and the feed to show
    /// (items JSON, read position), the feed kept again for `session` (the
    /// list usually comes in before the feed is read: its write keeps the
    /// feed shown, not none).
    pub(super) fn start_from(
        &mut self,
        session: u64,
        body: &Value,
    ) -> Option<(String, Option<(String, u64)>)> {
        let chats = chats_of(body)?;
        let feed = feed_of(body);
        // (Not over a feed this session read already; over one a late read
        // of the account before left behind.)
        if self.feed.as_ref().is_none_or(|(s, _)| *s != session)
            && let Some(f) = body.get("feed")
        {
            self.feed = Some((session, f.clone()));
            self.feed_account = body["me"].as_str().map(str::to_ascii_lowercase);
        }
        // (Nor over counts this run read for the account.)
        if let Some(me) = body["me"].as_str()
            && self.quick_of(me).is_none()
        {
            self.quick = counts_of(body).map(|c| Quick::kept(me, c));
        }
        Some((chats, feed))
    }

    /// The write for account `me` (see [`Kept::take`]): never with
    /// another account's feed. Only a feed of this write's session is
    /// dropped: a late write of the account before never touches the feed
    /// of the session after it (which [`Kept::take`] leaves out anyway).
    pub(super) fn take_for(
        &mut self,
        session: u64,
        me: &str,
        now: u64,
    ) -> Option<(Value, Option<Value>)> {
        if self.feed.as_ref().is_some_and(|(s, _)| *s == session) {
            self.drop_feed_not_of(me);
        }
        self.take(session, now)
    }

    /// What the write waiting for `session` keeps: its list, with its feed
    /// (pieces of another session are left out); none without a list.
    pub(super) fn take(&mut self, session: u64, now: u64) -> Option<(Value, Option<Value>)> {
        if self.queued == Some(session) {
            self.queued = None;
        }
        let chats = self
            .chats
            .as_ref()
            .filter(|(s, c)| *s == session && c.as_array().is_some_and(|a| !a.is_empty()))?
            .1
            .clone();
        let feed = self
            .feed
            .as_ref()
            .filter(|(s, _)| *s == session)
            .map(|(_, f)| f.clone());
        self.at = Some(now);
        Some((chats, feed))
    }

    /// The counts of account `me`.
    fn quick_of(&mut self, me: &str) -> Option<&mut Quick> {
        self.quick
            .as_mut()
            .filter(|q| q.me.eq_ignore_ascii_case(me))
    }

    /// A count read for account `me` (`change`). One read in a sign-in that
    /// has ended (`lands` false) changes only its own account's counts, and
    /// never takes the place of the next account's.
    fn keep_quick(
        &mut self,
        session: u64,
        me: &str,
        lands: bool,
        now: u64,
        change: impl FnOnce(&mut Quick),
    ) -> Option<u64> {
        if self.quick_of(me).is_none() {
            if !lands {
                return None;
            }
            self.quick = Some(Quick {
                me: me.to_ascii_lowercase(),
                ..Quick::default()
            });
        }
        change(self.quick_of(me)?);
        self.schedule(session, now)
    }

    /// The counts a load of `me`'s starts with: the file's, or this run's
    /// own when it has read them.
    fn counts_to_show(&mut self, me: &str) -> Option<Counts> {
        self.quick_of(me).map(|q| q.counts_now(""))
    }

    /// The saved messages' count of `me` and the read it comes from.
    fn saved_of(&mut self, me: &str) -> Option<(u16, ReadOf)> {
        let q = self.quick_of(me)?;
        Some((q.counts.saved?, q.saved.clone()?))
    }

    /// A sign-out: nothing this run would keep is written after it.
    pub(super) fn forget(&mut self) {
        self.quick = None;
        self.chats = None;
        self.feed = None;
        self.feed_account = None;
        self.queued = None;
    }
}

static KEPT: Mutex<Kept> = Mutex::new(Kept::new());

fn lock(kept: &Mutex<Kept>) -> std::sync::MutexGuard<'_, Kept> {
    kept.lock().unwrap_or_else(|e| e.into_inner())
}

fn kept() -> std::sync::MutexGuard<'static, Kept> {
    lock(&KEPT)
}

fn now_s() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// The session now.
pub(super) fn session() -> u64 {
    teams_cli::auth::session()
}

/// Whose file a write is and where it goes, taken where the change is
/// made and carried into the write.
#[derive(Clone)]
pub(super) struct Owner {
    pub(super) session: u64,
    pub(super) me: String,
    pub(super) path: std::path::PathBuf,
}

/// The signed-in account of `session`, none when signed out. Every
/// keep_*/set_* below is called on the Qt thread (the chat list's publish
/// and the Activity feed's reads and changes), and must be: the signed-in
/// state and the account's id are the core's, which answers there only
/// (off it, never signed in). A keep before both are known is dropped:
/// the first list is published after both are set (the overview's
/// answer sets them first), so it is kept.
fn owner(session: u64) -> Option<Owner> {
    if !super::core_signed_in() {
        return None;
    }
    Some(Owner {
        session,
        me: super::my_mri()?,
        path: teams_cli::config::kept_chat_list_path()?,
    })
}

/// The published chat list, kept for the next start.
pub(super) fn keep_chats(chats_json: &str) {
    let Ok(chats) = serde_json::from_str::<Value>(chats_json) else {
        return;
    };
    if let Some(o) = owner(session()) {
        keep_chats_in(&KEPT, o, chats, now_s());
    }
}

fn keep_chats_in(kept: &'static Mutex<Kept>, o: Owner, chats: Value, now: u64) {
    let wait = lock(kept).keep_chats(o.session, chats, now);
    write_after(kept, o, wait);
}

/// A read's position for `session` (see [`Kept::seen_for`]).
pub(super) fn seen_for(session: u64, horizon: Option<u64>) -> Option<u64> {
    let mut k = kept();
    if let Some(me) = super::my_mri() {
        k.drop_feed_not_of(&me);
    }
    k.seen_for(session, horizon)
}

/// The feed page read in `session` (begun then) with its read position.
pub(super) fn keep_feed(session: u64, items_json: &str, horizon: Option<u64>) {
    if let Some(o) = owner(session) {
        keep_feed_in(&KEPT, o, items_json, horizon, now_s());
    }
}

fn keep_feed_in(
    kept: &'static Mutex<Kept>,
    o: Owner,
    items_json: &str,
    horizon: Option<u64>,
    now: u64,
) {
    let wait = lock(kept).keep_feed_of(o.session, Some(&o.me), items_json, horizon, now);
    write_after(kept, o, wait);
}

/// Activity opened: read up to `seen`.
pub(super) fn set_seen(seen: u64) {
    let s = session();
    set_seen_in(&KEPT, owner(s), s, seen, now_s());
}

/// [`set_seen`] in `kept`: before the account is known (`o` none, the
/// overview still loading) the position is held for its next write.
fn set_seen_in(kept: &'static Mutex<Kept>, o: Option<Owner>, session: u64, seen: u64, now: u64) {
    let Some(o) = o else {
        lock(kept).hold_seen(session, seen);
        return;
    };
    let wait = lock(kept).set_seen(o.session, seen, now);
    write_after(kept, o, wait);
}

/// An item marked read or unread.
pub(super) fn set_item_unread(id: &str, unread: bool) {
    let Some(o) = owner(session()) else { return };
    let wait = kept().set_item_unread(o.session, id, unread, now_s());
    write_after(&KEPT, o, wait);
}

/// An item removed.
pub(super) fn remove_item(id: &str) {
    let Some(o) = owner(session()) else { return };
    let wait = kept().remove_item(o.session, id, now_s());
    write_after(&KEPT, o, wait);
}

/// The start: the kept list and feed to show (see [`Kept::start_from`]).
/// The Quick views' counts, which go with them, are told to the views here.
pub(super) fn start_from(body: &Value) -> Option<(String, Option<(String, u64)>)> {
    let (shown, counts) = {
        let mut k = kept();
        let shown = k.start_from(session(), body)?;
        (shown, k.counts_to_show(body["me"].as_str()?))
    };
    if let Some(counts) = counts {
        // (The session makes the same counts, told again to the same account
        // signed in again, another answer: the views hear changes alone.)
        let told = json!({ "op": KEPT_COUNTS, "channel": "", "ok": true, "data": counts,
            "session": session() });
        super::CHAT.with(|c| {
            // identity_mask: numbers alone
            c.set_channel_action_result(super::QString::from(told.to_string().as_str()));
        });
    }
    Some(shown)
}

/// The answer (channelActionResult) that tells the Quick views' counts as
/// kept. A name of its own: the Saved view takes "quick-saved" for its items.
const KEPT_COUNTS: &str = "quick-kept";

/// The argument of "quick-saved" that asks for the count alone: read only
/// when the kept one doesn't stand.
const UNLESS_UNCHANGED: &str = "unless-unchanged";

/// The name a channel action's answer goes by: `op`, but for a kept count
/// ([`saved_answer`]).
pub(super) fn answer_name<'a>(op: &'a str, result: &anyhow::Result<Value>) -> &'a str {
    match result {
        Ok(Value::Object(_)) if op == "quick-saved" => KEPT_COUNTS,
        _ => op,
    }
}

/// "quick-saved": the saved messages, or, asked for the count alone
/// ([`UNLESS_UNCHANGED`]) while the kept one stands, that, and nothing read.
pub(super) async fn saved_answer(client: &super::TeamsClient, arg: &str) -> anyhow::Result<Value> {
    saved_answer_in(&KEPT, client, arg).await
}

async fn saved_answer_in(
    kept: &'static Mutex<Kept>,
    client: &super::TeamsClient,
    arg: &str,
) -> anyhow::Result<Value> {
    if arg == UNLESS_UNCHANGED {
        let before = lock(kept).saved_of(&client.self_mri().unwrap_or_default());
        if let Some((n, of)) = before
            && of.stands(client)
        {
            tracing::info!("48:saved is as it was listed: not read");
            return Ok(json!({ "saved": n }));
        }
    }
    let (items, of) = super::api::quick_views::saved_read(client).await?;
    keep_quick_in(kept, client, |q| {
        q.counts.saved = Some(count(items.len()));
        q.saved = Some(of);
    });
    Ok(serde_json::to_value(items)?)
}

/// "quick-followed": the followed threads, read each time.
pub(super) async fn followed_answer(client: &super::TeamsClient) -> anyhow::Result<Value> {
    let items = super::api::quick_views::followed(client).await?;
    keep_quick_in(&KEPT, client, |q| q.followed = Some(places(&items)));
    Ok(serde_json::to_value(items)?)
}

/// "quick-mentions": the mentions, read each time.
pub(super) async fn mentions_answer(client: &super::TeamsClient) -> anyhow::Result<Value> {
    let items = super::api::quick_views::mentions(client).await?;
    let seen = places(items.iter().map(|m| &m.item));
    keep_quick_in(&KEPT, client, |q| q.mentions = Some(seen));
    Ok(serde_json::to_value(items)?)
}

/// What `client`'s sign-in read, kept for its account.
fn keep_quick_in(
    kept: &'static Mutex<Kept>,
    client: &super::TeamsClient,
    change: impl FnOnce(&mut Quick),
) {
    let (Some(me), Some(path)) = (client.self_mri(), teams_cli::config::kept_chat_list_path())
    else {
        return;
    };
    let session = client.session();
    let wait = lock(kept).keep_quick(session, &me, lands(session), now_s(), change);
    write_after(kept, Owner { session, me, path }, wait);
}

/// The reminders due, as shown.
pub(super) fn keep_reminders_due(due: usize) {
    let Some(o) = owner(session()) else { return };
    let wait = kept().keep_quick(o.session, &o.me, true, now_s(), |q| {
        q.counts.reminders_due = Some(count(due));
    });
    write_after(&KEPT, o, wait);
}

/// The teams as shown now (teamsJson), "" before they are read.
async fn teams_shown() -> String {
    let (tell, told) = tokio::sync::oneshot::channel();
    super::CHAT.queue(move |c| {
        let _ = tell.send(c.teams_json().to_string());
    });
    told.await.unwrap_or_default()
}

/// Whose views the window holds (the chat list, the open chat, the
/// Activity feed and its badge): the account the last load was begun for,
/// with its sign-in session. Not one before the first load.
#[derive(Default)]
pub(super) struct ShownFor(Option<(u64, Option<String>)>);

impl ShownFor {
    pub(super) const fn new() -> Self {
        Self(None)
    }

    /// A load begun in sign-in `session` for `me` (none: the account isn't
    /// in the config yet): whether what the window holds goes first.
    /// Another known account's goes. When either can't be told, it goes
    /// only with a new sign-in (a session changes at every sign-in and
    /// refusal, and only then can the account change): a first load before
    /// the account was known, and the next that knows it, are the same
    /// sign-in's and keep the chat just opened. The same account's stays,
    /// in a new sign-in too (its session ended and it signed in again).
    pub(super) fn load_for(&mut self, session: u64, me: Option<&str>) -> bool {
        let goes = match (&self.0, me) {
            (None, _) => false,
            (Some((_, Some(was))), Some(me)) => was != me,
            (Some((was, _)), _) => *was != session,
        };
        self.0 = Some((session, me.map(str::to_string)));
        goes
    }
}

static SHOWN_FOR: Mutex<ShownFor> = Mutex::new(ShownFor::new());

/// A load begun for `me` in this sign-in (see [`ShownFor::load_for`]).
pub(super) fn views_go(me: Option<&str>) -> bool {
    SHOWN_FOR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .load_for(session(), me)
}

/// Whether the feed in memory (`raw`, as fetched) shows anything: a push
/// or a read did, and the kept feed doesn't go over it. An empty one (none
/// yet, or forgotten with its account) doesn't.
pub(super) fn feed_shows(raw: &str) -> bool {
    serde_json::from_str::<Vec<Value>>(raw).is_ok_and(|v| !v.is_empty())
}

/// Whether a feed read begun in `begun` may still show what it brought:
/// not once its sign-in has ended. Its feed, badge and banners would land
/// on the next account's screen, and its read would count as that
/// account's first.
pub(super) fn lands(begun: u64) -> bool {
    lands_in(begun, session())
}

fn lands_in(begun: u64, now: u64) -> bool {
    begun == now
}

/// A sign-out (see [`Kept::forget`]).
pub(super) fn forget() {
    kept().forget();
}

/// Write `o`'s file after `wait` seconds, when one is due. (On the
/// runtime: everything it needs of the account came with `o`.)
fn write_after(kept: &'static Mutex<Kept>, o: Owner, wait: Option<u64>) {
    let Some(wait) = wait else { return };
    super::runtime().spawn(async move {
        if wait > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(wait)).await;
        }
        let teams = teams_shown().await;
        let b = {
            let mut k = lock(kept);
            let Some((chats, feed)) = k.take_for(o.session, &o.me, now_s()) else {
                return;
            };
            let mut b = body(&o.me, &chats, feed.as_ref());
            if let Some(q) = k.quick_of(&o.me) {
                b["quick"] = json!(q.counts_now(&teams));
            }
            b
        };
        // (Written only if this session is still the signed-in one: a
        // sign-out removes the file, and nothing begun before it may write
        // it back.)
        let _ = tokio::task::spawn_blocking(move || {
            teams_cli::auth::save_in_session(o.session, || write(&o.path, &b))
        })
        .await;
    });
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn temp_path() -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "ost-kept-start-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        (dir.join("chat-list.json"), dir)
    }

    /// A kept feed item keeps what the views draw and opening it needs, and
    /// leaves out what no view shows.
    #[test]
    fn a_kept_feed_item_keeps_only_what_the_views_show() {
        let items = json!([{ "id": "1795000000001", "kind": "mention", "title": "Ann", "preview": "hi",
            "thread_id": "19:a@thread.v2", "message_id": "1795", "activity_type": "mention",
            "display_banner": "Ann mentioned you", "display_banner_v2": "x", "template_params": { "a": 1 },
            "location": { "x": 1 }, "activity_context": { "y": 2 }, "thread_type": "chat" }]);
        let kept = feed_for_keeping(&items.to_string(), 7).unwrap();
        let i = &kept["items"][0];
        for k in FEED_NOT_KEPT {
            assert!(i.get(k).is_none(), "{k} kept");
        }
        for k in [
            "id",
            "kind",
            "title",
            "preview",
            "thread_id",
            "message_id",
            "activity_type",
        ] {
            assert_eq!(i[k], items[0][k], "{k}");
        }
        assert_eq!(kept["seen"], 7);
    }

    /// The feed comes back with the list for the same account only, the
    /// file owner-only; a file from before (no feed) gives the list alone.
    #[test]
    fn the_feed_is_kept_with_the_list_for_its_account_only() {
        let (path, dir) = temp_path();
        let me = "8:orgid:33333333-3333-3333-3333-00000000000f";
        let chats = json!([{ "id": "19:a@thread.v2", "name": "A" }]);
        let feed = feed_for_keeping(
            r#"[{"id":"1795000000002","kind":"reaction"}]"#,
            1795000000001,
        )
        .unwrap();
        write(&path, &body(&me.to_ascii_uppercase(), &chats, Some(&feed)));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let b = read(&path, me).expect("kept");
        assert_eq!(
            serde_json::from_str::<Value>(&chats_of(&b).unwrap()).unwrap(),
            chats
        );
        let (items, seen) = feed_of(&b).expect("feed");
        assert_eq!(seen, 1795000000001);
        assert_eq!(
            serde_json::from_str::<Value>(&items).unwrap()[0]["id"],
            "1795000000002"
        );
        assert!(read(&path, "8:orgid:someone-else").is_none());
        write(&path, &body(me, &chats, None));
        let b = read(&path, me).unwrap();
        assert!(chats_of(&b).is_some() && feed_of(&b).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The badge counts the items newer than the read position, a kept page
    /// as a read one.
    #[test]
    fn the_badge_counts_what_came_after_the_read_position() {
        let ids = ["1795000000003", "1795000000002", "1795000000001", "x"];
        assert_eq!(unread_of(ids, 1795000000001), 2);
        assert_eq!(unread_of(ids, 0), 3);
        assert_eq!(unread_of(ids, 1795000000003), 0);
    }

    const A: u64 = 1;
    const B: u64 = 2;

    fn page(items: &[(&str, bool)]) -> String {
        let v: Vec<Value> = items
            .iter()
            .map(|(id, u)| json!({ "id": id, "kind": "reaction", "unread": u }))
            .collect();
        serde_json::to_string(&v).unwrap()
    }

    /// One account's feed never goes into another's file: a read begun as
    /// A that ends after A signed out (and B in) isn't written with B's
    /// list, and a write waiting for A doesn't swallow B's.
    #[test]
    fn a_write_keeps_only_its_own_sessions_pieces() {
        let mut k = Kept::new();
        assert_eq!(k.keep_chats(A, json!([{ "id": "a" }]), 100), Some(0));
        k.forget();
        // (A's feed read ends after the sign-out.)
        assert!(
            k.keep_feed(A, &page(&[("9", true)]), Some(1), 101)
                .is_some()
        );
        // B's list: a write of its own, though one waits for A.
        assert!(k.keep_chats(B, json!([{ "id": "b" }]), 102).is_some());
        assert_eq!(k.take(A, 103), None, "A has no list to keep");
        let (chats, feed) = k.take(B, 103).expect("B's write");
        assert_eq!(chats, json!([{ "id": "b" }]));
        assert_eq!(feed, None, "A's feed isn't kept with B's list");
        // Without a sign-out in between (a sign-in that ended on its own):
        // a write waiting for A doesn't swallow B's first list.
        let mut k = Kept::new();
        assert!(k.keep_chats(A, json!([{ "id": "a" }]), 100).is_some());
        assert!(k.keep_chats(B, json!([{ "id": "b" }]), 101).is_some());
        assert_eq!(
            k.keep_chats(B, json!([{ "id": "b2" }]), 101),
            None,
            "one write waits for B"
        );
    }

    /// The kept feed shown at start goes with the start's first write: the
    /// list usually comes in before the feed is read (or the read is held).
    #[test]
    fn the_kept_feed_survives_a_list_written_before_the_feed_read() {
        let mut k = Kept::new();
        let feed = feed_for_keeping(&page(&[("7", true), ("5", false)]), 5).unwrap();
        let file = body("8:orgid:me", &json!([{ "id": "a" }]), Some(&feed));
        let (chats, shown) = k.start_from(A, &file).expect("kept start");
        assert_eq!(
            serde_json::from_str::<Value>(&chats).unwrap(),
            json!([{ "id": "a" }])
        );
        assert_eq!(shown.map(|(_, seen)| seen), Some(5));
        assert!(
            k.keep_chats(A, json!([{ "id": "a" }, { "id": "b" }]), 100)
                .is_some()
        );
        let (_, kept_feed) = k.take(A, 100).unwrap();
        assert_eq!(kept_feed, Some(feed.clone()));
        // A late read of another account left its feed behind: B's start
        // keeps B's own.
        let mut k = Kept::new();
        k.keep_feed(B, &page(&[("3", true)]), Some(1), 100);
        k.forget();
        k.keep_feed(B, &page(&[("3", true)]), Some(1), 101);
        k.start_from(A, &file).expect("kept start");
        k.keep_chats(A, json!([{ "id": "a" }]), 102);
        let (_, kept_feed) = k.take(A, 102).unwrap();
        assert_eq!(kept_feed, Some(feed.clone()));
        // A feed this session read already stays over the file's older one.
        let mut k = Kept::new();
        k.keep_feed(A, &page(&[("9", true)]), Some(9), 100);
        k.keep_chats(A, json!([{ "id": "a" }]), 100);
        let read = k.take(A, 100).unwrap().1;
        assert!(read.is_some());
        assert_ne!(read, Some(feed.clone()));
        k.start_from(A, &file).expect("kept start");
        k.keep_chats(A, json!([{ "id": "a" }]), 103);
        assert_eq!(k.take(A, 103).unwrap().1, read);
    }

    /// A read whose read position couldn't be read keeps nothing (the feed
    /// kept before stays) and leaves the badge as it was.
    #[test]
    fn an_unknown_read_position_keeps_the_feed_and_badge_before() {
        let mut k = Kept::new();
        assert!(
            k.keep_feed(A, &page(&[("7", true)]), Some(5), 100)
                .is_some()
        );
        assert_eq!(
            k.keep_feed(A, &page(&[("8", true), ("7", true)]), None, 101),
            None
        );
        k.keep_chats(A, json!([{ "id": "a" }]), 102);
        let (_, feed) = k.take(A, 102).unwrap();
        let feed = feed.unwrap();
        assert_eq!(feed["seen"], 5);
        assert_eq!(feed["items"].as_array().unwrap().len(), 1);
        let ids = ["8".to_string(), "7".to_string(), "4".to_string()];
        assert_eq!(badge_after_read(&ids, None, 1), 1);
        assert_eq!(badge_after_read(&ids, Some(5), 1), 2);
    }

    /// Activity opened while the overview still loads (no owner yet): the
    /// read position is held, the next read's badge counts from it rather
    /// than from the server's older one, and the overview's first write for
    /// the same account keeps it (Codex on #976).
    #[test]
    fn activity_opened_before_the_overview_keeps_its_read_position() {
        static K: Mutex<Kept> = Mutex::new(Kept::new());
        let feed = feed_for_keeping(&page(&[("9", true), ("7", true)]), 5).unwrap();
        let file = body("8:orgid:me", &json!([{ "id": "a" }]), Some(&feed));
        lock(&K).start_from(A, &file).expect("kept start");
        set_seen_in(&K, None, A, 9, 100);
        let mut k = lock(&K);
        assert_eq!(
            k.seen_for(A, Some(5)),
            Some(9),
            "the server's older position doesn't bring the badge back"
        );
        let ids = ["9".to_string(), "7".to_string()];
        assert_eq!(badge_after_read(&ids, k.seen_for(A, Some(5)), 2), 0);
        assert!(
            k.keep_chats(A, json!([{ "id": "a" }]), 100).is_some(),
            "the overview's list schedules the write"
        );
        let (_, kept) = k.take_for(A, "8:orgid:ME", 100).expect("the write");
        assert_eq!(kept.expect("the feed")["seen"], 9);
    }

    /// The sign-in turned out to be another account's, in the same session:
    /// the start's feed, with a read position held before the overview,
    /// goes. It is neither written into that account's file nor its read
    /// position.
    #[test]
    fn a_position_held_before_the_overview_never_goes_to_another_account() {
        let feed = feed_for_keeping(&page(&[("9", true), ("7", true)]), 5).unwrap();
        let file = body("8:orgid:a", &json!([{ "id": "a" }]), Some(&feed));
        let mut k = Kept::new();
        k.start_from(A, &file).expect("kept start");
        k.hold_seen(A, 9);
        k.keep_chats(A, json!([{ "id": "b" }]), 100);
        let (chats, kept) = k.take_for(A, "8:orgid:b", 100).expect("B's write");
        assert_eq!(chats, json!([{ "id": "b" }]));
        assert_eq!(kept, None, "A's feed isn't written into B's file");
        assert_eq!(k.seen_for(A, Some(5)), Some(5), "nor is A's position B's");
        // B's own read before any write: counted from B's position.
        let mut k = Kept::new();
        k.start_from(A, &file).expect("kept start");
        k.hold_seen(A, 9);
        k.keep_chats(A, json!([{ "id": "b" }]), 100);
        k.keep_feed_of(A, Some("8:orgid:b"), &page(&[("8", true)]), Some(5), 101);
        let (_, kept) = k.take_for(A, "8:orgid:b", 102).expect("B's write");
        assert_eq!(kept.expect("B's feed")["seen"], 5);
    }

    /// A late write of the account before (its session's write still
    /// waiting when another account signed in and started from its own
    /// file) leaves the new session's feed and its waiting write alone: the
    /// new account's next write keeps its list and its feed (Codex on #976).
    #[test]
    fn a_late_write_of_the_account_before_leaves_the_next_sessions_feed() {
        let mut k = Kept::new();
        assert!(k.keep_chats(A, json!([{ "id": "a" }]), 100).is_some());
        k.keep_feed_of(A, Some("8:orgid:a"), &page(&[("9", true)]), Some(1), 100);
        let feed = feed_for_keeping(&page(&[("7", true), ("5", false)]), 5).unwrap();
        let file = body("8:orgid:b", &json!([{ "id": "b" }]), Some(&feed));
        k.start_from(B, &file).expect("B's kept start");
        assert!(k.keep_chats(B, json!([{ "id": "b" }]), 101).is_some());
        assert_eq!(k.take_for(A, "8:orgid:a", 102), None, "A's late write");
        assert_eq!(
            k.feed.as_ref().map(|(s, f)| (*s, f["seen"].clone())),
            Some((B, json!(5))),
            "B's feed unchanged"
        );
        assert_eq!(k.feed_account.as_deref(), Some("8:orgid:b"));
        assert_eq!(
            k.keep_chats(B, json!([{ "id": "b2" }]), 102),
            None,
            "B's write still waits"
        );
        let (chats, kept) = k.take_for(B, "8:orgid:b", 103).expect("B's write");
        assert_eq!(chats, json!([{ "id": "b2" }]));
        assert_eq!(kept.expect("B's feed")["seen"], 5);
    }

    /// Opening Activity moves the kept read position (closing right after
    /// doesn't bring the badge back), and an item read, unread or removed is
    /// kept so; another session's feed isn't touched.
    #[test]
    fn opening_activity_and_item_changes_are_kept() {
        let mut k = Kept::new();
        k.keep_feed(
            A,
            &page(&[("9", true), ("7", true), ("6", true)]),
            Some(5),
            100,
        );
        k.keep_chats(A, json!([{ "id": "a" }]), 100);
        k.take(A, 100).unwrap();
        assert_eq!(k.set_seen(B, 9, 101), None);
        assert_eq!(k.set_seen(A, 9, 101), Some(29));
        assert_eq!(
            k.set_item_unread(A, "7", false, 102),
            None,
            "the write waits already"
        );
        k.remove_item(A, "6", 102);
        let (_, feed) = k.take(A, 130).unwrap();
        let feed = feed.unwrap();
        assert_eq!(feed["seen"], 9);
        let items = feed["items"].as_array().unwrap();
        assert_eq!(
            items
                .iter()
                .map(|i| i["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["9", "7"]
        );
        assert_eq!(items[1]["unread"], false);
        let ids: Vec<String> = items
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(unread_of(&ids, feed["seen"].as_u64().unwrap()), 0);
        // A read begun before Activity was opened comes back with the old
        // position: the kept one stays, and the badge counts from it.
        assert_eq!(k.seen_for(A, Some(5)), Some(9));
        k.keep_feed(A, &page(&[("9", true), ("7", false)]), Some(5), 140);
        k.keep_chats(A, json!([{ "id": "a" }]), 140);
        let (_, feed) = k.take(A, 170).unwrap();
        assert_eq!(feed.unwrap()["seen"], 9);
        assert_eq!(k.seen_for(B, Some(5)), Some(5));
        assert_eq!(k.seen_for(A, Some(12)), Some(12));
    }

    /// The 30 s count only from a write: a feed kept before any list (no
    /// write) doesn't hold the first list's write back.
    #[test]
    fn the_wait_counts_from_a_write_only() {
        let mut k = Kept::new();
        assert_eq!(k.keep_feed(A, &page(&[("7", true)]), Some(5), 100), Some(0));
        assert_eq!(k.take(A, 100), None);
        assert_eq!(k.keep_chats(A, json!([{ "id": "a" }]), 101), Some(0));
        assert!(k.take(A, 101).is_some());
        assert_eq!(k.keep_chats(A, json!([{ "id": "b" }]), 111), Some(20));
    }

    /// What arrived while OST was closed is announced exactly as without
    /// kept items: a run's first read announces nothing, a later read what
    /// it brings that no read brought before (also an item that was kept).
    #[test]
    fn reads_announce_what_they_bring_new_after_the_first() {
        let k = |v: &[&str]| v.iter().map(|s| (s.to_string(), None)).collect::<Vec<_>>();
        let mut s = FeedSeen::default();
        assert!(!s.has_read());
        assert!(s.read(&k(&["c", "a", "b"])).is_empty());
        assert!(s.has_read());
        assert_eq!(s.read(&k(&["d", "c", "a", "b"])), ["d"]);
        assert!(s.read(&k(&["d", "c", "a", "b"])).is_empty());
    }

    /// A start whose first read failed, or that a mention overtook: what
    /// came after the read was asked for is announced, what was there isn't
    /// (TASK-1465).
    #[test]
    fn a_first_read_announces_what_came_after_it_was_asked_for() {
        let item = |id: &str, at: i64| (id.to_string(), Some(at));
        let mut s = FeedSeen::default();
        s.asked(1_000);
        // (The one that failed brought nothing; its second try, later.)
        s.asked(4_000);
        let page = [item("new", 2_500), item("old", 999), ("?".into(), None)];
        assert_eq!(s.read(&page), ["new"]);
        assert!(s.read(&page).is_empty());
        // Away and back: what came meanwhile is new to the next read,
        // whenever it was (its age is banner_wanted's to judge).
        let mut back = page.to_vec();
        back.insert(0, item("while away", 500));
        assert_eq!(s.read(&back), ["while away"]);
        // Never asked (no time to count from): a start's first read.
        assert!(FeedSeen::default().read(&page).is_empty());
    }

    /// A pushed notification the feed's read doesn't bring (an empty page,
    /// or a failure) is asked for once more, and only once (TASK-1465).
    #[test]
    fn a_notification_the_feed_lacks_is_asked_for_once_more() {
        let k = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut a = FeedAwaited::default();
        // Nothing awaited: a read is a read.
        assert!(!a.read(&a.waiting(), Some(&[])));
        // The page came empty, then with it.
        a.pushed(k(&["7"]));
        assert!(a.read(&k(&["7"]), Some(&[])));
        assert!(!a.read(&k(&["7"]), Some(&k(&["7", "6"]))));
        assert!(a.waiting().is_empty());
        // Missing twice: let go.
        a.pushed(k(&["8"]));
        assert!(a.read(&k(&["8"]), Some(&k(&["7"]))));
        assert!(!a.read(&k(&["8"]), Some(&k(&["7"]))));
        assert!(a.waiting().is_empty());
        // Failed, then failed again; the next push starts afresh.
        a.pushed(k(&["9"]));
        assert!(a.read(&k(&["9"]), None));
        assert!(!a.read(&k(&["9"]), None));
        a.pushed(k(&["10"]));
        assert!(a.read(&a.waiting(), None));
        assert!(!a.read(&a.waiting(), Some(&k(&["10", "9"]))));
        assert!(a.waiting().is_empty());
        // One pushed while a read was under way isn't that read's to bring.
        let began = a.waiting();
        a.pushed(k(&["11"]));
        assert!(!a.read(&began, Some(&[])));
        assert_eq!(a.waiting(), ["11"]);
    }

    /// The way from a keep to the file, as the app goes it: the list and
    /// the feed kept from a thread that isn't the runtime's, written on the
    /// runtime for the owner taken at the call (none of it read there).
    #[test]
    fn the_list_and_the_feed_reach_the_file() {
        let (path, dir) = temp_path();
        std::fs::create_dir_all(&dir).unwrap();
        let kept: &'static Mutex<Kept> = Box::leak(Box::new(Mutex::new(Kept::new())));
        let o = Owner {
            session: session(),
            me: "8:orgid:A".into(),
            path: path.clone(),
        };
        let written = |done: &dyn Fn(&Value) -> bool| {
            for _ in 0..200 {
                if let Some(b) = read(&path, "8:orgid:a")
                    && done(&b)
                {
                    return Some(b);
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            None
        };
        let o1 = o.clone();
        std::thread::spawn(move || keep_chats_in(kept, o1, json!([{ "id": "a" }]), now_s()))
            .join()
            .unwrap();
        let b = written(&|b| b["chats"][0]["id"] == "a").expect("the list is written");
        assert_eq!(b["me"], "8:orgid:a");
        assert!(feed_of(&b).is_none());
        // The feed read after the write's wait (its clock passed in).
        let o2 = o.clone();
        let feed = page(&[("9", true), ("5", false)]);
        std::thread::spawn(move || keep_feed_in(kept, o2, &feed, Some(7), now_s() + EVERY_S))
            .join()
            .unwrap();
        let b = written(&|b| b.get("feed").is_some()).expect("the feed is written");
        assert_eq!(chats_of(&b).as_deref(), Some(r#"[{"id":"a"}]"#));
        let (items, seen) = feed_of(&b).unwrap();
        assert_eq!(seen, 7);
        let ids: Vec<Value> = serde_json::from_str::<Vec<Value>>(&items)
            .unwrap()
            .iter()
            .map(|i| i["id"].clone())
            .collect();
        assert_eq!(ids, [json!("9"), json!("5")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The file holds only what the views showed (`masked`): one an
    /// earlier build wrote (names in the clear) is never shown.
    #[test]
    fn only_a_file_kept_as_the_views_showed_it_is_shown() {
        let (path, dir) = temp_path();
        std::fs::create_dir_all(&dir).unwrap();
        let chats = json!([{ "id": "19:a@thread.v2" }]);
        std::fs::write(
            &path,
            json!({ "me": "8:orgid:a", "chats": chats }).to_string(),
        )
        .unwrap();
        assert!(
            read(&path, "8:orgid:a").is_none(),
            "an earlier build's file"
        );
        write(&path, &body("8:orgid:a", &chats, None));
        assert!(read(&path, "8:orgid:a").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// While the account's meeting masks aren't known, what is kept leaves
    /// out a meeting's chat, a channel (a channel meeting's) and an entry
    /// without a chat (no masking can place it).
    #[test]
    fn without_known_masks_nothing_of_a_meeting_is_kept() {
        let list = json!([
            { "id": "19:meeting_abc@thread.v2", "thread_id": "19:meeting_abc@thread.v2" },
            { "id": "19:x@thread.tacv2", "thread_id": "19:x@thread.tacv2" },
            { "id": "19:old@thread.skype", "thread_id": "19:old@thread.skype" },
            { "id": "19:a@thread.v2", "thread_id": "19:a@thread.v2" },
            { "title": "no chat" },
            { "id": "", "thread_id": "" },
            { "id": "8:orgid:b", "thread_id": "8:orgid:b" }
        ])
        .to_string();
        for key in ["id", "thread_id"] {
            let left: Vec<Value> = serde_json::from_str(&without_meetings(&list, key)).unwrap();
            assert_eq!(left.len(), 2, "{key}: {left:?}");
            let ids: Vec<&str> = left.iter().filter_map(|e| e[key].as_str()).collect();
            assert_eq!(ids, ["19:a@thread.v2", "8:orgid:b"], "{key}");
        }
    }

    /// A method's body, from its signature to its closing brace.
    fn fn_body<'a>(src: &'a str, sig: &str) -> &'a str {
        let b = &src[src.find(sig).unwrap_or_else(|| panic!("{sig}"))..];
        &b[..b
            .find("\n    }\n")
            .unwrap_or_else(|| panic!("{sig}: its end"))]
    }

    /// From a line in a method to the next method in the file: that
    /// method's own steps only (a step missing there isn't found in the
    /// next one).
    fn own_function<'a>(src: &'a str, at: &str) -> &'a str {
        let i = src.find(at).unwrap_or_else(|| panic!("{at}"));
        let end = ["\n    pub fn ", "\n    fn ", "\n    pub(super) fn "]
            .iter()
            .filter_map(|f| src[i..].find(f))
            .min()
            .unwrap_or_else(|| panic!("{at}: its method's end"));
        &src[i..i + end]
    }

    /// The start loads the account's meeting masks before it shows anything
    /// kept, and shows a meeting's chat only when they are known; the list
    /// and the feed are kept as the views show them (Codex security review
    /// on #976).
    #[test]
    fn the_start_masks_what_it_kept_and_keeps_only_what_it_showed() {
        let src = include_str!("backend_qobject.rs");
        let r = &src[src.find("pub fn refresh(").unwrap()..];
        let r = &r[..r.find("\n    }\n").unwrap()];
        let load = r
            .find("identity_mask::load_for_start(&me)")
            .expect("the masks are loaded at start");
        let list = r.find("chat::set_chats_json(").expect("the kept list");
        let feed = r.find("show_kept_activity(").expect("the kept feed");
        assert!(load < list && load < feed, "the masks come first");
        assert!(r.contains("chat::set_chats_json(QString::from(shown(&chats, \"id\").as_str()));"));
        assert!(r.contains("let items = shown(&items, \"thread_id\");"));
        assert!(r.contains("kept_start::without_meetings(json, key)"));
        let chat = include_str!("backend_chat.rs");
        let publish = fn_body(chat, "pub(super) fn publish_chats(");
        let show = publish
            .find("let shown = self.as_mut().show_chats(&text);")
            .expect("publish_chats shows the list");
        let keep = publish
            .find(
                "super::kept_start::keep_chats(&super::kept_start::kept_as_shown(shown, \"id\"));",
            )
            .expect("publish_chats keeps it");
        assert!(show < keep, "the list is kept as show_chats published it");
        assert!(fn_body(chat, "pub fn load_activity(").contains("let page = super::kept_start::as_the_views_show(&page, \"thread_id\", None);\n                        super::kept_start::keep_feed(session, &page, seen);"), "the feed is kept as shown");
    }

    /// A feed read begun under one sign-in whose answer comes after it
    /// ended shows nothing: the next account's feed, badge and first read
    /// stay its own, and a read the first one held back still comes.
    #[test]
    fn a_read_from_an_ended_sign_in_lands_nowhere() {
        let k = |v: &[&str]| v.iter().map(|s| (s.to_string(), None)).collect::<Vec<_>>();
        // Account B after the sign-out (forget_activity): no read yet.
        let mut seen = FeedSeen::default();
        let mut badge = 0;
        // A's read (session 1) answers in session 2.
        if lands_in(1, 2) {
            seen.read(&k(&["a1", "a2"]));
            badge = 2;
        }
        assert_eq!(badge, 0);
        assert!(!seen.has_read());
        // B's own first read announces nothing; its next only what's new.
        assert!(lands_in(2, 2));
        assert!(seen.read(&k(&["b1", "b2"])).is_empty());
        assert_eq!(seen.read(&k(&["b3", "b1", "b2"])), ["b3"]);
        // The two reads of the feed check it before anything else, and the
        // read held back while A's ran still comes.
        let src = include_str!("backend_chat.rs");
        let body = |f: &str| {
            let b = &src[src.find(f).expect(f)..];
            b[..b.find("\n    }\n").unwrap()].to_string()
        };
        let read = body("pub fn load_activity(");
        let landed = read
            .find("let _ = qt.queue(move |mut this| {\n                        if !super::kept_start::lands(session) {\n                            return;\n                        }")
            .expect("load_activity's answer checks its sign-in first");
        assert!(read[landed..].contains("if again {"));
        let older = body("pub fn load_older_activity(");
        assert!(older.contains("let session = super::kept_start::session();"));
        assert!(older.contains("this.as_mut().rust_mut().activity_paging = false;\n                if !super::kept_start::lands(session) {\n                    return;\n                }"), "load_older_activity's answer checks its sign-in");
    }

    /// Kept items are shown, never announced: the kept feed's show path
    /// reaches no banner (nor its sound), no meeting wake-up and doesn't
    /// count as a read, and the missed count leaves the kept badge out.
    /// Banners and meeting wake-ups come from a read's items only.
    #[test]
    fn kept_items_never_announce() {
        let src = include_str!("backend_chat.rs");
        let start = src
            .find("pub(super) fn show_kept_activity(")
            .expect("show_kept_activity");
        let body = &src[start..];
        let body = &body[..body.find("\n    }\n").unwrap()];
        for never in [
            "banner_new_activity",
            "meeting_wake",
            "activity_seen.read",
            "keep_feed",
            "notify",
        ] {
            assert!(!body.contains(never), "the kept feed reaches {never}");
        }
        assert!(body.contains("set_activity_kept(true)"));
        // (The one banner call is a read's, after its items are shown.)
        assert_eq!(src.matches(".banner_new_activity(").count(), 1);
        let read = &src[src.find("pub fn load_activity(").unwrap()..];
        let read = &read[..read.find("\n    }\n").unwrap()];
        assert!(read.contains(".banner_new_activity(&items)"));
        assert!(read.contains("set_activity_kept(false)"));
        assert_eq!(src.matches("meeting_wake::mentioned(").count(), 1);
        assert!(read.contains("meeting_wake::mentioned("));
        let main = include_str!("../qml/Main.qml");
        assert!(main.contains("(chatBackend.activityKept ? 0 : chatBackend.activityUnread)"));
    }

    /// A's token refused, B signs in in the same profile and B's Activity
    /// read fails: nothing of A is left. Its views (list, open chat, feed,
    /// badge) go before B's load shows anything, and B's file holds B's
    /// list without A's feed. A signing in again keeps its own: the views
    /// stay, and its kept feed shows again and is kept again (Codex
    /// security review on #976).
    #[test]
    fn another_account_after_a_refusal_finds_nothing_of_the_one_before() {
        let (a, b) = ("8:orgid:a", "8:orgid:b");
        let mut shown = ShownFor::new();
        assert!(
            !shown.load_for(A, Some(a)),
            "a start's first load has nothing to clear"
        );
        assert!(
            !shown.load_for(A, Some(a)),
            "the same account keeps its views"
        );
        assert!(
            !shown.load_for(B, Some(a)),
            "and in a new sign-in (signed in again after a refusal)"
        );
        assert!(
            shown.load_for(B, Some(b)),
            "another account's load clears A's first"
        );
        assert!(
            shown.load_for(3, None),
            "an account that can't be told, in a new sign-in, clears too"
        );
        assert!(
            !shown.load_for(3, Some(b)),
            "known later in the same sign-in: the chat just opened stays"
        );
        let mut first = ShownFor::new();
        assert!(!first.load_for(A, None));
        assert!(
            !first.load_for(A, Some(a)),
            "a first load before the account was in the config, then the next"
        );
        // The kept file: A's start (session A), the refusal moves the session
        // on, B's list comes and its feed read fails (nothing kept for it).
        let mut k = Kept::new();
        let feed = feed_for_keeping(&page(&[("7", true)]), 5).unwrap();
        let file = body(a, &json!([{ "id": "a" }]), Some(&feed));
        assert!(k.start_from(A, &file).is_some());
        assert!(k.keep_chats(B, json!([{ "id": "b" }]), 100).is_some());
        let (chats, kept_feed) = k.take(B, 100).expect("B's write");
        assert_eq!(chats, json!([{ "id": "b" }]));
        assert_eq!(kept_feed, None, "A's feed isn't written into B's file");
        // A forgotten feed (forget_activity shows "[]") lets a start show a
        // kept one again; a feed a push or read showed doesn't.
        assert!(!feed_shows("[]") && !feed_shows(""));
        assert!(feed_shows(&page(&[("9", true)])));
        // A again (a new session): its kept feed is kept again with its list.
        let mut k = Kept::new();
        assert!(k.start_from(A, &file).is_some());
        assert!(
            k.start_from(B, &file).is_some(),
            "A's start after the refusal"
        );
        assert!(k.keep_chats(B, json!([{ "id": "a" }]), 100).is_some());
        assert_eq!(k.take(B, 100).and_then(|(_, f)| f), Some(feed));
    }

    /// A refused sign-in that needs the sign-in page (only after the silent
    /// renewal failed too): every chat's box saves what it holds whole, then
    /// the boxes kept beside a draft keep theirs, then its drafts are sealed,
    /// and only then do the account's views go and its windows close (its
    /// main box leaving its chat writes nothing), all before the sign-in
    /// page shows; its returned files stay (Codex on #976).
    #[test]
    fn a_refusal_closes_the_accounts_windows_before_the_sign_in_page() {
        let src = include_str!("backend_qobject.rs");
        let f = &src[src
            .find("fn a_refused_accounts_windows_go() {")
            .expect("the function")..];
        let f = &f[..f.find("\n}\n").unwrap()];
        let whole = f
            .find("CHAT.with(|c| c.boxes_save_due());")
            .expect("the chats' boxes save first, whole");
        let due = f
            .find("CHAT.with(|c| c.drafts_due());")
            .expect("then the boxes kept beside a draft");
        let seal = f
            .find("chat::seal_drafts_for_sign_in();")
            .expect("the drafts sealed");
        let leaving = f.find("while_leaving(|| {").expect("its boxes leaving");
        let views = leaving
            + f[leaving..]
                .find("forget_shown_account();")
                .expect("the views go, its boxes leaving");
        let windows = leaving
            + f[leaving..]
                .find("CHAT.with(|c| c.account_gone());")
                .expect("its windows close, its boxes leaving");
        assert!(whole < due && due < seal && seal < leaving && leaving < views && views < windows);
        assert_eq!(f.matches("forget_shown_account();").count(), 1);
        // (Its open popups too, after the boxes kept their text.)
        let popups = f
            .find("popups_of_the_account_go();")
            .expect("its popups close");
        assert!(windows < popups);
        // (The desktop's notifications too, but a call's.)
        let notes = f
            .find("crate::notify_bus::close_all_but_calls();")
            .expect("its notifications go");
        assert!(windows < notes);
        // (Only the refusal's way: another account's load saves nothing.)
        assert_eq!(src.matches("c.drafts_due()").count(), 1);
        assert_eq!(src.matches("c.boxes_save_due()").count(), 1);
        let r = fn_body(src, "pub fn refresh(");
        let at = r
            .find("the account's session ended: signing in again")
            .expect("the refusal, in refresh");
        let renewal = r[..at]
            .rfind("this.as_mut().renew_sign_in();")
            .expect("the silent renewal first");
        assert!(
            r[renewal..at].contains("return;"),
            "a renewal under way returns before the refusal"
        );
        let call = r[at..]
            .find(".refused(crate::account_restart::Reason::SessionEnded {")
            .expect("the refusal's way (TASK-1188)");
        assert!(call < r[at..].find("return;").unwrap());
        let refused = fn_body(src, "pub(super) fn refused(");
        let close = refused
            .find("a_refused_accounts_windows_go();")
            .expect("the refusal closes its windows");
        let page = refused.find("begin_sign_in();").expect("the sign-in page");
        assert!(close < page, "the windows close before the sign-in page");
        let chat = include_str!("backend_chat.rs");
        let s = &chat[chat
            .find("pub(crate) fn seal_drafts_for_sign_in() {")
            .expect("the seal")..];
        let s = &s[..s.find("\n}\n").unwrap()];
        assert!(s.contains("seal_drafts(") && !s.contains("returned_files"));
    }

    /// One function takes what the window holds of an account, list and
    /// feed and badge together: at a sign-out, at a refused sign-in, and
    /// before a load for another account than the last, ahead of anything
    /// that load shows and of the push socket (Codex security review on
    /// #976).
    #[test]
    fn a_refusal_and_another_account_take_the_list_and_the_feed_together() {
        let src = include_str!("backend_qobject.rs");
        let f = &src[src
            .find("fn forget_shown_account() {")
            .expect("the function")..];
        let f = &f[..f.find("\n}\n").unwrap()];
        for piece in [
            "chat::set_chats_json(QString::from(\"[]\"));",
            "chat::set_messages_json(QString::from(\"[]\"));",
            "identity_mask::forget();",
            "chat::set_current_chat_id(QString::default());",
            ".chats.clear();",
            ".unread.clear();",
            "c.as_mut().forget_activity();",
            ".thread_windows.clear();",
            "c.as_mut().refresh_thread_windows();",
        ] {
            assert!(f.contains(piece), "forget_shown_account: {piece}");
        }
        // (Within refresh, which holds the refusal's answer: a window that
        // ran on past its function would find another one's steps.)
        let r = fn_body(src, "pub fn refresh(");
        let ended = &r[r
            .find("the account's session ended: signing in again")
            .expect("the refusal, in refresh")..];
        assert!(
            ended[..ended.find("return;").unwrap()]
                .contains(".refused(crate::account_restart::Reason::SessionEnded {"),
            "the refusal's way (TASK-1188)"
        );
        let refused = fn_body(src, "pub(super) fn refused(");
        let refused = &refused[..refused
            .find("begin_sign_in();")
            .expect("the refusal signs in again")];
        assert!(
            refused.contains("a_refused_accounts_windows_go();"),
            "the refusal"
        );
        // (It seals nothing itself: the refusal has sealed the drafts once
        // the boxes kept theirs, tst_refusal_keeps_the_box.qml.)
        assert!(!f.contains("seal"));
        assert!(!refused.contains("set_chats_json"), "not the list alone");
        let out = &src[src.find("pub fn sign_out(").unwrap()..];
        let out = &out[..out.find("\n    }\n").unwrap()];
        assert!(
            out.contains("while_leaving(forget_shown_account);"),
            "the sign-out"
        );
        let check = r
            .find("views_of_another_go();")
            .expect("refresh checks the account");
        for later in [
            "chat::set_chats_json(",
            "show_kept_activity(",
            "start_push_early()",
            "load_overview()",
        ] {
            assert!(
                check < r.find(later).unwrap(),
                "the check comes before {later}"
            );
        }
        // Another account's, in one block: its drafts sealed while its
        // views go (the box leaving its chat keeps, writes and roams
        // nothing), then this account's opened at once (what is typed
        // before the overview is kept), after the state kept for the other
        // went with its drafts file.
        let f = &src[src.find("fn views_of_another_go() {").expect("the check")..];
        let f = &f[..f.find("\n}\n").unwrap()];
        assert!(f.contains("if !kept_start::views_go(config_self_mri().as_deref()) {"));
        let seal = f.find("chat::seal_signed_out_drafts();").expect("sealed");
        let windows = f
            .find("CHAT.with(|c| c.account_gone());")
            .expect("its windows close");
        let gone = f.find("forget_shown_account();").expect("the views go");
        let leaving = f.find("while_leaving(|| {").expect("quietly, as leaving");
        assert!(seal < leaving && leaving < windows && windows < gone);
        let popups = f
            .find("popups_of_the_account_go();")
            .expect("its popups close");
        assert!(windows < popups && popups < gone);
        let open = f
            .find("open_this_accounts_drafts();")
            .expect("opened again");
        assert!(seal < gone && gone < open);
        let notes = f
            .find("crate::notify_bus::close_all_but_calls();")
            .expect("its notifications go");
        assert!(gone < notes && notes < open);
        let o = &src[src
            .find("fn open_this_accounts_drafts() {")
            .expect("the opening")..];
        let o = &o[..o.find("\n}\n").unwrap()];
        assert!(
            o.contains("if !drafts_sealed() || config_self_mri().is_none() {\n        return;"),
            "an unknown account's stay sealed"
        );
        let other = o
            .find("forget_another_accounts_state();")
            .expect("the other's state goes");
        assert!(
            other
                < o.find("chat::unseal_drafts_signed_in();")
                    .expect("unsealed")
        );
        // The overview opens them only so too (sealed at a sign-out, or for
        // an account that wasn't known then): in its own answer, once it is
        // known to be this sign-in's, before the list is shown.
        assert_eq!(src.matches("chat::unseal_drafts_signed_in();").count(), 1);
        assert_eq!(src.matches("open_this_accounts_drafts();").count(), 2);
        let ov = &r[r
            .find("tracing::info!(\"overview dropped: signed out while it read\");")
            .expect("the overview's answer, in refresh")..];
        let opened = ov
            .find("open_this_accounts_drafts();")
            .expect("the overview opens this account's drafts");
        assert!(
            opened
                < ov.find("chat::set_chats_failed(false);")
                    .expect("the overview's list")
        );
        // At a sign-in, before that account's kept drafts go: a box saved
        // after them would write the account before's text back into the
        // profile (both sign-ins, the device code's and the browser's).
        for done in [
            "tracing::info!(\"device sign-in complete\");",
            "\"browser sign-in {}\",",
        ] {
            assert_eq!(
                own_function(src, done)
                    .matches(
                        "views_of_another_go();\n                        forget_another_accounts_state();"
                    )
                    .count(),
                1,
                "{done}"
            );
        }
        assert_eq!(
            src.matches("forget_another_accounts_state();").count(),
            6,
            "and the start's, before any view, the opening's, a reload's restart (TASK-1153), and the restart for a sign-in stored elsewhere (TASK-1205)"
        );
        let start = fn_body(src, "pub fn start(");
        let forget = start
            .find("forget_another_accounts_state();")
            .expect("the start's");
        for view in [
            "CHAT.with(|c| c.publish_drafts());",
            "begin_sign_in();",
            "self.refresh();",
        ] {
            assert!(
                forget < start.find(view).expect(view),
                "the start's forget comes before {view}"
            );
        }
        let chat = include_str!("backend_chat.rs");
        let show = &chat[chat.find("pub(super) fn show_kept_activity(").unwrap()..];
        assert!(show.contains("if super::kept_start::feed_shows(&self.rust().activity_raw)"));
        // Sealed, the box's leaving writes, keeps and roams nothing.
        for (f, guard) in [
            (
                "    pub(super) fn store_draft(",
                "if id.is_empty() || drafts_sealed() {",
            ),
            (
                "    pub fn keep_draft_options(",
                "if drafts_sealed() {\n            return sealed_options_kept();",
            ),
            (
                "    pub fn set_draft_options(",
                "if drafts_sealed() {\n            return;",
            ),
            ("    pub(super) fn roam_draft(", "|| drafts_sealed() {"),
        ] {
            let body = &chat[chat.find(f).unwrap()..];
            let body = &body[..body.find("\n    }\n").unwrap()];
            assert!(body.contains(guard), "{f}");
        }
    }

    /// TASK-0967: what is kept in a profile is read only once it is known to
    /// be the signed-in account's.
    #[test]
    fn a_start_reads_nothing_kept_before_it_knows_whose_it_is() {
        let start = fn_body(include_str!("backend_qobject.rs"), "pub fn start(");
        // Signed out, whose the kept drafts are isn't known: none is read.
        assert!(
            start
                .contains("if stored {\n            CHAT.with(|c| c.publish_drafts());\n        }")
        );
        // (This account's refused sign-in renewed silently: its drafts show
        // meanwhile.)
        let renewal = &start[start.find("self.as_mut().renew_sign_in();").unwrap()..];
        let renewal = &renewal[..renewal.find("return;").unwrap()];
        assert!(
            renewal.contains("CHAT.with(|c| c.publish_drafts());"),
            "the renewal's"
        );
        // The load begun before the window reads nothing of another
        // account's either (its answered chat requests).
        let backend = include_str!("backend.rs");
        let early = &backend[backend.find("pub fn prefetch_overview() {").unwrap()..];
        let early = &early[..early.find("\n}\n").unwrap()];
        assert!(
            early
                .find("forget_another_accounts_state();")
                .expect("the early load's")
                < early.find("load_overview()").expect("the early load")
        );
    }

    /// Every window of its own in the QML shows nothing of the account
    /// before once another signs in or a sign-in is refused (Codex security
    /// review on #976): a file whose root is a Window, or that makes one,
    /// closes it at accountGone, or stands here with why not. A new window
    /// with neither fails here.
    #[test]
    fn every_window_lets_the_account_before_go() {
        const CALL: &str = "a call or meeting: it goes on as it is";
        const HARNESS: &str = "the test harness's own, no account";
        let not: &[(&str, &str)] = &[
            ("AnnotationOverlay.qml", CALL),
            ("CallMonitorSuggestion.qml", CALL),
            ("CallWindow.qml", CALL),
            ("CaptionsPopout.qml", CALL),
            ("CompactCallWindow.qml", CALL),
            ("PreJoin.qml", CALL),
            ("ShareBorder.qml", CALL),
            ("SharedDisplayWindow.qml", CALL),
            ("SharingControlBar.qml", CALL),
            (
                "HelpWindow.qml",
                "Teams' help pages, nothing of the account",
            ),
            (
                "NewChatWindow.qml",
                "Main.qml closes it at accountGone (newChatWin)",
            ),
            ("VideoItemTest.qml", HARNESS),
            ("HarnessMode_agenda_strip_test.qml", HARNESS),
            ("HarnessMode_web_window.qml", HARNESS),
            ("HarnessMode_webauthn_key_test.qml", HARNESS),
            ("HarnessMode_webauthn_live_test.qml", HARNESS),
            ("HarnessMode_webauthn_page_test.qml", HARNESS),
        ];
        let window = regex::Regex::new(r"(?m)(^|:)\s*(Window|ApplicationWindow)\s*\{").unwrap();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
        let mut windows = Vec::new();
        for e in std::fs::read_dir(&dir).unwrap() {
            let path = e.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            if !name.ends_with(".qml") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            if !window.is_match(&text) {
                continue;
            }
            windows.push(name.clone());
            let listed = not.iter().any(|(n, _)| *n == name);
            let handles = text.contains("function onAccountGone()");
            assert!(
                handles || listed,
                "{name}: a window of its own with neither onAccountGone nor a reason here"
            );
            assert!(
                !(handles && listed),
                "{name}: closes at accountGone, not one to list"
            );
        }
        // (A file listed here is still one with a window: the list says
        // only what is true.)
        for (n, why) in not {
            assert!(
                windows.iter().any(|w| w == n),
                "{n} ({why}): no window of its own any more"
            );
        }
        assert!(windows.len() >= 30, "the windows found: {windows:?}");
        // A call's windows go on as they are: their popups stay at an
        // account change (ost_close_popups_for_account), and a window
        // that says so is one of the calls'.
        for (n, why) in not {
            let text = std::fs::read_to_string(dir.join(n)).unwrap();
            let keeps = text.contains("readonly property bool keepsAccount: true");
            assert_eq!(
                keeps,
                *why == CALL,
                "{n}: keepsAccount only on a call's window"
            );
        }
    }

    /// What the main window still holds of the account before after its
    /// views went (the sweep of 12-26 at c272898ed): rows from feeds the
    /// backend doesn't empty, and boxes a handler mustn't empty, as the
    /// same account's refused sign-in says accountGone too and would lose
    /// that person's half-written text. Another account never sees them:
    /// OST restarts first (TASK-1153), which tells the two apart. Each is
    /// listed with that reason, and the list holds only while the restart
    /// is in both sign-in completions.
    #[test]
    fn what_the_main_window_keeps_goes_with_the_restart() {
        const RESTART: &str = "OST restarts before another account's views (TASK-1153)";
        let gaps: &[(&str, &str)] = &[
            ("NewChat.qml", "the new chat in place: To, name, box"),
            ("ClipBoxes.qml", "a clip being recorded in the main box"),
            ("VideoClipRecorder.qml", "a clip being recorded"),
            ("MeetingForm.qml", "the calendar's form in place"),
            ("CalendarView.qml", "the calendar"),
            (
                "ChatList.qml",
                "teams, channels, folders, communities, reminders, the filter",
            ),
            ("TitleBar.qml", "search text, suggestions, history"),
            ("SearchView.qml", "the query, filters, results"),
            ("SettingsView.qml", "settings and the out-of-office edits"),
            ("OofPage.qml", "the out-of-office edits"),
            ("YourTeams.qml", "the teams"),
            ("JoinTeamPage.qml", "the teams to join"),
            ("ManageTeam.qml", "a team's members, channels, tags"),
            ("ManageChannel.qml", "a channel's settings"),
            ("StoreView.qml", "the app store"),
            ("ManageAppsView.qml", "the apps"),
            ("AppRail.qml", "the apps pinned"),
            ("PeopleView.qml", "people"),
            ("PersonalPeopleView.qml", "contacts"),
            ("CallsView.qml", "calls, history, voicemail"),
            ("CallsDialPane.qml", "the dial pad's number"),
            ("PaPane.qml", "the parked calls"),
            ("MeetView.qml", "meetings"),
            ("MeetingRecapsView.qml", "recaps"),
            ("EventsView.qml", "events"),
            ("EventPeoplePicker.qml", "an event's people"),
            ("OneDriveView.qml", "files"),
            ("DetailsPane.qml", "a file's details"),
            ("FilePreview.qml", "a file's preview"),
            ("DownloadsFlyout.qml", "downloads"),
            ("DiscoverView.qml", "posts, a reply typed"),
            ("ActivityView.qml", "the typed filter"),
            (
                "WebApp.qml",
                "a web app's page, loaded as the account before",
            ),
        ];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
        for (file, what) in gaps {
            assert!(
                dir.join(file).is_file(),
                "{file} ({what}): not in the QML any more"
            );
        }
        let mut seen = std::collections::HashSet::new();
        assert!(gaps.iter().all(|(f, _)| seen.insert(*f)), "each once");
        // The reason holds only with the restart in both completions.
        let src = include_str!("backend_qobject.rs");
        assert_eq!(
            src.matches("if this.as_mut().restart_for_another_account() {")
                .count(),
            2,
            "{RESTART}"
        );
    }

    /// The open popups go with the account (Codex on #976), but a call
    /// window's, the sign-in page's and the sign-in's own: what the others
    /// show or hold is the account before's. No popup holds a box that
    /// draftsDue saves, so nothing typed there is kept first.
    #[test]
    fn the_popups_go_with_the_account() {
        let native = include_str!("native.cpp");
        let f = &native[native
            .find("extern \"C\" int ost_close_popups_for_account() noexcept")
            .expect("the closer")..];
        let f = &f[..f.find("\n}\n").unwrap()];
        for skip in [
            "if (w->property(\"keepsAccount\").toBool())\n            continue;",
            "if (o->property(\"keepOnAccountChange\").toBool() || underKeepsAccount(o))\n                continue;",
            "if (!o->inherits(\"QQuickPopup\") || !o->property(\"opened\").toBool())",
            "QMetaObject::invokeMethod(o, \"close\")",
        ] {
            assert!(f.contains(skip), "ost_close_popups_for_account: {skip}");
        }
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
        let read = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
        assert!(read("SignIn.qml").contains("readonly property bool keepsAccount: true"));
        assert!(
            read("PersonalRefusedDialog.qml")
                .contains("readonly property bool keepOnAccountChange: true")
        );
        // The main window's thread panes let go of their post, after the
        // thread's box kept its reply (draftsDue) and emptied.
        let thread = read("PostThread.qml");
        let gone = &thread[thread
            .find("function onAccountGone() {")
            .expect("the thread's")..];
        let gone = &gone[..gone.find("\n        }\n").unwrap()];
        let pane = gone
            .find("if (!win.inPane) return")
            .expect("in a pane only");
        let reset = gone.find("win.resetCompose()").expect("the box emptied");
        let left = gone.find("win.accountLetGo()").expect("the pane told");
        assert!(pane < reset && reset < left);
        let main = read("Main.qml");
        for (holder, pick) in [
            ("followedPostHolder", "quickView.threadPick = null"),
            ("activityPostHolder", "window.activityPost = null"),
        ] {
            let wired = format!(
                "        id: {holder}\n        // (Its post is the account before's, accountGone: let go.)\n        Connections {{ target: {holder}.item; ignoreUnknownSignals: true; function onAccountLetGo() {{ {pick} }} }}"
            );
            assert!(main.contains(&wired), "{holder}: {pick}");
        }
    }
}

#[cfg(test)]
#[path = "backend_kept_counts_tests.rs"]
mod counts_tests;
