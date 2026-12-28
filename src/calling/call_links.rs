// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What keeps a call's updates coming when it is long or OST's push address
//! changes, as Teams 26334's calling code does it:
//!
//! - the leg's keep-alive (TASK-1042): `{"callParticipantUpdate": {}}` to
//!   the call's `callLeg` link, 0.9 x the service's `callKeepAliveInterval`
//!   after each answer ([`Leg`]);
//! - the leg's callbacks at a new push address (TASK-1042, Teams'
//!   updateKeepAliveUrl): one `callParticipantUpdate` naming them there
//!   ([`Leg::update_for`]); a leg that missed it is told with its next
//!   keep-alive (TASK-1326: Teams' stays empty, and the leg's updates stay
//!   away until the address changes again);
//! - the conversation's keep-alive (TASK-1043): the whole
//!   UpdateConversationLinks again, 2700 s less 10 to 20% after each of its
//!   answers ([`Conversation`]);
//! - an answered call's conversation at a new push address (TASK-1041):
//!   the callbacks its attach registered ([`JoinedLinks`]).
//!
//! Leg and conversation each have one [`Keeper`]: it knows the link in use,
//! sends one request at a time, counts the time to the next from each
//! answer, and sends nothing once the call has ended.

use super::after_loss::Went;
use super::call_account::CallKey;
use super::outgoing::{LinksUpdate, Relinked};
use super::signaling::{Refused, trouter_callback};
use super::task_guard::AbortOnDrop;
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::time::Instant;

/// A callback base: Trouter's surl with the call's tag, and the endpoint id.
pub(crate) type Base = (String, String);

/// The leg's keep-alive interval when the service names none.
const DEFAULT_LEG_SECS: u64 = 45;

/// Teams' conversationKeepAliveTimeoutSec.
const CONVERSATION_SECS: u64 = 2700;

/// How long after an answer the leg's next keep-alive goes: Teams' 0.9 x
/// `callKeepAliveInterval`. (An interval of nothing would send without a
/// pause: 15 s at least, as before; a day at most.)
fn leg_period(interval_secs: Option<u64>) -> Duration {
    let secs = interval_secs.unwrap_or(DEFAULT_LEG_SECS);
    Duration::from_millis(secs.clamp(15, 86_400) * 900)
}

/// How long after an answer the conversation's next keep-alive goes: Teams'
/// 2700 s less `percent` (10 to 20, picked once per call).
fn conversation_period(percent: u64) -> Duration {
    Duration::from_millis(CONVERSATION_SECS * 10 * (100 - percent.clamp(10, 20)))
}

/// A call's own percentage for [`conversation_period`], from a random byte.
fn jitter_percent(random: u8) -> u64 {
    10 + u64::from(random) % 11
}

/// The status a request was refused with; None when no answer came (or
/// nothing was sent: no token).
fn refused_with(e: &anyhow::Error) -> Option<u16> {
    e.chain()
        .find_map(|c| c.downcast_ref::<Refused>())
        .map(|r| r.status.as_u16())
}

/// Whether a failure may pass (Teams: retryable): no answer, a token to
/// renew, a timeout, too many requests, or the service's own fault.
fn may_pass(status: Option<u16>) -> bool {
    status.is_none_or(|s| matches!(s, 401 | 408 | 429) || s >= 500)
}

/// Whether the service says the leg is gone: the call ended unheard.
fn leg_gone(status: Option<u16>) -> bool {
    matches!(status, Some(404 | 410))
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A request that is sent again and again while its call lasts.
pub(crate) trait Kept: Clone + Send + Sync + 'static {
    /// The service link it goes to.
    fn url(&self) -> &str;
    /// How long after an answer the next one goes.
    fn every(&self) -> Duration;
    /// The call's sign-in: renewed after a 401, when it's the stored one.
    fn key(&self) -> &CallKey;
    fn post(&self) -> impl Future<Output = Result<Value>> + Send;
    /// Whether, refused with `status`, no other goes to this link.
    fn stops(status: Option<u16>) -> bool;
    /// It was answered, and its link is still the one in use.
    fn took(&self) {}
    /// The keep-alive as it goes now, when the timer sends it.
    fn refreshed(self) -> Self {
        self
    }
    /// The one the timer sent was answered (`answer`); updates had been lost
    /// `asked` times when it went (after_loss).
    fn kept_alive(&self, _answer: Value, _asked: u64) {}
}

