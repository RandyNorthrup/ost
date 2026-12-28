// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' OS-wide call keys (docs/spec/call-and-meeting-window.md §13,
//! TASK-0620). Teams desktop registers a few of its call shortcuts with the
//! system so they work while another application has the keyboard: go to
//! the sharing toolbar, accept or decline a call ringing in, and join a
//! meeting (or open its chat) from the "meeting started" notification. On
//! Linux the way to do that is the desktop portal's GlobalShortcuts
//! interface: [`listen`] registers OST as its app id, opens a session,
//! binds the keys with Teams' preferred triggers (the desktop may ask the
//! user once, and the user may change them) and reports each activation.
//! A desktop binds a key nobody assigned too (KDE, from then on, once its
//! dialog was closed): only a key with a trigger counts as bound, and
//! [`run`] keeps what is assigned ([`CallKeysStatus`]) for the shortcuts
//! list, whose Assign opens the desktop's own page for them (TASK-1100).
//! Where the portal is missing (or refuses) the keys stay what they always
//! were: application shortcuts, working while an OST window has the
//! keyboard. When the portal goes away while OST runs (the desktop session
//! restarts it), [`serve_on`] says so and binds the keys again once it's back.

use anyhow::{Context, Result};
use ashpd::desktop::Session;
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use ashpd::zbus;
use futures::StreamExt;
use futures::future::OptionFuture;
use std::collections::{BTreeMap, HashMap};
use tokio::sync::mpsc::UnboundedReceiver;

/// A call key Teams makes global: the id OST acts on, the portal's
/// description (shown in the desktop's shortcut settings) and its preferred
/// trigger in the XDG shortcuts notation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallKey {
    pub id: &'static str,
    pub description: &'static str,
    pub trigger: &'static str,
    /// The key as Qt writes it (the application shortcut it stands for).
    pub sequence: &'static str,
}

/// Teams' global call keys (its Windows key map: class `P` in 504800,
/// marked global): ToggleSharingToolbar, AcceptIncomingCallWithVideo,
/// AcceptIncomingCallWithAudio, RejectIncomingCall, JoinMeetingFromToast
/// and the toast's chat.
pub const CALL_KEYS: &[CallKey] = &[
    CallKey {
        id: "sharing-toolbar",
        description: "Go to the sharing toolbar",
        trigger: "CTRL+SHIFT+space",
        sequence: "Ctrl+Shift+Space",
    },
    CallKey {
        id: "accept-video",
        description: "Accept video call",
        trigger: "CTRL+SHIFT+a",
        sequence: "Ctrl+Shift+A",
    },
    CallKey {
        id: "accept-audio",
        description: "Accept audio call",
        trigger: "CTRL+SHIFT+s",
        sequence: "Ctrl+Shift+S",
    },
    CallKey {
        id: "decline",
        description: "Decline call",
        trigger: "CTRL+SHIFT+d",
        sequence: "Ctrl+Shift+D",
    },
    CallKey {
        id: "join-from-toast",
        description: "Join meeting from meeting started notification",
        trigger: "CTRL+SHIFT+j",
        sequence: "Ctrl+Shift+J",
    },
    CallKey {
        id: "chat-from-toast",
        description: "Open meeting chat from meeting started notification",
        trigger: "CTRL+SHIFT+r",
        sequence: "Ctrl+Shift+R",
    },
];

/// The app id the portal knows OST by (its .desktop file).
pub const APP_ID: &str = "io.github.RandyNorthrup.ost";

/// How long start-up waits for the portal's host registry to answer.
const REGISTER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// The desktop portal's bus name.
const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";

/// How long [`serve_on`] waits for a portal that went away to come back before
/// it asks for it anyway (a portal started on demand only comes back when
/// asked).
pub const PORTAL_BACK: std::time::Duration = std::time::Duration::from_secs(30);

/// How [`serve_on`] paces binding again: at least `first` after the portal
/// went away, doubling (up to `most`) each time a portal goes away again
/// within `most` of its bind, so a portal that keeps going away and coming
/// back can't make OST bind in a tight loop; a run that lasted `most` or
/// longer starts the pace again. And how long Assign waits for the desktop
/// to say its settings opened (`assign`).
#[derive(Debug, Clone, Copy)]
struct Pace {
    first: std::time::Duration,
    most: std::time::Duration,
    assign: std::time::Duration,
}

