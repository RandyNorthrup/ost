// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Presenting as Teams (TASK-0210; docs/spec/call-and-meeting-window.md
//! §9–10): presenter modes and Add background, Give control and Take
//! control, and what the Sharing control bar does (Share sound, Optimize,
//! Layout). The call window shows it from `call_presenting_json`:
//!
//! `{mode, background, optimize, control: {capable, deniedBySharer,
//! state, controller, request, controllable}}`, where `state` is "none",
//! "requested" (we asked), "controlling" (we control their screen) or
//! "controlled" (someone controls ours), and the people are MRIs.

use super::*;
use teams_cli::calling::meeting_media::ControlCommand;
use teams_cli::calling::presenter_mode::{Background, Mode, Published};

/// What the call window shows of presenting.
#[derive(Default)]
pub struct Presenting {
    /// Our presenter mode (chosen in the tray before sharing, or with
    /// the bar's Layout while sharing).
    pub mode: Mode,
    /// Add background's picture for Side-by-side and Reporter.
    pub background: Option<Background>,
    /// Optimize for video content.
    pub optimize: bool,
    /// What we shared (the remote control portal offers the same).
    pub kind: Option<teams_cli::calling::screencast::Source>,
    /// The mode published for this share.
    pub published: Mode,
    pub control: Control,
}

#[derive(Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Control {
    pub capable: bool,
    pub denied_by_sharer: bool,
    pub state: String,
    pub controller: String,
    pub request: String,
    /// The data source of the request shown (`request`): Allow grants
    /// control to it alone.
    #[serde(skip)]
    pub request_source: Option<u32>,
    pub controllable: Vec<String>,
    /// A 1:1 call's other side's data source (its data line's SSRC): the
    /// call's roster names no data sources there (TASK-0503).
    #[serde(skip)]
    pub peer_source: Option<u32>,
    /// A 1:1 call on Teams' mixer (after a hold): the other side's roster
    /// entry there, with its mixer data sources (the window keeps no
    /// roster for a 1:1 call), TASK-0504.
    #[serde(skip)]
    pub peer_roster: Vec<teams_cli::calling::roster::Participant>,
}

/// The injector's input channel, numbered so a session that failed to
/// start clears only its own slot.
type InjectorSlot = Option<(u64, tokio::sync::mpsc::UnboundedSender<Vec<u8>>)>;

/// The remote control portal's session while someone controls our screen:
/// the controller's events, in order.
fn injector() -> &'static std::sync::Mutex<InjectorSlot> {
    static I: std::sync::Mutex<InjectorSlot> = std::sync::Mutex::new(None);
    &I
}

/// Someone controls our screen now (the control plane's "changed" with
/// them in control): only then is input played. Cleared at once on take
/// back, when they release it and when sharing stops.
static CONTROL_GRANTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Note whether control of our screen is granted; when it isn't, the
/// injector stops, letting go of any key or button the controller held.
pub(super) fn set_control_granted(granted: bool) {
    CONTROL_GRANTED.store(granted, std::sync::atomic::Ordering::SeqCst);
    if !granted {
        stop_injector();
    }
}

/// Start the injector (the portal asks the person once) unless running.
fn start_injector(kind: teams_cli::calling::screencast::Source) {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut slot = injector().lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_some() {
        return;
    }
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
    *slot = Some((id, tx));
    runtime().spawn(async move {
        let mut inj = match teams_cli::calling::remote_input::Injector::start(kind).await {
            Ok(i) => i,
            Err(e) => {
                tracing::warn!("remote control: {}", short_error(&e));
                let mut slot = injector().lock().unwrap_or_else(|e| e.into_inner());
                if slot.as_ref().is_some_and(|(i, _)| *i == id) {
                    *slot = None;
                    drop(slot);
                    // The desktop refused (the portal was denied or
                    // closed): the controller can't move anything, so end
                    // their control rather than leave them "in control".
                    CONTROL_GRANTED.store(false, std::sync::atomic::Ordering::SeqCst);
                    command(ControlCommand::Terminate);
                }
                return;
            }
        };
        // What came while the desktop asked isn't played late.
        let mut stale = 0usize;
        while rx.try_recv().is_ok() {
            stale += 1;
        }
        if stale > 0 {
            tracing::info!(
                stale,
                "remote control: input before the desktop allowed it dropped"
            );
        }
        while let Some(bytes) = rx.recv().await {
            if let Err(e) = inj.inject(&bytes).await {
                tracing::debug!("remote control input: {}", short_error(&e));
            }
        }
        inj.stop().await;
        tracing::info!("remote control session ended");
    });
}

