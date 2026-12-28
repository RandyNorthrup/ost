// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The desktop's notifications (org.freedesktop.Notifications) over one
//! shared session-bus connection, where OST has no banner window of its own
//! (GNOME Wayland, or OST_SYSTEM_NOTIFICATIONS=1).
//!
//! One listener follows the server's ActionInvoked and NotificationClosed
//! signals for every notification OST shows and runs the clicked one's
//! handler, looked up by the notification's id (review H-8). Before, each
//! notification held a thread and a session-bus connection of its own until
//! it was clicked or dismissed.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use futures::StreamExt;

const DEST: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const ICON: &str = "io.github.RandyNorthrup.ost";

/// What a click on a notification does, given the action's key
/// ("default" for the notification itself).
pub type OnAction = Box<dyn FnOnce(String) + Send>;

/// At most this many notifications wait for a click: a server that never
/// says a notification closed (one kept in its history) can't grow the
/// table without bound; the oldest go first.
const MAX_PENDING: usize = 256;

/// The handlers of shown notifications, by id, oldest first.
#[derive(Default)]
struct Pending {
    order: VecDeque<u32>,
    handlers: HashMap<u32, OnAction>,
}

impl Pending {
    fn insert(&mut self, id: u32, on_action: OnAction) {
        if self.handlers.insert(id, on_action).is_none() {
            self.order.push_back(id);
        }
        while self.order.len() > MAX_PENDING {
            if let Some(old) = self.order.pop_front() {
                self.handlers.remove(&old);
            }
        }
    }

    /// The handler for `id`, removed: a notification's first action runs
    /// it, and closing it (or a later action) finds nothing.
    fn take(&mut self, id: u32) -> Option<OnAction> {
        let f = self.handlers.remove(&id)?;
        self.order.retain(|i| *i != id);
        Some(f)
    }

    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    fn len(&self) -> usize {
        self.handlers.len()
    }

    /// A signal from the server: ActionInvoked runs the notification's
    /// handler with the action's key; NotificationClosed forgets it.
    /// Signals for notifications that aren't OST's are ignored.
    fn signal(&mut self, member: &str, id: u32, key: Option<String>) -> Option<(OnAction, String)> {
        match (member, key) {
            ("ActionInvoked", Some(key)) => self.take(id).map(|f| (f, key)),
            ("NotificationClosed", _) => {
                self.take(id);
                None
            }
            _ => None,
        }
    }
}

/// The notifications shown and not closed yet, oldest first, each with
/// whether it is a call's (at most MAX_PENDING); and the generation: raised
/// when they are forgotten (another account, or OST quitting), so a
/// notification asked for before it gets no handler when its id comes in
/// after (Notifier::show_at).
#[derive(Default)]
struct Shown {
    list: VecDeque<(u32, bool)>,
    /// Raised at every forgetting.
    generation: u64,
    /// Raised only when OST quits (a call's goes too).
    quits: u64,
}

/// When a notification was asked for: [`Shown`]'s generation and quits
/// then.
#[derive(Clone, Copy)]
struct Stamp {
    generation: u64,
    quits: u64,
}

/// A connection to the notification server, made when asked.
type Connect = Box<
    dyn Fn() -> futures::future::BoxFuture<'static, zbus::Result<zbus::Connection>> + Send + Sync,
>;