/// Why a request never went: its call ended, or has another link by its
/// turn.
#[derive(Debug)]
pub struct NotSent(pub(crate) &'static str);

impl std::fmt::Display for NotSent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "not sent: {}", self.0)
    }
}

impl std::error::Error for NotSent {}

/// A question to a call's conversation (`question`: as the call is then;
/// none when there is nowhere to ask), its answer waited for `limit` at
/// most from when it goes. One whose link was another by its turn was never
/// sent: it's asked anew where the conversation is now, so that never counts
/// as "asked, no answer" (TASK-1221). What was asked, how often updates had
/// been lost before it went (after_loss), and the answer; none when there
/// was nowhere to ask.
/// (`went`: once it goes.)
pub async fn ask_conversation<F: Future<Output = Option<LinksUpdate>>>(
    question: impl Fn() -> F,
    limit: Duration,
    went: &Went,
) -> Option<(LinksUpdate, u64, Result<Value>)> {
    let mut unsent: Option<String> = None;
    loop {
        let asked = super::after_loss::losses();
        // (Not sent, and still the same link: it's gone, or the call is.)
        let update = question()
            .await
            .filter(|u| unsent.as_deref() != Some(u.url()))?;
        let answer = update.send_within(limit, went).await;
        if answer.as_ref().is_err_and(|e| e.is::<NotSent>()) {
            unsent = Some(update.url().to_string());
            continue;
        }
        return Some((update, asked, answer));
    }
}

struct Now<R> {
    /// The keep-alive as it goes next; none without a link.
    request: Option<R>,
    /// When it goes; none before [`Keeping::start`].
    due: Option<Instant>,
    started: bool,
    /// The link the service refused for good: not taken up again.
    gone: Option<String>,
}

/// One link's requests: its keep-alive, and what else goes there.
pub(crate) struct Keeper<R> {
    now: Mutex<Now<R>>,
    changed: tokio::sync::Notify,
    /// Held while a request is out: never two at once.
    turn: tokio::sync::Mutex<()>,
    /// The call ended.
    over: tokio::sync::watch::Sender<bool>,
}

impl<R: Kept> Keeper<R> {
    fn new() -> Self {
        Self {
            now: Mutex::new(Now {
                request: None,
                due: None,
                started: false,
                gone: None,
            }),
            changed: Default::default(),
            turn: Default::default(),
            over: tokio::sync::watch::Sender::new(false),
        }
    }

    /// `request` is what the keep-alive sends from now on. A new link (or
    /// interval) starts the time anew; the same one keeps it.
    pub(crate) fn keep(&self, request: R) {
        let mut now = lock(&self.now);
        if *self.over.borrow() || now.gone.as_deref() == Some(request.url()) {
            return;
        }
        let same = now
            .request
            .as_ref()
            .is_some_and(|r| r.url() == request.url() && r.every() == request.every());
        if now.started && !same {
            now.due = Some(Instant::now() + request.every());
        }
        now.gone = None;
        now.request = Some(request);
        self.changed.notify_one();
    }

    fn request(&self) -> Option<R> {
        lock(&self.now).request.clone()
    }

    /// `request`, once no other is out. Not sent when the call ends first
    /// or its link is no longer the one in use.
    pub(crate) async fn send(&self, request: &R) -> Result<Value> {
        self.send_within(request, None, &Went::default()).await
    }