/// End the injector's session: its channel closes, and the session lets
/// go of anything held before it ends (`Injector::stop`).
pub(super) fn stop_injector() {
    *injector().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The controller's event for the injector: played only while control of
/// our screen is granted (dropped before the injector is ready, and after
/// take back or release).
pub fn control_input(bytes: Vec<u8>) {
    if !CONTROL_GRANTED.load(std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    if let Some((_, tx)) = injector()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        let _ = tx.send(bytes);
    }
}

/// The keys we hold down on the presenter's screen (virtual-key codes),
/// let go of when the picture loses the focus.
fn held_keys<T>(f: impl FnOnce(&mut Vec<u8>) -> T) -> T {
    static HELD: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());
    f(&mut HELD.lock().unwrap_or_else(|e| e.into_inner()))
}

/// What to let go of on blur: Teams' four (Ctrl, Shift, Alt, Win), then
/// anything else still held.
fn release_on_blur(held: &[u8]) -> Vec<u8> {
    const TEAMS_SYNC: [u8; 4] = [0x11, 0x10, 0x12, 0x5b];
    let mut out = TEAMS_SYNC.to_vec();
    out.extend(held.iter().copied().filter(|k| !TEAMS_SYNC.contains(k)));
    out
}

/// The screen being shared, as the call window's Screen reports it:
/// logical width, full and work-area heights, and its device pixel ratio
/// (Teams' annotationWindowSize and Annotate's shared screen size).
#[derive(Debug, Clone, Copy, Default)]
pub struct ShareScreen {
    pub width: f64,
    pub full_height: f64,
    pub work_height: f64,
    pub dpr: f64,
}

static SHARE_SCREEN: std::sync::Mutex<ShareScreen> = std::sync::Mutex::new(ShareScreen {
    width: 0.0,
    full_height: 0.0,
    work_height: 0.0,
    dpr: 1.0,
});

pub fn share_screen() -> ShareScreen {
    *SHARE_SCREEN.lock().unwrap_or_else(|e| e.into_inner())
}

/// How long a control command waits for its call to be in place.
const COMMAND_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// Until when a command made at `queued` may wait for its call. The
/// join's first commands (a share already on: watch it) come before the
/// call is in its slot, so they wait up to [`COMMAND_WAIT`] from when they
/// were made, not from when the queue reaches them: commands queued while
/// there is no call all expire together instead of 10 s each (review
/// M-5). Our own mouse and keyboard events never wait: with no call they
/// are dropped at once rather than reach a later call.
fn command_deadline(c: &ControlCommand, queued: tokio::time::Instant) -> tokio::time::Instant {
    match c {
        ControlCommand::Input(_) => queued,
        _ => queued + COMMAND_WAIT,
    }
}

/// Deliver queued commands in order through `send`, which gives a command
/// back while there is no call; a command waits for its call until its
/// deadline and is then dropped. Returns when the queue closes.
async fn run_commands<F, Fut>(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<(tokio::time::Instant, ControlCommand)>,
    mut send: F,
) where
    F: FnMut(ControlCommand) -> Fut,
    Fut: std::future::Future<Output = Result<(), ControlCommand>>,
{
    while let Some((queued, c)) = rx.recv().await {
        let deadline = command_deadline(&c, queued);
        let mut c = c;
        loop {
            match send(c).await {
                Ok(()) => break,
                Err(back) if tokio::time::Instant::now() < deadline => {
                    c = back;
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                }
                Err(_) => {
                    // (Not the command: input may be typed secrets.)
                    tracing::debug!("screen control: no call for a command");
                    break;
                }
            }
        }
    }
}

