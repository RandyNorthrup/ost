// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Presenting content-sharing sessions as Teams (TASK-0214;
//! docs/spec/content-sharing.md): Microsoft Whiteboard, PowerPoint Live,
//! Excel Live and Annotate. The call window shows them from
//! `call_content_json`:
//!
//! `{mine: Session|null, others: [Session], starting: kind|"", error}`,
//! a Session being content_sharing::Session (`correlationId, presenter,
//! presenterName, content, state, sequence, mine`).

use super::*;
use teams_cli::calling::content_sharing as cs;

// Its decisions, apart from the QObject's invokables and the Qt-thread
// glue below, so they're measured and unit-tested.
#[path = "content_share_logic.rs"]
mod logic;
use logic::*;

/// What the call window shows of content sharing.
#[derive(Default)]
pub struct ContentShare {
    pub mine: Option<cs::Session>,
    /// Sessions others present, in the order they started.
    pub others: Vec<cs::Session>,
    /// The kind being started ("whiteboard", "ppt", "excel",
    /// "annotation"), until the session starts or fails.
    pub starting: String,
    pub error: String,
    /// The board our frame shows while we present Whiteboard or Annotate
    /// (the session's own address; Annotate's comes from the meeting).
    pub board: String,
    /// The tray's recent decks and workbooks: {ppt: [...], excel: [...]}.
    pub recent: serde_json::Value,
    /// Who took our presentation over (Teams' PptSharingStolen alert),
    /// until it's dismissed or we take it back.
    pub taken_by: String,
    /// The meeting (call id) it was saved with while that meeting is held
    /// for a waiting call ([`content_of`]).
    pub held_for: String,
    /// Stop presenting, so far: a start answered after one is stopped
    /// already (its session may have shown first, by its own event).
    pub stops: u64,
}

/// The content state of the meeting `call_id`, and whether it's shown: the
/// window's while that meeting is shown, or the one saved with it while
/// it's held for a waiting call. None once it's neither (it ended).
fn content_of<'a>(rust: &'a mut CallRust, call_id: &str) -> Option<(&'a mut ContentShare, bool)> {
    let CallRust {
        call_ids,
        content,
        held_content,
        ..
    } = rust;
    content_in(call_ids, content, held_content, call_id)
}

impl calling::qobject::CallBackend {
    pub(crate) fn show_content(self: Pin<&mut Self>) {
        let json = content_json(&self.rust().content);
        if calling::call_content_json().to_string() != json {
            calling::set_call_content_json(QString::from(json.as_str()));
        }
    }

    /// Start presenting `kind` ("whiteboard", "annotation"; `args` JSON
    /// for the others): Teams' startWhiteboardSharing / startAnnotation /
    /// startFileSharing. The board's address is found first (the
    /// meeting's own board, as Teams' getMeetingWhiteboard), then the
    /// session is added to the conversation.
    pub fn content_share_start(mut self: Pin<&mut Self>, kind: &QString, args: &QString) {
        let kind = kind.to_string();
        let args: serde_json::Value = serde_json::from_str(&args.to_string()).unwrap_or_default();
        if !self.rust().content.starting.is_empty() || self.rust().content.mine.is_some() {
            return;
        }
        self.as_mut().rust_mut().content.starting = kind.clone();
        self.as_mut().rust_mut().content.error.clear();
        let stops = self.rust().content.stops;
        self.as_mut().show_content();
        let title = calling::call_peer().to_string();
        let me_oid = teams_cli::identity::mri_id(&core_user_mri()).to_string();
        let qt = self.qt_thread();
        let generation = call_generation();
        // The meeting it's started in.
        let asked = self
            .rust()
            .call_ids
            .placed
            .as_ref()
            .map(|p| p.0.clone())
            .unwrap_or_default();
        runtime().spawn(async move {
            let r = start_content(&kind, &args, &title, &me_oid).await;
            let _ = qt.queue(move |mut this| {
                // The meeting it was started in, wherever it is: shown, held
                // for a waiting call taken meanwhile (its content saved with
                // it, still starting), or shown again; else it's gone. Not
                // in a meeting: the window's own, while the same call shows.
                let no_meeting = asked.is_empty() && call_generation() == generation;
                let mut rust = this.as_mut().rust_mut();
                let found = if no_meeting {
                    Some((&mut rust.content, true))
                } else {
                    content_of(&mut rust, &asked)
                };
                let Some((content, shown)) = found else {
                    tracing::info!("presenting {kind}: the meeting is gone");
                    return;
                };
                finish_start(content, &kind, stops, r);
                if shown {
                    this.as_mut().show_content();
                }
            });
        });
    }