    /// [`Self::send`], its answer waited for `limit` at most (none: as long
    /// as the request takes). The time starts when it goes, not while it
    /// waits for its turn: a question never sent must never count as
    /// "asked, no answer" (TASK-1221). `went`: once it goes.
    pub(crate) async fn send_within(
        &self,
        request: &R,
        limit: Option<Duration>,
        went: &Went,
    ) -> Result<Value> {
        let mut over = self.over.subscribe();
        let ended = async move {
            let _ = over.wait_for(|o| *o).await;
        };
        tokio::select! {
            biased;
            () = ended => Err(NotSent("the call ended").into()),
            answer = async {
                let _turn = self.turn.lock().await;
                let in_use = self.request().is_some_and(|r| r.url() == request.url());
                if !in_use {
                    return Err(NotSent("the call has another link now, or none").into());
                }
                went.set();
                match limit {
                    None => self.out(request).await,
                    Some(limit) => tokio::time::timeout(limit, self.out(request))
                        .await
                        .unwrap_or_else(|_| Err(anyhow::anyhow!("no answer in time"))),
                }
            } => answer,
        }
    }

    /// `request` sent, and what its answer means for the next one.
    async fn out(&self, request: &R) -> Result<Value> {
        let answer = request.post().await;
        let status = answer.as_ref().err().and_then(refused_with);
        if status == Some(401) {
            request.key().renew_refused().await;
        }
        let mut now = lock(&self.now);
        // (Moved to another link meanwhile: this answer says nothing of it.)
        if now
            .request
            .as_ref()
            .is_none_or(|r| r.url() != request.url())
        {
            return answer;
        }
        if answer.is_ok() {
            request.took();
        } else if R::stops(status) {
            tracing::info!(status, "calls: the link is gone; nothing more goes there");
            *now = Now {
                request: None,
                due: None,
                gone: Some(request.url().to_string()),
                ..*now
            };
        }
        if now.started && now.request.is_some() {
            now.due = Some(Instant::now() + request.every());
        }
        self.changed.notify_one();
        answer
    }

    /// The keep-alives, until the task is dropped with the call. One that is
    /// overdue (a suspended laptop) goes once: the next counts from its
    /// answer.
    async fn run(self: Arc<Self>) {
        loop {
            let due = lock(&self.now).due;
            let changed = self.changed.notified();
            match due {
                None => changed.await,
                Some(at) => tokio::select! {
                    () = tokio::time::sleep_until(at) => self.beat().await,
                    () = changed => {}
                },
            }
        }
    }

    async fn beat(&self) {
        let _turn = self.turn.lock().await;
        let request = {
            // (Another request's answer meanwhile started the time anew.)
            let now = lock(&self.now);
            let due = now.due.is_some_and(|at| at <= Instant::now());
            now.request.clone().filter(|_| due)
        };
        let Some(request) = request.map(R::refreshed) else {
            return;
        };
        // (Before it goes: a loss while it's out may be newer than its answer.)
        let asked = super::after_loss::losses();
        match self.out(&request).await {
            Ok(answer) => request.kept_alive(answer, asked),
            // (The message alone: a transport error under it names the URL.)
            Err(e) => tracing::warn!("calls: keep-alive: {e}"),
        }
    }

    fn end(&self) {
        self.over.send_replace(true);
        let mut now = lock(&self.now);
        now.request = None;
        now.due = None;
    }
}

/// A call's hold of its [`Keeper`]: dropped with the call, everything stops.
pub(crate) struct Keeping<R: Kept> {
    keeper: Arc<Keeper<R>>,
    task: Option<AbortOnDrop<()>>,
}

impl<R: Kept> Default for Keeping<R> {
    fn default() -> Self {
        Self {
            keeper: Arc::new(Keeper::new()),
            task: None,
        }
    }
}

impl<R: Kept> Keeping<R> {
    /// The keep-alives start, the first counted from `since`.
    fn start(&mut self, since: Instant) {
        let mut now = lock(&self.keeper.now);
        now.started = true;
        now.due = now.request.as_ref().map(|r| since + r.every());
        drop(now);
        self.task = Some(AbortOnDrop::spawn(self.keeper.clone().run()));
    }