/// Tell the call's data channel (a meeting's media control plane or a 1:1
/// call's channel), in order (keys and clicks
/// must reach the presenter as they were made).
fn command(c: ControlCommand) {
    type Queued = (tokio::time::Instant, ControlCommand);
    static QUEUE: std::sync::OnceLock<tokio::sync::mpsc::UnboundedSender<Queued>> =
        std::sync::OnceLock::new();
    let tx = QUEUE.get_or_init(|| {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Queued>();
        runtime().spawn(run_commands(rx, |cmd| async move {
            let slot = call_slot().lock().await;
            // A call we placed or joined, or one we answered (1:1 calls run
            // control on their own data channel, TASK-0503).
            match (slot.outgoing.as_ref(), slot.active.as_ref()) {
                (Some(call), _) => {
                    call.screen_control(cmd);
                    Ok(())
                }
                (None, Some(call)) => {
                    call.screen_control(cmd);
                    Ok(())
                }
                (None, None) => Err(cmd),
            }
        }));
        tx
    });
    let _ = tx.send((tokio::time::Instant::now(), c));
}

/// Publish (or take back) our presenter mode for this share.
fn publish(mode: Mode, background: Option<Background>) {
    ost_vfx::set_presenter_mask(mode.cuts_background());
    runtime().spawn(async move {
        let layout = (mode != Mode::ContentOnly).then(|| {
            serde_json::to_value(Published::initial(mode, background)).unwrap_or_default()
        });
        match outgoing_op(|call| call.weather_person_op(layout)).await {
            Some(Err(e)) => tracing::warn!("presenter mode: {}", short_error(&e)),
            Some(Ok(())) => tracing::info!(?mode, "presenter mode published"),
            None => {}
        }
    });
}

/// Whose data sources (in a meeting, from the roster; in a 1:1 call, the
/// other side's own, `peer`: their data source and MRI, as a 1:1 call's
/// roster names no data sources) give / take control talks to.
struct Sources<'a> {
    roster: &'a [teams_cli::calling::roster::Participant],
    peer: Option<(u32, String)>,
}

impl Sources<'_> {
    /// The MRIs whose data sources are in `sources`.
    fn mris(&self, sources: &[u32]) -> Vec<String> {
        let mut out: Vec<String> = self
            .roster
            .iter()
            .filter(|p| {
                p.data_sources
                    .iter()
                    .chain(p.share_data_source.iter())
                    .any(|d| sources.contains(&(*d as u32)))
            })
            .map(|p| p.id.clone())
            .collect();
        if let Some((source, mri)) = &self.peer
            && sources.contains(source)
            && !out.contains(mri)
        {
            out.push(mri.clone());
        }
        out
    }

    /// A participant's data source.
    fn source_of(&self, mri: &str) -> Option<u32> {
        self.roster
            .iter()
            .find(|p| p.id.eq_ignore_ascii_case(mri))
            .and_then(|p| {
                p.share_data_source
                    .or_else(|| p.data_sources.first().copied())
            })
            .map(|s| s as u32)
            .or_else(|| {
                self.peer
                    .as_ref()
                    .filter(|(_, m)| m.eq_ignore_ascii_case(mri))
                    .map(|(s, _)| *s)
            })
    }
}

/// A 1:1 call's other side as give / take control names them: their data
/// source (from the call's data line) and MRI (the call's peer id, an
/// MRI or a bare object id).
fn one_to_one_peer(meeting: bool, source: Option<u32>, peer_id: &str) -> Option<(u32, String)> {
    let source = source.filter(|_| !meeting)?;
    let id = peer_id.trim();
    if id.is_empty() {
        return None;
    }
    let mri = if id.contains(':') {
        id.to_ascii_lowercase()
    } else {
        format!("8:orgid:{}", id.to_ascii_lowercase())
    };
    Some((source, mri))
}

impl calling::qobject::CallBackend {
    fn show_presenting(self: Pin<&mut Self>) {
        let p = &self.rust().presenting;
        let mode = match p.mode {
            Mode::ContentOnly => "ContentOnly",
            Mode::Weatherperson => "Weatherperson",
            Mode::SideBySide => "SideBySide",
            Mode::NewsAnchor => "NewsAnchor",
        };
        let json = serde_json::json!({
            "mode": mode,
            "background": p.background,
            "optimize": p.optimize,
            "control": p.control,
        })
        .to_string();
        if calling::call_presenting_json().to_string() != json {
            calling::set_call_presenting_json(QString::from(json.as_str()));
        }
    }

    /// The call window's screen (logical size, work-area height, DPR).
    pub fn set_share_screen(
        self: Pin<&mut Self>,
        width: f64,
        height: f64,
        work_height: f64,
        dpr: f64,
    ) {
        *SHARE_SCREEN.lock().unwrap_or_else(|e| e.into_inner()) = ShareScreen {
            width,
            full_height: height,
            work_height,
            dpr: if dpr > 0.0 { dpr } else { 1.0 },
        };
    }