    /// The session we present changed its state (Whiteboard reported its
    /// board, a slide moved): Teams' updateContentSharingSessionState.
    pub fn content_share_state(self: Pin<&mut Self>, state: &QString) {
        let state = state.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            // The session's links come with addModalitySuccess, which can
            // follow the page's first report: wait for them (Teams' 65 s).
            let mut slot = call_slot().lock().await;
            // The meeting the state is for: the update goes to it only.
            let Some(asked) = slot.outgoing.as_ref().map(|c| c.call_id().to_string()) else {
                return;
            };
            for _ in 0..130 {
                let ready = slot
                    .outgoing
                    .as_ref()
                    .and_then(|c| c.my_content())
                    .is_some_and(|m| m.links.update_state.is_some());
                let gone = slot
                    .outgoing
                    .as_ref()
                    .filter(|c| c.call_id() == asked)
                    .and_then(|c| c.my_content())
                    .is_none();
                if ready || gone {
                    break;
                }
                drop(slot);
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                slot = call_slot().lock().await;
            }
            // In the meeting's queue (states keep their order), sent without
            // the call slot, to that meeting wherever it is by its turn
            // (held for a waiting call taken meanwhile, too); our session as
            // it then stands is read off it.
            let Some(queue) = meeting_queue(&slot, &asked) else {
                return;
            };
            drop(slot);
            let Some(updated) = queued_op_on(&queue, outgoing_by_queue, |call| {
                call.update_content_state_op(&state)
                    .then_on_call(|call, ()| Ok(call.my_content().cloned()))
            })
            .await
            else {
                return;
            };
            let mine = match updated {
                Ok(mine) => mine,
                Err(e) => {
                    tracing::warn!("content state: {}", short_error(&e));
                    return;
                }
            };
            let _ = qt.queue(move |mut this| {
                // That meeting's content: shown, or saved with it.
                let mut rust = this.as_mut().rust_mut();
                let Some((content, shown)) = content_of(&mut rust, &asked) else {
                    return;
                };
                content.mine = mine;
                if shown {
                    this.as_mut().show_content();
                }
            });
        });
    }

    /// Stop presenting (Teams' Stop sharing / Stop presenting).
    pub fn content_share_stop(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().content.stops += 1;
        self.as_mut().rust_mut().content.mine = None;
        self.as_mut().rust_mut().content.board.clear();
        self.as_mut().show_content();
        // The window shows it stopped already: the stop goes to that
        // meeting even if it's held for a waiting call by its turn.
        let Some(asked) = self.rust().call_ids.placed.as_ref().map(|p| p.0.clone()) else {
            return;
        };
        runtime().spawn(async move {
            let Some(queue) = meeting_queue(&*call_slot().lock().await, &asked) else {
                return;
            };
            if let Some(Err(e)) = queued_op_on(&queue, outgoing_by_queue, |call| {
                call.stop_content_sharing_op()
            })
            .await
            {
                tracing::warn!("stopping the content share: {}", short_error(&e));
            }
        });
    }

    /// Take over a PowerPoint Live session someone else presents (Teams'
    /// Take control): once the service answers it is ours, and the stage
    /// switches PowerPoint to the presenter's role.
    pub fn content_take_control(self: Pin<&mut Self>, correlation: &QString) {
        let corr = correlation.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut asked = String::new();
            let r = outgoing_op(|call| {
                asked = call.call_id().to_string();
                call.take_content_control_op(&corr)
            })
            .await
            .unwrap_or_else(|| Err(anyhow::anyhow!("Not in a meeting")));
            let _ = qt.queue(move |mut this| {
                // The meeting that asked: shown, or held for a waiting call
                // taken meanwhile (its content saved with it).
                let mut rust = this.as_mut().rust_mut();
                let Some((c, shown)) = content_of(&mut rust, &asked) else {
                    tracing::info!("taking control: the meeting is gone");
                    return;
                };
                took_control(c, r, shown);
                if shown {
                    this.as_mut().show_content();
                }
            });
        });
    }

    /// PowerPoint Live's Layout ▸ Cameo (on) or Content only (off): Teams
    /// publishes the presenter's weatherPerson state with mode "Cameo" (the
    /// default presenter position, zOrder 2) so attendees switch their
    /// slide shows too; Content only takes it back.
    pub fn content_ppt_cameo(self: Pin<&mut Self>, on: bool) {
        runtime().spawn(async move {
            let s = teams_cli::calling::presenter_mode::config::WP_PRESENTER_SIZE;
            let layout = on.then(|| serde_json::json!({ "mode": "Cameo", "x": 1.0 - s, "y": 1.0 - s, "width": s, "height": s, "zOrder": 2 }));
            match outgoing_op(|call| call.weather_person_op(layout)).await {
                Some(Ok(())) => tracing::info!(on, "PowerPoint Live layout published"),
                Some(Err(e)) => tracing::warn!("PowerPoint Live layout: {}", short_error(&e)),
                None => {}
            }
        });
    }

    pub fn cameo_socket(&self) -> QString {
        QString::from(crate::cameo_feed::socket().as_str())
    }

    /// PowerPoint Live's pointer to everyone (LiveInking).
    pub fn content_send_inking(self: Pin<&mut Self>, event_data: &QString) {
        let data = event_data.to_string();
        runtime().spawn(async move {
            let sender = call_slot()
                .lock()
                .await
                .outgoing
                .as_ref()
                .and_then(|c| c.live_inking_sender());
            if let Some(s) = sender
                && let Err(e) = s.send(&data).await
            {
                tracing::debug!("LiveInking: {}", short_error(&e));
            }
        });
    }

    pub fn current_call_id(&self) -> QString {
        let (id, _) = self.rust().call_ids.placed_id_thread();
        QString::from(id.as_str())
    }

    pub fn content_stage_frame_allowed(&self, kind: &QString, url: &QString) -> bool {
        api::app_host::stage_frame_allowed(&kind.to_string(), &url.to_string())
    }

    pub fn presenter_background_url(&self, url: &QString) -> QString {
        QString::from(
            teams_cli::calling::roster::presenter_background_url(&url.to_string())
                .unwrap_or_default()
                .as_str(),
        )
    }

    /// A shared board's frame address (Teams' whiteboard renderer): the
    /// session's address with Teams' parameters.
    pub fn content_board_frame_url(
        &self,
        session_url: &QString,
        initiator: bool,
        extra: &QString,
    ) -> QString {
        let (call_id, thread) = self.rust().call_ids.placed_id_thread();
        let pairs = extra_pairs(&extra.to_string());
        let pairs: Vec<(&str, String)> =
            pairs.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        let meeting_id = cs::meeting_id(&thread);
        let user = teams_cli::identity::mri_id(&core_user_mri()).to_string();
        let url = api::app_host::shared_board_frame_url(
            &session_url.to_string(),
            &uuid::Uuid::new_v4().to_string(),
            initiator,
            &meeting_id,
            &call_id,
            &user,
            &core_tenant_id().to_string(),
            &pairs,
        );
        QString::from(url.unwrap_or_default().as_str())
    }

    /// Keep the board Whiteboard reported (`changeWhiteboardUrl`) for the
    /// meeting, as Teams does: v2/whiteboard for Whiteboard, annotation for
    /// Annotate.
    pub fn content_save_board(self: Pin<&mut Self>, kind: &QString, url: &QString) {
        let (kind, url) = (kind.to_string(), url.to_string());
        let me_oid = teams_cli::identity::mri_id(&core_user_mri()).to_string();
        runtime().spawn(async move {
            let (thread, organizer) = {
                let slot = call_slot().lock().await;
                let Some(c) = slot.outgoing.as_ref() else {
                    return;
                };
                (
                    c.thread().to_string(),
                    c.organizer_oid().unwrap_or(&me_oid).to_string(),
                )
            };
            let r = async {
                let client = TeamsClient::new().await?;
                if kind == "annotation" {
                    api::app_host::save_meeting_annotation_board(&client, &thread, &organizer, &url)
                        .await
                } else {
                    api::app_host::save_meeting_board(&client, &thread, "0", &organizer, &url).await
                }
            }
            .await;
            match r {
                Ok(()) => tracing::info!(%kind, "kept the meeting's board"),
                Err(e) => tracing::warn!("keeping the meeting's {kind} board: {}", short_error(&e)),
            }
        });
    }

    /// What PowerPoint Live's host (ppt_host.js) posts and says: the slide
    /// show form (Teams' populateFormData fields, in its order) and the
    /// Initialize message's file, for the session's deck (`session`), as
    /// the presenter or an attendee.
    pub fn content_ppt_config(
        &self,
        session: &QString,
        presenter_name: &QString,
        attendees: i32,
        dark: bool,
    ) -> QString {
        let cfg = ppt_config(
            &PptAsk {
                session: &session.to_string(),
                presenter_name: &presenter_name.to_string(),
                attendees,
                dark,
                placed: self.rust().call_ids.placed.clone().unwrap_or_default(),
                user: teams_cli::identity::mri_id(&core_user_mri()),
                tenant: &core_tenant_id().to_string(),
                ring: &api::ecs::ring(),
                now: &teams_cli::clock::now_ms().to_string(),
            },
            || uuid::Uuid::new_v4().to_string(),
        );
        QString::from(cfg.to_string().as_str())
    }

    pub fn ppt_host_script(&self) -> QString {
        QString::from(include_str!("ppt_host.js"))
    }

    pub fn ppt_cameo_stream_script(&self) -> QString {
        QString::from(include_str!("ppt_cameo_stream.js"))
    }

    /// Load the share tray's recent decks and workbooks (Office's MRU).
    pub fn content_recent_load(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            let ppt = api::live_share::recent_docs(&client, false)
                .await
                .unwrap_or_else(|e| {
                    tracing::warn!("recent decks: {}", api::client::log_error(&e, 200));
                    Vec::new()
                });
            let excel = api::live_share::recent_docs(&client, true)
                .await
                .unwrap_or_default();
            tracing::info!(
                decks = ppt.len(),
                workbooks = excel.len(),
                "share tray recent files"
            );
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().content.recent =
                    serde_json::json!({ "ppt": ppt, "excel": excel });
                this.as_mut().show_content();
            });
        });
    }

    /// The call ended: nothing is presented any more.
    pub(crate) fn content_reset(mut self: Pin<&mut Self>) {
        reset_keeping_recent(&mut self.as_mut().rust_mut().content);
        self.as_mut().show_content();
    }

    /// The roster changed: the sessions others present (Teams'
    /// handleIncomingContentSharingFromRoster). New ones are joined, to
    /// get their state updates; ended ones go.
    pub(crate) fn content_from_roster(mut self: Pin<&mut Self>) {
        // Your other devices' sessions too (Teams presenting on another
        // device): only the one this device presents is left out.
        let mine = self
            .rust()
            .content
            .mine
            .as_ref()
            .map(|m| m.correlation_id.clone())
            .unwrap_or_default();
        let me = core_user_mri().to_ascii_lowercase();
        let starting = !self.rust().content.starting.is_empty();
        let now = roster_sessions(&self.rust().roster, &mine, &me, starting);
        let before = std::mem::take(&mut self.as_mut().rust_mut().content.others);
        let (others, fresh, gone) = merge_roster_sessions(&before, now);
        self.as_mut().rust_mut().content.others = others;
        self.as_mut().show_content();
        if fresh.is_empty() && gone.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            // A meeting we joined, or one we were invited into and
            // answered (a Teams Rooms device).
            // Its queue: the joins go to that meeting even if it's held for
            // a waiting call by their turn (the window keeps the sessions
            // as seen, so they aren't asked again once it's back).
            let (answered, queue, meeting) = {
                let mut guard = call_slot().lock().await;
                let slot = &mut *guard;
                if let Some(call) = slot.outgoing.as_mut() {
                    for g in &gone {
                        call.forget_content(g);
                    }
                    (false, call.queue().clone(), call.call_id().to_string())
                } else if let Some(call) = slot.active.as_mut() {
                    for g in &gone {
                        call.forget_content(g);
                    }
                    (
                        true,
                        call.queue().clone(),
                        call.call_id().unwrap_or_default(),
                    )
                } else {
                    // Not answered yet (a room's invitation: the roster can
                    // come before the answer): seen again as new next time,
                    // so it's joined then.
                    let ids: Vec<String> = fresh.iter().map(|s| s.correlation_id.clone()).collect();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .rust_mut()
                            .content
                            .others
                            .retain(|o| !ids.contains(&o.correlation_id))
                    });
                    return;
                }
            };
            // Each join goes out without the call slot.
            for s in fresh {
                let joined = if answered {
                    queued_op_on(&queue, active_by_queue, |call| call.join_content_op(s)).await
                } else {
                    queued_op_on(&queue, outgoing_by_queue, |call| call.join_content_op(s)).await
                };
                let Some(joined) = joined else {
                    return;
                };
                match joined {
                    Ok(joined) => {
                        let meeting = meeting.clone();
                        let _ = qt.queue(move |mut this| {
                            // Its meeting's content: shown, or saved with it
                            // while it's held for a waiting call.
                            let mut rust = this.as_mut().rust_mut();
                            let Some((content, shown)) = content_of(&mut rust, &meeting) else {
                                return;
                            };
                            apply_joined(content, &joined);
                            if shown {
                                this.as_mut().show_content();
                            }
                        });
                    }
                    Err(e) => tracing::warn!("joining a content share: {}", short_error(&e)),
                }
            }
        });
    }
}