    /// The call ended (or is being ended): nothing more is sent, a request
    /// that is out included.
    fn end(&self) {
        self.keeper.end();
        if let Some(t) = &self.task {
            t.abort();
        }
    }
}

impl<R: Kept> Drop for Keeping<R> {
    fn drop(&mut self) {
        self.end();
    }
}

// --- The leg --------------------------------------------------------------

/// The keys of Teams' `callParticipantUpdate.links` (each the last part of
/// its path, `/call/<key>/`). Teams' updateMediaDescriptions path has no
/// closing slash, so its code files that one under the key "call": a slip
/// of theirs, left out here.
const LEG_KEYS: [&str; 23] = [
    "mediaAcknowledgement",
    "rejection",
    "acknowledgement",
    "mediaRenegotiation",
    "replacement",
    "progress",
    "mediaAnswer",
    "newMediaOffer",
    "redirection",
    "balanceUpdate",
    "acceptance",
    "controlVideoStreaming",
    "dominantSpeakerInfo",
    "csrcInfo",
    "end",
    "retargetCompletion",
    "transfer",
    "transferAcceptance",
    "transferCompletion",
    "holdCompletion",
    "resumeCompletion",
    "monitorCompletion",
    "updateCallStateCompletion",
];

/// Those a media controller is given too.
const CONTROLLER_KEYS: [&str; 3] = ["controlVideoStreaming", "csrcInfo", "dominantSpeakerInfo"];