    /// Tray Presenter mode, or the bar's Layout: Teams' setSharingLayoutMode.
    pub fn set_presenter_mode(mut self: Pin<&mut Self>, mode: &QString) {
        let mode = Mode::parse(&mode.to_string());
        self.as_mut().rust_mut().presenting.mode = mode;
        if calling::call_sharing() && self.rust().presenting.published != mode {
            self.as_mut().rust_mut().presenting.published = mode;
            let bg = self.rust().presenting.background.clone();
            publish(mode, bg);
            // Side-by-side and Reporter can't be controlled (Teams:
            // "Unavailable with this layout.").
        }
        self.show_presenting();
    }

    /// Add background: `{id, url, name}` (or empty for none).
    pub fn set_presenter_background(mut self: Pin<&mut Self>, json: &QString) {
        let bg: Option<Background> = serde_json::from_str(&json.to_string())
            .ok()
            .filter(|b: &Background| !b.id.is_empty());
        self.as_mut().rust_mut().presenting.background = bg.clone();
        let mode = self.rust().presenting.published;
        if calling::call_sharing() && mode.takes_background() {
            publish(mode, bg);
        }
        self.show_presenting();
    }

    /// Optimize for video content: the screen at a video's frame rate.
    pub fn set_share_optimize(mut self: Pin<&mut Self>, on: bool) {
        self.as_mut().rust_mut().presenting.optimize = on;
        teams_cli::calling::webrtc_video::set_screen_motion(on);
        self.show_presenting();
    }