/// A call event about content sharing: our session started or failed, or
/// a state update or end for one we joined. True when it was one.
pub(crate) async fn content_event(
    json: &str,
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
) -> bool {
    // Someone's PowerPoint Live pointer (proxied LiveInking messages).
    if json.contains("\"LiveInking\"") && json.contains("conversation/receiveMessage") {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
            return false;
        };
        let inks = cs::live_inking(&v);
        if inks.is_empty() {
            return false;
        }
        let _ = qt.queue(move |mut this| {
            for (from, _, data) in inks {
                this.as_mut()
                    .content_inking(QString::from(from.as_str()), QString::from(data.as_str()));
            }
        });
        return true;
    }
    if !(json.contains("conversation/addModality") || json.contains("conversation/contentSharing"))
    {
        return false;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return false;
    };
    let mut slot = call_slot().lock().await;
    // An answered call (a room invited into a meeting): the updates and
    // ends of the sessions it joined.
    if slot.outgoing.is_none()
        && let Some(call) = slot.active.as_mut()
    {
        let Some((corr, state)) = call.content_event(&v) else {
            return false;
        };
        drop(slot);
        let _ = qt.queue(move |mut this| {
            apply_session_state(&mut this.as_mut().rust_mut().content, &corr, state, false);
            this.as_mut().show_content();
        });
        return true;
    }
    let Some(call) = slot.outgoing.as_mut() else {
        return false;
    };
    // Someone took control of a presentation (ours, or one we view).
    if let Some((corr, presenter, taken)) = call.content_presenter(&v) {
        let _ = qt.queue(move |mut this| {
            let name = roster_name(&this.rust().roster, &presenter);
            apply_presenter(
                &mut this.as_mut().rust_mut().content,
                &corr,
                &presenter,
                name,
                taken,
            );
            this.as_mut().show_content();
        });
    }
    if let Some(r) = call.content_started(&v) {
        drop(slot);
        let _ = qt.queue(move |mut this| {
            apply_started(&mut this.as_mut().rust_mut().content, r);
            this.as_mut().show_content();
        });
        return true;
    }
    if let Some((corr, state)) = call.content_event(&v) {
        drop(slot);
        let _ = qt.queue(move |mut this| {
            apply_session_state(&mut this.as_mut().rust_mut().content, &corr, state, true);
            this.as_mut().show_content();
        });
        return true;
    }
    false
}