/// The call callbacks OST gave the service for one call: only these are
/// given again at a new address (one OST doesn't handle isn't offered
/// then). Shared by whatever builds the call's callback URLs.
#[derive(Clone, Debug, Default)]
pub(crate) struct Given(Arc<Mutex<BTreeSet<&'static str>>>);

impl Given {
    /// The callback at `path` was given (a conversation's isn't the leg's).
    pub(crate) fn note(&self, path: &str) {
        let key = path.strip_prefix("call/").map(|p| p.trim_end_matches('/'));
        if let Some(k) = LEG_KEYS.iter().find(|k| Some(**k) == key) {
            lock(&self.0).insert(k);
        }
    }

    /// Those a placed or joined call gives: in its invitation, in the
    /// Trouter reply to its acceptance and, `acknowledged` by a request of
    /// its own (any call but a meeting's), nearly all.
    pub(crate) fn placed(acknowledged: bool) -> Self {
        let given = Self::default();
        let invitation = [
            "progress",
            "mediaAnswer",
            "acceptance",
            "redirection",
            "end",
            "controlVideoStreaming",
            "csrcInfo",
            "dominantSpeakerInfo",
        ];
        let reply = [
            "mediaRenegotiation",
            "transfer",
            "replacement",
            "balanceUpdate",
            "retargetCompletion",
        ];
        let mut keys = lock(&given.0);
        keys.extend(invitation);
        keys.extend(reply);
        if acknowledged {
            let all = LEG_KEYS.into_iter();
            keys.extend(all.filter(|k| *k != "updateCallStateCompletion"));
        }
        drop(keys);
        given
    }

    /// Those given with `other` too.
    pub(crate) fn add(&self, other: &Self) {
        if !Arc::ptr_eq(&self.0, &other.0) {
            let theirs = lock(&other.0).clone();
            lock(&self.0).extend(theirs);
        }
    }

    /// Teams' `callParticipantUpdate` with these callbacks at `to`.
    fn body(&self, to: &Base) -> Value {
        let given = lock(&self.0);
        let at = |keys: &[&str]| -> Value {
            keys.iter()
                .filter(|k| given.contains(*k))
                .map(|k| {
                    let url = trouter_callback(&to.0, &to.1, &format!("call/{k}/"));
                    (k.to_string(), Value::String(url))
                })
                .collect::<serde_json::Map<_, _>>()
                .into()
        };
        json!({ "callParticipantUpdate": {
            "links": at(&LEG_KEYS),
            "clientContentForMediaController": at(&CONTROLLER_KEYS),
        } })
    }
}

/// Where a leg sends the call's updates.
#[derive(Debug, Default)]
struct LegAt {
    taken: Base,
    /// The address last asked, and at which leg.
    asked: Option<(Base, String)>,
}

impl LegAt {
    /// Whether the leg at `url` is to be told of the address `live`: once
    /// per address, and again when the call moved to another leg before the
    /// old one took it.
    fn owes(&self, live: &Base, url: &str) -> bool {
        match &self.asked {
            Some((base, leg)) if base == live => leg != url && self.taken != *live,
            Some(_) => true,
            None => self.taken != *live,
        }
    }

    /// The address last asked that the leg hasn't taken: none once OST's
    /// changed again (the leg is asked for that one next).
    fn missed(&self) -> Option<Base> {
        let (asked, _) = self.asked.as_ref()?;
        (*asked != self.taken && is_live(asked)).then(|| asked.clone())
    }
}

/// Whether `at` is a callback base at the Trouter session connected now.
fn is_live(at: &Base) -> bool {
    crate::trouter::current_endpoint().is_some_and(|(surl, epid)| {
        let rest = at.0.strip_prefix(surl.trim_end_matches('/'));
        at.1 == epid && rest.is_some_and(|r| r.is_empty() || r.starts_with('/'))
    })
}

/// A `callParticipantUpdate` for a call's leg.
#[derive(Clone)]
pub struct LegUpdate {
    url: String,
    every: Duration,
    body: Value,
    http: reqwest::Client,
    key: CallKey,
    /// The address it moves the callbacks to; none: a keep-alive.
    to: Option<Base>,
    given: Given,
    at: Arc<Mutex<LegAt>>,
    keeper: Weak<Keeper<LegUpdate>>,
}

impl LegUpdate {
    /// The request that has the leg take the call's callbacks at `to`.
    fn moving_to(self, to: Base) -> Self {
        Self {
            body: self.given.body(&to),
            to: Some(to),
            ..self
        }
    }

    /// What it sends.
    pub fn body(&self) -> &Value {
        &self.body
    }

    /// Sends it in the leg's turn; not once the call ended or left the leg.
    pub async fn send(&self) -> Result<Value> {
        match self.keeper.upgrade() {
            Some(k) => k.send(self).await,
            None => anyhow::bail!("not sent: the call ended"),
        }
    }
}

impl Kept for LegUpdate {
    fn url(&self) -> &str {
        &self.url
    }

    fn every(&self) -> Duration {
        self.every
    }

    fn key(&self) -> &CallKey {
        &self.key
    }

    /// With the Skype token stored now, renewed when due: a call can outlast
    /// the token it was answered with (a personal account's lasts 8 hours).
    async fn post(&self) -> Result<Value> {
        let token = self.key.token_or_err().await?;
        super::call_request::dev_delay("Call leg update").await;
        let sent = self
            .http
            .post(&self.url)
            .header("X-Skypetoken", &token)
            .json(&self.body)
            .send()
            .await;
        let status = match sent {
            Ok(r) => r.status(),
            Err(e) => anyhow::bail!("Call leg update failed to send: {}", e.without_url()),
        };
        if !status.is_success() {
            let message = format!("Call leg update failed: HTTP {status}");
            return Err(Refused::new(status, message).into());
        }
        tracing::info!(moved = self.to.is_some(), "Call leg update: HTTP {status}");
        Ok(Value::Null)
    }

    fn stops(status: Option<u16>) -> bool {
        leg_gone(status)
    }

    fn took(&self) {
        if let Some(to) = &self.to {
            lock(&self.at).taken = to.clone();
        }
    }

    /// Empty, but for a leg that missed the move to the address it was last
    /// asked for (both tries): that one names the callbacks there.
    fn refreshed(self) -> Self {
        let missed = lock(&self.at).missed();
        match missed {
            Some(to) => self.moving_to(to),
            None => self,
        }
    }
}

/// A call's leg: its keep-alive, and its callbacks at a new push address.
pub(crate) struct Leg {
    keeping: Keeping<LegUpdate>,
    pub(crate) given: Given,
    at: Arc<Mutex<LegAt>>,
    every: Duration,
}

impl std::fmt::Debug for Leg {
    /// (Its link and addresses are the call's own.)
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Leg").finish_non_exhaustive()
    }
}