const REBIND_PACE: Pace = Pace {
    first: std::time::Duration::from_secs(1),
    most: std::time::Duration::from_secs(60),
    assign: std::time::Duration::from_secs(10),
};

/// What the portal said about the call keys.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Report {
    /// The desktop is asked to bind them (its GlobalShortcuts version): it
    /// may be showing the person its dialog.
    Asking { version: u32 },
    /// The keys as they are assigned now (id, the desktop's words for the
    /// key), once they're bound and each time the person changes them. One
    /// nobody assigned isn't in it.
    Assigned(Vec<(String, String)>),
    /// A key was pressed (its id).
    Activated(String),
    /// Assign: whether the desktop opened its settings.
    Configured(bool),
    /// The portal went away: nothing is bound until it's back.
    Lost,
}

/// The portal's list of shortcuts (`a(sa{sv})`), read as loosely as
/// desktops write it: GNOME's leaves `trigger_description` out for a key
/// nobody assigned, and ashpd's own types refuse the whole list then.
type ShortcutList = Vec<(String, HashMap<String, zbus::wire::OwnedVariant>)>;

/// The call keys somebody assigned, in [`CALL_KEYS`]' order, of the
/// portal's `list` (all of the session's shortcuts, each time).
fn assigned(list: &ShortcutList) -> Vec<(String, String)> {
    let trigger = |id: &str| {
        let (_, info) = list.iter().find(|(i, _)| i == id)?;
        let trigger = info.get("trigger_description")?.downcast_ref::<&str>();
        trigger.ok().map(str::trim).filter(|t| !t.is_empty())
    };
    CALL_KEYS
        .iter()
        .filter_map(|k| Some((k.id.to_string(), trigger(k.id)?.to_string())))
        .collect()
}

/// The call keys assigned after a ShortcutsChanged: the portal's spec has it
/// carry "some of the shortcuts", so a key it lists takes its trigger now
/// (none: not assigned any more) and one it doesn't list keeps the one it had
/// (TASK-1100).
fn changed(now: &[(String, String)], list: &ShortcutList) -> Vec<(String, String)> {
    let listed = assigned(list);
    CALL_KEYS
        .iter()
        .filter_map(|k| {
            if list.iter().any(|(i, _)| i == k.id) {
                listed.iter().find(|(i, _)| i == k.id).cloned()
            } else {
                now.iter().find(|(i, _)| i == k.id).cloned()
            }
        })
        .collect()
}

/// Where the call keys stand with the desktop, for the shortcuts list.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CallKeysStatus {
    /// "asking" (it hasn't answered: no portal yet, or the person hasn't
    /// answered its dialog), "bound" (it answered: `keys` is what's
    /// assigned), "refused" (it, or the person, said no) or "none" (it has
    /// no GlobalShortcuts portal).
    state: &'static str,
    /// The portal's GlobalShortcuts version: from 2 on it opens its
    /// settings for them (Assign).
    version: u32,
    /// The assigned keys: id to the desktop's words for the key.
    keys: BTreeMap<String, String>,
    /// Assign was pressed and the desktop didn't open its settings.
    assign_failed: bool,
    /// This is KDE Plasma, whose way to the keys by hand OST can name.
    kde: bool,
}

impl CallKeysStatus {
    /// Nothing answered yet, on `desktop` (XDG_CURRENT_DESKTOP).
    fn new(desktop: &str) -> Self {
        Self {
            state: "asking",
            version: 0,
            keys: BTreeMap::new(),
            assign_failed: false,
            kde: desktop.to_uppercase().contains("KDE"),
        }
    }

    /// The ids of the keys that work now, whatever has the keyboard.
    pub fn bound(&self) -> Vec<&str> {
        self.keys.keys().map(String::as_str).collect()
    }

    /// What `report` changes.
    fn heard(&mut self, report: &Report) {
        match report {
            Report::Asking { version } => {
                self.state = "asking";
                self.version = *version;
            }
            Report::Assigned(keys) => {
                self.state = "bound";
                self.keys = keys.iter().cloned().collect();
                self.assign_failed = false;
            }
            Report::Activated(_) => {}
            Report::Configured(opened) => self.assign_failed = !opened,
            Report::Lost => {
                self.state = "asking";
                self.keys.clear();
                self.assign_failed = false;
            }
        }
    }