/// Where notifications go: a connection made on first use (and again once
/// it was lost) with its listener, the handlers of the notifications shown,
/// and whether the server reads bodies as markup. The app has one, on the
/// session bus ([`desktop`]); a test makes its own over a private
/// connection.
struct Notifier {
    connect: Connect,
    /// Runs the listener (the engine's runtime in the app).
    spawn: Box<dyn Fn(futures::future::BoxFuture<'static, ()>) + Send + Sync>,
    slot: tokio::sync::Mutex<Option<zbus::Connection>>,
    pending: Mutex<Pending>,
    /// The notifications shown and not closed yet, and the generation they
    /// belong to (taken with `pending` inside it, as one).
    shown: Mutex<Shown>,
    markup: tokio::sync::OnceCell<bool>,
}

impl Notifier {
    fn new(
        connect: Connect,
        spawn: Box<dyn Fn(futures::future::BoxFuture<'static, ()>) + Send + Sync>,
    ) -> Self {
        Notifier {
            connect,
            spawn,
            slot: tokio::sync::Mutex::const_new(None),
            pending: Mutex::new(Pending::default()),
            shown: Mutex::new(Shown::default()),
            markup: tokio::sync::OnceCell::const_new(),
        }
    }

    /// The shared connection, with its listener; made again if it was lost.
    async fn bus(&'static self) -> zbus::Result<zbus::Connection> {
        let mut slot = self.slot.lock().await;
        if let Some(c) = slot.as_ref() {
            return Ok(c.clone());
        }
        let conn = (self.connect)().await?;
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface(DEST)
            .path(PATH)
            .build()?;
        // Subscribed before the first notification is shown, so no click is
        // missed.
        let stream =
            zbus::MessageStream::for_match_rule(rule, &conn, std::num::NonZeroUsize::new(64))
                .await?;
        *slot = Some(conn.clone());
        (self.spawn)(Box::pin(async move {
            self.listen(stream).await;
            tracing::info!("notifications: session bus listener ended");
            *self.slot.lock().await = None;
        }));
        Ok(conn)
    }

    async fn listen(&self, mut stream: zbus::MessageStream) {
        while let Some(msg) = stream.next().await {
            let Ok(msg) = msg else { continue };
            let header = msg.header();
            let Some(member) = header.member().map(|m| m.to_string()) else {
                continue;
            };
            let (id, key) = match member.as_str() {
                "ActionInvoked" => match msg.body().deserialize::<(u32, String)>() {
                    Ok((id, key)) => (id, Some(key)),
                    Err(_) => continue,
                },
                "NotificationClosed" => match msg.body().deserialize::<(u32, u32)>() {
                    Ok((id, _reason)) => {
                        self.shown
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .list
                            .retain(|(i, _)| *i != id);
                        (id, None)
                    }
                    Err(_) => continue,
                },
                _ => continue,
            };
            let run = self
                .pending
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .signal(&member, id, key);
            if let Some((f, key)) = run {
                f(key);
            }
        }
    }

    /// Whether the server parses bodies as markup (asked once).
    async fn body_markup(&self, conn: &zbus::Connection) -> bool {
        *self
            .markup
            .get_or_init(|| async {
                let caps = conn
                    .call_method(Some(DEST), PATH, Some(DEST), "GetCapabilities", &())
                    .await
                    .and_then(|r| r.body().deserialize::<Vec<String>>());
                // Unknown (no answer): escape, the safe side.
                caps.map(|c| c.iter().any(|c| c == "body-markup"))
                    .unwrap_or(true)
            })
            .await
    }

    /// Show `toast`; `on_action` runs (once, on the listener's task) when one
    /// of its actions is clicked. Stamped now, when it is asked for, not
    /// when the returned future first runs.
    fn show(
        &'static self,
        toast: Toast,
        on_action: Option<OnAction>,
    ) -> impl std::future::Future<Output = zbus::Result<u32>> + Send + 'static {
        let stamp = self.stamp();
        self.show_at(stamp, toast, on_action)
    }

    /// The generation now (see [`Shown`]).
    fn stamp(&self) -> Stamp {
        let shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
        Stamp {
            generation: shown.generation,
            quits: shown.quits,
        }
    }