impl Default for Leg {
    fn default() -> Self {
        Self::new(Base::default(), Given::default())
    }
}

impl Leg {
    /// A call's, whose callbacks (`given`) were given at `at`. No link yet.
    pub(crate) fn new(at: Base, given: Given) -> Self {
        Self {
            keeping: Default::default(),
            given,
            at: Arc::new(Mutex::new(LegAt {
                taken: at,
                asked: None,
            })),
            every: leg_period(None),
        }
    }

    /// The leg's link as an acceptance or a retarget gave it
    /// (`callLeg`), with that message's `callKeepAliveInterval` (none said:
    /// the one before). A link that isn't a Teams service's gets nothing.
    pub(crate) fn at_link(
        &mut self,
        url: &str,
        interval_secs: Option<u64>,
        http: &reqwest::Client,
        key: &CallKey,
    ) {
        if !super::incoming::is_service_link(url) {
            tracing::warn!("Call keep-alive: not a Teams service link");
            return;
        }
        if interval_secs.is_some() {
            self.every = leg_period(interval_secs);
        }
        self.keeping.keeper.keep(LegUpdate {
            url: url.to_string(),
            every: self.every,
            body: json!({ "callParticipantUpdate": {} }),
            http: http.clone(),
            key: key.clone(),
            to: None,
            given: self.given.clone(),
            at: self.at.clone(),
            keeper: Arc::downgrade(&self.keeping.keeper),
        });
    }

    /// The keep-alives start (on a Tokio runtime).
    pub(crate) fn start(&mut self) {
        self.keeping.start(Instant::now());
    }

    /// Whether the leg is still to be told of the address `live`.
    pub(crate) fn behind(&self, live: &Base) -> bool {
        let request = self.keeping.keeper.request();
        request.is_some_and(|r| lock(&self.at).owes(live, &r.url))
    }

    /// The request that has the leg take the call's callbacks at `live`, as
    /// Teams' updateKeepAliveUrl does. None once it was asked there, and
    /// while the call has no leg link: it goes as soon as there is one.
    pub(crate) fn update_for(&self, live: &Base) -> Option<LegUpdate> {
        let request = self.keeping.keeper.request()?;
        let mut at = lock(&self.at);
        if !at.owes(live, &request.url) {
            return None;
        }
        at.asked = Some((live.clone(), request.url.clone()));
        Some(request.moving_to(live.clone()))
    }

    /// The call is being ended: nothing more is sent.
    pub(crate) fn end(&self) {
        self.keeping.end();
    }
}

// --- The conversation -----------------------------------------------------

/// A call's conversation: the keep-alive of its notificationLinks link.
pub(crate) struct Conversation {
    keeping: Keeping<LinksUpdate>,
    every: Duration,
}

impl Default for Conversation {
    fn default() -> Self {
        let random = uuid::Uuid::new_v4().as_bytes()[0];
        Self {
            keeping: Default::default(),
            every: conversation_period(jitter_percent(random)),
        }
    }
}

impl Conversation {
    /// `update` as this conversation's: sent in its turn, and what its
    /// keep-alive sends from now on (the whole request, never an empty one).
    pub(crate) fn keep(&self, mut update: LinksUpdate) -> LinksUpdate {
        update.every = self.every;
        update.keeper = Arc::downgrade(&self.keeping.keeper);
        self.keeping.keeper.keep(update.clone());
        update
    }