    /// The binding ended: by a no to a portal that was asked (`version`
    /// known, state "asking"), or for want of a portal.
    fn ended(&mut self, refused: bool) {
        self.state = if refused { "refused" } else { "none" };
        self.keys.clear();
        self.assign_failed = false;
    }
}

/// The desktop, or the person at its dialog, refused the keys.
#[derive(Debug, thiserror::Error)]
#[error("BindShortcuts refused (response {0})")]
struct Refused(u32);

/// The portal went away before it answered (its dialog may have been open):
/// as a refusal, nothing asks again until the person presses Assign, so no
/// dialog comes up that nobody asked for (TASK-1100).
#[derive(Debug, thiserror::Error)]
#[error("the portal went away before it answered BindShortcuts")]
struct Unanswered;

/// Name OST to xdg-desktop-portal as [`APP_ID`] (the host app registry).
/// Unsandboxed (the .deb, the tarball) the portal otherwise guesses the app
/// from the process's systemd scope, and a desktop that keys permissions by
/// app (KDE's camera portal) finds none and cancels (TASK-0819).
///
/// The registry names a D-Bus connection once, and only before that
/// connection's first portal call; ashpd makes every request on one shared
/// connection. So this runs once per process: start-up starts it before any
/// portal use, and each portal path awaits it before its first request (the
/// camera, screen sharing, remote input, the call keys), so none can go
/// first. A refusal (already named, an older portal without the registry)
/// is logged and otherwise ignored; a Flatpak or Snap is named by its
/// sandbox, so there is nothing to do.
pub async fn register_host_app() {
    static NAMED: tokio::sync::OnceCell<()> = tokio::sync::OnceCell::const_new();
    NAMED
        .get_or_init(|| async {
            if ashpd::is_sandboxed() {
                return;
            }
            let Ok(id) = ashpd::AppID::try_from(APP_ID) else {
                return;
            };
            match tokio::time::timeout(REGISTER_TIMEOUT, ashpd::register_host_app(id)).await {
                Ok(Ok(())) => tracing::info!("named to the desktop portal as {APP_ID}"),
                Ok(Err(e)) => tracing::info!("the desktop portal's host registry: {e}"),
                Err(_) => tracing::info!("the desktop portal's host registry didn't answer"),
            }
        })
        .await;
}

/// Keep [`CALL_KEYS`] bound with the portal for as long as OST runs:
/// `show` gets where they stand each time that changes, `activated` a key's
/// id each time the desktop reports it pressed. When the portal goes away
/// (its bus name loses its owner, as when the desktop session restarts it),
/// none is bound until a portal is back; OST then names itself to it again
/// and binds the keys anew. With no GlobalShortcuts portal, or when the
/// desktop refuses (or the person cancels) the binding, the keys stay
/// application shortcuts.
///
/// Each message on `assign` is the person pressing Assign in the shortcuts
/// list: the desktop's own page for the keys opens (ConfigureShortcuts).
/// After a refusal it asks the desktop again first; nothing else does, so
/// no dialog comes up that nobody asked for.
pub async fn run(
    assign: UnboundedReceiver<()>,
    show: impl Fn(&CallKeysStatus) + Send + Sync,
    activated: impl Fn(String) + Send + Sync,
) {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    run_on(
        None,
        PORTAL_BACK,
        REBIND_PACE,
        CallKeysStatus::new(&desktop),
        assign,
        &show,
        &activated,
    )
    .await
}