    /// [`Notifier::show`] for a notification asked for at `stamp`. Its id
    /// comes in after a forgetting since (Codex on #976: A's message left on
    /// the desktop of B's OST, its click and reply working): it gets no
    /// handler and is closed at once; but a call's, when only another
    /// account came since, stays as the calls shown then do.
    async fn show_at(
        &'static self,
        stamp: Stamp,
        toast: Toast,
        on_action: Option<OnAction>,
    ) -> zbus::Result<u32> {
        let conn = self.bus().await?;
        let markup = self.body_markup(&conn).await;
        let body = crate::backend::notify_body_for(&toast.body, markup);
        let actions: Vec<&str> = toast
            .actions
            .iter()
            .flat_map(|(k, l)| [k.as_str(), l.as_str()])
            .collect();
        let mut hints: HashMap<&str, zbus::Variant> = HashMap::new();
        if let Some(c) = toast.category {
            hints.insert("category", c.into());
        }
        if let Some(s) = toast.suppress_sound {
            hints.insert("suppress-sound", s.into());
        }
        let reply = conn
            .call_method(
                Some(DEST),
                PATH,
                Some(DEST),
                "Notify",
                &(
                    "OST",
                    0u32,
                    ICON,
                    toast.summary.as_str(),
                    body.as_str(),
                    actions,
                    hints,
                    toast.timeout_ms,
                ),
            )
            .await?;
        let id: u32 = reply.body().deserialize()?;
        let call = toast.category == Some("call");
        let (kept, evicted) = {
            let mut shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
            let kept = shown.generation == stamp.generation || (call && shown.quits == stamp.quits);
            let mut evicted = Vec::new();
            if kept {
                shown.list.push_back((id, call));
                let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
                // More than MAX_PENDING (a server that never says one
                // closed): the oldest but a call's goes from the desktop
                // now, with its handler, as an account change would take
                // it (Codex on #976: an id dropped here could never be
                // closed). A ringing call stays. (Before the new handler
                // goes in, so the handlers never pass the limit either.)
                while shown.list.len() > MAX_PENDING {
                    let at = shown.list.iter().position(|(_, c)| !c).unwrap_or(0);
                    if let Some((old, _)) = shown.list.remove(at) {
                        pending.take(old);
                        evicted.push(old);
                    }
                }
                if let Some(f) = on_action
                    && !evicted.contains(&id)
                {
                    pending.insert(id, f);
                }
            }
            (kept, evicted)
        };
        let close = (!kept).then_some(id).into_iter().chain(evicted);
        for gone in close {
            if let Err(e) = conn
                .call_method(Some(DEST), PATH, Some(DEST), "CloseNotification", &(gone,))
                .await
            {
                tracing::warn!("notification not closed: {e}");
            }
        }
        Ok(id)
    }

    /// Every notification shown but a call's: forgotten at once (a click
    /// or a reply on one of them later does nothing), their ids returned.
    fn forget_all_but_calls(&self) -> Vec<u32> {
        let mut shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
        shown.generation += 1;
        let gone: Vec<u32> = shown
            .list
            .iter()
            .filter(|(_, call)| !call)
            .map(|(i, _)| *i)
            .collect();
        shown.list.retain(|(_, call)| *call);
        let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        for id in &gone {
            pending.take(*id);
        }
        gone
    }

    /// One notification: forgotten (its click does nothing), true when it
    /// was still shown.
    fn forget(&self, id: u32) -> bool {
        let mut shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
        let had = shown.list.iter().any(|(i, _)| *i == id);
        shown.list.retain(|(i, _)| *i != id);
        self.pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take(id);
        had
    }

    /// Every notification shown, a call's too: forgotten, their ids
    /// returned (OST quitting: nothing is left to act on a click).
    fn forget_all(&self) -> Vec<u32> {
        let mut shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
        shown.generation += 1;
        shown.quits += 1;
        let gone: Vec<u32> = shown.list.drain(..).map(|(i, _)| i).collect();
        let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        for id in &gone {
            pending.take(*id);
        }
        gone
    }

    /// The server takes these notifications away (CloseNotification).
    async fn close(&'static self, ids: Vec<u32>) {
        let Ok(conn) = self.bus().await else {
            return;
        };
        for id in ids {
            if let Err(e) = conn
                .call_method(Some(DEST), PATH, Some(DEST), "CloseNotification", &(id,))
                .await
            {
                tracing::warn!("notification not closed: {e}");
            }
        }
    }
}

/// The app's notifications, on the session bus.
static DESKTOP: std::sync::OnceLock<Notifier> = std::sync::OnceLock::new();

/// [`DESKTOP`], made on first use.
fn desktop() -> &'static Notifier {
    DESKTOP.get_or_init(|| {
        Notifier::new(
            Box::new(|| futures::FutureExt::boxed(zbus::Connection::session())),
            Box::new(|f: futures::future::BoxFuture<'static, ()>| {
                crate::backend::runtime().spawn(f);
            }),
        )
    })
}

/// A notification to show.
pub struct Toast {
    pub summary: String,
    /// Plain text: escaped here when the server reads markup.
    pub body: String,
    /// (key, label) pairs; "default" is a click on the notification.
    pub actions: Vec<(String, String)>,
    pub category: Option<&'static str>,
    pub suppress_sound: Option<bool>,
    /// Milliseconds, or -1 for the server's default.
    pub timeout_ms: i32,
}