/// The screen we share, for Annotate (its size in device pixels).
fn shared_screen() -> cs::SharedScreen {
    let s = presenting::share_screen();
    let (w, h) = teams_cli::calling::screencast::last_size()
        .unwrap_or(((s.width * s.dpr) as u32, (s.full_height * s.dpr) as u32));
    cs::SharedScreen {
        width: w,
        height: h,
        window: false,
    }
}

/// Find the content and add the session (in the background).
async fn start_content(
    kind: &str,
    args: &serde_json::Value,
    title: &str,
    me_oid: &str,
) -> anyhow::Result<(cs::Session, String)> {
    let client = TeamsClient::new().await?;
    let (thread, message, organizer, participant) = {
        let slot = call_slot().lock().await;
        let call = slot.outgoing.as_ref().context("Not in a meeting")?;
        anyhow::ensure!(call.can_share_content(), "This call can't share content");
        (
            call.thread().to_string(),
            call.message_id().to_string(),
            call.organizer_oid().unwrap_or(me_oid).to_string(),
            call.participant_id().to_string(),
        )
    };
    let now = teams_cli::clock::now_ms();
    // A file named in your OneDrive's root (the harness): its ids.
    let mut args = args.clone();
    if let Some(name) = root_item_name(&args) {
        let path = teams_cli::api::tabs::encode_uri_component(&name);
        let v: serde_json::Value = client
            .graph_get(&format!(
                "/me/drive/root:/{path}?$select=id,webUrl,webDavUrl,parentReference"
            ))
            .await?
            .json()
            .await?;
        apply_root_item(&mut args, &v);
    }
    let args = &args;
    let mut board = String::new();
    let (content, subject, state) = match kind {
        // Teams' WhiteboardProvider: the meeting's own board (fluidboard),
        // with who started it and when.
        "whiteboard" => {
            let meeting =
                api::app_host::meeting_board(&client, &thread, "0", &organizer, title).await?;
            let url = whiteboard_url(&meeting, me_oid, now);
            board = url.clone();
            (
                cs::whiteboard_content(&thread, &message, &url, &participant),
                String::new(),
                None,
            )
        }
        // Annotate: the meeting's annotation board (beta/meetings/annotation),
        // its address sent once Whiteboard reports it.
        "annotation" => {
            let url = api::app_host::meeting_annotation_board(&client, &thread, &organizer, title)
                .await?;
            let initiated = annotation_url(&url, me_oid, now);
            let screen = shared_screen();
            let (share_url, content_url) = cs::annotation_urls(
                &initiated,
                screen,
                "linux",
                &uuid::Uuid::new_v4().to_string(),
            );
            board = share_url.clone();
            (
                cs::annotation_content(&thread, &message, &share_url, &content_url),
                String::new(),
                None,
            )
        }
        // PowerPoint Live (Teams' startFileSharing1): redeem the deck, ask
        // PowerPoint's snap service for the presentation, then the session
        // with the deck as its content and its name as the subject.
        "ppt" => {
            let url = args
                .get("url")
                .and_then(|u| u.as_str())
                .unwrap_or_default()
                .to_string();
            let url = if url.is_empty() {
                let (d, i) = (
                    args.get("driveId")
                        .and_then(|x| x.as_str())
                        .unwrap_or_default(),
                    args.get("itemId")
                        .and_then(|x| x.as_str())
                        .unwrap_or_default(),
                );
                let v: serde_json::Value = client
                    .graph_get(&format!("/drives/{d}/items/{i}?$select=webUrl,webDavUrl"))
                    .await?
                    .json()
                    .await?;
                v.get("webDavUrl")
                    .or_else(|| v.get("webUrl"))
                    .and_then(|u| u.as_str())
                    .unwrap_or_default()
                    .to_string()
            } else {
                url
            };
            let item = api::live_share::redeem(&url).await?;
            let correlation = uuid::Uuid::new_v4().to_string();
            let mut file = api::live_share::ppt_file(&item, &correlation, now as u64)?;
            let call_id = call_slot()
                .lock()
                .await
                .outgoing
                .as_ref()
                .map(|c| c.call_id().to_string())
                .unwrap_or_default();
            file.snap_url = api::live_share::snap_url(&file, &call_id).await?;
            let name = file.name.clone();
            (cs::ppt_content(&file), name, None)
        }
        // Excel Live (calling-app NP): the meeting's people get edit
        // access, Excel's meeting stage page hosts the workbook.
        "excel" => {
            let (d, i) = (
                args.get("driveId")
                    .and_then(|x| x.as_str())
                    .unwrap_or_default(),
                args.get("itemId")
                    .and_then(|x| x.as_str())
                    .unwrap_or_default(),
            );
            let people: Vec<String> = args
                .get("people")
                .and_then(|p| p.as_array())
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(str::to_string))
                .collect();
            let call_id = call_slot()
                .lock()
                .await
                .outgoing
                .as_ref()
                .map(|c| c.call_id().to_string())
                .unwrap_or_default();
            let x = api::live_share::excel_share(&client, d, i, &people, &call_id).await?;
            let s = |k: &str| {
                x.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            let content = cs::excel_content(
                &thread,
                &message,
                &s("url"),
                "Excel",
                &s("fileId"),
                &s("substrateId"),
            );
            let permitted = excel_permitted(me_oid, &people);
            let state = cs::excel_state(&permitted, &s("fileId"));
            (content, String::new(), Some(state))
        }
        "content" => {
            // A prepared content DTO (PowerPoint Live, Excel Live: the call
            // window builds them from the file).
            let c = args.get("content").cloned().context("No content")?;
            let subject = args
                .get("subject")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string();
            let state = args
                .get("state")
                .and_then(|s| s.as_str())
                .map(str::to_string);
            (c, subject, state)
        }
        other => anyhow::bail!("Can't present {other}"),
    };
    // In the call's queue, sent without the call slot; the session is read
    // off the meeting the reply was applied to (held for a waiting call by
    // then, it may be).
    let s = outgoing_op(|call| {
        call.start_content_sharing_op(content, &subject, state.as_deref())
            .then_on_call(|call, correlation| {
                call.my_content()
                    .filter(|m| m.correlation_id == correlation)
                    .cloned()
                    .context("The session didn't start")
            })
    })
    .await
    .context("Not in a meeting")??;
    Ok((s, board))
}