/// [`run`] on `connection`, as [`serve_on`], from `status`; ends when
/// `assign`'s sender is gone and nothing is bound.
async fn run_on(
    connection: Option<zbus::Connection>,
    back: std::time::Duration,
    pace: Pace,
    status: CallKeysStatus,
    mut assign: UnboundedReceiver<()>,
    show: &(impl Fn(&CallKeysStatus) + Send + Sync),
    activated: &(impl Fn(String) + Send + Sync),
) {
    let status = std::sync::Mutex::new(status);
    let change = |f: &dyn Fn(&mut CallKeysStatus)| {
        let mut s = status.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut s);
        show(&s);
    };
    change(&|_| {});
    let mut asked_for = false;
    loop {
        let report = |r: Report| match r {
            Report::Activated(id) => activated(id),
            r => change(&|s| s.heard(&r)),
        };
        let served = serve_on(
            connection.clone(),
            back,
            pace,
            &mut assign,
            asked_for,
            &report,
        );
        if let Err(e) = served.await {
            tracing::info!("global call keys: {e:#}");
            change(&|s| s.ended(e.is::<Refused>() || e.is::<Unanswered>()));
        }
        // Only the person asks again.
        while assign.try_recv().is_ok() {}
        if assign.recv().await.is_none() {
            return;
        }
        asked_for = true;
    }
}

/// Bind the keys and `report` what the portal says, over its restarts,
/// until there's no portal, it refuses, or it goes away before it answered
/// (an error; a [`Refused`] or an [`Unanswered`] for the latter two: only a
/// portal that had bound the keys is asked again by itself): on `connection` (ashpd's shared session-bus connection when
/// None), waiting at most `back` for a portal that went away, binding again
/// at `pace`. `asked_for`: the person pressed Assign for it, so when nothing
/// is assigned still, the desktop's settings open.
async fn serve_on(
    connection: Option<zbus::Connection>,
    back: std::time::Duration,
    pace: Pace,
    assign: &mut UnboundedReceiver<()>,
    asked_for: bool,
    report: &(impl Fn(Report) + Send + Sync),
) -> Result<()> {
    let mut first = true;
    let mut gap = pace.first;
    loop {
        let began = std::time::Instant::now();
        let asked_for = asked_for && first;
        let connection = listen(
            connection.clone(),
            first,
            pace.assign,
            assign,
            asked_for,
            report,
        )
        .await?;
        report(Report::Lost);
        if began.elapsed() >= pace.most {
            gap = pace.first;
        }
        tokio::time::sleep(gap).await;
        gap = (gap * 2).min(pace.most);
        portal_back(&connection, back).await;
        first = false;
    }
}

/// Name OST to the portal on `connection`: the first time through
/// [`register_host_app`] (once per process, shared with the other portal
/// paths), again to a portal that came back after it went away (a new
/// portal knows no connection).
async fn name_to_portal(connection: Option<&zbus::Connection>, first: bool) {
    if first && connection.is_none() {
        return register_host_app().await;
    }
    if ashpd::is_sandboxed() {
        return;
    }
    let Ok(id) = ashpd::AppID::try_from(APP_ID) else {
        return;
    };
    let register = async {
        match connection {
            Some(c) => ashpd::register_host_app_with_connection(c.clone(), id).await,
            None => ashpd::register_host_app(id).await,
        }
    };
    match tokio::time::timeout(REGISTER_TIMEOUT, register).await {
        Ok(Ok(())) => tracing::info!("named to the desktop portal as {APP_ID} again"),
        Ok(Err(e)) => tracing::info!("the desktop portal's host registry: {e}"),
        Err(_) => tracing::info!("the desktop portal's host registry didn't answer"),
    }
}