impl Toast {
    pub fn new(summary: impl Into<String>, body: impl Into<String>) -> Self {
        Toast {
            summary: summary.into(),
            body: body.into(),
            actions: Vec::new(),
            category: None,
            suppress_sound: None,
            timeout_ms: -1,
        }
    }

    pub fn action(mut self, key: &str, label: &str) -> Self {
        self.actions.push((key.into(), label.into()));
        self
    }
}

/// [`Notifier::show`] on the engine's runtime, logging a failure.
pub fn spawn_show(toast: Toast, on_action: Option<OnAction>) {
    let shown = desktop().show(toast, on_action);
    crate::backend::runtime().spawn(async move {
        if let Err(e) = shown.await {
            tracing::warn!("notification failed: {e}");
        }
    });
}

/// A notice before the window exists (TASK-1202: OST waiting for the sound
/// service at start; TASK-1137: OST not starting at all): shown, and its id
/// waited for, at most `limit`: once the server has answered, the notice
/// stays when OST's process ends. None when it wasn't shown (no notification
/// server, no session bus).
pub fn show_now(toast: Toast, limit: std::time::Duration) -> Option<u32> {
    let shown = desktop().show(toast, None);
    match crate::backend::runtime().block_on(async { tokio::time::timeout(limit, shown).await }) {
        Ok(Ok(id)) => Some(id),
        Ok(Err(e)) => {
            tracing::warn!("notification failed: {e}");
            None
        }
        Err(_) => {
            tracing::warn!("notification failed: no answer in {} s", limit.as_secs());
            None
        }
    }
}

/// [`show_now`]'s notice taken away again (forgotten, then closed), waited
/// for at most a second.
pub fn withdraw_now(id: u32) {
    let n = desktop();
    {
        let mut shown = n.shown.lock().unwrap_or_else(|e| e.into_inner());
        shown.list.retain(|(i, _)| *i != id);
        n.pending.lock().unwrap_or_else(|e| e.into_inner()).take(id);
    }
    let _ = crate::backend::runtime().block_on(async {
        tokio::time::timeout(std::time::Duration::from_secs(1), n.close(vec![id])).await
    });
}

/// The note that a refused sign-in needs you (TASK-1188): its id once
/// shown, and whether it was withdrawn before that.
#[derive(Default)]
struct SignInNote {
    id: Option<u32>,
    withdrawn: bool,
}

static SIGN_IN_NOTE: Mutex<SignInNote> = Mutex::new(SignInNote {
    id: None,
    withdrawn: false,
});

/// What becomes of the sign-in note's id when the server gives it: kept
/// to be withdrawn later, or closed at once when it was withdrawn
/// meanwhile (true).
fn sign_in_note_shown(note: &mut SignInNote, id: u32) -> bool {
    if note.withdrawn {
        return true;
    }
    note.id = Some(id);
    false
}

/// The sign-in note withdrawn: its id to close, if it was shown.
fn sign_in_note_withdrawn(note: &mut SignInNote) -> Option<u32> {
    note.withdrawn = true;
    note.id.take()
}

/// A refused sign-in's note (TASK-1188): shown as [`spawn_show`], and
/// withdrawn by [`withdraw_sign_in_note`] once somebody has signed in.
pub fn show_sign_in_note(toast: Toast, on_action: Option<OnAction>) {
    let shown = desktop().show(toast, on_action);
    crate::backend::runtime().spawn(async move {
        match shown.await {
            Ok(id) => {
                let close = sign_in_note_shown(
                    &mut SIGN_IN_NOTE.lock().unwrap_or_else(|e| e.into_inner()),
                    id,
                );
                if close && desktop().forget(id) {
                    desktop().close(vec![id]).await;
                }
            }
            Err(e) => tracing::warn!("notification failed: {e}"),
        }
    });
}

/// Somebody signed in: the refused sign-in's note goes from the
/// notification centre (a later one is shown again only by another
/// refusal's restart).
pub fn withdraw_sign_in_note() {
    let id = sign_in_note_withdrawn(&mut SIGN_IN_NOTE.lock().unwrap_or_else(|e| e.into_inner()));
    if let Some(id) = id
        && let Some(n) = DESKTOP.get()
        && n.forget(id)
    {
        crate::backend::runtime().spawn(n.close(vec![id]));
    }
}