    /// The keep-alives start, `since` the conversation's first answer (on a
    /// Tokio runtime).
    pub(crate) fn start(&mut self, since: Instant) {
        self.keeping.start(since);
    }

    /// The conversation is being left: nothing more is sent.
    pub(crate) fn end(&self) {
        self.keeping.end();
    }
}

static ROSTER_PUSHES: OnceLock<fn(&str) -> u64> = OnceLock::new();

/// How the app counts the roster pushes of a call (by its tag): a
/// keep-alive that is the first to be answered at a new address (the move
/// failed) is noted with that count, as a move is.
pub fn count_roster_pushes_with(count: fn(&str) -> u64) {
    let _ = ROSTER_PUSHES.set(count);
}

/// A call's conversation that took its callbacks at a new push address with
/// a keep-alive, as it was asked how the meeting stands (TASK-1221) or as
/// they were registered again: both tries of the move there had failed.
#[derive(Debug, Clone)]
pub struct MadeGood {
    /// The call's callback tag.
    pub tag: String,
    /// The conversation's answer, as a move's.
    pub answer: Value,
}

fn made_good_tx() -> &'static broadcast::Sender<MadeGood> {
    static TX: OnceLock<broadcast::Sender<MadeGood>> = OnceLock::new();
    TX.get_or_init(|| broadcast::channel(16).0)
}

/// The missed moves made good from now on: who joined or left in between is
/// read then, as after a move that worked (TASK-1326).
pub fn made_good() -> broadcast::Receiver<MadeGood> {
    made_good_tx().subscribe()
}

impl LinksUpdate {
    /// [`Self::answered`] (with `answer`) for one that wasn't sent as a move:
    /// the first at a new push address makes good a missed one, and the app
    /// is told. Whichever of them it was: the next is no news.
    pub fn answered_after_all(&self, pushes: u64, answer: &Value) {
        if !self.first_answered(pushes) {
            return;
        }
        tracing::info!(
            "calls: the conversation took the call's callbacks at the new push address after all"
        );
        // (No one listens: a call without the app.)
        let _ = made_good_tx().send(MadeGood {
            tag: self.tag.clone(),
            answer: answer.clone(),
        });
    }
}

/// Told of a conversation's answer: the call's tag, what it said, and how
/// often updates had been lost when the request went (after_loss).
type Answered = fn(&str, Value, u64);

static KEEP_ALIVE_ANSWERS: OnceLock<Answered> = OnceLock::new();

/// How the app hears what a conversation answers to a keep-alive: it says
/// how the meeting stands, as the answer to any other
/// UpdateConversationLinks does (TASK-1221).
pub fn tell_keep_alive_answers_to(tell: Answered) {
    let _ = KEEP_ALIVE_ANSWERS.set(tell);
}

impl Kept for LinksUpdate {
    fn url(&self) -> &str {
        &self.link
    }

    fn every(&self) -> Duration {
        self.every
    }

    fn key(&self) -> &CallKey {
        &self.token
    }

    async fn post(&self) -> Result<Value> {
        self.post_now().await
    }

    fn stops(status: Option<u16>) -> bool {
        !may_pass(status)
    }

    fn kept_alive(&self, answer: Value, asked: u64) {
        // (A leg's says so itself, with its status.)
        tracing::debug!("calls: keep-alive: UpdateConversationLinks answered");
        let pushes = ROSTER_PUSHES.get().map_or(0, |count| count(&self.tag));
        self.answered_after_all(pushes, &answer);
        if let Some(tell) = KEEP_ALIVE_ANSWERS.get() {
            tell(&self.tag, answer, asked);
        }
    }
}

/// A conversation joined with a request of its own: as a call was attached
/// to (an answered call's), or a main meeting's kept without a call while
/// we're in a breakout room.
#[derive(Debug, Clone)]
pub struct Joined {
    pub(crate) at: Base,
    /// Our participant.
    pub(crate) from: Value,
    /// The callbacks: `roster` and `links`.
    pub(crate) registered: Value,
    pub(crate) since: Instant,
    /// The call callbacks given with it.
    pub(crate) given: Given,
}