    /// The call window saw sharing start or stop: tell the control plane,
    /// publish the chosen mode (Teams' startSharing with its layout), and
    /// take it all back when it stops.
    pub fn presenting_sharing_changed(mut self: Pin<&mut Self>) {
        let on = calling::call_sharing();
        if on {
            let mode = self.rust().presenting.mode;
            let mode = if calling::call_camera_on() {
                mode
            } else {
                Mode::ContentOnly
            };
            self.as_mut().rust_mut().presenting.published = mode;
            if mode != Mode::ContentOnly {
                publish(mode, self.rust().presenting.background.clone());
            }
            // A screen can be controlled. A window can't: the
            // desktop's remote control portal moves the pointer over the
            // whole screen, and nothing tells an app where the shared
            // window is, so the controller's clicks would land elsewhere.
            let whole_screen =
                self.rust().presenting.kind == Some(teams_cli::calling::screencast::Source::Screen);
            // What we share, with the screen's size (viewers size Annotate to it).
            runtime().spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                // Teams: the screen's logical size, its work area's height and
                // its full height (taskbar adjustment).
                let s = share_screen();
                let size = (whole_screen && s.width > 0.0).then_some((
                    s.width.round() as u32,
                    s.work_height.round() as u32,
                    s.full_height.round() as u32,
                ));
                let source = if whole_screen { 1 } else { 2 };
                if let Some(Err(e)) =
                    outgoing_request(|call| call.screen_sharer_attributes_request(source, size))
                        .await
                {
                    tracing::warn!("screen sharer attributes: {}", short_error(&e));
                }
            });
            runtime().spawn(async move {
                let enabled = whole_screen && teams_cli::calling::remote_input::available().await;
                tracing::info!(enabled, "sharing: give control");
                command(ControlCommand::Sharing { on: true, enabled });
            });
        } else {
            if self.rust().presenting.published != Mode::ContentOnly {
                publish(Mode::ContentOnly, None);
            }
            ost_vfx::set_presenter_mask(false);
            self.as_mut().rust_mut().presenting.published = Mode::ContentOnly;
            self.as_mut().rust_mut().presenting.mode = Mode::ContentOnly;
            command(ControlCommand::Sharing {
                on: false,
                enabled: false,
            });
            set_control_granted(false);
            teams_cli::calling::webrtc_video::set_screen_motion(false);
            self.as_mut().rust_mut().presenting.optimize = false;
            let mut rust = self.as_mut().rust_mut();
            let c = &mut rust.presenting.control;
            c.controllable.clear();
            c.request.clear();
            if c.state == "controlled" {
                c.state = "none".into();
                c.controller.clear();
            }
        }
        self.show_presenting();
    }

    /// The camera went off: the camera modes stop (Teams' "presenter video
    /// stopped": back to Content only).
    pub fn presenting_camera_changed(mut self: Pin<&mut Self>) {
        if !calling::call_camera_on() && self.rust().presenting.mode != Mode::ContentOnly {
            let mode = QString::from("ContentOnly");
            self.as_mut().set_presenter_mode(&mode);
        }
    }

    /// Give / take control from the call window: "request", "cancel",
    /// "release" (viewer); "accept", "deny" (`arg`: the MRI of the
    /// requester the alert showed), "give" (`arg`: their MRI), "takeBack"
    /// (sharer).
    pub fn screen_control(mut self: Pin<&mut Self>, action: &QString, arg: &QString) {
        let c = match action.to_string().as_str() {
            "request" => {
                self.as_mut().rust_mut().presenting.control.state = "requested".into();
                ControlCommand::Request
            }
            "cancel" => {
                self.as_mut().rust_mut().presenting.control.state = "none".into();
                ControlCommand::CancelRequest
            }
            "release" | "takeBack" => {
                // No more of their input, and nothing left held.
                set_control_granted(false);
                ControlCommand::Terminate
            }
            "accept" => {
                // Only the request the alert showed (`arg`: its MRI): if it
                // was withdrawn and another came in, that one is shown
                // again instead of being granted.
                let control = &self.rust().presenting.control;
                let Some(from) = control
                    .request_source
                    .filter(|_| control.request == arg.to_string())
                else {
                    tracing::info!("allow control: the request shown is no longer pending");
                    self.as_mut().show_control_request();
                    return;
                };
                if let Some(kind) = self.rust().presenting.kind {
                    start_injector(kind);
                }
                let control = &mut self.as_mut().rust_mut().presenting.control;
                control.request.clear();
                control.request_source = None;
                ControlCommand::Accept(from)
            }
            "deny" => {
                // As Allow: only the request the alert showed.
                if self.rust().presenting.control.request != arg.to_string() {
                    tracing::info!("deny control: the request shown is no longer pending");
                    self.as_mut().show_control_request();
                    return;
                }
                let control = &mut self.as_mut().rust_mut().presenting.control;
                control.request.clear();
                control.request_source = None;
                ControlCommand::Deny
            }
            "give" => {
                let roster = self.control_roster();
                let sources = Sources {
                    roster: &roster,
                    peer: one_to_one_peer(
                        calling::call_meeting(),
                        self.rust().presenting.control.peer_source,
                        &calling::call_peer_id().to_string(),
                    ),
                };
                let Some(to) = sources.source_of(&arg.to_string()) else {
                    tracing::warn!("give control: no data source for them");
                    return;
                };
                if let Some(kind) = self.rust().presenting.kind {
                    start_injector(kind);
                }
                ControlCommand::Give(to)
            }
            other => {
                tracing::warn!(other, "screen control: unknown action");
                return;
            }
        };
        command(c);
        self.show_presenting();
    }

    /// The viewer's mouse over the shared screen while in control: `kind`
    /// 0 move, 1 wheel, 2 button; `x`, `y` from 0 to 1 over the picture.
    pub fn control_mouse(
        self: Pin<&mut Self>,
        kind: i32,
        button: i32,
        down: bool,
        x: f64,
        y: f64,
        wheel: i32,
    ) {
        if self.rust().presenting.control.state != "controlling" {
            return;
        }
        let e = teams_cli::calling::screen_control::MouseEvent {
            kind: kind as u8,
            button: button as u8,
            down,
            x: (x.clamp(0.0, 1.0) * 65535.0).round() as u16,
            y: (y.clamp(0.0, 1.0) * 65535.0).round() as u16,
            wheel: wheel.clamp(-120, 120) as i8,
        };
        command(ControlCommand::Input(e.encode()));
    }

    /// The viewer's key while in control (Qt key and native scan code).
    pub fn control_key(self: Pin<&mut Self>, key: i32, scan_code: u32, up: bool, repeat: bool) {
        if self.rust().presenting.control.state != "controlling" {
            return;
        }
        let Some(code) = teams_cli::calling::screen_control::keys::vk_from_qt(key, scan_code)
        else {
            return;
        };
        held_keys(|held| {
            if up {
                held.retain(|k| *k != code);
            } else if !held.contains(&code) {
                held.push(code);
            }
        });
        let e = teams_cli::calling::screen_control::KeyEvent { code, up, repeat };
        command(ControlCommand::Input(e.encode()));
    }

    /// The picture lost the keyboard focus while in control: let go of
    /// what we hold on the presenter's screen, as Teams' capturer does on
    /// blur (Ctrl, Shift, Alt and Win up), and of any other key still down.
    pub fn control_release_keys(self: Pin<&mut Self>) {
        let held = held_keys(std::mem::take);
        if self.rust().presenting.control.state != "controlling" {
            return;
        }
        for code in release_on_blur(&held) {
            let e = teams_cli::calling::screen_control::KeyEvent {
                code,
                up: true,
                repeat: false,
            };
            command(ControlCommand::Input(e.encode()));
        }
    }

    /// Where a receiver draws a presenter's mode: Teams' compositor
    /// arithmetic for the published `layout` on a `w` x `h` stage.
    pub fn presenter_layout(
        &self,
        layout: &QString,
        w: f64,
        h: f64,
        content_aspect: f64,
        presenter_aspect: f64,
    ) -> QString {
        let Ok(p) = serde_json::from_str::<Published>(&layout.to_string()) else {
            return QString::default();
        };
        let c = teams_cli::calling::presenter_mode::composite(
            &p,
            (w.max(1.0), h.max(1.0)),
            (content_aspect > 0.0).then_some(content_aspect),
            (presenter_aspect > 0.0).then_some(presenter_aspect),
        );
        QString::from(serde_json::to_string(&c).unwrap_or_default().as_str())
    }

    /// Whom give / take control can name: the call's roster, or a 1:1
    /// call's other side on Teams' mixer.
    fn control_roster(&self) -> Vec<teams_cli::calling::roster::Participant> {
        if self.rust().roster.is_empty() && !calling::call_meeting() {
            self.rust().presenting.control.peer_roster.clone()
        } else {
            self.rust().roster.clone()
        }
    }

    /// A give / take control event from the control plane
    /// (`ost/screenControl/`'s body).
    pub(super) fn screen_control_event(mut self: Pin<&mut Self>, body: serde_json::Value) {
        let roster = self.control_roster();
        let share_kind = self.rust().presenting.kind;
        let src = |v: &serde_json::Value| v.as_u64().map(|s| s as u32);
        // A 1:1 call's other side, named by its data line.
        if body.get("type").and_then(|t| t.as_str()) == Some("peer") {
            self.as_mut().rust_mut().presenting.control.peer_source = src(&body["source"]);
            return;
        }
        let peer = one_to_one_peer(
            calling::call_meeting(),
            self.rust().presenting.control.peer_source,
            &calling::call_peer_id().to_string(),
        );
        let sources = Sources {
            roster: &roster,
            peer,
        };
        let who = |s: Option<u32>| {
            s.map(|s| sources.mris(&[s]).into_iter().next().unwrap_or_default())
                .unwrap_or_default()
        };
        let kind = body
            .get("type")
            .and_then(|t| t.as_str())
            .unwrap_or_default()
            .to_string();
        let mut notice: Option<(String, String)> = None;
        {
            let mut rust = self.as_mut().rust_mut();
            let c = &mut rust.presenting.control;
            match kind.as_str() {
                "capable" => {
                    c.capable = body["capable"].as_bool().unwrap_or(false);
                    c.denied_by_sharer = body["deniedBySharer"].as_bool().unwrap_or(false);
                }
                "controllable" => {
                    let list: Vec<u32> = body["sources"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(src)
                        .collect();
                    c.controllable = sources.mris(&list);
                }
                "request" => {
                    c.request_source = src(&body["source"]);
                    c.request = who(c.request_source);
                    notice = Some(("request".into(), c.request.clone()));
                }
                "withdrawn" => {
                    let s = src(&body["source"]);
                    let w = who(s);
                    if c.request_source == s {
                        c.request.clear();
                        c.request_source = None;
                    }
                    notice = Some(("withdrawn".into(), w));
                }
                "changed" => {
                    let in_control = body["inControl"].as_bool().unwrap_or(false);
                    let reason = body["reason"].as_u64().unwrap_or(0) as u8;
                    let controller = who(src(&body["controller"]));
                    let was = c.state.clone();
                    if body["controller"].is_null() {
                        // Ours: we control the presenter's screen, or not
                        // (their side lets go of what we held).
                        held_keys(Vec::clear);
                        c.state = if in_control { "controlling" } else { "none" }.into();
                        let n = if in_control {
                            "given"
                        } else if reason
                            == teams_cli::calling::screen_control::reason::SHARER_TERMINATED
                        {
                            "takenBack"
                        } else {
                            "stopped"
                        };
                        // Our own Stop control already said so.
                        if was != "controlling" && !in_control {
                            notice = None;
                        } else {
                            notice = Some((n.into(), String::new()));
                        }
                    } else {
                        set_control_granted(in_control);
                        // Handing control from one viewer to another ends
                        // the first's grant (and its injector session)
                        // before the second's: start one for the new
                        // controller (a no-op while one runs).
                        if in_control && let Some(kind) = share_kind {
                            start_injector(kind);
                        }
                        c.state = if in_control { "controlled" } else { "none" }.into();
                        c.controller = if in_control {
                            controller.clone()
                        } else {
                            String::new()
                        };
                        notice = Some((
                            if in_control {
                                "hasControl"
                            } else {
                                "controlEnded"
                            }
                            .into(),
                            controller,
                        ));
                    }
                    tracing::info!(was, now = %c.state, reason, "screen control changed");
                }
                "failed" => {
                    let reason = body["reason"].as_u64().unwrap_or(0) as u8;
                    c.state = "none".into();
                    if reason != teams_cli::calling::screen_control::reason::VIEWER_CANCELLED {
                        notice = Some(("denied".into(), String::new()));
                    }
                }
                _ => {}
            }
        }
        self.as_mut().show_presenting();
        if let Some((kind, mri)) = notice {
            self.as_mut().control_notice(&kind, &mri);
        }
    }

    /// A control alert for QML, with the person's name.
    fn control_notice(mut self: Pin<&mut Self>, kind: &str, mri: &str) {
        let roster = self.control_roster();
        let peer = one_to_one_peer(
            calling::call_meeting(),
            self.rust().presenting.control.peer_source,
            &calling::call_peer_id().to_string(),
        );
        let name = roster
            .iter()
            .find(|p| p.id == mri)
            .map(|p| p.name.clone())
            .or_else(|| {
                // A 1:1 call's other side (no roster here).
                peer.as_ref()
                    .filter(|(_, m)| *m == mri)
                    .map(|_| calling::call_peer().to_string())
            })
            .unwrap_or_default();
        self.as_mut().screen_control_notice(
            QString::from(kind),
            QString::from(mri),
            QString::from(name.as_str()),
        );
    }

    /// The pending request's alert again (Allow was clicked on an older
    /// one).
    fn show_control_request(mut self: Pin<&mut Self>) {
        if self.rust().presenting.control.request_source.is_none() {
            return;
        }
        let mri = self.rust().presenting.control.request.clone();
        self.as_mut().control_notice("request", &mri);
    }

    /// The roster changed: who we watch (the presenter's data source),
    /// who left, and whose camera carries an implicit mask.
    pub(super) fn presenting_roster(
        self: Pin<&mut Self>,
        left: &[teams_cli::calling::roster::Participant],
        presenter: Option<&teams_cli::calling::roster::Participant>,
    ) {
        let gone: Vec<u32> = left
            .iter()
            .flat_map(|p| p.data_sources.iter().map(|d| *d as u32))
            .collect();
        if !gone.is_empty() {
            command(ControlCommand::Left(gone));
        }
        let viewing = presenter
            .and_then(|p| {
                p.share_data_source
                    .or_else(|| p.data_sources.first().copied())
            })
            .map(|s| s as u32);
        if self.rust().presenting_viewing != viewing {
            self.rust_mut().presenting_viewing = viewing;
            tracing::info!(?viewing, "screen control: watching");
            command(ControlCommand::Viewing(viewing));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    /// A 1:1 call's roster has no data sources: the other side is named by
    /// its data line's SSRC, and given control by it (TASK-0503).
    #[test]
    fn a_one_to_one_peer_is_named_by_its_data_line() {
        let peer = one_to_one_peer(false, Some(60926), "9EDCC62F-2f4b");
        assert_eq!(peer, Some((60926, "8:orgid:9edcc62f-2f4b".to_string())));
        assert_eq!(
            one_to_one_peer(false, Some(1), "8:orgid:ABC"),
            Some((1, "8:orgid:abc".to_string()))
        );
        assert_eq!(
            one_to_one_peer(true, Some(1), "8:orgid:abc"),
            None,
            "a meeting"
        );
        assert_eq!(one_to_one_peer(false, None, "8:orgid:abc"), None);
        let s = Sources { roster: &[], peer };
        assert_eq!(s.mris(&[60926]), vec!["8:orgid:9edcc62f-2f4b".to_string()]);
        assert!(s.mris(&[5]).is_empty());
        assert_eq!(s.source_of("8:orgid:9EDCC62F-2f4b"), Some(60926));
        assert_eq!(s.source_of("8:orgid:someone"), None);
    }

    /// Losing the focus lets go of Teams' four modifiers and of any key
    /// still held, once each.
    #[test]
    fn blur_releases_modifiers_and_held_keys() {
        assert_eq!(release_on_blur(&[]), vec![0x11, 0x10, 0x12, 0x5b]);
        assert_eq!(
            release_on_blur(&[0x10, b'A', 0x25]),
            vec![0x11, 0x10, 0x12, 0x5b, b'A', 0x25]
        );
    }

    /// With no call, queued commands expire together (10 s from when they
    /// were made, not 10 s each) and our input is dropped at once; a call
    /// that appears in time still gets the waiting command (review M-5).
    #[tokio::test(start_paused = true)]
    async fn queued_commands_without_a_call_expire_together() {
        use std::sync::{Arc, Mutex};
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let start = tokio::time::Instant::now();
        for _ in 0..5 {
            tx.send((start, ControlCommand::Viewing(Some(7)))).unwrap();
        }
        tx.send((start, ControlCommand::Input(vec![1, 2, 3])))
            .unwrap();
        drop(tx);
        let tries = Arc::new(Mutex::new(Vec::new()));
        let t = tries.clone();
        run_commands(rx, move |c| {
            t.lock().unwrap().push(c.clone());
            async move { Err(c) }
        })
        .await;
        let waited = tokio::time::Instant::now() - start;
        assert!(
            waited <= COMMAND_WAIT + std::time::Duration::from_millis(400),
            "{waited:?}"
        );
        // The input was tried once, then dropped.
        let inputs = tries
            .lock()
            .unwrap()
            .iter()
            .filter(|c| matches!(c, ControlCommand::Input(_)))
            .count();
        assert_eq!(inputs, 1);

        // A call appearing within the wait still gets the command.
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let start = tokio::time::Instant::now();
        tx.send((start, ControlCommand::Request)).unwrap();
        drop(tx);
        let sent = Arc::new(Mutex::new(Vec::new()));
        let s = sent.clone();
        run_commands(rx, move |c| {
            let ready = tokio::time::Instant::now() - start >= std::time::Duration::from_secs(2);
            let s = s.clone();
            async move {
                if ready {
                    s.lock().unwrap().push(c);
                    Ok(())
                } else {
                    Err(c)
                }
            }
        })
        .await;
        assert_eq!(*sent.lock().unwrap(), vec![ControlCommand::Request]);
    }

    /// Input is played only while control is granted; take back ends the
    /// injector's session (which lets go of held keys) and later input,
    /// from the network or a late controller, goes nowhere.
    #[test]
    fn no_input_after_take_back() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
        *injector().lock().unwrap() = Some((u64::MAX, tx));

        // The injector is up (accepted or given) but control isn't
        // granted yet: dropped.
        CONTROL_GRANTED.store(false, Ordering::SeqCst);
        control_input(vec![0, 65, 0]);
        assert!(rx.try_recv().is_err());

        // Granted: played.
        CONTROL_GRANTED.store(true, Ordering::SeqCst);
        control_input(vec![1, 0, 0]);
        assert_eq!(rx.try_recv().unwrap(), vec![1, 0, 0]);

        // Taken back (what "takeBack", "release" and a "changed" with the
        // controller out of control do): the session ends and later
        // input goes nowhere.
        set_control_granted(false);
        assert!(injector().lock().unwrap().is_none());
        control_input(vec![0, 65, 0]);
        assert_eq!(
            rx.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected)
        );
    }
}