/// Ask for [`CALL_KEYS`] in `session`, and wait for the answer (which the
/// person may be giving in the desktop's dialog): what's bound, or
/// [`Refused`]. (The call ashpd's `bind_shortcuts` makes, with the answer
/// read as a [`ShortcutList`].)
async fn bind(
    portal: &GlobalShortcuts,
    session: &Session<GlobalShortcuts>,
) -> Result<ShortcutList> {
    /// Each request's own token.
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let keys: Vec<NewShortcut> = CALL_KEYS
        .iter()
        .map(|k| NewShortcut::new(k.id, k.description).preferred_trigger(k.trigger))
        .collect();
    let connection = portal.connection();
    let token = format!(
        "ost_call_keys_{}",
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let me = connection.unique_name().context("no name on the bus")?;
    let me = me.trim_start_matches(':').replace('.', "_");
    let request = zbus::Proxy::new(
        connection,
        PORTAL_NAME,
        format!("/org/freedesktop/portal/desktop/request/{me}/{token}"),
        "org.freedesktop.portal.Request",
    )
    .await
    .context("BindShortcuts' request")?;
    // Listened for before the call, so no answer is missed.
    let mut answers = request
        .receive_signal("Response")
        .await
        .context("BindShortcuts' answer")?;
    let options = HashMap::from([("handle_token", zbus::wire::Variant::from(token.as_str()))]);
    portal
        .call_method("BindShortcuts", &(session, &keys, "", options))
        .await
        .context("BindShortcuts")?;
    let answer = answers.next().await.context("no answer to BindShortcuts")?;
    let body = answer.body();
    let (response, mut results): (u32, HashMap<String, zbus::wire::OwnedVariant>) =
        body.deserialize().context("BindShortcuts' answer")?;
    if response != 0 {
        return Err(Refused(response).into());
    }
    let list = results
        .remove("shortcuts")
        .context("BindShortcuts' answer lists no shortcuts")?;
    ShortcutList::try_from(list).context("BindShortcuts' shortcuts")
}

/// One portal's run: bind the keys, report the keys and the presses of
/// this session's until the portal goes away, then give back the connection
/// it ran on. Fails as [`serve_on`] does.
async fn listen(
    connection: Option<zbus::Connection>,
    first: bool,
    assign_wait: std::time::Duration,
    assign: &mut UnboundedReceiver<()>,
    asked_for: bool,
    report: &(impl Fn(Report) + Send + Sync),
) -> Result<zbus::Connection> {
    // OST named to the portal first (TASK-0819); an older portal without
    // the registry still knows it from its .desktop file.
    name_to_portal(connection.as_ref(), first).await;
    let portal = match connection {
        Some(c) => GlobalShortcuts::with_connection(c).await,
        None => GlobalShortcuts::new().await,
    }
    .context("No GlobalShortcuts portal")?;
    let connection = portal.connection().clone();
    let bus = zbus::fdo::DBusProxy::new(&connection)
        .await
        .context("the session bus")?;
    // The portal's going away: its name's owner changes (from the one that
    // binds the keys now).
    let mut owner_changes = bus
        .receive_name_owner_changed_with_args(&[(0, PORTAL_NAME)])
        .await
        .context("the portal's owner")?;
    // Activations are listened for before anything is bound (TASK-0620): a
    // key pressed while the bind is being answered, or between the answer
    // and the loop below, is kept by the stream and handled in the loop,
    // after `bound`. Subscribing after the bind lost it (at sign-in and
    // after the portal restarts).
    let mut stream = portal
        .receive_activated()
        .await
        .context("GlobalShortcuts Activated")?;
    // The keys the person assigns, changes or takes away from now on.
    let mut changes = portal
        .receive_signal("ShortcutsChanged")
        .await
        .context("GlobalShortcuts ShortcutsChanged")?;
    let asking = async {
        let session = portal
            .create_session(Default::default())
            .await
            .context("GlobalShortcuts session")?;
        report(Report::Asking {
            version: portal.version(),
        });
        let answer = bind(&portal, &session).await;
        if answer.is_err() {
            // Its session isn't used again (Assign asks in a new one).
            let _ = tokio::time::timeout(REGISTER_TIMEOUT, session.close()).await;
        }
        anyhow::Ok((session, answer?))
    };
    tokio::pin!(asking);
    // The person may take their time over the desktop's dialog, and the
    // portal may go away meanwhile: its answer never comes then, and the new
    // portal is asked only by Assign (its dialog would come up by itself).
    let (session, bound) = loop {
        tokio::select! {
            biased;
            c = owner_changes.next() => if portal_gone(c) {
                return Err(Unanswered.into());
            },
            answer = &mut asking => break answer?,
        }
    };
    let keys = assigned(&bound);
    for k in CALL_KEYS {
        let trigger = keys.iter().find(|(id, _)| id == k.id).map(|(_, t)| t);
        tracing::info!(id = k.id, trigger, "global call key");
    }
    let nothing_assigned = keys.is_empty();
    let mut keys_now = keys.clone();
    report(Report::Assigned(keys));
    // The desktop's own page for the keys, opening; at most one at a time.
    let open = || {
        Box::pin(tokio::time::timeout(
            assign_wait,
            portal.configure_shortcuts(&session, None, Default::default()),
        ))
    };
    let mut opening = (asked_for && nothing_assigned).then(open);
    // Assign, pressed while nothing could open.
    while assign.try_recv().is_ok() {}
    // The session lives as long as this loop; its activations are the only
    // ones this connection gets (the portal sends them to the session's
    // owner).
    loop {
        tokio::select! {
            a = stream.next() => match a {
                Some(a) => report(Report::Activated(a.shortcut_id().to_string())),
                None => break,
            },
            Some(change) = changes.next() => {
                match change.body().deserialize::<(zbus::wire::OwnedObjectPath, ShortcutList)>() {
                    Ok((_, list)) => {
                        keys_now = changed(&keys_now, &list);
                        tracing::info!(keys = ?keys_now, "global call keys changed");
                        report(Report::Assigned(keys_now.clone()));
                    }
                    Err(e) => tracing::warn!("ShortcutsChanged: {e}"),
                }
            },
            Some(()) = assign.recv() => {
                opening.get_or_insert_with(open);
            },
            Some(opened) = OptionFuture::from(opening.as_mut()) => {
                opening = None;
                let opened = match opened {
                    Ok(Ok(())) => true,
                    Ok(Err(e)) => {
                        tracing::info!("the desktop's page for the call keys: {e}");
                        false
                    }
                    Err(_) => {
                        tracing::info!("the desktop's page for the call keys: no answer");
                        false
                    }
                };
                report(Report::Configured(opened));
            },
            c = owner_changes.next() => if portal_gone(c) {
                break;
            },
        }
    }
    Ok(connection)
}

/// Whether `change`, of the portal's name on the bus, means OST has lost
/// the portal: it went away, or (None) the connection itself did. The
/// portal taking the name (a desktop that starts it when first asked, and
/// it came after the subscription) isn't: nothing went away, the session
/// bound stays.
fn portal_gone(change: Option<zbus::fdo::NameOwnerChanged>) -> bool {
    let Some(change) = change else { return true };
    let gone = change
        .args()
        .ok()
        .is_some_and(|a| went_away(a.old_owner().is_some(), a.new_owner().is_some()));
    if gone {
        tracing::info!(
            "the desktop portal went away: the global call keys are application shortcuts until it's back"
        );
    }
    gone
}

/// Whether a change of the portal's name owner means the portal went away:
/// only when it had an owner (gone, or replaced by another process, whose
/// sessions are new); a portal taking the free name hasn't gone anywhere.
fn went_away(had_owner: bool, _has_owner: bool) -> bool {
    had_owner
}

/// Wait (at most `back`) for the portal's name to have an owner again.
async fn portal_back(connection: &zbus::Connection, back: std::time::Duration) {
    let wait = async {
        let bus = zbus::fdo::DBusProxy::new(connection).await.ok()?;
        let mut changes = bus
            .receive_name_owner_changed_with_args(&[(0, PORTAL_NAME)])
            .await
            .ok()?;
        let name = zbus::names::BusName::try_from(PORTAL_NAME).ok()?;
        if bus.name_has_owner(name).await.unwrap_or(false) {
            return Some(());
        }
        while let Some(c) = changes.next().await {
            if c.args().ok().is_some_and(|a| a.new_owner().is_some()) {
                return Some(());
            }
        }
        None
    };
    let _ = tokio::time::timeout(back, wait).await;
}

#[cfg(test)]
#[path = "global_shortcuts_fixture_tests.rs"]
pub(crate) mod fixture_tests;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn listed(
        id: &str,
        trigger: Option<&str>,
    ) -> (String, HashMap<String, zbus::wire::OwnedVariant>) {
        let text = |t: &str| zbus::wire::Variant::from(t.to_string()).try_into().unwrap();
        let mut info = HashMap::from([("description".to_string(), text("d"))]);
        if let Some(t) = trigger {
            info.insert("trigger_description".to_string(), text(t));
        }
        (id.to_string(), info)
    }

    /// Only a key with a trigger is assigned (TASK-1100): not one with an
    /// empty or blank one (KDE), nor one listed without (GNOME), nor one
    /// that isn't listed or isn't OST's.
    #[test]
    fn only_a_key_with_a_trigger_is_assigned() {
        let list = vec![
            listed("mute", Some("F1")),
            listed("decline", Some("Meta+D")),
            listed("accept-audio", Some("")),
            listed("accept-video", Some(" ")),
            listed("chat-from-toast", None),
            listed("sharing-toolbar", Some("F9")),
        ];
        let want = [("sharing-toolbar", "F9"), ("decline", "Meta+D")];
        assert_eq!(
            assigned(&list),
            want.map(|(i, t)| (i.to_string(), t.to_string()))
        );
    }

    /// A ShortcutsChanged that lists some of the keys changes those alone: a
    /// key it gives a trigger is assigned, one it lists without is not any
    /// more, and one it doesn't list keeps its key (TASK-1100).
    #[test]
    fn a_change_of_some_keys_keeps_the_others() {
        let now = vec![
            ("decline".to_string(), "Meta+D".to_string()),
            ("sharing-toolbar".to_string(), "F9".to_string()),
        ];
        let list = vec![
            listed("accept-audio", Some("F1")),
            listed("sharing-toolbar", Some("")),
        ];
        let want = [("accept-audio", "F1"), ("decline", "Meta+D")]
            .map(|(i, t)| (i.to_string(), t.to_string()));
        assert_eq!(
            changed(&now, &list),
            want,
            "the keys it didn't list keep theirs"
        );
    }

    /// What the shortcuts list shows after each thing the portal says.
    #[test]
    fn the_status_follows_the_portal() {
        let mut s = CallKeysStatus::new("ubuntu:GNOME");
        assert!(!s.kde);
        assert_eq!((s.state, s.version), ("asking", 0));
        s.heard(&Report::Asking { version: 2 });
        assert_eq!((s.state, s.version), ("asking", 2));
        let decline = vec![("decline".to_string(), "F9".to_string())];
        s.heard(&Report::Assigned(decline.clone()));
        assert_eq!((s.state, s.bound()), ("bound", vec!["decline"]));
        // Assign failed, until it opens or a key is assigned.
        s.heard(&Report::Configured(false));
        assert!(s.assign_failed);
        s.heard(&Report::Activated("decline".into()));
        assert!(s.assign_failed);
        s.heard(&Report::Configured(true));
        assert!(!s.assign_failed);
        s.heard(&Report::Configured(false));
        s.heard(&Report::Assigned(decline));
        assert!(!s.assign_failed);
        // The portal went away, then a no, then no portal: none works.
        s.heard(&Report::Lost);
        assert_eq!((s.state, s.bound()), ("asking", vec![]));
        s.ended(true);
        assert_eq!(s.state, "refused");
        s.ended(false);
        assert_eq!(s.state, "none");
        assert!(CallKeysStatus::new("KDE").kde);
    }

    /// Only an owner that leaves (or is replaced) is the portal going away;
    /// the portal taking the name after OST subscribed is not.
    #[test]
    fn the_portal_went_away_only_when_it_had_the_name() {
        assert!(went_away(true, false), "gone");
        assert!(went_away(true, true), "replaced by another process");
        assert!(!went_away(false, true), "started after OST subscribed");
        assert!(!went_away(false, false));
    }

    /// Teams' keys, with unique ids and triggers in the XDG notation
    /// (upper-case modifiers joined by "+", then the key's keysym name).
    #[test]
    fn call_keys_are_teams_global_keys() {
        let seqs: Vec<&str> = CALL_KEYS.iter().map(|k| k.sequence).collect();
        assert_eq!(
            seqs,
            [
                "Ctrl+Shift+Space",
                "Ctrl+Shift+A",
                "Ctrl+Shift+S",
                "Ctrl+Shift+D",
                "Ctrl+Shift+J",
                "Ctrl+Shift+R"
            ]
        );
        let mut ids: Vec<&str> = CALL_KEYS.iter().map(|k| k.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CALL_KEYS.len());
        for k in CALL_KEYS {
            let (mods, key) = k.trigger.rsplit_once('+').unwrap();
            assert_eq!(mods, "CTRL+SHIFT");
            assert_eq!(key, key.to_lowercase());
            assert_eq!(key, k.sequence.rsplit('+').next().unwrap().to_lowercase());
        }
    }
}