impl Joined {
    /// Joined now as `from`, with the callbacks such a join registers.
    pub(crate) fn new(at: Base, from: Value, given: Given) -> Self {
        let cb = |name: &str| trouter_callback(&at.0, &at.1, &format!("conversation/{name}/"));
        let links: serde_json::Map<_, _> = [
            "conversationEnd",
            "conversationUpdate",
            "localParticipantUpdate",
            "addParticipantSuccess",
            "addParticipantFailure",
            "receiveMessage",
        ]
        .into_iter()
        .map(|n| (n.to_string(), Value::String(cb(n))))
        .collect();
        let registered = json!({
            "roster": { "type": "Delta", "rosterUpdate": cb("rosterUpdate") },
            "links": links,
        });
        Self {
            at,
            from,
            registered,
            since: Instant::now(),
            given,
        }
    }
}

/// Such a conversation: told of each new push address once, as
/// a placed call's is, and kept alive.
#[derive(Default)]
pub(crate) struct JoinedLinks {
    joined: Option<Joined>,
    link: String,
    tag: String,
    relinked: Arc<Mutex<Relinked>>,
    conversation: Conversation,
}

impl JoinedLinks {
    /// The conversation `joined`, whose answer gave the notificationLinks
    /// link `link`; without either only the call's leg is moved. (On a Tokio
    /// runtime: its keep-alives start.)
    pub(crate) fn start(
        joined: Option<Joined>,
        link: Option<String>,
        tag: &str,
        http: &reqwest::Client,
        key: &CallKey,
    ) -> Self {
        let mut links = Self {
            joined: joined.filter(|_| link.is_some()),
            link: link.unwrap_or_default(),
            tag: tag.to_string(),
            ..Self::default()
        };
        if let Some(j) = &links.joined {
            links.relinked = Relinked::at(j.at.clone());
            let _ = links.update(http, key);
            links.conversation.start(j.since);
        }
        links
    }

    pub(crate) fn behind(&self, live: &Base) -> bool {
        self.joined.as_ref().is_some_and(|j| j.at != *live)
    }

    /// UpdateConversationLinks with the callbacks at `live`; None when they
    /// were asked there already.
    pub(crate) fn update_for(
        &mut self,
        live: &Base,
        http: &reqwest::Client,
        key: &CallKey,
    ) -> Option<LinksUpdate> {
        let joined = self.joined.as_mut().filter(|j| j.at != *live)?;
        joined.registered = super::outgoing::rebase_callbacks(&joined.registered, &joined.at, live);
        joined.at = live.clone();
        lock(&self.relinked).asked = live.clone();
        self.update(http, key)
    }

    fn update(&self, http: &reqwest::Client, key: &CallKey) -> Option<LinksUpdate> {
        let j = self.joined.as_ref()?;
        Some(self.conversation.keep(LinksUpdate {
            link: self.link.clone(),
            body: json!({
                "participants": { "from": j.from },
                "roster": j.registered["roster"],
                "links": j.registered["links"],
            }),
            http: http.clone(),
            token: key.clone(),
            to: j.at.clone(),
            relinked: self.relinked.clone(),
            tag: self.tag.clone(),
            every: Duration::ZERO,
            keeper: Weak::new(),
        }))
    }

    pub(crate) fn end(&self) {
        self.conversation.end();
    }
}

/// The `callKeepAliveInterval` a call message's body gives: its own, or the
/// one of the part it wraps (`callAcceptance`…).
pub(crate) fn keep_alive_interval(body: &Value) -> Option<u64> {
    let own = |v: &Value| v.get("callKeepAliveInterval").and_then(Value::as_u64);
    own(body).or_else(|| body.as_object()?.values().find_map(own))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_links_tests.rs"]
pub(super) mod tests;