/// Another account, or a refused sign-in (Codex security review on #976):
/// the desktop's notifications of the account before, but a call's, go
/// from the notification centre, and their clicks and replies are
/// forgotten now: none acts in the next account's OST.
pub fn close_all_but_calls() {
    let ids = desktop().forget_all_but_calls();
    if ids.is_empty() {
        return;
    }
    crate::backend::runtime().spawn(desktop().close(ids));
}

/// OST quitting: every notification it still shows, a call's too, goes
/// from the notification centre, waited for at most a second (none is left
/// whose click or reply would find no OST, or start one).
pub fn close_all_at_quit() {
    let Some(n) = DESKTOP.get() else {
        return;
    };
    let ids = n.forget_all();
    if ids.is_empty() {
        return;
    }
    let _ = crate::backend::runtime().block_on(async {
        tokio::time::timeout(std::time::Duration::from_secs(1), n.close(ids)).await
    });
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn counter(hits: &Arc<Mutex<Vec<(u32, String)>>>, id: u32) -> OnAction {
        let hits = hits.clone();
        Box::new(move |key| hits.lock().unwrap().push((id, key)))
    }

    /// Each notification's click runs its own handler, once; closing a
    /// notification forgets it; other apps' notifications are ignored.
    #[test]
    fn signals_reach_the_notification_by_id() {
        let hits = Arc::new(Mutex::new(Vec::new()));
        let mut p = Pending::default();
        for id in [10, 11, 12] {
            p.insert(id, counter(&hits, id));
        }
        assert_eq!(p.len(), 3);

        let (f, key) = p.signal("ActionInvoked", 11, Some("join".into())).unwrap();
        f(key);
        assert_eq!(*hits.lock().unwrap(), vec![(11, "join".to_string())]);
        // GNOME closes the notification after the click: nothing to run.
        assert!(p.signal("NotificationClosed", 11, None).is_none());
        // A second click on the same notification finds nothing.
        assert!(
            p.signal("ActionInvoked", 11, Some("default".into()))
                .is_none()
        );

        // Dismissed: forgotten, its handler never runs.
        assert!(p.signal("NotificationClosed", 10, None).is_none());
        assert!(
            p.signal("ActionInvoked", 10, Some("default".into()))
                .is_none()
        );

        // Another app's notification.
        assert!(
            p.signal("ActionInvoked", 99, Some("default".into()))
                .is_none()
        );
        // Some other signal of the interface.
        assert!(p.signal("ActivationToken", 12, Some("x".into())).is_none());

        let (f, key) = p
            .signal("ActionInvoked", 12, Some("default".into()))
            .unwrap();
        f(key);
        assert_eq!(hits.lock().unwrap().len(), 2);
        assert_eq!(p.len(), 0);
    }

    /// A server that never reports closing can't grow the table without
    /// bound: past the cap, the oldest notifications are forgotten.
    #[test]
    fn pending_is_capped_oldest_first() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let mut p = Pending::default();
        for id in 0..(MAX_PENDING as u32 + 20) {
            let d = dropped.clone();
            p.insert(
                id,
                Box::new(move |_| {
                    d.fetch_add(1, Ordering::SeqCst);
                }),
            );
        }
        assert_eq!(p.len(), MAX_PENDING);
        assert!(p.take(0).is_none());
        assert!(p.take(19).is_none());
        assert!(p.take(20).is_some());
        assert!(p.take(MAX_PENDING as u32 + 19).is_some());
    }

    /// A refused sign-in's note: withdrawn once somebody signs in, also
    /// when that comes before the server gave its id (then it is closed as
    /// soon as the id comes); withdrawn twice, nothing more.
    #[test]
    fn the_sign_in_note_goes_once_somebody_signs_in_whenever_its_id_came() {
        let mut note = SignInNote::default();
        assert!(!sign_in_note_shown(&mut note, 7), "kept to withdraw");
        assert_eq!(sign_in_note_withdrawn(&mut note), Some(7));
        assert_eq!(sign_in_note_withdrawn(&mut note), None);
        let mut early = SignInNote::default();
        assert_eq!(sign_in_note_withdrawn(&mut early), None);
        assert!(sign_in_note_shown(&mut early, 9), "closed as it comes");
        assert_eq!(early.id, None);
    }
}

#[cfg(test)]
#[path = "notify_bus_more_tests.rs"]
mod more_tests;

#[cfg(test)]
#[path = "notify_bus_server_tests.rs"]
mod server_tests;
