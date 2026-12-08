//! The QML-facing invokables of the desktop backend's QObject (the cxx-qt
//! `impl qobject::Backend` block), moved here unchanged from backend.rs.
//! They run on the Qt thread against the signed-in account, so unit tests
//! can't run them; docs/testing/coverage.md leaves this file out of the
//! coverage figure. Helpers they call stay in backend.rs, where they're
//! tested.

use super::*;

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let _ = QT_THREAD.set(self.qt_thread());
        let _ = GUI_THREAD.set(std::thread::current().id());
        if cfg!(feature = "test-harness") && std::env::var_os("OST_GUI_STALL_WATCH").is_some() {
            spawn_gui_stall_watch(self.qt_thread());
        }
        // Teams' regional formats for text the engine formats.
        api::regional::set_current(regional_in_effect().1.clone());
        // The machine's lock state feeds presence, as Teams' host does.
        // Teams reads "Turn off my camera and mic when my screen locks" when
        // it starts ("Restart Teams to apply this setting").
        LOCK_MEDIA_OFF.store(
            load_settings()
                .get("turnOffMediaOnDeviceLock")
                .and_then(|v| v.as_str())
                == Some("true"),
            std::sync::atomic::Ordering::SeqCst,
        );
        runtime().spawn(crate::lock_watch::run());
        // Teams' headset call controls (HID telephony): its buttons come
        // back here.
        teams_cli::calling::hid_telephony::start(|action| {
            CALL.queue(move |call| call.on_headset_action(action));
        });
        // A Bluetooth (HFP) headset: its answer and hang-up come through
        // PipeWire's audio gateway to OST's calls, its mute as its
        // microphone gain going to zero and back (TASK-0223).
        crate::hfp_calls::start(|action| {
            CALL.queue(move |call| call.on_headset_action(action));
        });
        teams_cli::calling::hfp::start(Box::new(|mic, muted| {
            let ctx = teams_cli::calling::hfp::context();
            if ctx.mic.as_deref() != Some(mic.as_str()) {
                return;
            }
            if let Err(why) = ctx.gate() {
                tracing::info!(%mic, muted, "hfp: headset mute ignored: {why}");
                return;
            }
            tracing::info!(%mic, muted, "hfp: headset mute");
            CALL.queue(move |call| {
                // Teams' mute from the device acts on a call only.
                let state = call.call_state().to_string();
                if matches!(
                    state.as_str(),
                    "calling" | "connecting" | "connected" | "lobby"
                ) {
                    call.on_headset_action(teams_cli::calling::hid_telephony::Action::SetMuted(
                        muted,
                    ));
                }
            });
        }));
        let frame = std::env::var_os("OST_SYSTEM_FRAME").is_some_and(|v| v != "0");
        self.as_mut().set_system_frame(frame);
        // Teams' default theme is "Follow operating system theme".
        let theme = load_settings()
            .get("theme")
            .and_then(|t| t.as_str())
            .filter(|t| ["system", "light", "dark", "classic", "highContrast"].contains(t))
            .unwrap_or("system")
            .to_string();
        SETTINGS_BACKEND.with(|s| s.set_theme_mode(QString::from(theme.as_str())));
        apply_audio_devices(&load_settings());
        crate::video_effects::apply(&load_settings());
        self.as_mut().publish_drafts();
        let stored = teams_cli::auth::has_credentials();
        self.as_mut().set_has_credentials(stored);
        self.as_mut().set_personal_account(
            teams_cli::config::Config::load()
                .ok()
                .and_then(|c| c.identity().map(|i| i.is_personal()))
                .unwrap_or(false),
        );
        self.as_mut().load_meeting_limits();
        // The browser sign-in's refresh token was refused as the app
        // started (the start's chat-list load renews expired tokens before
        // the window is made): first a silent sign-in in the web view with
        // the Microsoft session, as MSAL.js falls back to its hidden frame;
        // the sign-in page only if that needs the user (TASK-0492).
        if !stored
            && teams_cli::auth::browser_session().is_some()
            && teams_cli::auth::take_sign_in_refused()
        {
            tracing::info!("the refresh token was refused: renewing the sign-in silently");
            // (That load failed on the refused token.)
            OVERVIEW_PREFETCH
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take();
            self.as_mut().rust_mut().renewed_after_refusal = true;
            self.as_mut().set_has_credentials(true);
            self.as_mut().renew_sign_in();
            if !self.rust().renewing {
                self.as_mut().set_has_credentials(false);
                self.as_mut().begin_sign_in();
            }
            return;
        }
        // The first account signed out while others stayed signed in (as
        // Teams, its window closed): a plain start opens another
        // account's window instead of the sign-in.
        if !stored
            && teams_cli::config::profile().is_none()
            && std::env::args().len() <= 1
            && let Some(other) = teams_cli::config::accounts()
                .into_iter()
                .find(|a| !a.profile.is_empty() && !a.upn.is_empty())
        {
            tracing::info!("first account signed out: opening another account's window");
            launch_profile(&other.profile);
            // (once the event loop runs: this is before it starts)
            let _ = self.qt_thread().queue(|_| quit_application());
            return;
        }
        if stored && teams_cli::auth::browser_session().is_some() {
            // A browser sign-in's refresh token lasts 24 hours. While it
            // has more than an hour left, the tokens are renewed with it
            // over HTTPS (as MSAL.js in Teams on the web), without a web
            // view: Qt WebEngine and its helper processes aren't started
            // (TASK-0492). Near its end, renew it silently (work or
            // personal, see renew_sign_in), and meanwhile load with the
            // tokens stored: the chat list doesn't wait for the web view
            // (half a minute on a slow machine). Should they have ended,
            // the load is done again once the renewal is in.
            self.as_mut().renew_sign_in_if_due();
            self.refresh();
        } else if stored {
            self.refresh();
        } else {
            self.begin_sign_in();
        }
    }

    pub fn begin_sign_in(mut self: Pin<&mut Self>) {
        if *self.has_credentials() {
            return;
        }
        // As Teams: Microsoft's sign-in page (Teams on the web's sign-in, in
        // OST's web view), whose tokens can broker embedded apps' (TASK-0196).
        // An existing device-code session keeps refreshing with its own
        // client until the account signs in this way.
        let pending = teams_cli::auth::spa::BrowserSignIn::new(None, false);
        let url = pending.url.clone();
        self.as_mut().rust_mut().browser_sign_in = Some(pending);
        self.as_mut().set_status_text(QString::default());
        self.as_mut().set_sign_in_page(QString::from(url.as_str()));
    }

    /// A work sign-in is showing Microsoft's page (one a personal
    /// address may hand off from).
    pub(super) fn work_sign_in_pending(&self) -> bool {
        self.rust()
            .browser_sign_in
            .as_ref()
            .is_some_and(|p| !p.is_personal())
    }

    pub fn sign_in_address_refused(self: Pin<&mut Self>, address: &QString) {
        let address = address.to_string().trim().to_string();
        if address.is_empty() || !self.work_sign_in_pending() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let personal = teams_cli::auth::spa::is_personal_address(
                &teams_cli::auth::token_hosts::http_client(),
                &address,
            )
            .await;
            match personal {
                Ok(true) => {
                    let _ = qt.queue(move |mut this| {
                        // (only while that work sign-in is still the one shown)
                        if !this.work_sign_in_pending() {
                            return;
                        }
                        tracing::info!("browser sign-in: a personal account");
                        let pending =
                            teams_cli::auth::spa::BrowserSignIn::personal(Some(&address), false);
                        let next = pending.url.clone();
                        this.as_mut().rust_mut().browser_sign_in = Some(pending);
                        this.as_mut().set_sign_in_page(QString::from(next.as_str()));
                    });
                }
                Ok(false) => {}
                Err(e) => tracing::warn!("sign-in realm discovery: {}", short_error(&e)),
            }
        });
    }

    pub fn sign_in_return_address(&self, url: &QString) -> bool {
        teams_cli::auth::spa::BrowserSignIn::is_redirect(&url.to_string())
    }

    pub fn sign_in_navigated(mut self: Pin<&mut Self>, url: &QString, silent: bool) -> bool {
        let url = url.to_string();
        // A personal address on Microsoft's work sign-in page, handed on to
        // login.live.com: Teams' sign-in goes on with the personal account
        // (Teams on the web for personal use's sign-in) for that address,
        // not as a guest of a work tenant.
        if !silent
            && self.work_sign_in_pending()
            && let Some(hint) = teams_cli::auth::spa::personal_hand_off(&url)
        {
            tracing::info!("browser sign-in: a personal account");
            let pending = teams_cli::auth::spa::BrowserSignIn::personal(
                Some(hint.as_str()).filter(|h| !h.is_empty()),
                false,
            );
            let next = pending.url.clone();
            self.as_mut().rust_mut().browser_sign_in = Some(pending);
            // (not from inside this navigation request: see below)
            let qt = self.qt_thread();
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_sign_in_page(QString::from(next.as_str()));
            });
            return true;
        }
        if !teams_cli::auth::spa::BrowserSignIn::is_redirect(&url) {
            return false;
        }
        let pending = if silent {
            self.as_mut().rust_mut().renew_sign_in_pending.take()
        } else {
            self.as_mut().rust_mut().browser_sign_in.take()
        };
        let Some(pending) = pending else {
            return true;
        };
        // Close the sign-in views after this navigation has been refused:
        // changing a WebEngineView's url from inside its navigation request
        // crashes Chromium.
        let qt = self.qt_thread();
        let _ = qt.queue(move |mut this| {
            if silent {
                this.as_mut().set_renew_page(QString::default());
            } else {
                this.as_mut().set_sign_in_page(QString::default());
            }
        });
        let code = match pending.code_from(&url) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("browser sign-in: {}", short_error(&e));
                if silent {
                    self.as_mut().rust_mut().renewing = false;
                }
                // A silent renewal that needs the user (no Microsoft session):
                // back to the sign-in screen, as Teams on the web. A
                // personal account keeps its refresh token until that ends
                // (refresh then opens the sign-in page), unless it was
                // already refused (the renewal answered that refusal).
                if silent
                    && teams_cli::auth::personal_session()
                    && teams_cli::auth::has_credentials()
                {
                    self.as_mut().refresh();
                } else if silent {
                    self.as_mut().set_has_credentials(false);
                    self.as_mut().set_signed_in(false);
                } else {
                    self.as_mut()
                        .set_status_text(QString::from(short_error(&e).as_str()));
                }
                return true;
            }
        };
        // (A silent renewal leaves busy to the load it may run beside.)
        if !silent {
            self.as_mut().set_busy(true);
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = teams_cli::auth::finish_browser_sign_in(&pending, &code).await;
            let _ = qt.queue(move |mut this| {
                if !silent {
                    this.as_mut().set_busy(false);
                }
                if silent {
                    this.as_mut().rust_mut().renewing = false;
                }
                match result {
                    Ok(missing) => {
                        if !missing.is_empty() {
                            tracing::warn!("signed in without: {}", missing.join(", "));
                        }
                        tracing::info!(
                            "browser sign-in {}",
                            if silent { "renewed" } else { "complete" }
                        );
                        if !silent && this.as_mut().refuse_second_personal() {
                            return;
                        }
                        if this.as_mut().refuse_by_policy() {
                            return;
                        }
                        this.as_mut().set_has_credentials(true);
                        // The start's load still reading: it carries on (and
                        // is done again should it fail on the old tokens).
                        if silent && this.rust().busy {
                            this.as_mut().rust_mut().reload_after_renewal = true;
                            return;
                        }
                        this.as_mut().refresh();
                    }
                    Err(e) => {
                        tracing::warn!("browser sign-in failed: {}", short_error(&e));
                        if silent
                            && teams_cli::auth::personal_session()
                            && teams_cli::auth::has_credentials()
                        {
                            this.as_mut().refresh();
                        } else if silent {
                            this.as_mut().set_has_credentials(false);
                            this.as_mut().set_signed_in(false);
                        } else {
                            this.as_mut()
                                .set_status_text(QString::from(short_error(&e).as_str()));
                        }
                    }
                }
            });
        });
        true
    }

    /// An account the organization's policy doesn't allow (a personal one
    /// where only work accounts may sign in, or a tenant not on its list)
    /// is signed out before anything is read with it: its tokens go, and
    /// the sign-in screen says why. True when refused.
    pub(super) fn refuse_by_policy(mut self: Pin<&mut Self>) -> bool {
        let Some(why) = account_policy_refusal() else {
            return false;
        };
        tracing::info!("sign-in refused by the organization's policy");
        if let Err(e) = teams_cli::auth::sign_out() {
            tracing::warn!("couldn't drop the refused sign-in: {}", short_error(&e));
        }
        self.as_mut().set_busy(false);
        self.as_mut().set_has_credentials(false);
        self.as_mut().set_signed_in(false);
        self.as_mut().set_status_text(QString::from(why.as_str()));
        true
    }

    /// After a sign-in: a personal account when another profile already
    /// has one is refused as Teams refuses it (its dialog, `personal_refused`)
    /// and its tokens are dropped. True when refused.
    pub(super) fn refuse_second_personal(mut self: Pin<&mut Self>) -> bool {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.identity().cloned())
            .filter(|i| i.is_personal())
        else {
            return false;
        };
        let mine = teams_cli::config::profile().unwrap_or_default();
        if teams_cli::config::other_personal_account(&teams_cli::config::accounts(), &mine)
            .is_none()
        {
            return false;
        }
        tracing::info!("a second personal account signed in: refused, as Teams");
        if let Err(e) = teams_cli::auth::sign_out() {
            tracing::warn!("couldn't drop the refused sign-in: {}", short_error(&e));
        }
        let refused = json!({
            "name": me.display_name.unwrap_or_default(),
            "upn": me.upn.unwrap_or_default(),
        });
        self.as_mut()
            .set_personal_refused(QString::from(refused.to_string().as_str()));
        true
    }

    pub fn dismiss_personal_refused(mut self: Pin<&mut Self>, open_web: bool) {
        if open_web {
            let _ = self.open_external(&QString::from(TEAMS_PERSONAL_WEB));
        }
        self.as_mut().set_personal_refused(QString::default());
        // The personal account's Microsoft session is in this profile's web
        // storage: it goes, with the profile when it was a new one (Add
        // another account's window closes, as Teams' sign-in dialog does).
        if teams_cli::config::profile().is_some() {
            REMOVE_PROFILE.store(true, std::sync::atomic::Ordering::SeqCst);
            quit_application();
        } else if let Some(marker) = web_wipe_marker() {
            if let Some(dir) = marker.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if std::fs::write(&marker, b"").is_ok() {
                RESTART.store(true, std::sync::atomic::Ordering::SeqCst);
                quit_application();
            } else {
                self.as_mut().begin_sign_in();
            }
        }
    }

    pub fn renew_sign_in_if_due(self: Pin<&mut Self>) {
        if teams_cli::auth::browser_renewal_due() {
            tracing::info!("the browser sign-in's refresh token ends soon: renewing it");
            self.renew_sign_in();
        }
    }

    pub fn renew_sign_in(mut self: Pin<&mut Self>) {
        // A browser sign-in renews silently (prompt=none) with the web
        // profile's Microsoft session, as MSAL.js does in Teams on the web
        // once its 24-hour refresh token ends. A personal account's comes
        // from login.live.com's persistent "Stay signed in" cookie
        // (`__Host-MSAAUTHP`, checked live 2026-11-28, TASK-0292); when
        // login.live.com wants the user (that cookie is gone, or the device
        // isn't trusted), the account carries on with its refresh token
        // and signs in again once that ends (see signInNavigated).
        let Some(personal) = teams_cli::auth::browser_session() else {
            return;
        };
        if !self.rust().renew_page.is_empty() {
            return;
        }
        let hint = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.user_principal_name());
        let pending = if personal {
            teams_cli::auth::spa::BrowserSignIn::personal(hint.as_deref(), true)
        } else {
            teams_cli::auth::spa::BrowserSignIn::new(hint.as_deref(), true)
        };
        let url = pending.url.clone();
        self.as_mut().rust_mut().renew_sign_in_pending = Some(pending);
        self.as_mut().rust_mut().renewing = true;
        self.as_mut().set_renew_page(QString::from(url.as_str()));
    }

    pub fn other_accounts_json(self: Pin<&mut Self>) -> QString {
        let me = teams_cli::config::profile().unwrap_or_default();
        let all = teams_cli::config::accounts();
        // Teams lists accounts in the order they were added: "before" marks
        // those added before this one.
        let mine = all
            .iter()
            .position(|a| a.profile == me)
            .unwrap_or(usize::MAX);
        // One entry per account (Teams lists users, not OST's profiles): a
        // second profile of the same account isn't listed.
        let my_upn = all
            .get(mine)
            .map(|a| a.upn.to_lowercase())
            .unwrap_or_default();
        let mut seen = std::collections::HashSet::from([my_upn]);
        // (an account's organisation as any of its profiles recorded it)
        let org_of = |upn: &str| {
            all.iter()
                .find(|x| x.upn.eq_ignore_ascii_case(upn) && !x.org.is_empty())
                .map(|x| x.org.clone())
                .unwrap_or_default()
        };
        let list: Vec<serde_json::Value> = all
            .iter()
            .enumerate()
            .filter(|(_, a)| a.profile != me && !a.upn.is_empty() && seen.insert(a.upn.to_lowercase()))
            .map(|(i, a)| json!({ "profile": a.profile, "upn": a.upn, "name": a.name, "objectId": a.object_id, "availability": a.availability, "org": if a.org.is_empty() { org_of(&a.upn) } else { a.org.clone() }, "before": i < mine, "personal": a.kind == teams_cli::identity::AccountKind::Personal }))
            .collect();
        QString::from(serde_json::Value::Array(list).to_string().as_str())
    }

    pub fn other_accounts_hub_json(mut self: Pin<&mut Self>) -> QString {
        let list: Vec<serde_json::Value> =
            serde_json::from_str(&self.as_mut().other_accounts_json().to_string())
                .unwrap_or_default();
        let all = teams_cli::config::accounts();
        let pins = teams_cli::config::hub_pins();
        let out: Vec<serde_json::Value> = list
            .into_iter()
            .map(|mut a| {
                // An account can have more than one profile on the device:
                // the one whose window is running, else the freshest summary.
                let upn = a["upn"].as_str().unwrap_or_default().to_lowercase();
                let mut cands: Vec<(bool, String, serde_json::Value)> = all
                    .iter()
                    .filter(|x| x.upn.to_lowercase() == upn)
                    .map(|x| {
                        let hub =
                            teams_cli::config::hub_summary(&x.profile).unwrap_or_else(|| json!({}));
                        (profile_socket(&x.profile).is_some(), x.profile.clone(), hub)
                    })
                    .collect();
                cands.sort_by(|p, q| {
                    (q.0, q.2["updated"].as_str().unwrap_or_default())
                        .cmp(&(p.0, p.2["updated"].as_str().unwrap_or_default()))
                });
                let (running, profile, hub) = cands.into_iter().next().unwrap_or((
                    false,
                    a["profile"].as_str().unwrap_or_default().to_string(),
                    json!({}),
                ));
                a["profile"] = json!(profile);
                a["running"] = json!(running);
                a["missed"] = hub.get("missed").cloned().unwrap_or(json!(0));
                a["items"] = hub.get("items").cloned().unwrap_or(json!([]));
                a["updated"] = hub.get("updated").cloned().unwrap_or(json!(""));
                a["pinned"] = json!(pins.contains(&upn));
                a
            })
            .collect();
        QString::from(serde_json::Value::Array(out).to_string().as_str())
    }

    pub fn hub_stamp(&self) -> QString {
        let time = |p: &std::path::Path| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        };
        let mut stamp: Vec<String> = teams_cli::config::hub_files()
            .iter()
            .map(|p| time(p).to_string())
            .collect();
        // (A window's instance socket, there while it runs.)
        stamp.extend(teams_cli::config::accounts().iter().map(|a| {
            instance_socket_for(&a.profile)
                .map(|s| time(&s).to_string())
                .unwrap_or_default()
        }));
        QString::from(stamp.join(",").as_str())
    }

    pub fn pinned_orgs_json(mut self: Pin<&mut Self>) -> QString {
        let others: Vec<serde_json::Value> =
            serde_json::from_str(&self.as_mut().other_accounts_hub_json().to_string())
                .unwrap_or_default();
        let me = teams_cli::config::profile().unwrap_or_default();
        let all = teams_cli::config::accounts();
        let mine = all.iter().find(|a| a.profile == me);
        let out: Vec<serde_json::Value> = teams_cli::config::hub_pins()
            .into_iter()
            .filter_map(|upn| {
                if let Some(a) = others.iter().find(|a| a["upn"].as_str().is_some_and(|u| u.eq_ignore_ascii_case(&upn))) {
                    return Some(a.clone());
                }
                // This account's own org: Teams' "Current org" tile.
                let m = mine.filter(|m| m.upn.eq_ignore_ascii_case(&upn))?;
                let org = if m.org.is_empty() {
                    all.iter().find(|x| x.upn.eq_ignore_ascii_case(&upn) && !x.org.is_empty()).map(|x| x.org.clone()).unwrap_or_default()
                } else {
                    m.org.clone()
                };
                Some(json!({ "current": true, "profile": m.profile, "upn": m.upn, "name": m.name, "org": org, "objectId": m.object_id, "missed": 0, "items": [] }))
            })
            .collect();
        QString::from(serde_json::Value::Array(out).to_string().as_str())
    }

    pub fn set_org_pinned(self: Pin<&mut Self>, upn: &QString, on: bool) -> bool {
        let upn = upn.to_string();
        let pins = teams_cli::config::hub_pins();
        if on
            && pins.len() >= teams_cli::config::MAX_PINNED_ORGS
            && !pins.contains(&upn.to_lowercase())
        {
            return false;
        }
        match teams_cli::config::set_hub_pin(&upn, on) {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("couldn't save the pinned orgs: {e}");
                false
            }
        }
    }

    pub fn publish_hub(self: Pin<&mut Self>, json: &QString) {
        if let Err(e) = teams_cli::config::write_hub_summary(&json.to_string()) {
            tracing::warn!("couldn't publish the hub summary: {e}");
        }
    }

    pub fn open_in_account(
        self: Pin<&mut Self>,
        profile: &QString,
        thread_id: &QString,
        name: &QString,
    ) {
        use std::io::Write;
        let profile = profile.to_string();
        // The instance socket's protocol is one line; tabs and newlines
        // can't be in a thread id or chat name sent on it.
        let clean = |s: String| s.replace(['\t', '\n', '\r'], " ");
        match profile_socket(&profile) {
            Some(mut s) => {
                let line = format!(
                    "open\t{}\t{}\n",
                    clean(thread_id.to_string()),
                    clean(name.to_string())
                );
                if let Err(e) = s.write_all(line.as_bytes()) {
                    tracing::warn!("couldn't reach the other account's window: {e}");
                }
            }
            None => launch_profile(&profile),
        }
    }

    pub fn open_link_in_account(self: Pin<&mut Self>, profile: &QString, link: &QString) {
        use std::io::Write;
        let profile = profile.to_string();
        let link = link.to_string().replace(['\t', '\n', '\r'], "");
        if crate::teams_link::parse(&link).is_none() {
            tracing::warn!("links: not a Teams link; not passed on");
            return;
        }
        match profile_socket(&profile) {
            Some(mut s) => {
                if let Err(e) = s.write_all(format!("link\t{link}\n").as_bytes()) {
                    tracing::warn!("couldn't reach the other account's window: {e}");
                }
            }
            None => launch_profile_with(&profile, Some(&link)),
        }
    }

    /// The account's meeting limits for the call window and the meeting
    /// form ([`teams_cli::calling::consumer::meeting_limits`]).
    pub(super) fn load_meeting_limits(mut self: Pin<&mut Self>) {
        let license = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.get_license_details());
        let (minutes, people) = teams_cli::calling::consumer::meeting_limits(license.as_ref());
        self.as_mut()
            .set_meeting_minutes_limit(i32::try_from(minutes).unwrap_or(i32::MAX));
        self.as_mut()
            .set_meeting_people_limit(i32::try_from(people).unwrap_or(i32::MAX));
    }

    pub fn personal_account_profile(self: Pin<&mut Self>) -> QString {
        let me = teams_cli::config::profile().unwrap_or_default();
        let profile = teams_cli::config::accounts()
            .into_iter()
            .find(|a| a.profile != me && a.kind == teams_cli::identity::AccountKind::Personal)
            .map(|a| a.profile);
        QString::from(
            json!({ "found": profile.is_some(), "profile": profile.unwrap_or_default() })
                .to_string()
                .as_str(),
        )
    }

    pub fn add_account(self: Pin<&mut Self>) {
        let list = teams_cli::config::accounts();
        let profile =
            teams_cli::config::new_profile_name(&list, &teams_cli::config::profile_folders());
        launch_profile(&profile);
    }

    pub fn switch_account(self: Pin<&mut Self>, profile: &QString) {
        launch_profile(&profile.to_string());
    }

    pub fn note_account_presence(self: Pin<&mut Self>, availability: &QString) {
        let avail = availability.to_string();
        let mine = teams_cli::config::accounts()
            .into_iter()
            .find(|a| a.profile == teams_cli::config::profile().unwrap_or_default());
        if let Some(a) = mine.filter(|a| a.availability != avail) {
            let _ = teams_cli::config::record_account(Some(teams_cli::config::Account {
                availability: avail,
                ..a
            }));
        }
    }

    pub fn test_harness(&self) -> bool {
        cfg!(feature = "test-harness")
    }

    pub fn perf_enabled(&self) -> bool {
        crate::open_timing::enabled()
    }

    pub fn perf_click(&self) {
        crate::open_timing::click();
    }

    pub fn trim_memory(&self, why: &QString) {
        crate::mem_trim::trim(&why.to_string());
    }

    pub fn trim_working_set(&self, why: &QString) {
        crate::mem_trim::trim_working_set(&why.to_string());
    }

    pub fn ms_since_input(&self) -> f64 {
        crate::mem_trim::ms_since_input() as f64
    }

    pub fn heap_in_use_mb(&self) -> f64 {
        if !cfg!(feature = "test-harness") {
            return -1.0;
        }
        crate::mem_trim::heap_in_use_mb()
    }

    pub fn perf_mark(&self, stage: &QString, took_ms: f64, count: i32) {
        crate::open_timing::mark(&stage.to_string(), took_ms, i64::from(count));
    }

    pub fn accounts_cmd_file(&self) -> QString {
        if !cfg!(feature = "test-harness") {
            return QString::default();
        }
        QString::from(
            std::env::var("OST_ACCOUNTS_CMD")
                .unwrap_or_default()
                .as_str(),
        )
    }

    pub fn web_storage_name(&self) -> QString {
        QString::from(web_storage_name().as_str())
    }

    pub fn token_storage_json(&self) -> QString {
        let opt_in = teams_cli::config::Config::load()
            .map(|c| c.allow_token_file)
            .unwrap_or(false);
        QString::from(
            json!({
                "storage": teams_cli::config::token_storage(),
                "optIn": opt_in,
                "forced": teams_cli::config::keyring_disabled(),
            })
            .to_string()
            .as_str(),
        )
    }

    pub fn set_allow_token_file(self: Pin<&mut Self>, on: bool) {
        if let Err(e) = teams_cli::config::set_allow_token_file(on) {
            tracing::warn!(
                "couldn't change where the sign-in is kept: {}",
                short_error(&e)
            );
        }
    }

    pub fn sign_out(mut self: Pin<&mut Self>) {
        let _ = teams_cli::config::record_account(None);
        // As Teams: remove this presence endpoint before the tokens go
        // (the request needs them).
        let _ = runtime().block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(5),
                teams_cli::api::presence::delete_endpoint(
                    &teams_cli::auth::token_hosts::http_client(),
                ),
            )
            .await
        });
        if let Err(e) = teams_cli::auth::sign_out() {
            self.as_mut()
                .set_status_text(QString::from(short_error(&e).as_str()));
            return;
        }
        // The kept OneDrive and channel Files listings go with the account,
        // on disk too, on every way out below (TASK-0511).
        forget_kept_listings_everywhere();
        // So do the timelines kept on disk (TASK-0493).
        crate::timeline_cache::clear();
        // And the queued sends, drafts and answered chat requests, of the
        // first account too (its profile stays for the next sign-in).
        forget_signed_out_account_state();
        // (The kept chat list and group chats' names went with the sign-in:
        // teams_cli::auth::sign_out.)
        // Other accounts stay signed in, as Teams: this account's window
        // closes (an added account's profile is removed once it has; the
        // first account's web storage goes at its next start).
        let others = teams_cli::config::accounts()
            .into_iter()
            .any(|a| !a.upn.is_empty());
        if others {
            tracing::info!("signed out of this account; the others stay signed in");
            if teams_cli::config::profile().is_some() {
                REMOVE_PROFILE.store(true, std::sync::atomic::Ordering::SeqCst);
            } else if let Some(marker) = web_wipe_marker() {
                if let Some(dir) = marker.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = std::fs::write(&marker, b"");
            }
            quit_application();
            return;
        }
        // The embedded pages' cookies and site data go too: Qt WebEngine
        // can't delete a profile's storage while it is open, so OST
        // restarts (as Teams does after signing out) and removes it before
        // the web profile opens again; the next sign-in starts clean.
        if let Some(marker) = web_wipe_marker() {
            if let Some(dir) = marker.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            match std::fs::write(&marker, b"") {
                Ok(()) => {
                    RESTART.store(true, std::sync::atomic::Ordering::SeqCst);
                    tracing::info!("signed out; restarting to clear web storage");
                    quit_application();
                }
                Err(e) => tracing::warn!("couldn't note the web storage to clear: {e}"),
            }
        }
        self.as_mut().set_has_credentials(false);
        self.as_mut().set_signed_in(false);
        self.as_mut().set_user_name(QString::default());
        self.as_mut().set_chats_json(QString::from("[]"));
        self.as_mut().set_messages_json(QString::from("[]"));
        self.as_mut().set_messages_cached(false);
        // The messages kept from chats' last visits (shown again when one
        // reopens) go with the account.
        server_timelines().lock().unwrap().clear();
        pushed_messages().lock().unwrap().clear();
        kept_pages().lock().unwrap().clear();
        older_pages().lock().unwrap().clear();
        read_at_open().lock().unwrap().clear();
        self.as_mut().set_current_chat_id(QString::default());
        self.as_mut().set_current_chat_name(QString::default());
        self.as_mut().rust_mut().unread.clear();
        self.as_mut().rust_mut().chats.clear();
    }

    /// Hand the chat list, with unread flags, to QML.
    pub(super) fn publish_chats(mut self: Pin<&mut Self>) {
        let unread = &self.rust().unread;
        let list: Vec<_> = self
            .rust()
            .chats
            .iter()
            .map(|c| {
                let mut c = c.clone();
                let id = c["id"].as_str().unwrap_or_default().to_string();
                c["unread"] = json!(unread.contains(&id));
                if let Some(mri) = c["peerMri"].as_str()
                    && let Some(p) = self.rust().presence.get(mri)
                {
                    c["presence"] = json!(p);
                }
                if let Some(mri) = c["peerMri"].as_str()
                    && let Some(n) = self.rust().peer_notes.get(mri)
                {
                    c["peerNote"] = n.clone();
                }
                c
            })
            .collect();
        let text = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_chats_json(QString::from(text.as_str()));
        // (Kept for the next start: at most every 30 s.)
        static KEPT_AT: AtomicU64 = AtomicU64::new(0);
        let now_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        if self.rust().signed_in
            && !list.is_empty()
            && now_s.saturating_sub(KEPT_AT.load(Ordering::Relaxed)) >= 30
            && let Some(me) = self.rust().my_mri.clone()
            && let Some(path) = kept_chat_list_path()
        {
            KEPT_AT.store(now_s, Ordering::Relaxed);
            // (Written only if this account is still signed in by then: a
            // sign-out removes the file, and nothing begun before it may
            // write it back.)
            let session = teams_cli::auth::session();
            runtime().spawn_blocking(move || {
                teams_cli::auth::save_in_session(session, || {
                    write_kept_chat_list(&path, &me, &text)
                })
            });
        }
        // Draft names come from the chat list.
        self.as_mut().publish_drafts();
        // Other devices' drafts, once the chats are known (Teams syncs its
        // drafts stream at startup).
        static DRAFTS_SYNCED: AtomicBool = AtomicBool::new(false);
        if !DRAFTS_SYNCED.swap(true, Ordering::Relaxed) {
            self.as_mut().sync_roamed_drafts();
        }
    }

    /// Connect to Trouter once per process and react to pushed chat events:
    /// reload the open chat, mark others unread, and refresh the list order.
    pub(super) fn start_push(mut self: Pin<&mut Self>) {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let mut events = teams_cli::event_hub::subscribe();
        // Better Together: subscribed before the socket connects, so no
        // phone's command is missed.
        // (Unless the organization's policy turns them off: then they
        // don't listen at all.)
        let policy = teams_cli::policy::current();
        if policy.better_together_allowed()
            && let Some(call) = CALL.thread()
        {
            crate::better_together::start(call);
        }
        if policy.teams_rooms_allowed()
            && let Some(call) = CALL.thread()
        {
            crate::room_remote::start(call);
        }
        self.as_mut().load_recent_reactions();
        // The outbox: redraw the open chat whenever a send changes state, and
        // replay queued sends at startup and every 10 minutes (Teams'
        // OfflineActionsSyncStrategy); Trouter connects replay too (below).
        {
            let qt = self.qt_thread();
            let mut changes = outbox().changes();
            runtime().spawn(async move {
                while changes.changed().await.is_ok() {
                    let _ = qt.queue(|mut this| this.as_mut().refresh_lies());
                }
            });
            runtime().spawn(async {
                loop {
                    outbox().replay();
                    tokio::time::sleep(api::outbox::REPLAY_INTERVAL).await;
                }
            });
        }
        runtime().spawn(async {
            let opts = teams_cli::trouter::ListenOptions::EMBEDDED;
            if let Err(e) = teams_cli::trouter::listen(opts, std::future::pending).await {
                tracing::warn!("push channel stopped: {}", short_error(&e));
            }
        });
        let qt = self.qt_thread();
        // Whose messages make nothing unread (yours, from another device).
        let me = self.rust().my_mri.clone().unwrap_or_default();
        runtime().spawn(async move {
            use teams_cli::event_hub::EventKind;
            use tokio::sync::broadcast::error::RecvError;
            loop {
                let ev = match events.recv().await {
                    Ok(ev) => ev,
                    Err(RecvError::Lagged(n)) => {
                        tracing::warn!("missed {n} push events; reloading");
                        let _ = qt.queue(|mut this| {
                            this.as_mut().reload_messages();
                            this.as_mut().reload_chats_soon();
                        });
                        continue;
                    }
                    Err(RecvError::Closed) => return,
                };
                if ev.kind == EventKind::Connected {
                    // Teams replays its offline queue when Trouter connects.
                    outbox().replay();
                    continue;
                }
                if ev.kind == EventKind::Call {
                    if let Some(call) = CALL.thread() {
                        on_call_event(&call, &ev.json).await;
                    }
                    continue;
                }
                // (parsed once for everything read from it below)
                let push = teams_cli::event_hub::ChatPush::parse(&ev.json);
                // A call started or ended in one of our chats: maybe on
                // another device of ours (the banner).
                if push.call_activity() {
                    CALL.queue(|mut call| call.as_mut().other_device_calls_changed());
                }
                for m in push.message_events() {
                    let qt2 = qt.clone();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().typer_posted(&m);
                        this.as_mut().maybe_chat_bubble(&m);
                        this.as_mut().maybe_notify(m, qt2)
                    });
                }
                for t in push.typing_events() {
                    let _ = qt.queue(move |mut this| this.as_mut().on_typing(t));
                }
                // A personal account's Activity thread, first named by the
                // push that makes it.
                for id in push.notification_streams() {
                    api::activity::note_personal_stream(&id);
                }
                let ids = push.conversation_ids();
                if ids.is_empty() {
                    continue;
                }
                let unread = push.unread_conversation_ids(&me);
                tracing::info!(chats = ids.len(), new = unread.len(), "chat push");
                // (The new messages it carries whole: the open chat's are
                // shown from it, TASK-0546.)
                let whole: Vec<_> = push
                    .whole_messages()
                    .into_iter()
                    .filter(|w| !w.messages.is_empty())
                    .collect();
                let arrived = std::time::Instant::now();
                let _ = qt
                    .queue(move |mut this| this.as_mut().on_chat_push(ids, unread, whole, arrived));
            }
        });
    }

    /// Once signed in: run as a Teams Rooms device when the account is a
    /// room's (`room_host::wanted`): the beacon, the auto-join check and
    /// the front-of-room home.
    pub(super) fn start_room_mode(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let license = match TeamsClient::new().await {
                Ok(c) => api::ecs::license(&c).await,
                Err(_) => None,
            };
            if !crate::room_host::wanted(license.as_ref()) {
                return;
            }
            let config = teams_cli::config::Config::load().ok();
            let Some((oid, me)) = config
                .as_ref()
                .and_then(|c| c.object_id().zip(c.self_mri()))
            else {
                return;
            };
            let tenant = config
                .as_ref()
                .and_then(|c| c.tenant_id())
                .unwrap_or_default();
            let name = config.and_then(|c| c.display_name()).unwrap_or_default();
            let (mri, qr_name, qr_qt) = (me, name.clone(), qt.clone());
            crate::room_host::start(oid, move |salt| {
                let rows = crate::room_host::qr_rows(&crate::room_host::qr_link(
                    &mri, &tenant, salt, &qr_name,
                ));
                let _ = qr_qt
                    .queue(move |mut this| this.as_mut().set_room_qr(QString::from(rows.as_str())));
            });
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_room_name(QString::from(name.as_str()));
                this.as_mut().set_room_mode(true);
            });
        });
    }

    pub fn random_token(&self) -> QString {
        QString::from(random_token_string().as_str())
    }

    pub fn video_clip_load(self: Pin<&mut Self>, id: &QString, url: &QString, quality: &QString) {
        let (id, url, quality) = (id.to_string(), url.to_string(), quality.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let path = clip_cache_path(&id, &quality)?;
                let client = TeamsClient::new().await?;
                let mpd = api::video_clips::manifest(&client, &url).await.ok();
                if !path.exists() {
                    let bytes = api::video_clips::playable(
                        &client,
                        &url,
                        Some(quality.as_str()).filter(|q| !q.is_empty()),
                        mpd.as_deref(),
                    )
                    .await?;
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir)?;
                    }
                    write_private(&path, &bytes)?;
                }
                let qualities = mpd
                    .as_deref()
                    .map(api::video_clips::renditions)
                    .unwrap_or_default();
                anyhow::Ok(
                    json!({ "path": format!("file://{}", path.display()), "qualities": qualities }),
                )
            }
            .await;
            let mut v = result.unwrap_or_else(|e| json!({ "error": short_error(&e) }));
            v["id"] = json!(id);
            v["quality"] = json!(quality);
            let s = v.to_string();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .video_clip_ready(QString::from(id.as_str()), QString::from(s.as_str()))
            });
        });
    }

    pub fn personal_video_load(
        self: Pin<&mut Self>,
        id: &QString,
        share_url: &QString,
        name: &QString,
    ) {
        let (id, url, name) = (id.to_string(), share_url.to_string(), name.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let ext = std::path::Path::new(&name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
                    .map(|e| format!(".{e}"))
                    .unwrap_or_else(|| ".mp4".to_string());
                // (Cached by the file's version: a file replaced under the
                // same link plays its new content.)
                let client = TeamsClient::new().await?;
                let (version, download) = api::personal_files::shared_item(&client, &url).await?;
                let path = ost_cache_subdir("videos")?.join(api::personal_files::cache_name(
                    &format!("{url}#{version}"),
                    &ext,
                ));
                if !path.exists() {
                    api::personal_files::download_to(&download, &path).await?;
                }
                anyhow::Ok(json!({ "path": format!("file://{}", path.display()), "qualities": [] }))
            }
            .await;
            let mut v = result.unwrap_or_else(|e| json!({ "error": short_error(&e) }));
            v["id"] = json!(id);
            v["quality"] = json!("");
            let s = v.to_string();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .video_clip_ready(QString::from(id.as_str()), QString::from(s.as_str()))
            });
        });
    }

    pub fn video_clip_upload(
        self: Pin<&mut Self>,
        chat_id: &QString,
        path: &QString,
        thumb: &QString,
    ) {
        let (chat, path, thumb) = (chat_id.to_string(), path.to_string(), thumb.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let file = crate::link_gate::file_url_to_path;
                let original = tokio::fs::read(file(&path))
                    .await
                    .context("Reading the recording")?;
                let poster = tokio::fs::read(file(&thumb)).await.unwrap_or_default();
                let client = TeamsClient::new().await?;
                let id = api::video_clips::upload(&client, &chat, original, poster).await?;
                let base = client.ams_url().context("No media store address")?;
                anyhow::Ok(
                    json!({ "id": id, "url": format!("{base}/v1/objects/{id}/views/video") }),
                )
            }
            .await;
            let v = result
                .unwrap_or_else(|e| json!({ "error": short_error(&e) }))
                .to_string();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .video_clip_uploaded(QString::from(path.as_str()), QString::from(v.as_str()))
            });
        });
    }

    pub fn render_clip(self: Pin<&mut Self>, spec_json: &QString) {
        let spec: serde_json::Value =
            serde_json::from_str(&spec_json.to_string()).unwrap_or_default();
        let qt = self.qt_thread();
        // Which clip this is (its first recording), told back with the
        // result: several boxes' clips can render at once.
        let source = spec["segments"][0]["path"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let out = self
            .recorder_file(&QString::from(
                format!("clip-{}.mp4", teams_cli::clock::now_ms()).as_str(),
            ))
            .to_string();
        runtime().spawn_blocking(move || {
            let result = (|| {
                let local = crate::link_gate::file_url_to_path_string;
                let segments: Vec<api::video_clips::Segment> = spec["segments"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|s| {
                        Some(api::video_clips::Segment {
                            path: local(s["path"].as_str()?),
                            start_ms: s["start_ms"].as_f64()?.max(0.0) as u64,
                            end_ms: s["end_ms"].as_f64()?.max(0.0) as u64,
                        })
                    })
                    .collect();
                anyhow::ensure!(!segments.is_empty(), "Nothing to render");
                let music = spec["music"]["path"]
                    .as_str()
                    .map(|p| api::video_clips::Music {
                        path: local(p),
                        level: spec["music"]["level"].as_f64().unwrap_or(0.15),
                    });
                let graph = api::video_clips::edit_graph(&segments, music.as_ref(), 1280, 720);
                crate::clip_edit::render(&graph, &out, 1280, 720)?;
                let duration: u64 = segments
                    .iter()
                    .map(|s| s.end_ms.saturating_sub(s.start_ms))
                    .sum();
                anyhow::Ok(json!({ "path": format!("file://{out}"), "duration": duration }))
            })();
            let mut v = result.unwrap_or_else(|e| json!({ "error": short_error(&e) }));
            v["source"] = source.into();
            let v = v.to_string();
            let _ =
                qt.queue(move |mut this| this.as_mut().clip_rendered(QString::from(v.as_str())));
        });
    }

    pub fn video_frame_stats(&self, key: &QString) -> QString {
        let Some(f) = teams_cli::calling::frames::latest(&key.to_string()) else {
            return QString::default();
        };
        // Every 97th byte is enough to tell two pictures apart.
        let sum = f
            .rgba()
            .iter()
            .step_by(97)
            .fold(0u64, |a, &b| a.wrapping_mul(31).wrapping_add(u64::from(b)));
        QString::from(
            serde_json::json!({ "seq": f.seq, "width": f.width, "height": f.height, "sum": sum })
                .to_string()
                .as_str(),
        )
    }

    pub fn save_video_frame(&self, key: &QString, path: &QString) -> bool {
        // A test harness helper (it writes where it is told).
        if !cfg!(feature = "test-harness") {
            return false;
        }
        let Some(f) = teams_cli::calling::frames::latest(&key.to_string()) else {
            return false;
        };
        // A quarter-size picture, written off the GUI thread: test runs save
        // several a second during a call without loading the machine.
        let path = path.to_string();
        std::thread::spawn(move || {
            let rgba = f.rgba();
            if rgba.len() < f.width as usize * f.height as usize * 4 {
                return;
            }
            let (w, h) = ((f.width / 4).max(1), (f.height / 4).max(1));
            let mut small = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                let row = ((y * 4) * f.width) as usize * 4;
                for x in 0..w {
                    let i = row + (x * 4) as usize * 4;
                    small.extend_from_slice(&rgba[i..i + 4]);
                }
            }
            let write = || -> anyhow::Result<()> {
                let file = std::fs::File::create(&path)?;
                let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
                enc.set_color(png::ColorType::Rgba);
                enc.set_depth(png::BitDepth::Eight);
                enc.set_compression(png::Compression::Fast);
                enc.write_header()?.write_image_data(&small)?;
                Ok(())
            };
            if let Err(e) = write() {
                tracing::warn!("saving a video frame failed: {e}");
            }
        });
        true
    }

    pub fn time_zone_name(self: Pin<&mut Self>) -> QString {
        QString::from(system_time_zone().as_str())
    }

    pub fn set_green_screen_picking(self: Pin<&mut Self>, on: bool) {
        ost_vfx::set_picking(on);
    }

    pub fn preview_color_at(self: Pin<&mut Self>, fx: f64, fy: f64) -> QString {
        QString::from(
            crate::video_effects::preview_colour_at(fx, fy)
                .map(crate::video_effects::hex)
                .unwrap_or_default()
                .as_str(),
        )
    }

    pub fn green_screen_detected(self: Pin<&mut Self>) -> QString {
        QString::from(
            ost_vfx::detected_backdrop()
                .map(crate::video_effects::hex)
                .unwrap_or_default()
                .as_str(),
        )
    }

    pub fn hubble_search(self: Pin<&mut Self>, tag: &QString, searches_json: &QString) {
        let tag = tag.to_string();
        let list: Vec<serde_json::Value> =
            serde_json::from_str(&searches_json.to_string()).unwrap_or_default();
        let searches: Vec<api::hubble::Search> = list
            .iter()
            .map(|s| api::hubble::Search {
                query: s["query"].as_str().unwrap_or_default().to_string(),
                pivot: match s["pivot"].as_str().unwrap_or_default() {
                    "videos" => api::hubble::STOCK_VIDEOS,
                    "stickers" => api::hubble::EMOJI,
                    _ => api::hubble::STOCK_IMAGES,
                }
                .to_string(),
                category: s["category"].as_str().map(str::to_string),
                page_size: s["pageSize"].as_u64().unwrap_or(50).clamp(1, 50) as u32,
                page_offset: s["pageOffset"].as_u64().unwrap_or(0) as u32,
            })
            .collect();
        let qt = self.qt_thread();
        let lang = app_locale().to_lowercase();
        runtime().spawn(async move {
            let results = match api::hubble::search(&searches, &lang).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!("hubble: {}", short_error(&e));
                    vec![Vec::new(); searches.len()]
                }
            };
            let v = serde_json::to_string(&results).unwrap_or_else(|_| "[]".into());
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .hubble_results(QString::from(tag.as_str()), QString::from(v.as_str()))
            });
        });
    }

    pub fn send_with_clip(
        mut self: Pin<&mut Self>,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
    ) {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some((clip_html, id)) = clip_message_html(&clip) else {
            return;
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (text, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let html = clip_html + &text;
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        self.as_mut().rust_mut().next_ams_refs = vec![id];
        self.enqueue_with(chat_id, html, mentions);
    }

    pub fn video_clip_download(self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        if !api::messages::is_ams_url(&url) {
            return;
        }
        if ask_where_to_save() {
            FILES.with(|f| f.ask_save(PendingSave::Clip(url), CLIP_DOWNLOAD_NAME));
            return;
        }
        let Some(dir) = download_dir() else { return };
        FILES.with(|f| f.run_clip_download(url, dir, None));
    }

    pub fn image_download(mut self: Pin<&mut Self>, local_path: &QString, name: &QString) {
        // Only OST's own picture cache (as the file system resolves the
        // path: no `..` or link out of it).
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
            .map(|b| b.join("ost").join("images"));
        let Some(path) = file_inside(&local_path.to_string(), cache) else {
            return;
        };
        let Some(dir) = download_dir() else { return };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_string();
        let base = name.to_string();
        let base = if base.trim().is_empty() || base.contains(['/', '\\']) {
            "image".to_string()
        } else {
            base
        };
        let file_name = if base.contains('.') {
            base
        } else {
            format!("{base}.{ext}")
        };
        let result = std::fs::read(&path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| api::files::save_unique(&dir, &file_name, &bytes));
        let msg = match result {
            Ok(_) => file_downloaded(false),
            Err(e) => short_error(&e),
        };
        self.as_mut().set_status_text(QString::from(msg.as_str()));
    }

    pub fn load_smart_replies(self: Pin<&mut Self>, chat_id: &QString) {
        let chat = chat_id.to_string();
        if chat.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let set = match TeamsClient::new().await {
                Ok(client) => api::smart_replies::for_chat(&client, &chat)
                    .await
                    .unwrap_or_else(|e| {
                        tracing::debug!("suggested replies unavailable: {}", short_error(&e));
                        None
                    }),
                Err(_) => None,
            };
            let json = serde_json::to_string(&set).unwrap_or_else(|_| "null".into());
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .smart_replies_ready(QString::from(chat.as_str()), QString::from(json.as_str()))
            });
        });
    }

    pub fn card_invoke(
        mut self: Pin<&mut Self>,
        op: &QString,
        target_json: &QString,
        action_json: &QString,
        inputs_json: &QString,
        automatic: bool,
    ) {
        let op = op.to_string();
        let target: api::bot_invoke::Target =
            serde_json::from_str(&target_json.to_string()).unwrap_or_default();
        let action: serde_json::Value =
            serde_json::from_str(&action_json.to_string()).unwrap_or_default();
        let inputs: serde_json::Value =
            serde_json::from_str(&inputs_json.to_string()).unwrap_or(json!({}));
        // A messageBack (a plain Action.Submit, msteams messageBack, or a
        // hero card's button): its displayText goes to the chat first, as
        // Teams' BotMessageBack (a Text message not fanned out to bots).
        // (Not for an app the organization's policy blocks: the invoke
        // below is refused too.)
        let blocked = !target.app_id.is_empty()
            && !teams_cli::policy::current().app_allowed(&target.app_id, false);
        let message_back = api::bot_invoke::message_back(&action, &inputs).filter(|_| !blocked);
        if let Some(text) = message_back.as_ref().and_then(|m| m.display_text.clone()) {
            let chat = target.thread_id.clone();
            let mut o = self.outgoing(
                &chat,
                chat.clone(),
                text,
                String::new(),
                None,
                String::new(),
            );
            o.url_preview = None;
            o.url_preview_on_send = false;
            o.app_card = None;
            o.bot_message_back = true;
            self.as_mut().submit_outgoing(o);
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut target = target;
            let result: anyhow::Result<serde_json::Value> = async {
                let client = TeamsClient::new().await?;
                // Teams names the bot's app when it knows it.
                if target.app_id.is_empty()
                    && let Some((app, _, _)) =
                        api::app_details::app_for_bot(&client, &target.bot_mri).await
                {
                    target.app_id = app;
                }
                let kind = action["type"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let (name, text, value) = if kind == "action.execute" {
                    (
                        Some("adaptiveCard/action"),
                        None,
                        api::bot_invoke::execute_value(&action, &inputs, automatic),
                    )
                } else if let Some(mb) = message_back {
                    (Some("messageback"), mb.text, mb.value)
                } else {
                    (
                        None,
                        None,
                        api::bot_invoke::submit_value(&action["data"], &inputs),
                    )
                };
                tracing::info!(
                    "card action {op}: {} text={}",
                    name.unwrap_or("invoke"),
                    text.is_some()
                );
                let reply = api::bot_invoke::invoke(
                    &client,
                    &target,
                    name,
                    text.as_deref(),
                    value,
                    automatic,
                )
                .await?;
                Ok(match api::bot_invoke::outcome(&reply) {
                    api::bot_invoke::Outcome::Sent => json!({ "kind": "sent" }),
                    api::bot_invoke::Outcome::Card(card) => json!({ "kind": "card", "card": card }),
                    api::bot_invoke::Outcome::Message(m) => {
                        json!({ "kind": "message", "message": m })
                    }
                    api::bot_invoke::Outcome::Error(e) => json!({ "kind": "error", "message": e }),
                })
            }
            .await;
            let (value, error) = match result {
                Ok(v) => (v.to_string(), String::new()),
                Err(e) => {
                    tracing::warn!("card invoke {op}: {}", short_error(&e));
                    (String::new(), short_error(&e))
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().card_invoke_done(
                    QString::from(op.as_str()),
                    QString::from(value.as_str()),
                    QString::from(error.as_str()),
                )
            });
        });
    }

    pub fn suggested_invoke(
        self: Pin<&mut Self>,
        message_id: &QString,
        target_json: &QString,
        name: &QString,
        value: &QString,
    ) {
        let id = message_id.to_string();
        let mut target: api::bot_invoke::Target =
            serde_json::from_str(&target_json.to_string()).unwrap_or_default();
        let name = name.to_string();
        // Teams' transport: the value's JSON when it is an object, else {}.
        let value = serde_json::from_str::<serde_json::Value>(&value.to_string())
            .ok()
            .filter(|v| v.is_object())
            .unwrap_or_else(|| json!({}));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                if target.app_id.is_empty()
                    && let Some((app, _, _)) =
                        api::app_details::app_for_bot(&client, &target.bot_mri).await
                {
                    target.app_id = app;
                }
                tracing::info!("suggested action invoke: {name}");
                api::bot_invoke::invoke(&client, &target, Some(&name), None, value, false).await
            }
            .await;
            let error = match result {
                Ok(_) => String::new(),
                Err(e) => {
                    tracing::warn!("suggested action invoke: {}", short_error(&e));
                    short_error(&e)
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().suggested_invoke_done(
                    QString::from(id.as_str()),
                    QString::from(error.as_str()),
                )
            });
        });
    }

    pub fn chat_notes_load(mut self: Pin<&mut Self>, chat: &QString, create: bool, recreate: bool) {
        let chat = chat.to_string();
        let mut busy: serde_json::Value =
            serde_json::from_str(&self.rust().chat_notes_json.to_string()).unwrap_or(json!({}));
        if busy.get("chat").and_then(|c| c.as_str()) != Some(chat.as_str()) {
            busy = json!({ "chat": chat, "state": "preparing" });
        }
        busy["busy"] = json!(true);
        self.as_mut()
            .set_chat_notes_json(QString::from(busy.to_string().as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                if create || recreate {
                    api::chat_notes::open(&client, &chat, recreate).await
                } else {
                    api::chat_notes::read(&client, &chat).await
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let mut state = match result {
                    Ok(s) => serde_json::to_value(&s).unwrap_or(json!({ "state": "error" })),
                    Err(e) => {
                        tracing::warn!("chat notes {chat}: {}", short_error(&e));
                        json!({ "state": "error", "error": short_error(&e) })
                    }
                };
                state["chat"] = json!(chat);
                state["busy"] = json!(false);
                this.as_mut()
                    .set_chat_notes_json(QString::from(state.to_string().as_str()));
            });
        });
    }

    pub fn load_ddv(self: Pin<&mut Self>) {
        let mut v = serde_json::to_value(api::ddv::state()).unwrap_or_else(|_| json!({}));
        v["events"] = json!(api::ddv::events());
        calling::set_ddv_json(QString::from(v.to_string().as_str()));
    }

    pub fn set_ddv_enabled(mut self: Pin<&mut Self>, on: bool) {
        api::ddv::set_enabled(on);
        self.as_mut().load_ddv();
    }

    pub fn connect_ddv(self: Pin<&mut Self>, connection: &QString) {
        let conn = connection.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let _ = api::ddv::connect(&conn).await;
            let _ = qt.queue(|mut this| this.as_mut().load_ddv());
        });
        // Teams shows "Attempting to establish connection..." meanwhile.
        let mut v = serde_json::to_value(api::ddv::state()).unwrap_or_else(|_| json!({}));
        v["state"] = json!("connecting");
        v["connectionString"] = json!(connection.to_string().trim());
        calling::set_ddv_json(QString::from(v.to_string().as_str()));
    }

    pub fn load_presences(mut self: Pin<&mut Self>, mris_json: &QString) {
        let mris: Vec<String> = serde_json::from_str(&mris_json.to_string()).unwrap_or_default();
        if mris.is_empty() {
            return;
        }
        // (Asked about just now: the minute poll keeps them current.)
        self.as_mut()
            .rust_mut()
            .presence_watch
            .touch(mris.iter().map(String::as_str), WATCHED_PRESENCES);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            match teams_cli::api::presence::get_presences(
                &teams_cli::auth::token_hosts::http_client(),
                &mris,
            )
            .await
            {
                Ok(found) => {
                    let _ = qt.queue(move |mut this| {
                        let mut map: serde_json::Map<String, serde_json::Value> =
                            serde_json::from_str(&this.rust().people_presence_json.to_string())
                                .unwrap_or_default();
                        for p in found {
                            map.insert(p.mri.clone(), json!(p.availability));
                        }
                        let text = serde_json::Value::Object(map).to_string();
                        this.as_mut()
                            .set_people_presence_json(QString::from(text.as_str()));
                    });
                }
                Err(e) => tracing::warn!("presence: {}", short_error(&e)),
            }
        });
    }

    pub fn remove_my_other_devices(self: Pin<&mut Self>) {
        runtime().spawn(async move {
            match outgoing_request(|call| call.remove_my_other_devices_request()).await {
                Some(Ok(())) => tracing::info!("transferred: our other devices leave the call"),
                Some(Err(e)) => tracing::warn!("transfer to this device: {}", short_error(&e)),
                None => tracing::info!("transfer to this device: not in a call"),
            }
        });
    }

    pub fn update_tray(
        self: Pin<&mut Self>,
        kind: &QString,
        status_label: &QString,
        name_line: &QString,
    ) {
        let (kind, label, name) = (
            kind.to_string(),
            status_label.to_string(),
            name_line.to_string(),
        );
        static TRAY: std::sync::OnceLock<
            tokio::sync::OnceCell<Option<ksni::Handle<crate::tray::OstTray>>>,
        > = std::sync::OnceLock::new();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let cell = TRAY.get_or_init(tokio::sync::OnceCell::new);
            let handle = cell
                .get_or_init(|| async {
                    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                    let handle = crate::tray::spawn(crate::tray::OstTray::new(tx)).await;
                    // The tray's requests, done on the Qt thread.
                    tokio::spawn(async move {
                        while let Some(action) = rx.recv().await {
                            let _ = qt.queue(move |mut this| match action {
                                crate::tray::Action::Show => this.as_mut().tray_show(),
                                crate::tray::Action::Quit => this.as_mut().tray_quit(),
                                crate::tray::Action::CollectSupportFiles => {
                                    this.collect_support_files()
                                }
                                crate::tray::Action::Status(key) => {
                                    this.as_mut().set_my_status(&QString::from(key))
                                }
                            });
                        }
                    });
                    handle
                })
                .await;
            if let Some(h) = handle {
                h.update(|t| {
                    t.kind = kind;
                    t.status_label = label;
                    t.name_line = name;
                })
                .await;
            }
        });
    }

    /// Poll the presence of 1:1 chat partners every minute (Teams shows a
    /// badge on each avatar).
    pub(super) fn start_presence(self: Pin<&mut Self>) {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            loop {
                let (tx, rx) = tokio::sync::oneshot::channel::<Vec<String>>();
                let _ = qt.queue(move |this| {
                    // The 1:1 chats' people, you (your status message), and
                    // the people views asked about lately (load_presences:
                    // channel posts' authors and the like), so their badges
                    // keep up; each once.
                    let peers = this
                        .rust()
                        .chats
                        .iter()
                        .filter_map(|c| c["peerMri"].as_str().map(str::to_string))
                        .collect::<Vec<_>>();
                    let mris = crate::presence_watch::poll_list(
                        peers
                            .into_iter()
                            .chain(this.rust().my_mri.clone())
                            .chain(this.rust().presence_watch.recent(WATCHED_PRESENCES)),
                    );
                    let _ = tx.send(mris);
                });
                let mris = rx.await.unwrap_or_default();
                match teams_cli::api::presence::get_presences(&http, &mris).await {
                    Ok(list) => {
                        let _ = qt.queue(move |mut this| {
                            let applied = std::time::Instant::now();
                            let answers = list.len();
                            let mut changed = false;
                            let me = this.rust().my_mri.clone().unwrap_or_default();
                            let people = this.rust().people_presence_json.to_string();
                            if let Some(text) = refreshed_presences(&people, list.iter().map(|p| (p.mri.as_str(), p.availability.as_str()))) {
                                this.as_mut().set_people_presence_json(QString::from(text.as_str()));
                            }
                            for p in list {
                                if p.mri.eq_ignore_ascii_case(&me) {
                                    let note = json!({ "text": p.note_text, "html": p.note_html, "pinned": p.note_pinned, "expiry": p.note_expiry }).to_string();
                                    if this.rust().my_note_json.to_string() != note {
                                        this.as_mut().set_my_note_json(QString::from(note.as_str()));
                                    }
                                    if this.rust().my_status_ends.to_string() != p.forced_until {
                                        this.as_mut().set_my_status_ends(QString::from(p.forced_until.as_str()));
                                    }
                                    if this.rust().my_work_location.to_string() != p.work_location {
                                        this.as_mut().set_my_work_location(QString::from(p.work_location.as_str()));
                                    }
                                    let detail = json!({ "building": p.work_location_building, "buildingId": p.work_location_building_id, "source": p.work_location_source }).to_string();
                                    if this.rust().my_work_location_detail.to_string() != detail {
                                        tracing::info!("work location {} {}", p.work_location, detail);
                                        this.as_mut().set_my_work_location_detail(QString::from(detail.as_str()));
                                    }
                                }
                                let note = json!({ "text": p.note_text, "html": p.note_html, "pinned": p.note_pinned, "ooo": p.out_of_office });
                                if this.rust().peer_notes.get(&p.mri) != Some(&note) {
                                    this.as_mut().rust_mut().peer_notes.insert(p.mri.clone(), note);
                                    changed = true;
                                }
                                if this.rust().presence.get(&p.mri) != Some(&p.availability) {
                                    this.as_mut()
                                        .rust_mut()
                                        .presence
                                        .insert(p.mri, p.availability);
                                    changed = true;
                                }
                            }
                            // (The chat list again only when someone's badge
                            // or note changed.)
                            if changed {
                                this.as_mut().publish_chats();
                            }
                            tracing::info!(
                                answers,
                                changed,
                                ms = applied.elapsed().as_millis() as u64,
                                "presence poll applied"
                            );
                        });
                    }
                    Err(e) => tracing::warn!("presence lookup failed: {}", short_error(&e)),
                }
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            }
        });
    }

    /// Teams' chat bubble: someone else's message in the chat of the call
    /// we're in, unless bubbles are off for this call.
    pub(super) fn maybe_chat_bubble(self: Pin<&mut Self>, m: &teams_cli::event_hub::PushedMessage) {
        let in_call = calling::call_state().to_string() == "connected";
        let thread = calling::call_thread_id().to_string();
        if !in_call
            || thread.is_empty()
            || m.conversation_id != thread
            || calling::call_chat_bubbles_suppressed()
        {
            return;
        }
        let mine = self
            .rust()
            .my_mri
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&m.sender_mri))
            || (!m.sender_name.is_empty() && m.sender_name == self.rust().user_name.to_string());
        if mine || m.text.trim().is_empty() {
            return;
        }
        // Teams previews the first 200 characters.
        let text: String = m.text.chars().take(200).collect();
        self.chat_bubble(
            QString::from(m.sender_mri.as_str()),
            QString::from(m.sender_name.as_str()),
            QString::from(text.as_str()),
        );
    }

    /// Show a desktop notification for someone else's message, unless its
    /// chat is open in the focused window.
    pub(super) fn maybe_notify(
        mut self: Pin<&mut Self>,
        m: teams_cli::event_hub::PushedMessage,
        qt: cxx_qt::CxxQtThread<qobject::Backend>,
    ) {
        let own = self.rust().user_name.to_string();
        let mine = (!m.sender_name.is_empty() && m.sender_name == own)
            || self
                .rust()
                .my_mri
                .as_deref()
                .is_some_and(|me| me.eq_ignore_ascii_case(&m.sender_mri));
        let open = self.rust().window_active
            && m.conversation_id == self.rust().current_chat_id.to_string();
        // Settings ▸ Notifications and activity, as Teams applies it.
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        // Muted for this call (More ▸ Settings ▸ Mute notifications), or
        // notifications off during calls and meetings.
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        let banners_on = (!prefs.mute_all || (m.urgent && prefs.allow_urgent_when_muted))
            && !(in_call && (calling::call_notifications_muted() || !prefs.during_calls));
        let mentioned = self
            .rust()
            .my_mri
            .as_deref()
            .is_some_and(|me| m.mentions.iter().any(|x| x.eq_ignore_ascii_case(me)));
        let channel = m.conversation_id.ends_with("@thread.tacv2");
        let muted = chat_muted(&self.rust().chats, &m.conversation_id);
        // A personal @mention banners unless that's off; a chat message
        // banners when chat banners are on; channel posts and muted chats
        // only for mentions.
        let mention_banner = mentioned && prefs.personal_mention_banners;
        if !should_notify(
            mine,
            open,
            m.text.is_empty(),
            banners_on,
            !prefs.chat_banners,
            channel || muted,
            mention_banner,
        ) {
            return;
        }
        // Your presence decides, as in Teams.
        let availability = self
            .rust()
            .my_mri
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        let decision = toast_decision(&availability, presenting, m.urgent);
        if decision == Toast::Drop {
            return;
        }
        let chat_name = if channel {
            self.channel_label(&m.conversation_id)
        } else {
            self.rust()
                .chats
                .iter()
                .find(|c| c["id"].as_str() == Some(m.conversation_id.as_str()))
                .and_then(|c| c["name"].as_str().map(str::to_string))
                .unwrap_or_default()
        };
        // Teams' wording (react-web-client 1920 `ir`): a 1:1 chat's
        // banner is the sender (or "<sender> sent an urgent message") and
        // the message; a group chat's is its name and "<sender>: <text>";
        // an @mention is "<sender> @mentioned you" (in a thread, for a
        // channel reply) over where it was said. Previews off: "Message
        // preview hidden".
        let one_on_one = m.conversation_id.ends_with("@unq.gbl.spaces");
        let sender = if m.sender_name.is_empty() {
            tr("Unknown User")
        } else {
            m.sender_name.clone()
        };
        let preview: String = if prefs.previews {
            m.text.chars().take(NOTIFICATION_BODY_CHARS).collect()
        } else {
            tr("Message preview hidden")
        };
        let mention = mentioned && prefs.personal_mention_banners;
        let (title, subtitle, text) = if mention {
            let title = if m.root_id.is_some() {
                tr("%1 @mentioned you in a thread").replace("%1", &sender)
            } else {
                tr("%1 @mentioned you").replace("%1", &sender)
            };
            let place = if chat_name.is_empty() {
                tr("Chat with %1").replace("%1", &sender)
            } else {
                chat_name.clone()
            };
            (title, place, preview.clone())
        } else if one_on_one {
            let title = if m.urgent {
                tr("%1 sent an urgent message").replace("%1", &sender)
            } else {
                sender.clone()
            };
            (title, String::new(), preview.clone())
        } else {
            let title = if chat_name.is_empty() {
                tr("Unknown")
            } else {
                chat_name.clone()
            };
            (
                title,
                String::new(),
                tr("%1: %2").replace("%1", &sender).replace("%2", &preview),
            )
        };
        let (title, subtitle, text) = if decision == Toast::Redacted {
            (
                tr("You have a new notification"),
                String::new(),
                String::new(),
            )
        } else {
            (title, subtitle, text)
        };
        let chat_id = m.conversation_id.clone();
        let busy = matches!(
            teams_cli::api::presence::Kind::of(&availability),
            teams_cli::api::presence::Kind::Busy | teams_cli::api::presence::Kind::Dnd
        ) || in_call;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy);
        let timeout = prefs.seconds * 1000;
        if prefs.flash {
            self.as_mut().flash_requested();
        }
        if banners_available() {
            // Teams offers a quick reply on chat messages it previews
            // (not on @mentions, nor in channels).
            let quick_reply = !mention && !channel && prefs.previews && decision != Toast::Redacted;
            let banner = serde_json::json!({
                "id": format!("msg:{}:{}", m.conversation_id, m.message_id),
                "kind": "standard",
                "title": title, "subtitle": subtitle, "text": text,
                "chatId": chat_id, "chatName": chat_name,
                "messageId": m.message_id,
                "senderMri": m.sender_mri, "senderName": m.sender_name,
                "urgent": m.urgent,
                "quickReply": quick_reply,
                "seconds": prefs.seconds,
                "silent": silent,
                "sound": if m.urgent && prefs.urgent_sounds { &prefs.urgent_sound_file } else { &prefs.sound_file },
            });
            // A group chat's banner names the sender as Teams does: "OST:
            // hello" (their short name, which needs their profile once).
            let group = !mention && !one_on_one && decision != Toast::Redacted;
            if group && !m.sender_mri.is_empty() {
                let (mri, display, preview) =
                    (m.sender_mri.clone(), sender.clone(), preview.clone());
                let qt = self.qt_thread();
                runtime().spawn(async move {
                    let short = sender_short_name(&mri, &display).await;
                    let mut banner = banner;
                    banner["text"] = serde_json::Value::String(
                        tr("%1: %2").replace("%1", &short).replace("%2", &preview),
                    );
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .banner_requested(QString::from(banner.to_string().as_str()))
                    });
                });
                return;
            }
            self.as_mut()
                .banner_requested(QString::from(banner.to_string().as_str()));
            return;
        }
        let body = if subtitle.is_empty() {
            text
        } else {
            format!("{subtitle}\n{text}")
        };
        let mut toast = crate::notify_bus::Toast::new(title, body).action("default", &tr("Open"));
        toast.category = Some("im.received");
        toast.suppress_sound = Some(silent);
        toast.timeout_ms = i32::try_from(timeout).unwrap_or(-1);
        crate::notify_bus::spawn_show(
            toast,
            Some(Box::new(move |action| {
                if action == "default" {
                    let _ = qt.queue(move |mut this| {
                        // Settings ▸ General ▸ Opening content in OST
                        // windows: the chat in a window of its own, or in
                        // the main window.
                        if load_settings()
                            .get("openContentIn")
                            .and_then(|v| v.as_str())
                            == Some("popout")
                        {
                            this.as_mut().open_chat_window_requested(
                                QString::from(chat_id.as_str()),
                                QString::from(chat_name.as_str()),
                            );
                            return;
                        }
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(chat_name.as_str()),
                        );
                        this.as_mut().activate_requested();
                    });
                }
            })),
        );
    }

    /// Teams' toast for Meet now started in a chat (527114 `uMe`): the chat's
    /// name (or "(No title)"), "{name} started a meeting", Join and Message.
    /// As Teams does, once per call, not for muted chats nor when we're
    /// already in that chat's call, and by the same banner and presence
    /// rules as messages. The
    /// chat list reloads too: its liveness entry has changed.
    pub(super) fn notify_meeting_start(
        mut self: Pin<&mut Self>,
        start: teams_cli::calling::incoming::MeetingStart,
        qt: cxx_qt::CxxQtThread<qobject::Backend>,
    ) {
        static SHOWN: OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
            OnceLock::new();
        // A scheduled meeting's notification names only who started it (its
        // MRI): Teams' "{{meetingCaller}} started the meeting" needs the name.
        let mut start = start;
        if start.initiator_name.is_empty() && !start.initiator.is_empty() {
            let known: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&self.rust().people_names_json.to_string())
                    .unwrap_or_default();
            if let Some(n) = known
                .get(&start.initiator)
                .and_then(|n| n.as_str())
                .filter(|n| !n.is_empty())
            {
                start.initiator_name = n.to_string();
            } else {
                let qt2 = qt.clone();
                runtime().spawn(async move {
                    let name = async {
                        let client = TeamsClient::new().await?;
                        api::directory::short_profiles(
                            &client,
                            std::slice::from_ref(&start.initiator),
                        )
                        .await
                    }
                    .await
                    .ok()
                    .and_then(|found| found.into_iter().next().map(|(_, n)| n))
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| tr("Someone"));
                    start.initiator_name = name;
                    let qt3 = qt2.clone();
                    let _ =
                        qt2.queue(move |mut this| this.as_mut().notify_meeting_start(start, qt3));
                });
                return;
            }
        }
        // Teams looks the scheduled meeting up in your calendar (its
        // calendar-service check). One that isn't in the range loaded here
        // (an invitation that came after it loaded, or another week shown)
        // is looked up around now first; a failed lookup counts as found,
        // as in Teams.
        static LOOKED_UP: OnceLock<std::sync::Mutex<HashMap<String, Option<serde_json::Value>>>> =
            OnceLock::new();
        let thread_enc = start
            .thread_id
            .replace(':', "%3a")
            .replace('@', "%40")
            .to_lowercase();
        let in_calendar = |e: &serde_json::Value| {
            e["join_url"]
                .as_str()
                .is_some_and(|u| u.to_lowercase().contains(&thread_enc))
        };
        let mut looked_up: Option<Option<serde_json::Value>> = None;
        if start.scheduled {
            let calendar: Vec<serde_json::Value> =
                serde_json::from_str(&calendar::events_json()).unwrap_or_default();
            if !calendar.iter().any(in_calendar) {
                let known = LOOKED_UP
                    .get_or_init(Default::default)
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&start.call_id));
                match known {
                    Some(found) => looked_up = Some(found),
                    None => {
                        let qt2 = qt.clone();
                        let thread_enc = thread_enc.clone();
                        runtime().spawn(async move {
                            let now = jiff::Timestamp::now();
                            let fmt = teams_cli::clock::iso_secs;
                            let found = async {
                                let client = TeamsClient::new().await?;
                                api::calendar::calendar_view(&client, &fmt(now - teams_cli::clock::days(1)), &fmt(now + teams_cli::clock::days(1))).await
                            }
                            .await;
                            let entry = match found {
                                Ok(events) => events
                                    .iter()
                                    .map(|e| serde_json::to_value(e).unwrap_or_default())
                                    .find(|e| e["join_url"].as_str().is_some_and(|u| u.to_lowercase().contains(&thread_enc)))
                                    .unwrap_or(serde_json::Value::Null),
                                Err(e) => {
                                    tracing::warn!("meeting start: calendar lookup failed, assuming it's there: {}", short_error(&e));
                                    serde_json::json!({})
                                }
                            };
                            let found = entry.get("id").is_some();
                            tracing::info!(found = !entry.is_null(), "meeting start: looked the meeting up in the calendar");
                            if let Ok(mut m) = LOOKED_UP.get_or_init(Default::default).lock() {
                                m.insert(start.call_id.clone(), Some(entry));
                            }
                            let qt3 = qt2.clone();
                            let _ = qt2.queue(move |mut this| {
                                // The calendar shown hasn't got it yet: reload it.
                                if found {
                                    calendar::refresh();
                                }
                                this.as_mut().notify_meeting_start(start, qt3)
                            });
                        });
                        return;
                    }
                }
            }
        }
        self.as_mut().reload_chats();
        let first = SHOWN
            .get_or_init(Default::default)
            .lock()
            .map(|mut s| s.insert(start.call_id.clone()))
            .unwrap_or(false);
        let mine = self
            .rust()
            .my_mri
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&start.initiator));
        let in_it = !calling::call_state().is_empty()
            && calling::call_thread_id().to_string() == start.thread_id;
        // Settings ▸ Notifications ▸ Meet now start notifications (off by
        // default, as in Teams), unless everything is muted. A scheduled
        // meeting: Meeting start notifications (on by default).
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        let banners_on = (if start.scheduled {
            prefs.meeting_start
        } else {
            prefs.meet_now
        }) && !prefs.mute_all;
        if start.scheduled {
            // Teams' live-meeting checks: the meeting is in your calendar
            // (by its thread), from 15 minutes before its start to 5 after
            // its end, and you didn't decline it.
            let calendar: Vec<serde_json::Value> =
                serde_json::from_str(&calendar::events_json()).unwrap_or_default();
            let now = jiff::Timestamp::now();
            let fetched = looked_up.clone().flatten();
            // Not found by the lookup (null): not in your calendar.
            let lookup_missed = fetched.as_ref().is_some_and(|v| v.is_null());
            let event = calendar
                .iter()
                .find(|e| in_calendar(e))
                .or(fetched.as_ref().filter(|v| v.is_object()));
            let at = |e: &serde_json::Value, k: &str| {
                e[k].as_str().and_then(teams_cli::clock::parse_instant)
            };
            let ok = match event {
                Some(e) => {
                    let declined = e["response"].as_str() == Some("declined");
                    let window = at(e, "start_utc")
                        .zip(at(e, "end_utc"))
                        .is_none_or(|(s, en)| {
                            now >= s - jiff::SignedDuration::from_mins(15)
                                && now <= en + jiff::SignedDuration::from_mins(5)
                        });
                    !declined && window
                }
                None => !lookup_missed,
            };
            let declined = start.rsvp.to_ascii_lowercase().contains("decline");
            tracing::info!(thread = %start.thread_id, ok, declined, rsvp = %start.rsvp, "scheduled meeting started");
            if !ok || declined {
                return;
            }
            // The live meeting join bar (Show meeting join bar).
            if prefs.join_bar && !in_it && !mine {
                let mut live: Vec<serde_json::Value> =
                    serde_json::from_str(&calendar::live_meetings_json()).unwrap_or_default();
                live.retain(|m| m["threadId"].as_str() != Some(start.thread_id.as_str()));
                live.push(serde_json::json!({
                    "threadId": start.thread_id, "callId": start.call_id,
                    "subject": if start.subject.is_empty() { event.and_then(|e| e["subject"].as_str()).map(str::to_string).unwrap_or_else(|| tr("(No title)")) } else { start.subject.clone() },
                    "joinUrl": if start.join_url.is_empty() { event.and_then(|e| e["join_url"].as_str()).unwrap_or_default() } else { &start.join_url },
                    "start": event.and_then(|e| e["start_utc"].as_str()).unwrap_or_default(),
                    "end": event.and_then(|e| e["end_utc"].as_str()).unwrap_or_default(),
                    // For Teams' "Live meetings" dialog: the card's location,
                    // "{organizer} invited you", your answer (its bar), how
                    // long the call has run and who started it.
                    "location": event.and_then(|e| e["location"].as_str()).unwrap_or_default(),
                    "organizer": event.and_then(|e| e["organizer"].as_str()).unwrap_or_default(),
                    "isOrganizer": event.and_then(|e| e["is_organizer"].as_bool()).unwrap_or(false),
                    "response": event.and_then(|e| e["response"].as_str()).unwrap_or_default(),
                    "showAs": event.and_then(|e| e["show_as"].as_str()).unwrap_or_default(),
                    "startedAt": teams_cli::clock::rfc3339(now),
                    "initiator": start.initiator, "initiatorName": start.initiator_name,
                }));
                let live = serde_json::Value::Array(live).to_string();
                CALENDAR.with(|c| c.set_live_meetings_json(QString::from(live.as_str())));
            }
        }
        let muted = chat_muted(&self.rust().chats, &start.thread_id);
        if !first || mine || in_it || !banners_on || muted {
            return;
        }
        let availability = self
            .rust()
            .my_mri
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        let decision = toast_decision(&availability, presenting, false);
        if decision == Toast::Drop {
            return;
        }
        let chat_name = self
            .rust()
            .chats
            .iter()
            .find(|c| c["id"].as_str() == Some(start.thread_id.as_str()))
            .and_then(|c| c["name"].as_str().map(str::to_string))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| tr("(No title)"));
        let who = if start.initiator_name.is_empty() {
            tr("Someone")
        } else {
            start.initiator_name.clone()
        };
        // A scheduled meeting is named by its subject; Teams' string is
        // "{{meetingCaller}} started the meeting", its actions Join and Chat.
        let chat_name = if start.scheduled && !start.subject.is_empty() {
            start.subject.clone()
        } else {
            chat_name
        };
        let (title, body) = if decision == Toast::Redacted {
            (tr("You have a new notification"), String::new())
        } else if start.scheduled {
            (
                chat_name.clone(),
                tr("%1 started the meeting").replace("%1", &who),
            )
        } else {
            (
                chat_name.clone(),
                tr("%1 started a meeting").replace("%1", &who),
            )
        };
        let second = if start.scheduled {
            ("chat", tr("Chat"))
        } else {
            ("message", tr("Message"))
        };
        let chat_id = start.thread_id.clone();
        let (scheduled, join_url) = (start.scheduled, start.join_url.clone());
        if banners_available() {
            // Teams' meeting-started banner (notifications-app `st`): on
            // screen 20 seconds, with Join and Message (Chat for a
            // scheduled meeting).
            let banner = serde_json::json!({
                "id": format!("msn:{}", start.call_id),
                "kind": "msn",
                "title": title, "text": body,
                "chatId": chat_id, "chatName": chat_name,
                "joinUrl": start.join_url,
                "senderMri": start.initiator, "senderName": who,
                "seconds": 20,
                // Teams' meeting-started sound (its MeetingStarted toast sound).
                "silent": !prefs.sound || !prefs.call_sounds,
                "sound": "teams_meet_up_reminder",
                "actions": [{ "id": "join", "label": tr("Join") }, { "id": second.0, "label": second.1 }],
            });
            self.as_mut()
                .banner_requested(QString::from(banner.to_string().as_str()));
            return;
        }
        let mut toast = crate::notify_bus::Toast::new(title, body)
            .action("join", &tr("Join"))
            .action(second.0, &second.1)
            .action("default", &tr("Open"));
        toast.category = Some("call");
        crate::notify_bus::spawn_show(
            toast,
            Some(Box::new(move |action| {
                let join = action == "join";
                if join || action == "message" || action == "chat" || action == "default" {
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(chat_name.as_str()),
                        );
                        this.as_mut().activate_requested();
                        if join {
                            if scheduled && !join_url.is_empty() {
                                CALL.with(|call| {
                                    call.prejoin_requested(
                                        QString::from(join_url.as_str()),
                                        QString::from(chat_name.as_str()),
                                    )
                                });
                            } else {
                                CALL.with(|call| call.join_group_call());
                            }
                        }
                    });
                }
            })),
        );
    }

    /// "Team > Channel" for a channel id, from the teams list.
    pub(super) fn channel_label(&self, id: &str) -> String {
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        teams
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|t| {
                let ch = t["channels"].as_array()?.iter().find(|c| c["id"] == id)?;
                Some(format!(
                    "{} > {}",
                    t["name"].as_str().unwrap_or_default(),
                    ch["name"].as_str().unwrap_or_default()
                ))
            })
            .unwrap_or_default()
    }

    pub(super) fn on_typing(mut self: Pin<&mut Self>, t: teams_cli::event_hub::Typing) {
        tracing::info!(
            stopped = t.stopped,
            named = !t.sender_name.is_empty(),
            "typing event"
        );
        let chat = self.rust().current_chat_id.to_string();
        let mine = self
            .rust()
            .my_mri
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&t.sender_mri))
            || (t.sender_mri.is_empty() && t.sender_name == self.rust().user_name.to_string());
        // Teams shows no typing indicator in channels, nor in chats above
        // its roster limit.
        if t.conversation_id != chat
            || mine
            || chat.ends_with("@thread.tacv2")
            || api::messages::roster_size(&chat).is_some_and(|n| n > api::messages::MAX_ROSTER)
        {
            return;
        }
        let key = if t.sender_mri.is_empty() {
            t.sender_name.clone()
        } else {
            t.sender_mri.to_ascii_lowercase()
        };
        // The name: the event's, else the person's (Teams resolves it from
        // the MRI); looked up first if not yet known.
        let name = if !t.sender_name.is_empty() {
            Some(t.sender_name.clone())
        } else {
            api::messages::cached_name(&t.sender_mri)
        };
        let Some(name) = name else {
            if t.stopped || t.sender_mri.is_empty() {
                return;
            }
            let qt = self.qt_thread();
            let one_on_one = chat.ends_with("@unq.gbl.spaces");
            let fallback = self.rust().current_chat_name.to_string();
            runtime().spawn(async move {
                let found = match TeamsClient::new().await {
                    Ok(client) => api::messages::person_name(&client, &t.sender_mri).await,
                    Err(_) => None,
                };
                // A 1:1 chat's other member is the one the chat is named after.
                let Some(name) = found.or_else(|| one_on_one.then_some(fallback)) else {
                    return;
                };
                let _ = qt.queue(move |mut this| {
                    this.as_mut().on_typing(teams_cli::event_hub::Typing {
                        sender_name: name,
                        ..t
                    })
                });
            });
            return;
        };
        let now = std::time::Instant::now();
        let typers = &mut self.as_mut().rust_mut().typers;
        typers.retain(|x| x.key != key && x.until > now);
        if !t.stopped {
            typers.push(Typer {
                key,
                name,
                until: now + std::time::Duration::from_secs(TYPING_TTL_SECS),
            });
        }
        self.as_mut().refresh_typing();
    }

    /// A message from someone typing ends their typing (Teams: any other
    /// message from that user removes them); the others stay.
    pub(super) fn typer_posted(mut self: Pin<&mut Self>, m: &teams_cli::event_hub::PushedMessage) {
        if m.conversation_id != self.rust().current_chat_id.to_string() {
            return;
        }
        let mri = m.sender_mri.to_ascii_lowercase();
        let before = self.rust().typers.len();
        self.as_mut()
            .rust_mut()
            .typers
            .retain(|x| x.key != mri && x.key != m.sender_name);
        if self.rust().typers.len() != before {
            self.as_mut().refresh_typing();
        }
    }

    /// Show who is typing, as Teams words it; when the last typer leaves,
    /// the line stays 3 s more. Expired typers drop off on their own.
    pub(super) fn refresh_typing(mut self: Pin<&mut Self>) {
        let now = std::time::Instant::now();
        self.as_mut().rust_mut().typers.retain(|x| x.until > now);
        let names: Vec<String> = self.rust().typers.iter().map(|x| x.name.clone()).collect();
        let generation = self.rust().typing_generation + 1;
        self.as_mut().rust_mut().typing_generation = generation;
        let qt = self.qt_thread();
        if names.is_empty() {
            runtime().spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(3000)).await;
                let _ = qt.queue(move |mut this| {
                    if this.rust().typing_generation == generation {
                        this.as_mut().set_typing_text(QString::default());
                        this.as_mut().set_typing_avatar(QString::default());
                        this.as_mut().set_typing_avatar_id(QString::default());
                    }
                });
            });
            return;
        }
        let text = typing_text(&names);
        if let Some(latest) = self.rust().typers.last().cloned() {
            let id = teams_cli::identity::work_object_id(&latest.key).unwrap_or_default();
            self.as_mut().set_typing_avatar_id(QString::from(id));
            self.as_mut()
                .set_typing_avatar(QString::from(latest.name.as_str()));
        }
        self.as_mut().set_typing_text(QString::from(text.as_str()));
        // Wake when the next typer expires.
        let next = self
            .rust()
            .typers
            .iter()
            .map(|x| x.until)
            .min()
            .unwrap_or(now);
        runtime().spawn(async move {
            tokio::time::sleep(next.saturating_duration_since(std::time::Instant::now())).await;
            let _ = qt.queue(move |mut this| {
                if this.rust().typing_generation == generation {
                    this.as_mut().refresh_typing();
                }
            });
        });
    }

    /// Teams 26304's status-note editor (async-entry `rC`, TASK-0439):
    /// "@" alone asks its top-N people (`zeroStateSuggestions`), anything
    /// longer its people search with the query as typed, "@" included
    /// (`searchPeoplePickerSuggestionsInSubstrate`, the statusNote
    /// scenario: middle-tier searchV2 `source=statusNote`).
    pub fn note_mention_people(mut self: Pin<&mut Self>, query: &QString) {
        let q = query.to_string();
        let generation = self.rust().note_people_generation + 1;
        self.as_mut().rust_mut().note_people_generation = generation;
        let (my_mail, my_name) = (
            self.rust().user_mail.to_string(),
            self.rust().user_name.to_string(),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let people: Vec<serde_json::Value> = if client.is_personal() {
                    // (A personal account's note searches the directory
                    // from two characters, as before.)
                    let term = q.trim_start_matches(['@', '\u{FF20}']).trim().to_string();
                    if term.chars().count() < 2 {
                        Vec::new()
                    } else {
                        api::directory::search_directory(&client, &term, true)
                            .await?
                            .into_iter()
                            .map(|p| json!({ "mri": teams_cli::identity::work_user_mri(&p.id), "name": p.name, "mail": p.mail }))
                            .collect()
                    }
                } else if q == "@" || q == "\u{FF20}" {
                    let me = client.object_id().unwrap_or_default();
                    api::search::zero_state_mentions(&me, &my_mail, &my_name)
                        .await?
                        .into_iter()
                        .map(|p| json!({ "mri": teams_cli::identity::work_user_mri(p["oid"].as_str().unwrap_or_default()), "name": p["name"], "mail": p["mail"] }))
                        .collect()
                } else {
                    api::contacts::status_note_people(&client, &q)
                        .await?
                        .into_iter()
                        .map(|c| json!({ "mri": c.mri, "name": c.name, "mail": c.mail }))
                        .collect()
                };
                anyhow::Ok(people)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // A newer query has been typed since.
                if this.rust().note_people_generation != generation {
                    return;
                }
                let people = match result {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::warn!("status note people failed: {}", short_error(&e));
                        Vec::new()
                    }
                };
                let v = json!({ "query": q, "people": people });
                this.as_mut()
                    .set_note_people_json(QString::from(v.to_string().as_str()));
            });
        });
    }

    pub fn start_external_chat(mut self: Pin<&mut Self>, mri: &QString, name: &QString) {
        let (mri, name) = (mri.to_string(), name.to_string());
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            return;
        };
        // (A personal account starts every chat this way, with work users
        // too.)
        let personal = self.rust().personal_account;
        let allowed = teams_cli::identity::is_consumer_mri(&mri)
            || (personal && teams_cli::identity::is_person_mri(&mri));
        if !allowed {
            return;
        }
        self.as_mut().set_busy(true);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::start_external_chat(&client, &me, &mri).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_busy(false);
                match result {
                    Ok(id) => {
                        tracing::info!("chat with a Teams free user started");
                        this.as_mut().select_chat(
                            &QString::from(id.as_str()),
                            &QString::from(name.as_str()),
                        );
                        this.as_mut().group_chat_created(QString::from(id.as_str()));
                        this.as_mut().reload_chats();
                    }
                    Err(e) if api::is_chat_refused(&e) => this.as_mut().new_chat_refused(),
                    Err(e) => this
                        .as_mut()
                        .set_status_text(QString::from(short_error(&e).as_str())),
                }
            });
        });
    }

    pub fn open_chat_with(self: Pin<&mut Self>, oid: &QString, name: &QString) {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.object_id())
        else {
            return;
        };
        let id = api::directory::one_on_one_chat_id(&me, &oid.to_string());
        self.select_chat(&QString::from(id.as_str()), name);
    }

    pub fn one_on_one_chat_id(&self, oid: &QString) -> QString {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.object_id())
        else {
            return QString::default();
        };
        QString::from(api::directory::one_on_one_chat_id(&me, &oid.to_string()).as_str())
    }

    pub fn create_meeting_private_chat(self: Pin<&mut Self>, oids: &QString) {
        let asked = oids.to_string();
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            return;
        };
        let mut members = vec![me];
        members.extend(
            asked
                .split(',')
                .map(str::trim)
                .filter(|o| !o.is_empty())
                .map(teams_cli::identity::user_mri),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::create_group_chat(&client, &members, "").await
            }
            .await;
            let id = match result {
                Ok(id) => id,
                Err(e) => {
                    tracing::warn!("meeting chat tab: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().meeting_private_chat_created(
                    QString::from(asked.as_str()),
                    QString::from(id.as_str()),
                );
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn send_quick_message(self: Pin<&mut Self>, target: &QString, text: &QString) {
        let (target, text) = (target.to_string(), text.to_string().trim().to_string());
        if text.is_empty() || target.is_empty() {
            return;
        }
        let current = self.rust().current_chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let chat = if target.starts_with("19:") {
                    target.clone()
                } else {
                    let me = client
                        .self_mri()
                        .ok_or_else(|| anyhow::anyhow!("not signed in"))?;
                    api::ensure_one_on_one_chat(&client, &me, &target).await?
                };
                api::send_message_with_client(&client, &chat, &text).await?;
                anyhow::Ok(chat)
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(chat) => {
                    // The open chat shows it (the compose box is untouched).
                    if chat == current && this.rust().current_chat_id.to_string() == chat {
                        this.as_mut().reload_messages();
                    }
                    CALL.with(|call| call.call_action_done(QString::from("quick"), true));
                }
                Err(e) => {
                    tracing::warn!("quick message failed: {}", short_error(&e));
                    CALL.with(|call| call.call_action_done(QString::from("quick"), false));
                }
            });
        });
    }

    pub fn edit_message(self: Pin<&mut Self>, message_id: &QString, text: &QString) {
        let (id, text) = (message_id.to_string(), text.to_string());
        if text.trim().is_empty() {
            return;
        }
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move { api::messages::edit_message(&client, &chat, &id, &text).await })
        });
    }

    pub fn set_thread_read(
        self: Pin<&mut Self>,
        root_id: &QString,
        change: &QString,
        newest_reply: &QString,
    ) {
        use api::msgactions::HorizonChange;
        let id = root_id.to_string();
        let newest = newest_reply.to_string().parse::<i64>().unwrap_or(0);
        let change = match (change.to_string().as_str(), newest) {
            ("clear", _) => HorizonChange::ClearBookmark,
            ("read", n) if n > 0 => HorizonChange::ReadTo(n),
            ("unread", n) if n > 0 => HorizonChange::UnreadFrom(n),
            _ => return,
        };
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move {
                api::msgactions::set_thread_horizon(&client, &chat, &id, change).await
            })
        });
    }

    pub fn set_thread_following(self: Pin<&mut Self>, root_id: &QString, follow: bool) {
        let id = root_id.to_string();
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(
                async move { api::msgactions::set_following(&client, &chat, &id, follow).await },
            )
        });
    }

    pub fn edit_message_rich(
        self: Pin<&mut Self>,
        message_id: &QString,
        editor_html: &QString,
        quote_json: &QString,
        media_json: &QString,
    ) {
        let id = message_id.to_string();
        // The emoticons, custom emoji and pictures in the box go out in
        // Teams' own form (the edit form gave them back; the picker adds).
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        if html.trim().is_empty() {
            return;
        }
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move {
                api::messages::edit_message_html(
                    &client,
                    &chat,
                    &id,
                    &html,
                    quote.as_ref(),
                    Some(&mentions),
                )
                .await
            })
        });
    }

    pub fn edit_message_with(
        mut self: Pin<&mut Self>,
        message_id: &QString,
        editor_html: &QString,
        quote_json: &QString,
        media_json: &QString,
        extras_json: &QString,
    ) {
        let id = message_id.to_string();
        let x: serde_json::Value =
            serde_json::from_str(&extras_json.to_string()).unwrap_or_default();
        let strs = |v: &serde_json::Value, k: &str| -> Vec<String> {
            v.get(k)
                .and_then(|a| a.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (mut html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut extras = api::messages::EditExtras {
            importance: x
                .get("importance")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            removed_files: x
                .get("removedFiles")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|u| u.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            loop_component: x
                .get("loop")
                .and_then(|l| serde_json::from_value::<api::outbox::LoopEmbed>(l.clone()).ok())
                .filter(|l| !l.component_url.is_empty() && !l.card_client_id.is_empty()),
            // The message's own Loop components and clips taken out, and a
            // post's composer fields (TASK-0265).
            removed_loops: strs(&x, "removedLoops"),
            removed_clips: strs(&x, "removedClips"),
            subject: x
                .get("subject")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().chars().take(250).collect()),
            reply_permission: x
                .get("replyPermission")
                .and_then(|v| v.as_str())
                .filter(|v| matches!(*v, "Everyone" | "AuthorAndOwners"))
                .map(str::to_string),
            post: x.get("post").and_then(|v| v.as_bool()).unwrap_or(false),
            cross_channels: x.get("crossChannels").and_then(|v| v.as_array()).map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str())
                    .filter(|c| c.ends_with("@thread.tacv2"))
                    .map(str::to_string)
                    .collect()
            }),
            team_id: x
                .get("teamId")
                .and_then(|v| v.as_str())
                .filter(|t| t.ends_with("@thread.tacv2"))
                .unwrap_or_default()
                .to_string(),
            ..Default::default()
        };
        // A clip recorded in the edit goes before the text, as a send puts
        // it (Teams' AMSVideo), and the message refers to its object.
        let clip = x.get("clip").cloned().unwrap_or_default();
        let clip_id = clip["id"].as_str().unwrap_or_default().to_string();
        if !clip_id.is_empty() {
            let url = clip["url"].as_str().unwrap_or_default().to_string();
            let ok_id = clip_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-');
            let Some(base) = url
                .split_once("/v1/objects/")
                .map(|(b, _)| b.to_string())
                .filter(|_| ok_id && api::messages::is_ams_url(&url))
            else {
                return;
            };
            html = api::video_clips::clip_html(
                &base,
                &clip_id,
                &api::video_clips::new_card_id(),
                clip["duration"].as_f64().unwrap_or(0.0).max(0.0) as u64,
                clip["width"].as_u64().unwrap_or(1280) as u32,
                clip["height"].as_u64().unwrap_or(720) as u32,
            ) + &html;
            extras.ams_references = vec![clip_id];
        }
        let lines: Vec<String> = x
            .get("files")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let kept_files = x.get("keptFiles").and_then(|v| v.as_u64()).unwrap_or(0);
        if html.trim().is_empty()
            && lines.is_empty()
            && kept_files == 0
            && extras.loop_component.is_none()
        {
            return;
        }
        if !lines.is_empty() {
            self.as_mut().set_busy(true);
        }
        let busy = !lines.is_empty();
        let at = id.clone();
        let qt = self.qt_thread();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move {
                // New files as a send makes them: uploaded to your chat
                // files (a channel's folder for a channel), or a cloud
                // file shared with the chat.
                for l in &lines {
                    let entry = match l.strip_prefix("cloud:") {
                        Some(j) => {
                            let f: api::cloud_attach::CloudFile = serde_json::from_str(j)?;
                            api::cloud_attach::send_record(&client, &chat, &f).await
                        }
                        None => {
                            let p = crate::link_gate::file_url_to_path(l);
                            api::files::upload_for_chat(&client, &chat, &p).await
                        }
                    };
                    match entry {
                        Ok(e) => extras.added_files.push(e),
                        Err(e) => {
                            if busy {
                                let _ = qt.queue(|mut this| this.as_mut().set_busy(false));
                            }
                            return Err(e);
                        }
                    }
                }
                let r = api::messages::edit_message_with(
                    &client,
                    &chat,
                    &id,
                    &html,
                    quote.as_ref(),
                    Some(&mentions),
                    &extras,
                )
                .await;
                if busy {
                    let _ = qt.queue(|mut this| this.as_mut().set_busy(false));
                }
                r
            })
        });
    }

    pub fn delete_message(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        deleted_here()
            .lock()
            .unwrap()
            .insert(id.clone(), std::time::Instant::now());
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move { api::messages::delete_message(&client, &chat, &id).await })
        });
    }

    /// Undo a delete made in this session (Teams' Undo on the tombstone).
    pub fn undo_delete_message(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        deleted_here().lock().unwrap().remove(&id);
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move { api::messages::undelete_message(&client, &chat, &id).await })
        });
    }

    /// Run a message change in the open chat, then reload it.
    pub(super) fn message_action<F>(self: Pin<&mut Self>, message_id: &str, act: F)
    where
        F: FnOnce(
                TeamsClient,
                String,
            ) -> std::pin::Pin<
                Box<dyn std::future::Future<Output = anyhow::Result<()>> + Send>,
            > + Send
            + 'static,
    {
        let chat_id = self.chat_of(message_id);
        if chat_id.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let changed = chat_id.clone();
            let result = match TeamsClient::new().await {
                Ok(client) => act(client, chat_id).await,
                Err(e) => Err(e),
            };
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&changed),
                Err(e) => this
                    .as_mut()
                    .set_status_text(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn toggle_reaction(self: Pin<&mut Self>, message_id: &QString, key: &QString, on: bool) {
        let (message_id, key) = (message_id.to_string(), key.to_string());
        let chat_id = self.chat_of(&message_id);
        if chat_id.is_empty() || message_id.is_empty() {
            return;
        }
        // Adding another skin tone of an emoticon we reacted with replaces
        // that one (Teams: one tone per emoticon).
        let replaces: Option<String> = on
            .then(|| {
                let shown: serde_json::Value =
                    serde_json::from_str(&self.shown_json_of(&chat_id)).ok()?;
                let common = api::messages::common_key(&key);
                let m = shown
                    .as_array()?
                    .iter()
                    .find(|m| m["id"].as_str() == Some(message_id.as_str()))?;
                m["reactions"]
                    .as_array()?
                    .iter()
                    .find(|r| {
                        r["mine"].as_bool() == Some(true)
                            && r["key"].as_str() == Some(common)
                            && r["my_key"].as_str() != Some(key.as_str())
                    })
                    .and_then(|r| r["my_key"].as_str().map(str::to_string))
            })
            .flatten();
        // Adding one moves it to the front of Recent, which roams (Teams'
        // addEmojisInRecent).
        let recent = on.then(|| {
            let now: Vec<String> =
                serde_json::from_str(&self.rust().recent_reactions_json.to_string())
                    .unwrap_or_default();
            api::emoticons::note_recent(&now, &key)
        });
        let mut this = self;
        if let Some(r) = &recent {
            let text = serde_json::to_string(r).unwrap_or_default();
            this.as_mut()
                .set_recent_reactions_json(QString::from(text.as_str()));
        }
        let qt = this.qt_thread();
        let changed = chat_id.clone();
        runtime().spawn(async move {
            // One reaction write at a time: the service rejects concurrent
            // changes to a message's emotions.
            static WRITES: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
            let _turn = WRITES.get_or_init(Default::default).lock().await;
            let result = async {
                let client = TeamsClient::new().await?;
                if let Some(old) = &replaces {
                    let wire = api::emoticons::server_key(old);
                    api::messages::set_reaction(&client, &chat_id, &message_id, wire, false)
                        .await?;
                }
                // The service keys a few emoticons differently (Teams' 77708).
                let wire = api::emoticons::server_key(&key);
                api::messages::set_reaction(&client, &chat_id, &message_id, wire, on).await?;
                if let Some(r) = recent
                    && let Err(e) = api::emoticons::set_recent_reactions(&client, &r).await
                {
                    tracing::warn!("recent reactions not saved: {}", short_error(&e));
                }
                anyhow::Ok(())
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&changed),
                Err(e) => {
                    tracing::warn!("reaction not changed: {}", short_error(&e));
                    // A message at the service's size limit takes no more
                    // reactions (413); Teams' words for it.
                    let text = if format!("{e:#}").contains("HTTP 413") {
                        tr("Current message size limit reached. We can't add any more reactions.")
                    } else {
                        short_error(&e)
                    };
                    this.as_mut().set_status_text(QString::from(text.as_str()));
                }
            });
        });
    }

    pub fn user_typing(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let now = std::time::Instant::now();
        if self
            .rust()
            .last_typing_sent
            .is_some_and(|t| now.duration_since(t).as_secs() < TYPING_SEND_INTERVAL_SECS)
        {
            return;
        }
        self.as_mut().rust_mut().last_typing_sent = Some(now);
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::send_typing(&client, &chat_id).await
            }
            .await;
            if let Err(e) = result {
                tracing::debug!("typing indicator failed: {}", short_error(&e));
            }
        });
    }

    /// Show the open chat's new messages a push carried whole (`messages`,
    /// as the service lists them; the push arrived at `arrived`) from the
    /// push, as Teams does, instead of fetching the chat again (TASK-0546):
    /// parsed and their pictures fetched off the GUI thread, then added to
    /// its timeline, drawn and kept on disk, and the chat marked read as a
    /// load would. If they can't be (a message a page would show
    /// differently, no timeline yet) and the push said nothing else
    /// (`complete`, so no fetch was made for it), the chat is fetched.
    pub(super) fn show_from_push(
        self: Pin<&mut Self>,
        chat_id: String,
        messages: Vec<serde_json::Value>,
        complete: bool,
        arrived: std::time::Instant,
    ) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let views = pushed_views(&chat_id, messages).await;
            let _ = qt.queue(move |mut this| {
                // (Another chat opened meanwhile: it loads its own.)
                if this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                let newest = views
                    .as_deref()
                    .and_then(|v| show_pushed(&chat_id, v, arrived));
                let Some(newest) = newest else {
                    if complete {
                        this.as_mut().reload_messages();
                    }
                    return;
                };
                this.as_mut().publish_open_timeline();
                let owner = this.rust().my_mri.clone().unwrap_or_default();
                keep_shown_on_disk(owner, &chat_id);
                if newest.is_some() {
                    this.as_mut().rust_mut().newest_message_id = newest;
                    this.as_mut().mark_current_read();
                }
                tracing::info!(
                    messages = views.as_ref().map_or(0, Vec::len),
                    ms = arrived.elapsed().as_millis() as u64,
                    "shown from the push"
                );
            });
        });
    }

    /// Pushed chat events: `ids` the conversations they changed, `unread`
    /// those of them that got a new message from someone else, and `whole`
    /// the new messages the push carried whole, by chat (the open chat's
    /// are shown from the push, `show_from_push`: when that is all it said
    /// about the chat, it isn't fetched again). The push came at `arrived`.
    pub(super) fn on_chat_push(
        mut self: Pin<&mut Self>,
        ids: Vec<String>,
        unread: Vec<String>,
        whole: Vec<teams_cli::event_hub::WholeMessages>,
        arrived: std::time::Instant,
    ) {
        // Waiting in a lobby whose chat already exists: the first push of
        // the lobby chat thread is how its messages reach us (no
        // conversationUpdate then); a meeting thread that is the lobby's
        // chat (meetingChatType "lobby") becomes the call's lobby chat.
        if calling::call_state().to_string() == "lobby" && calling::call_lobby_thread().is_empty() {
            let main = calling::call_thread_id().to_string();
            let candidates: Vec<String> = ids
                .iter()
                .filter(|i| i.starts_with("19:meeting_") && **i != main)
                .cloned()
                .collect();
            if !candidates.is_empty() {
                let qt = self.qt_thread();
                runtime().spawn(async move {
                    let Ok(client) = TeamsClient::new().await else {
                        return;
                    };
                    for id in candidates {
                        let url = format!(
                            "{}/v1/threads/{}?view=msnp24Equivalent",
                            client.chat_service_url(),
                            id
                        );
                        let Ok(resp) = client.chat_get(&url).await else {
                            continue;
                        };
                        let Ok(v) = resp.json::<serde_json::Value>().await else {
                            continue;
                        };
                        if v.pointer("/properties/meetingChatType")
                            .and_then(|t| t.as_str())
                            == Some("lobby")
                        {
                            tracing::info!("lobby chat thread from a chat push");
                            let _ = qt.queue(move |_| {
                                if calling::call_lobby_thread().is_empty() {
                                    calling::set_call_lobby_thread(QString::from(id.as_str()));
                                }
                            });
                            break;
                        }
                    }
                });
            }
        }
        let current = self.rust().current_chat_id.to_string();
        let mut shown_whole = false;
        if let Some(w) = whole.into_iter().find(|w| w.conversation_id == current) {
            shown_whole = w.complete;
            self.as_mut()
                .show_from_push(current.clone(), w.messages, w.complete, arrived);
        }
        let mut list_changed = false;
        // New notifications: refresh Activity (and its badge).
        if ids.iter().any(|i| api::activity::is_feed_conversation(i)) {
            CHAT.with(|b| b.load_activity());
        }
        // Followed threads, Saved or Mentions changed: the list's Quick
        // views recount.
        if ids
            .iter()
            .any(|i| i == "48:threads" || i == "48:saved" || i == "48:mentions")
        {
            let v = self.rust().quick_views_version.wrapping_add(1);
            self.as_mut().set_quick_views_version(v);
        }
        // A reminder set, changed or come due (Teams' reminders slice
        // follows its 48:reminders stream live).
        if ids.iter().any(|i| i == "48:reminders") {
            CHAT.with(|b| b.load_reminders());
        }
        for id in ids.iter().filter(|i| !i.starts_with("48:")) {
            let channel = id.split(';').next().unwrap_or_default().to_string();
            let open: Vec<String> = self
                .rust()
                .thread_windows
                .iter()
                .filter(|t| window_channel(t) == channel.as_str())
                .cloned()
                .collect();
            for t in open {
                self.as_mut().reload_thread_window(t);
            }
        }
        let mut reload = false;
        // (a personal account's Activity thread is the feed, not a chat)
        for id in ids
            .into_iter()
            .filter(|i| !i.starts_with("48:") && !api::activity::is_feed_conversation(i))
        {
            // It changed: a read-back of its unread state taken before
            // this push no longer holds (UnreadChats::apply_read_back).
            self.as_mut().rust_mut().unread.touch(&id);
            // A thread's push names "<channel>;messageid=<post>": the open
            // channel shows its replies (and, in the Threads layout, their
            // counts and replies also sent to the channel).
            if id == current || id.split(';').next() == Some(current.as_str()) {
                reload |= !(shown_whole && id == current);
            } else if unread.contains(&id) {
                list_changed |= self.as_mut().rust_mut().unread.insert(id);
            } else if id.starts_with("19:")
                && !id.contains(';')
                && !id.ends_with("@thread.tacv2")
                && !id.ends_with("@thread.skype")
            {
                // A chat's properties changed (a hide or unhide, its read
                // horizon, Mark as unread on another device): its unread
                // state is read back once the pushes settle.
                if let Ok(mut s) = unread_to_check().lock() {
                    s.insert(id);
                }
            }
        }
        if reload {
            self.as_mut().reload_messages();
        }
        if list_changed {
            self.as_mut().publish_chats();
        }
        self.as_mut().reload_chats_soon();
    }

    /// Reload the chat list once pushes settle: a burst of them (another
    /// client hiding hundreds of chats in a row, each pushing conversation
    /// updates) reads and publishes the list a few times, not once per
    /// push. It waits for a quiet moment, never longer than
    /// `CHAT_RELOAD_MAX_WAIT` after the first push.
    pub(super) fn reload_chats_soon(self: Pin<&mut Self>) {
        static PENDING: AtomicBool = AtomicBool::new(false);
        static LAST_MS: AtomicU64 = AtomicU64::new(0);
        let now_ms = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or_default()
        };
        LAST_MS.store(now_ms(), Ordering::SeqCst);
        if PENDING.swap(true, Ordering::SeqCst) {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let first = now_ms();
            loop {
                tokio::time::sleep(CHAT_RELOAD_QUIET).await;
                let now = now_ms();
                let quiet = now.saturating_sub(LAST_MS.load(Ordering::SeqCst));
                let waited = now.saturating_sub(first);
                if quiet >= CHAT_RELOAD_QUIET.as_millis() as u64
                    || waited >= CHAT_RELOAD_MAX_WAIT.as_millis() as u64
                {
                    break;
                }
            }
            let _ = qt.queue(|mut this| {
                PENDING.store(false, Ordering::SeqCst);
                this.as_mut().reload_chats();
                this.as_mut().check_unread();
            });
        });
    }

    /// Take the chat service's unread state for the chats whose properties
    /// changed (`unread_to_check`): marked unread or read on another device
    /// shows here too, as in Teams. Chats beyond the service's latest
    /// hundred keep theirs.
    pub(super) fn check_unread(self: Pin<&mut Self>) {
        let ids: Vec<String> = match unread_to_check().lock() {
            Ok(mut s) => s.drain().collect(),
            Err(_) => return,
        };
        if ids.is_empty() {
            return;
        }
        // Where each chat stood as the request went out.
        let marks = self.rust().unread.marks(ids);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::messages::chat_unread_states(&client).await
            }
            .await;
            let states: HashMap<String, bool> = match result {
                Ok(s) => s.into_iter().collect(),
                Err(e) => {
                    tracing::warn!("unread state failed: {}", short_error(&e));
                    return;
                }
            };
            let _ = qt.queue(move |mut this| {
                let current = this.rust().current_chat_id.to_string();
                if this
                    .as_mut()
                    .rust_mut()
                    .unread
                    .apply_read_back(marks, &states, &current)
                {
                    this.as_mut().publish_chats();
                }
            });
        });
    }

    /// Reload the chat list quietly (new chats, new order), keeping unread
    /// flags. Pushes arriving while a reload runs are folded into it.
    pub(super) fn reload_chats(self: Pin<&mut Self>) {
        static RUNNING: AtomicBool = AtomicBool::new(false);
        static AGAIN: AtomicBool = AtomicBool::new(false);
        if RUNNING.swap(true, Ordering::SeqCst) {
            AGAIN.store(true, Ordering::SeqCst);
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let started = std::time::Instant::now();
            let result = load_overview().await;
            let read_ms = started.elapsed().as_millis() as u64;
            let _ = qt.queue(move |mut this| {
                RUNNING.store(false, Ordering::SeqCst);
                match result {
                    Ok((_, chats)) => {
                        let shown = std::time::Instant::now();
                        this.as_mut().rust_mut().chats = chats;
                        this.as_mut().publish_chats();
                        tracing::info!(
                            read_ms,
                            publish_ms = shown.elapsed().as_millis() as u64,
                            "chat list reloaded"
                        );
                    }
                    Err(e) => tracing::warn!("chat list reload failed: {}", short_error(&e)),
                }
                if AGAIN.swap(false, Ordering::SeqCst) {
                    this.as_mut().reload_chats();
                }
            });
        });
    }

    pub fn refresh(mut self: Pin<&mut Self>) {
        // (Also at start: an account signed in before the policy came is
        // refused now, before anything is read.)
        if self.as_mut().refuse_by_policy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_status_text(QString::from(tr("Loading…")));
        // The chat list as last shown, until the overview's is in.
        if self.rust().chats.is_empty()
            && let Some(path) = kept_chat_list_path()
            && let Some(me) = config_self_mri()
            && let Some(kept) = read_kept_chat_list(&path, &me)
        {
            self.as_mut().set_chats_json(QString::from(kept.as_str()));
        }
        let qt = self.qt_thread();
        // The start's first load, begun before the window was made
        // (prefetch_overview), when there is one.
        let prefetched = OVERVIEW_PREFETCH
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        runtime().spawn(async move {
            let started = std::time::Instant::now();
            let result = match prefetched {
                Some(load) => load
                    .await
                    .unwrap_or_else(|e| Err(anyhow::anyhow!("overview load: {e}"))),
                None => load_overview().await,
            };
            tracing::info!(
                ok = result.is_ok(),
                read_ms = started.elapsed().as_millis() as u64,
                "overview loaded"
            );
            // Your End-to-end encrypted calls setting (Teams reads it at
            // start): 1:1 calls ask for E2EE while it is on.
            runtime().spawn(async {
                if let Ok(client) = TeamsClient::new().await
                    && let Ok(on) = api::preferences::e2ee_calls_enabled(&client).await
                {
                    tracing::info!(on, "end-to-end encrypted calls setting");
                    teams_cli::calling::webrtc_audio::set_prefer_e2ee(on);
                }
            });
            if let Err(e) = &result {
                tracing::warn!("overview failed: {}", short_error(e));
            }
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_busy(false);
                match result {
                    Ok((name, chats)) => {
                        this.as_mut().rust_mut().reload_after_renewal = false;
                        this.as_mut().rust_mut().renewed_after_refusal = false;
                        // Signed out meanwhile (the start's silent renewal
                        // found the browser session ended, or the user
                        // signed out): this load is of no use any more.
                        if !this.rust().has_credentials {
                            tracing::info!("overview dropped: signed out while it read");
                            return;
                        }
                        this.as_mut().set_signed_in(true);
                        let personal = teams_cli::config::Config::load()
                            .ok()
                            .and_then(|c| c.identity().map(|i| i.is_personal()))
                            .unwrap_or(false);
                        this.as_mut().set_personal_account(personal);
                        this.as_mut().load_meeting_limits();
                        this.as_mut().set_user_name(QString::from(name.as_str()));
                        this.as_mut().load_profile();
                        this.as_mut().load_engagement();
                        let cfg = teams_cli::config::Config::load().ok();
                        // This device's accounts (Teams' Accounts and orgs).
                        if let Some(c) = &cfg
                            && let Some(upn) = c.user_principal_name()
                        {
                            let me = teams_cli::config::profile().unwrap_or_default();
                            let org = teams_cli::config::accounts()
                                .into_iter()
                                .find(|a| a.profile == me)
                                .map(|a| a.org)
                                .unwrap_or_default();
                            let _ = teams_cli::config::record_account(Some(
                                teams_cli::config::Account {
                                    upn,
                                    name: c.display_name().unwrap_or_default(),
                                    object_id: c.object_id().unwrap_or_default(),
                                    org,
                                    kind: c.identity().map(|i| i.kind).unwrap_or_default(),
                                    ..Default::default()
                                },
                            ));
                        }
                        let oid = cfg
                            .as_ref()
                            .and_then(|c| c.object_id())
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                        this.as_mut().set_user_oid(QString::from(oid.as_str()));
                        this.as_mut().rust_mut().my_mri = cfg
                            .and_then(|c| c.self_mri())
                            .map(|m| m.to_ascii_lowercase());
                        let mri = this.rust().my_mri.clone().unwrap_or_default();
                        this.as_mut().set_user_mri(QString::from(mri.as_str()));
                        let shown = std::time::Instant::now();
                        this.as_mut().rust_mut().chats = chats;
                        this.as_mut().publish_chats();
                        tracing::info!(
                            publish_ms = shown.elapsed().as_millis() as u64,
                            "chat list shown"
                        );
                        this.as_mut().set_status_text(QString::default());
                        this.as_mut().start_push();
                        this.as_mut().start_room_mode();
                        this.as_mut().start_presence();
                        this.as_mut().load_server_unread();
                        this.as_mut().load_teams();
                        this.as_mut().folders_load();
                        CHAT.with(|b| b.load_activity());
                        // Teams' live settings (ECS), as Teams loads them
                        // at start.
                        runtime().spawn(async {
                            let r = async {
                                let client = TeamsClient::new().await?;
                                api::ecs::load(&client, &cache_base()).await
                            }
                            .await;
                            match r {
                                Ok(()) => tracing::info!(
                                    "ECS settings loaded (ring {})",
                                    api::ecs::segment("TeamsRing").unwrap_or_default()
                                ),
                                Err(e) => tracing::warn!("ECS settings: {}", short_error(&e)),
                            }
                            // Write with Copilot needs the licence and the
                            // settings.
                            if let Ok(client) = TeamsClient::new().await {
                                if let Some(t) = client.tenant_id() {
                                    let _ = TENANT_ID.set(t.to_string());
                                }
                                let license = api::ecs::license(&client).await;
                                let state = compose_copilot_state(license.as_ref()).to_string();
                                tracing::info!("compose Copilot: {state}");
                                if let Some(qt) = QT_THREAD.get() {
                                    let _ = qt.queue(move |mut this| {
                                        this.as_mut()
                                            .set_compose_copilot_json(QString::from(state.as_str()))
                                    });
                                }
                            }
                            // The apps that unfurl links (app link cards).
                            let r = async {
                                let client = TeamsClient::new().await?;
                                api::link_unfurl::load_index(&client, &cache_base()).await
                            }
                            .await;
                            if let Err(e) = r {
                                tracing::warn!("app link index: {}", short_error(&e));
                            }
                        });
                    }
                    Err(e) => {
                        // The browser sign-in's renewal is under way (its
                        // tokens may be what this lacked): it loads again
                        // once it's in; or it came in while this read.
                        if this.rust().renewing {
                            tracing::info!("overview waits for the sign-in renewal");
                            return;
                        }
                        if std::mem::take(&mut this.as_mut().rust_mut().reload_after_renewal) {
                            this.as_mut().refresh();
                            return;
                        }
                        // A browser sign-in's refresh token refused (it
                        // ended, or Azure AD wants an interaction): first a
                        // silent sign-in in the web view with the Microsoft
                        // session, as MSAL.js falls back to its hidden frame
                        // (TASK-0492); the sign-in page only if that needs
                        // the user.
                        if teams_cli::auth::spa::needs_renewal(&e)
                            && teams_cli::auth::browser_session().is_some()
                            && !std::mem::replace(
                                &mut this.as_mut().rust_mut().renewed_after_refusal,
                                true,
                            )
                        {
                            tracing::info!(
                                "the refresh token was refused: renewing the sign-in silently"
                            );
                            this.as_mut().renew_sign_in();
                            if this.rust().renewing {
                                return;
                            }
                        }
                        this.as_mut().set_signed_in(false);
                        // A personal account's ended 24-hour session (its
                        // refresh token refused): Microsoft's sign-in page
                        // again, as Teams on the web for personal use asks.
                        // A work account's too: the refused refresh signed
                        // the profile out (TASK-0471).
                        if teams_cli::auth::spa::needs_renewal(&e)
                            && (teams_cli::auth::personal_session()
                                || !teams_cli::auth::has_credentials())
                        {
                            tracing::info!("the account's session ended: signing in again");
                            this.as_mut().set_has_credentials(false);
                            // (The list kept from the last run isn't shown
                            // behind the sign-in: it may be another account's
                            // next.)
                            if this.rust().chats.is_empty() {
                                this.as_mut().set_chats_json(QString::from("[]"));
                            }
                            this.as_mut().begin_sign_in();
                            return;
                        }
                        this.as_mut()
                            .set_status_text(QString::from(short_error(&e).as_str()));
                    }
                }
            });
        });
    }

    pub fn select_chat(mut self: Pin<&mut Self>, chat_id: &QString, chat_name: &QString) {
        use crate::open_timing::{Watch, mark};
        crate::open_timing::open_started();
        // Its messages start loading first: the views' own work for the
        // switch (hundreds of ms) then overlaps the requests (TASK-0457).
        read_at_open().lock().unwrap().remove(&chat_id.to_string());
        // Opening a chat marks it read again, even after Mark as unread.
        self.as_mut()
            .rust_mut()
            .marked_read
            .reopened(&chat_id.to_string());
        if !chat_id.is_empty() {
            self.as_mut().start_messages_load(chat_id.to_string());
        }
        let watch = Watch::start();
        if self.as_mut().rust_mut().unread.remove(&chat_id.to_string()) {
            self.as_mut().publish_chats();
        }
        self.as_mut().rust_mut().typers.clear();
        self.as_mut().rust_mut().reply_quote = None;
        self.as_mut().rust_mut().next_importance.clear();
        self.as_mut().rust_mut().next_url_preview = None;
        self.as_mut().rust_mut().next_url_preview_on_send = false;
        self.as_mut().rust_mut().next_app_card = None;
        self.as_mut().rust_mut().next_loop = None;
        self.as_mut().rust_mut().next_post = None;
        self.as_mut().rust_mut().next_schedule_ms = None;
        self.as_mut().rust_mut().typing_generation += 1;
        self.as_mut().set_typing_text(QString::default());
        self.as_mut().set_typing_avatar(QString::default());
        self.as_mut().set_typing_avatar_id(QString::default());
        self.as_mut().rust_mut().newest_message_id = None;
        mark("select: chat list and typing reset", watch.ms(), 0);
        let watch = Watch::start();
        self.as_mut().chat_opened(chat_id.clone());
        mark("select: chat_opened (QML handlers)", watch.ms(), 0);
        let watch = Watch::start();
        self.as_mut().set_current_chat_id(chat_id.clone());
        mark("select: currentChatId set (QML bindings)", watch.ms(), 0);
        // (This visit hasn't loaded the chat yet: until it has, a pushed
        // message is shown by that load, not added to what is kept from
        // the last visit, TASK-0546.)
        kept_pages().lock().unwrap().remove(&chat_id.to_string());
        let watch = Watch::start();
        self.as_mut().set_current_chat_name(chat_name.clone());
        mark("select: currentChatName set (QML bindings)", watch.ms(), 0);
        // The messages loaded on its last visit show at once (as Teams
        // shows its cached ones) while they load again; without their
        // "Last read" line, which is from that visit (TASK-0457).
        let kept = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id.to_string())
            .cloned();
        // Not visited since start: the timeline kept on disk from the
        // last time (TASK-0493/0494), kept for the redraws until the
        // fresh one lands.
        let kept = kept.or_else(|| {
            let watch = Watch::start();
            let owner = self.rust().my_mri.clone().unwrap_or_default();
            let t = crate::timeline_cache::load(&chat_id.to_string(), &owner)?;
            mark(
                "select: timeline read from disk",
                watch.ms(),
                t.len() as i64,
            );
            server_timelines()
                .lock()
                .unwrap()
                .entry(chat_id.to_string())
                .or_insert_with(|| t.clone());
            // (Counted among the kept ones, even if its load fails.)
            keep_timeline(&chat_id.to_string());
            Some(t)
        });
        let shown = kept
            .map(|mut t| {
                for m in t.iter_mut() {
                    m.first_unread = false;
                }
                with_lies(&chat_id.to_string(), t)
            })
            .filter(|t| !t.is_empty())
            .and_then(|t| serde_json::to_string(&t).ok());
        self.as_mut().set_messages_cached(shown.is_some());
        let watch = Watch::start();
        self.as_mut()
            .set_messages_json(QString::from(shown.as_deref().unwrap_or("[]")));
        match &shown {
            Some(json) => mark("gui: cached messages shown", watch.ms(), json.len() as i64),
            None => mark("select: messages cleared", watch.ms(), 0),
        }
        let watch = Watch::start();
        self.as_mut().set_chat_read_to(QString::default());
        self.as_mut().load_chat_members();
        self.as_mut().load_chat_meeting();
        self.as_mut().set_scheduled_json(QString::from("[]"));
        self.as_mut().rust_mut().scheduled_after_load = true;
        if chat_id.to_string().ends_with("@thread.tacv2") {
            self.as_mut().check_channel_layout(chat_id.to_string());
        }
        mark("select: members and meeting asked", watch.ms(), 0);
    }

    /// A channel's layout as the chat service has it, when the teams list
    /// says otherwise (or nothing): Teams lays the channel out by it.
    pub(super) fn check_channel_layout(self: Pin<&mut Self>, channel: String) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            let Ok(Some(modality)) = api::messages::thread_modality(&client, &channel).await else {
                return;
            };
            let _ = qt.queue(move |mut this| {
                let mut teams: serde_json::Value =
                    serde_json::from_str(&this.rust().teams_json.to_string()).unwrap_or_default();
                let mut changed = false;
                for t in teams.as_array_mut().into_iter().flatten() {
                    for c in t["channels"].as_array_mut().into_iter().flatten() {
                        if c["id"].as_str() == Some(channel.as_str())
                            && c["layout"].as_str() != Some(modality.as_str())
                        {
                            c["layout"] = json!(modality);
                            changed = true;
                        }
                    }
                }
                let was_threads = this.channel_is_threads(&channel);
                this.as_mut()
                    .rust_mut()
                    .channel_layouts
                    .insert(channel.clone(), modality.clone());
                if changed {
                    tracing::info!(%modality, "channel layout from the chat service");
                    this.as_mut()
                        .set_teams_json(QString::from(teams.to_string().as_str()));
                }
                // The list was loaded for the other layout: a posts
                // channel keeps its tombstones, a threads channel doesn't.
                if was_threads != this.channel_is_threads(&channel)
                    && this.rust().current_chat_id.to_string() == channel
                {
                    this.as_mut().reload_messages();
                }
            });
        });
    }

    /// The open chat's scheduled messages (from your 48:drafts stream),
    /// and those of the channels shown in windows of their own.
    pub(super) fn load_scheduled(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.as_mut().set_scheduled_json(QString::from("[]"));
        let chat_shown = !chat_id.is_empty() && !chat_id.starts_with("48:");
        if !chat_shown && self.rust().thread_windows.is_empty() {
            return;
        }
        let me = self.rust().my_mri.clone().unwrap_or_default();
        let name = self.rust().user_name.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::drafts::page(&client).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // Other devices' drafts come in with it (Teams' drafts sync).
                if let Ok(page) = &result {
                    this.as_mut().apply_roamed(page);
                }
                let list = match result {
                    Ok(page) => api::scheduled::scheduled_from(&page, &me, &name),
                    Err(e) => {
                        tracing::debug!("scheduled messages unavailable: {}", short_error(&e));
                        return;
                    }
                };
                this.as_mut().show_window_scheduled(&list);
                if !chat_shown || this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                // The chat's or channel's, with a channel's replies
                // waiting in their threads (TASK-0420).
                let mine: Vec<_> = list
                    .into_iter()
                    .filter(|s| in_conversation(&s.conversation, &chat_id))
                    .collect();
                let json = serde_json::to_string(&mine).unwrap_or_else(|_| "[]".into());
                this.as_mut()
                    .set_scheduled_json(QString::from(json.as_str()));
            });
        });
    }

    /// Only the windows' scheduled messages (a window opened): the open
    /// chat's list stays as it is.
    pub(super) fn load_window_scheduled(self: Pin<&mut Self>) {
        let me = self.rust().my_mri.clone().unwrap_or_default();
        let name = self.rust().user_name.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::drafts::page(&client).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(page) => {
                    this.as_mut().apply_roamed(&page);
                    let list = api::scheduled::scheduled_from(&page, &me, &name);
                    this.as_mut().show_window_scheduled(&list);
                }
                Err(e) => tracing::debug!("scheduled messages unavailable: {}", short_error(&e)),
            });
        });
    }

    /// window_scheduled_json from your scheduled messages: those in the
    /// channels that thread windows and channel pop-outs show.
    pub(super) fn show_window_scheduled(
        mut self: Pin<&mut Self>,
        list: &[api::scheduled::Scheduled],
    ) {
        let channels: Vec<String> = self
            .rust()
            .thread_windows
            .iter()
            .map(|t| window_channel(t).to_string())
            .filter(|c| c.ends_with("@thread.tacv2"))
            .collect();
        let shown: Vec<_> = list
            .iter()
            .filter(|s| channels.iter().any(|c| in_conversation(&s.conversation, c)))
            .collect();
        let json = serde_json::to_string(&shown).unwrap_or_else(|_| "[]".into());
        if self.rust().window_scheduled_json.to_string() != json {
            self.as_mut()
                .set_window_scheduled_json(QString::from(json.as_str()));
        }
    }

    pub fn set_next_schedule(mut self: Pin<&mut Self>, ms: &QString) {
        self.as_mut().rust_mut().next_schedule_ms =
            ms.to_string().parse::<i64>().ok().filter(|m| *m > 0);
    }

    pub fn feedback_issue_url(self: Pin<&mut Self>, report_json: &QString) -> QString {
        // Feedback turned off by the organization's policy: no report is
        // written and no form opens.
        if !teams_cli::policy::current().feedback_allowed() {
            return QString::default();
        }
        let text = report_json.to_string();
        let mut report: teams_cli::feedback::Report =
            serde_json::from_str(&text).unwrap_or_default();
        let v = serde_json::from_str::<serde_json::Value>(&text).unwrap_or_default();
        let dir = v["dir"]
            .as_str()
            .map(std::path::PathBuf::from)
            .filter(|d| d.starts_with(feedback_base()));
        // Copy text and open a blank form: GitHub gets nothing typed until
        // the reporter pastes it and submits.
        let blank = v["blank"].as_bool().unwrap_or(false);
        // The report goes to GitHub in English, whatever the app language:
        // where it was sent from, as OST's English.
        report.area = teams_cli::i18n::english(&report.area);
        report.context = teams_cli::i18n::english(&report.context);
        let logs = if report.share_logs {
            // Only the log's end is read (a long session's log is big, and
            // this runs on the GUI thread).
            teams_cli::feedback::read_tail(&crate::log_path(), teams_cli::feedback::LOG_TAIL_BYTES)
                .map(|l| teams_cli::feedback::masked_tail(&l, 400))
                .unwrap_or_default()
        } else {
            String::new()
        };
        let version = format!("OST desktop {}", env!("CARGO_PKG_VERSION"));
        let details = teams_cli::feedback::details_text(
            &report,
            &version,
            &teams_cli::feedback::os_name(),
            &logs,
        );
        let saved = dir.as_ref().is_some_and(|d| {
            save_feedback_details(d, &details)
                .inspect_err(|e| tracing::warn!("saving the report details failed: {e}"))
                .is_ok()
        });
        let url = if blank {
            teams_cli::feedback::blank_issue_url(&report)
        } else {
            teams_cli::feedback::issue_url(&report)
        };
        // The diagnostic data a report carries (View Diagnostic Data).
        api::ddv::record(
            "Ost.Feedback.Report",
            json!({
                "kind": report.kind, "area": report.area, "version": version, "os": teams_cli::feedback::os_name(),
                "logsSavedForReview": saved && !logs.is_empty(), "contact": report.contact, "files": report.files.len(),
                "destination": teams_cli::feedback::repo(), "url": url, "prefilled": !blank,
            }),
        );
        if blank {
            if let Ok(t) = std::ffi::CString::new(report.text.as_str()) {
                // SAFETY: NUL-terminated strings, copied by Qt before
                // returning.
                unsafe { ost_set_clipboard(t.as_ptr(), c"".as_ptr()) };
            }
            return QString::from(url.as_str());
        }
        // GitHub takes pictures by paste: the first one goes on the clipboard.
        let picture = report.files.iter().find(|f| {
            let f = f.to_ascii_lowercase();
            [".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp"]
                .iter()
                .any(|e| f.ends_with(e))
        });
        if let Some(Ok(p)) = picture.map(|p| std::ffi::CString::new(p.as_str())) {
            // SAFETY: a NUL-terminated path, read by Qt before returning.
            unsafe { ost_set_clipboard_image(p.as_ptr()) };
        }
        QString::from(url.as_str())
    }

    pub fn feedback_issue_title(&self, report_json: &QString) -> QString {
        let report: teams_cli::feedback::Report =
            serde_json::from_str(&report_json.to_string()).unwrap_or_default();
        QString::from(teams_cli::feedback::title(&report).as_str())
    }

    pub fn duration_text(&self, kind: &QString, seconds: i64) -> QString {
        QString::from(api::messages::duration_text(&kind.to_string(), seconds).as_str())
    }

    pub fn english_text(&self, text: &QString) -> QString {
        QString::from(teams_cli::i18n::english(&text.to_string()).as_str())
    }

    pub fn feedback_repo(&self) -> QString {
        QString::from(teams_cli::feedback::repo())
    }

    pub fn smart_reply_feedback_categories(&self, kinds_json: &QString) -> QString {
        let kinds: Vec<String> = serde_json::from_str(&kinds_json.to_string()).unwrap_or_default();
        QString::from(
            serde_json::to_string(&api::smart_replies::feedback_categories(&kinds))
                .unwrap_or_else(|_| "[]".into())
                .as_str(),
        )
    }

    pub fn smart_reply_feedback_url(&self, json: &QString) -> QString {
        // Feedback turned off by the organization's policy: no report.
        if !teams_cli::policy::current().feedback_allowed() {
            return QString::default();
        }
        let v: serde_json::Value = serde_json::from_str(&json.to_string()).unwrap_or_default();
        let list = |k: &str| -> Vec<String> {
            v[k].as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        };
        let suggestions = list("suggestions");
        let last = v["last_message"].as_str().unwrap_or_default().to_string();
        let attach = v["attach"].as_bool().unwrap_or(false);
        let report = api::smart_replies::feedback_report(
            &list("categories"),
            v["comment"].as_str().unwrap_or_default(),
            &list("kinds"),
            attach.then_some((suggestions.as_slice(), last.as_str())),
        );
        let version = format!("OST desktop {}", env!("CARGO_PKG_VERSION"));
        let url = teams_cli::feedback::issue_url(&report);
        let details = teams_cli::feedback::details_text(
            &report,
            &version,
            &teams_cli::feedback::os_name(),
            "",
        );
        let dir = new_feedback_dir();
        let folder = save_feedback_details(&dir, &details)
            .inspect_err(|e| tracing::warn!("saving the feedback details failed: {e}"))
            .map(|_| dir.display().to_string())
            .unwrap_or_default();
        api::ddv::record(
            "Ost.Feedback.SuggestedReplies",
            json!({
                "categories": list("categories"), "kinds": list("kinds"), "messageSavedForReview": attach,
                "version": version, "os": teams_cli::feedback::os_name(), "destination": teams_cli::feedback::repo(), "url": url,
            }),
        );
        QString::from(json!({ "url": url, "folder": folder }).to_string().as_str())
    }

    pub fn feedback_link(&self, which: &QString) -> QString {
        let url = match which.to_string().as_str() {
            "ideas" => teams_cli::feedback::ideas_url(),
            "privacy" => teams_cli::feedback::privacy_url(""),
            "privacy-feedback" => teams_cli::feedback::privacy_url("feedback"),
            "docs" => teams_cli::feedback::docs_url(),
            _ => teams_cli::feedback::repo_url(),
        };
        QString::from(url.as_str())
    }

    pub fn request_feedback(
        self: Pin<&mut Self>,
        kind: &QString,
        area: &QString,
        context: &QString,
    ) {
        self.feedback_requested(kind.clone(), area.clone(), context.clone());
    }

    pub fn help_library(&self) -> QString {
        let lib = teams_cli::help::library(crate::help_bundle::FILES);
        QString::from(
            serde_json::to_string(&lib)
                .unwrap_or_else(|_| "[]".into())
                .as_str(),
        )
    }

    pub fn help_search(&self, query: &QString) -> QString {
        let lib = teams_cli::help::library(crate::help_bundle::FILES);
        let found = teams_cli::help::search(&lib, &query.to_string());
        QString::from(
            serde_json::to_string(&found)
                .unwrap_or_else(|_| "[]".into())
                .as_str(),
        )
    }

    pub fn feedback_dir(&self) -> QString {
        QString::from(new_feedback_dir().display().to_string().as_str())
    }

    pub fn compose_picture_copy(&self, path: &QString) -> QString {
        let src = std::path::PathBuf::from(path.to_string());
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .filter(|e| ["png", "jpg", "jpeg", "gif", "bmp", "webp"].contains(&e.as_str()));
        let (Some(ext), true) = (ext, src.is_file()) else {
            return QString::default();
        };
        let dir = pasted_dir();
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join(format!("{}.{ext}", uuid::Uuid::new_v4()));
        if let Err(e) = std::fs::copy(&src, &dest) {
            tracing::warn!("attach media: {e}");
            return QString::default();
        }
        QString::from(
            json!({ "path": dest.display().to_string() })
                .to_string()
                .as_str(),
        )
    }

    pub fn paste_compose_picture(&self) -> QString {
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join("ost").join("pasted");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{}.png", uuid::Uuid::new_v4()));
        let Ok(c) = std::ffi::CString::new(path.display().to_string()) else {
            return QString::default();
        };
        let (mut w, mut h) = (0i32, 0i32);
        // SAFETY: a NUL-terminated path and two live ints, written by Qt.
        let r = unsafe { ost_save_clipboard_picture(c.as_ptr(), &mut w, &mut h) };
        let out = match r {
            1 => json!({ "path": format!("file://{}", path.display()), "width": w, "height": h }),
            -1 => json!({ "failed": true }),
            _ => return QString::default(),
        };
        QString::from(out.to_string().as_str())
    }

    pub fn paste_clipboard_image(&self, dir: &QString) -> QString {
        let dir = std::path::PathBuf::from(dir.to_string());
        let n = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0) + 1;
        let path = dir.join(format!("Pasted image {n}.png"));
        let Ok(c) = std::ffi::CString::new(path.display().to_string()) else {
            return QString::default();
        };
        // SAFETY: a NUL-terminated path, written by Qt before returning.
        if unsafe { ost_save_clipboard_image(c.as_ptr()) } {
            QString::from(path.display().to_string().as_str())
        } else {
            QString::default()
        }
    }

    pub fn find_file_action(mut self: Pin<&mut Self>, op: &QString, url: &QString) {
        let (op, url) = (op.to_string(), url.to_string());
        if !url.starts_with("https://") {
            return;
        }
        let dir = if op == "download" {
            let Some(d) = download_dir() else { return };
            Some(d)
        } else {
            None
        };
        let qt = self.qt_thread();
        self.as_mut()
            .set_status_text(QString::from(if op == "download" {
                teams_cli::i18n::tr_id("Downloading...", "files:k9b1qlyvw")
            } else {
                String::new()
            }));
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let item = api::drive::item_by_url(&client, &url).await?;
                match dir {
                    Some(dir) => {
                        let path = api::drive::download(&client, &item, &dir).await?;
                        tracing::info!(path = %path.display(), "file downloaded");
                        Ok(file_downloaded(false))
                    }
                    None => {
                        api::drive::set_favorite(&client, &item.drive_id, &item.id, true).await?;
                        Ok(tr("Added \"%1\" to OneDrive Favorites").replace("%1", &item.name))
                    }
                }
            }
            .await;
            let msg = match result {
                Ok(m) => m,
                Err(e) => short_error(&e),
            };
            let _ = qt
                .queue(move |mut this| this.as_mut().set_status_text(QString::from(msg.as_str())));
        });
    }

    pub fn cancel_scheduled(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        // A channel reply's leaves its tombstone in the thread (TASK-0442).
        let tomb = [
            self.rust().scheduled_json.to_string(),
            self.rust().window_scheduled_json.to_string(),
        ]
        .iter()
        .filter_map(|j| serde_json::from_str::<Vec<serde_json::Value>>(j).ok())
        .flatten()
        .find(|s| s["id"].as_str() == Some(id.as_str()))
        .and_then(|s| draft_tombstone(&s));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::scheduled::cancel(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    if let Some(tomb) = tomb {
                        deleted_drafts().lock().unwrap().push(tomb);
                        this.as_mut().refresh_lies();
                    }
                    this.as_mut().load_scheduled()
                }
                Err(e) => this
                    .as_mut()
                    .set_status_text(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn edit_scheduled(
        self: Pin<&mut Self>,
        id: &QString,
        client_message_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        send_at_ms: &QString,
        quote_json: &QString,
        extras_json: &QString,
    ) {
        let Ok(at_ms) = send_at_ms.to_string().parse::<i64>() else {
            return;
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let chat_id = self.rust().current_chat_id.to_string();
        if html.trim().is_empty() {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        // Where it goes: the draft's own conversation (a reply's thread
        // keeps it, TASK-0420; a thread window's or channel pop-out's
        // too, TASK-0424), else the chat shown.
        let draft = id.to_string();
        let find_in = |json: &QString| {
            serde_json::from_str::<Vec<serde_json::Value>>(&json.to_string())
                .unwrap_or_default()
                .into_iter()
                .find(|s| s["id"].as_str() == Some(draft.as_str()))
        };
        let in_chat = find_in(&self.rust().scheduled_json).filter(|s| {
            s["conversation"]
                .as_str()
                .is_some_and(|c| in_conversation(c, &chat_id))
        });
        let found = in_chat.or_else(|| find_in(&self.rust().window_scheduled_json));
        let conversation = found
            .as_ref()
            .and_then(|s| s["conversation"].as_str().map(str::to_string))
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| chat_id.clone());
        if conversation.is_empty() {
            return;
        }
        // (Placed after the newest message of the chat or channel it goes
        // to.)
        let timeline = conversation
            .split(';')
            .next()
            .unwrap_or_default()
            .to_string();
        // (Its delivery option stays as it was scheduled.)
        let importance = found
            .as_ref()
            .and_then(|s| s["message"]["importance"].as_str())
            .filter(|i| *i == "high" || *i == "urgent")
            .unwrap_or_default()
            .to_string();
        // (Its quote, as the edit box still has it.)
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut o = self.outgoing(&timeline, conversation, html, mentions, quote, importance);
        // (And a Threads reply sent to the channel too stays so.)
        o.shared_in_main = found
            .as_ref()
            .and_then(|s| s["message"]["shared_in_main"].as_bool())
            .unwrap_or(false);
        if !client_message_id.is_empty() {
            o.client_message_id = client_message_id.to_string();
        }
        // Its clip and Loop component stay unless the edit took them out.
        let extras: serde_json::Value =
            serde_json::from_str(&extras_json.to_string()).unwrap_or_default();
        let none_removed = |k: &str| extras[k].as_array().is_none_or(|a| a.is_empty());
        let (keep_clips, keep_loop) = (none_removed("removedClips"), none_removed("removedLoops"));
        let id = id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut o = o;
            let result = async {
                let client = TeamsClient::new().await?;
                let page = api::drafts::page(&client).await?;
                if let Some(d) = page["drafts"]
                    .as_array()
                    .and_then(|a| a.iter().find(|m| m["id"].as_str() == Some(id.as_str())))
                {
                    let (clips, refs, kept_loop) =
                        api::scheduled::kept_parts(d, keep_clips, keep_loop);
                    if !clips.is_empty() {
                        // (A clip goes before the text, after a quote.)
                        let quote = o
                            .quote
                            .as_ref()
                            .map(api::messages::quote_html)
                            .unwrap_or_default();
                        let text = o
                            .content
                            .strip_prefix(quote.as_str())
                            .unwrap_or(&o.content)
                            .to_string();
                        o.content = format!("{quote}{clips}{text}");
                    }
                    o.ams_references.extend(refs);
                    if o.loop_component.is_none() {
                        o.loop_component = kept_loop;
                    }
                }
                api::scheduled::edit(&client, &id, &o, at_ms).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().load_scheduled(),
                Err(e) => {
                    tracing::warn!("scheduled edit failed: {}", short_error(&e));
                    this.as_mut()
                        .set_status_text(QString::from(tr("Failed to edit scheduled message")))
                }
            });
        });
    }

    /// Schedule `o` (Teams' Schedule message), then show it waiting.
    pub(super) fn schedule_outgoing(self: Pin<&mut Self>, o: api::outbox::Outgoing, at_ms: i64) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::scheduled::schedule(&client, &o, at_ms).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(_) => this.as_mut().load_scheduled(),
                Err(e) => {
                    tracing::warn!("schedule failed: {}", short_error(&e));
                    this.as_mut()
                        .set_status_text(QString::from(tr("Failed to schedule.")))
                }
            });
        });
    }

    /// Fetch the open chat's members (names and e-mail from Graph).
    /// A meeting chat's meeting (for the header's Join).
    pub(super) fn load_chat_meeting(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.as_mut().set_chat_meeting_json(QString::default());
        if !chat_id.starts_with("19:meeting_") {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let id = &chat_id;
            let result = retry_throttled(|| async move {
                let client = TeamsClient::new().await?;
                api::chat_meeting(&client, id).await
            })
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                match result {
                    Ok(Some(m)) => {
                        let text = serde_json::to_string(&m).unwrap_or_default();
                        this.as_mut()
                            .set_chat_meeting_json(QString::from(text.as_str()));
                    }
                    Ok(None) => {}
                    Err(e) => tracing::warn!("meeting unavailable: {}", short_error(&e)),
                }
            });
        });
    }

    pub(super) fn load_chat_members(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.as_mut().set_chat_members_json(QString::from("[]"));
        if chat_id.is_empty() || chat_id.ends_with("@thread.tacv2") || chat_id.starts_with("48:") {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = retry_throttled(|| members_with_presence(&chat_id)).await;
            let _ = qt.queue(move |mut this| {
                if this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                match result {
                    Ok(text) => this
                        .as_mut()
                        .set_chat_members_json(QString::from(text.as_str())),
                    Err(e) => tracing::warn!("chat members unavailable: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn send_message(self: Pin<&mut Self>, text: &QString) {
        let body = text.to_string();
        let chat_id = self.rust().current_chat_id.to_string();
        if body.trim().is_empty() || chat_id.is_empty() {
            return;
        }
        self.enqueue(chat_id, api::outbox::plain_html(&body));
    }

    /// The conversation a message action applies to: where that message
    /// is shown, the open chat or a thread window's channel.
    pub(super) fn chat_of(&self, message_id: &str) -> String {
        let current = self.rust().current_chat_id.to_string();
        let timelines = server_timelines().lock().unwrap();
        let has = |key: &str| {
            timelines
                .get(key)
                .is_some_and(|t| t.iter().any(|m| m.id == message_id))
        };
        // (With nothing open, a message shown elsewhere, a Discover card's
        // post, is still found in its thread window.)
        if !current.is_empty() && has(&current) {
            return current;
        }
        self.rust()
            .thread_windows
            .iter()
            .find(|t| has(t))
            .map(|t| window_channel(t).to_string())
            .unwrap_or(current)
    }

    /// The messages shown for `chat` (JSON array): the open chat's, or
    /// those of the thread windows in that channel.
    pub(super) fn shown_json_of(&self, chat: &str) -> String {
        if chat == self.rust().current_chat_id.to_string() {
            return self.rust().messages_json.to_string();
        }
        let channel = chat.split(';').next().unwrap_or_default();
        let all: serde_json::Value =
            serde_json::from_str(&self.rust().thread_windows_json.to_string()).unwrap_or_default();
        let list: Vec<serde_json::Value> = all
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(k, _)| window_channel(k) == channel)
            .flat_map(|(_, v)| v.as_array().cloned().unwrap_or_default())
            .collect();
        serde_json::to_string(&list).unwrap_or_else(|_| "[]".into())
    }

    /// Something changed in `chat`: reload it where it shows (the open
    /// chat, and the thread windows of that channel).
    pub(super) fn reload_where(mut self: Pin<&mut Self>, chat: &str) {
        let channel = chat.split(';').next().unwrap_or_default().to_string();
        if self.rust().current_chat_id.to_string() == channel
            || self.rust().current_chat_id.to_string() == chat
        {
            self.as_mut().reload_messages();
        }
        let open: Vec<String> = self
            .rust()
            .thread_windows
            .iter()
            .filter(|t| window_channel(t) == channel.as_str())
            .cloned()
            .collect();
        for t in open {
            self.as_mut().reload_thread_window(t);
        }
    }

    pub fn open_thread_window(mut self: Pin<&mut Self>, channel_id: &QString, root_id: &QString) {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let thread = format!("{channel};messageid={root}");
        // (Counted: several views can show one post, e.g. Activity's post
        // view and its pop-out.)
        *self
            .as_mut()
            .rust_mut()
            .chat_window_refs
            .entry(thread.clone())
            .or_insert(0) += 1;
        if !self.rust().thread_windows.contains(&thread) {
            self.as_mut().rust_mut().thread_windows.push(thread.clone());
            // (Your scheduled replies wait at its end, TASK-0424.)
            self.as_mut().load_window_scheduled();
        }
        // Not loaded yet: the replies the channel's page brought (fresh
        // from this visit), else the thread as it was kept on disk, show
        // at once while it loads (TASK-0495).
        if !server_timelines().lock().unwrap().contains_key(&thread) {
            let from_channel = server_timelines()
                .lock()
                .unwrap()
                .get(&channel)
                .and_then(|t| loaded_thread(t, &root));
            let seed = from_channel.or_else(|| {
                let owner = self.rust().my_mri.clone().unwrap_or_default();
                crate::timeline_cache::load(&thread, &owner)
            });
            if let Some(t) = seed {
                server_timelines()
                    .lock()
                    .unwrap()
                    .entry(thread.clone())
                    .or_insert(t);
            }
        }
        self.as_mut().refresh_thread_windows();
        self.as_mut().reload_thread_window(thread);
    }

    pub fn close_thread_window(mut self: Pin<&mut Self>, channel_id: &QString, root_id: &QString) {
        let thread = format!("{};messageid={}", channel_id, root_id);
        // Another view still shows it: keep it loaded.
        let left = {
            let mut this = self.as_mut().rust_mut();
            let refs = this.chat_window_refs.entry(thread.clone()).or_insert(1);
            *refs = refs.saturating_sub(1);
            *refs
        };
        if left > 0 {
            return;
        }
        self.as_mut().rust_mut().chat_window_refs.remove(&thread);
        self.as_mut()
            .rust_mut()
            .thread_windows
            .retain(|t| *t != thread);
        server_timelines().lock().unwrap().remove(&thread);
        self.as_mut().refresh_thread_windows();
    }

    pub fn open_channel_window(mut self: Pin<&mut Self>, channel_id: &QString) {
        let channel = channel_id.to_string();
        if !channel.ends_with("@thread.tacv2") {
            return;
        }
        let key = format!("win:{channel}");
        if !self.rust().thread_windows.contains(&key) {
            self.as_mut().rust_mut().thread_windows.push(key.clone());
            self.as_mut().load_window_scheduled();
        }
        self.as_mut().refresh_thread_windows();
        self.as_mut().reload_thread_window(key);
    }

    pub fn open_chat_window(mut self: Pin<&mut Self>, chat_id: &QString) {
        let chat = chat_id.to_string();
        if !is_chat_id(&chat) {
            return;
        }
        let key = format!("win:{chat}");
        *self
            .as_mut()
            .rust_mut()
            .chat_window_refs
            .entry(key.clone())
            .or_insert(0) += 1;
        if !self.rust().thread_windows.contains(&key) {
            self.as_mut().rust_mut().thread_windows.push(key.clone());
        }
        self.as_mut().refresh_thread_windows();
        self.as_mut().reload_thread_window(key);
    }

    pub fn close_chat_window(mut self: Pin<&mut Self>, chat_id: &QString) {
        let key = format!("win:{}", chat_id);
        // Another view still shows it (a meeting tab and a pop-out of the
        // same chat): keep it loaded.
        let left = {
            let mut this = self.as_mut().rust_mut();
            let refs = this.chat_window_refs.entry(key.clone()).or_insert(1);
            *refs = refs.saturating_sub(1);
            *refs
        };
        if left > 0 {
            return;
        }
        self.as_mut().rust_mut().chat_window_refs.remove(&key);
        self.as_mut()
            .rust_mut()
            .thread_windows
            .retain(|t| *t != key);
        server_timelines().lock().unwrap().remove(&key);
        self.as_mut().refresh_thread_windows();
    }

    pub fn send_chat_window_message(
        self: Pin<&mut Self>,
        chat_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let chat = chat_id.to_string();
        if !is_chat_id(&chat) {
            return;
        }
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        // The window's compose Loop component (set just before), which
        // goes even without text, as from the main window.
        let mut this = self;
        let loop_component = this.as_mut().rust_mut().next_loop.take();
        if html.trim().is_empty() && loop_component.is_none() {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut o = this.outgoing(
            &format!("win:{chat}"),
            chat.clone(),
            html,
            mentions,
            quote,
            String::new(),
        );
        o.loop_component = loop_component;
        this.submit_outgoing(o);
    }

    pub fn send_chat_window_files(
        self: Pin<&mut Self>,
        chat_id: &QString,
        paths: &QString,
        text: &QString,
    ) {
        let chat = chat_id.to_string();
        if !is_chat_id(&chat) {
            return;
        }
        self.send_files_in(chat.clone(), chat, paths, text, None);
    }

    pub fn close_channel_window(mut self: Pin<&mut Self>, channel_id: &QString) {
        let key = format!("win:{}", channel_id);
        self.as_mut()
            .rust_mut()
            .thread_windows
            .retain(|t| *t != key);
        server_timelines().lock().unwrap().remove(&key);
        self.as_mut().refresh_thread_windows();
    }

    pub fn send_channel_post(
        self: Pin<&mut Self>,
        channel_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        self.send_channel_post_as(channel_id, None, editor_html, media_json, quote_json);
    }

    /// A channel window's new post with a recorded clip (Teams' post
    /// compose ▸ Record video clip): the clip's card before the text, as
    /// the main window's (send_with_clip), with the recording referenced.
    pub fn send_channel_clip_post(
        self: Pin<&mut Self>,
        channel_id: &QString,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some(clip) = clip_message_html(&clip) else {
            return;
        };
        self.send_channel_post_as(channel_id, Some(clip), editor_html, media_json, quote_json);
    }

    pub(super) fn send_channel_post_as(
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        clip: Option<(String, String)>,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let channel = channel_id.to_string();
        if !channel.ends_with("@thread.tacv2") {
            return;
        }
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        // A recorded clip's card goes first, as in the main window's post.
        let (html, clip_id) = match clip {
            Some((card, id)) => (card + &html, Some(id)),
            None => (html, None),
        };
        if html.trim().is_empty() {
            return;
        }
        if html.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
            self.as_mut()
                .set_status_text(QString::from(&teams_cli::i18n::tr_id(
                    "Message is too large to send.",
                    "messaging:k9etc63g",
                )));
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut o = self.outgoing(
            &format!("win:{channel}"),
            channel.clone(),
            html,
            mentions,
            quote,
            String::new(),
        );
        // (The clip's recording, as Teams lists it with the message.)
        o.ams_references.extend(clip_id);
        self.as_mut().apply_next_post(&mut o);
        self.submit_outgoing(o);
    }

    /// Load a thread window's post and replies again.
    pub(super) fn reload_thread_window(self: Pin<&mut Self>, thread: String) {
        // (A posts channel's thread, and the channel in a window of its
        // own, keep their tombstones; a threads channel's thread is shown
        // as a chat, which doesn't.)
        let channel = window_channel(&thread);
        let tombstones = (is_post_thread(&thread) || channel == window_conversation(&thread))
            && channel_keeps_tombstones(channel, self.channel_is_threads(channel));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = load_thread(&thread, tombstones).await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().refresh_thread_windows(),
                Err(e) => tracing::warn!("thread not loaded: {}", short_error(&e)),
            });
        });
    }

    /// Whether a channel is in the threads layout (Conversational), as
    /// the chat service or the teams list has it.
    pub(super) fn channel_is_threads(&self, channel: &str) -> bool {
        if let Some(layout) = self.rust().channel_layouts.get(channel) {
            return layout == "Conversational";
        }
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        teams
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|t| t["channels"].as_array().into_iter().flatten())
            .any(|c| {
                c["id"].as_str() == Some(channel) && c["layout"].as_str() == Some("Conversational")
            })
    }

    /// thread_windows_json from the loaded threads and what is being sent.
    pub(super) fn refresh_thread_windows(mut self: Pin<&mut Self>) {
        // What's on screen keeps its timeline (keep_timeline).
        {
            let mut shown = shown_timelines().lock().unwrap();
            shown.clear();
            shown.extend(self.rust().thread_windows.iter().cloned());
            shown.insert(self.rust().current_chat_id.to_string());
        }
        let mut all = serde_json::Map::new();
        for thread in self.rust().thread_windows.clone() {
            let timeline = server_timelines()
                .lock()
                .unwrap()
                .get(&thread)
                .cloned()
                .unwrap_or_default();
            let shown = with_thread_lies(&thread, timeline);
            all.insert(thread, serde_json::to_value(&shown).unwrap_or_default());
        }
        let json = serde_json::Value::Object(all).to_string();
        if self.rust().thread_windows_json.to_string() != json {
            self.as_mut()
                .set_thread_windows_json(QString::from(json.as_str()));
        }
    }

    pub fn send_thread_reply(
        self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
        also_channel: bool,
    ) {
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        // The link preview and app card set for this reply, kept with it:
        // another send could change them while its pictures upload.
        let reply = ThreadReply {
            channel: channel_id.to_string(),
            root: root_id.to_string(),
            html: editor_html.to_string(),
            quote: quote_json.to_string(),
            also_channel,
            url_preview: self.rust().next_url_preview.clone(),
            url_preview_on_send: self.rust().next_url_preview_on_send,
            app_card: self.rust().next_app_card.clone(),
            importance: String::new(),
            loop_component: None,
            schedule_ms: None,
            clip: None,
        };
        self.send_thread_reply_with(reply, media);
    }

    /// A reply with its box's delivery option, Loop component and
    /// scheduled time (set with setNextImportance, setNextLoop and
    /// setNextSchedule just before): they go with this reply only.
    pub(super) fn send_thread_reply_with(
        mut self: Pin<&mut Self>,
        mut reply: ThreadReply,
        media: Vec<api::messages::ComposeMedia>,
    ) {
        reply.importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        reply.loop_component = self.as_mut().rust_mut().next_loop.take();
        reply.schedule_ms = self.as_mut().rust_mut().next_schedule_ms.take();
        self.send_thread_reply_as(reply, media);
    }

    /// A reply with a recorded video clip (Teams' reply compose ▸ Record
    /// video clip): the clip's card, then the text, as a chat's clip
    /// message, in the post's thread.
    pub fn send_thread_clip(
        self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
        also_channel: bool,
    ) {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some((html, id)) = clip_message_html(&clip) else {
            return;
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let reply = ThreadReply {
            channel: channel_id.to_string(),
            root: root_id.to_string(),
            html: editor_html.to_string(),
            quote: quote_json.to_string(),
            also_channel,
            url_preview: None,
            url_preview_on_send: false,
            app_card: None,
            importance: String::new(),
            loop_component: None,
            schedule_ms: None,
            clip: Some((html, id)),
        };
        self.send_thread_reply_with(reply, media);
    }

    pub(super) fn send_thread_reply_as(
        mut self: Pin<&mut Self>,
        reply: ThreadReply,
        media: Vec<api::messages::ComposeMedia>,
    ) {
        let (channel, root) = (reply.channel.clone(), reply.root.clone());
        if !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        // Pasted pictures and captioned stickers go to the media store first.
        let waiting = reply.clone();
        if self.as_mut().upload_compose_pictures(
            channel.clone(),
            media.clone(),
            move |this, media| this.send_thread_reply_as(waiting, media),
        ) {
            return;
        }
        let (html, mentions) = api::messages::teams_html_with_media(&reply.html, &media);
        // A recorded clip's card goes first, as in a chat's clip message.
        let html = match &reply.clip {
            Some((clip, _)) => clip.clone() + &html,
            None => html,
        };
        // (An app's card or a Loop component goes even with no text.)
        if html.trim().is_empty() && reply.app_card.is_none() && reply.loop_component.is_none() {
            return;
        }
        if html.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
            // Teams' words for each.
            let text = if reply.schedule_ms.is_some() {
                tr("Failed to schedule. Message too large.")
            } else {
                teams_cli::i18n::tr_id("Message is too large to send.", "messaging:k9etc63g")
            };
            self.as_mut().set_status_text(QString::from(text));
            return;
        }
        if reply
            .schedule_ms
            .is_some_and(|ms| ms <= teams_cli::clock::now_ms())
        {
            self.as_mut().set_status_text(QString::from(tr(
                "This message was scheduled for a time in the past.",
            )));
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> = serde_json::from_str(&reply.quote).ok();
        let thread = format!("{channel};messageid={root}");
        let mut o = self.outgoing(
            &thread,
            thread.clone(),
            html,
            mentions,
            quote,
            reply.importance,
        );
        o.shared_in_main = reply.also_channel;
        o.loop_component = reply.loop_component;
        o.url_preview_on_send = reply.url_preview_on_send && reply.app_card.is_none();
        o.url_preview = reply.url_preview;
        o.app_card = reply
            .app_card
            .map(|c| (c, api::link_unfurl::new_card_client_id()));
        // (Its pasted pictures, as Teams lists them; a clip's recording.)
        o.ams_references = std::mem::take(&mut self.as_mut().rust_mut().next_ams_refs);
        o.blur_hash = std::mem::take(&mut self.as_mut().rust_mut().next_blur_hash);
        if let Some((_, id)) = reply.clip {
            o.ams_references.push(id);
        }
        // Schedule message: Teams' drafts, in the post's thread.
        if let Some(ms) = reply.schedule_ms {
            self.schedule_outgoing(o, ms);
            return;
        }
        let _rt = runtime().enter();
        outbox().submit(o);
    }

    pub fn send_reply(self: Pin<&mut Self>, root_id: &QString, text: &QString) {
        let (root, body) = (root_id.to_string(), text.to_string());
        let channel = self.rust().current_chat_id.to_string();
        // Replies go to "<channel>;messageid=<post>"; post ids are digits.
        if body.trim().is_empty()
            || !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        self.enqueue(
            format!("{channel};messageid={root}"),
            api::outbox::plain_html(&body),
        );
    }

    /// Send as Teams does: the message shows at once (Sending) and goes
    /// through the outbox, which retries and queues it as Teams' send
    /// pipeline does (docs/spec/send-pipeline.md).
    pub(super) fn enqueue(self: Pin<&mut Self>, conversation: String, content: String) {
        self.enqueue_with(conversation, content, String::new())
    }

    pub(super) fn enqueue_with(
        mut self: Pin<&mut Self>,
        conversation: String,
        content: String,
        mentions: String,
    ) {
        let schedule = self.as_mut().rust_mut().next_schedule_ms.take();
        if content.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
            // Teams' words for each.
            let text = if schedule.is_some() {
                tr("Failed to schedule. Message too large.")
            } else {
                teams_cli::i18n::tr_id("Message is too large to send.", "messaging:k9etc63g")
            };
            self.as_mut().set_status_text(QString::from(text));
            return;
        }
        if schedule.is_some_and(|ms| ms <= teams_cli::clock::now_ms()) {
            self.as_mut().set_status_text(QString::from(tr(
                "This message was scheduled for a time in the past.",
            )));
            return;
        }
        let chat_id = self.rust().current_chat_id.to_string();
        let quote = self.as_mut().rust_mut().reply_quote.take();
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        let mut o = self.outgoing(&chat_id, conversation, content, mentions, quote, importance);
        o.ams_references = std::mem::take(&mut self.as_mut().rust_mut().next_ams_refs);
        o.blur_hash = std::mem::take(&mut self.as_mut().rust_mut().next_blur_hash);
        // The compose Loop component goes with this message only.
        o.loop_component = self.as_mut().rust_mut().next_loop.take();
        self.as_mut().apply_next_post(&mut o);
        // Sent: the draft for this chat is done.
        self.as_mut()
            .set_draft(&QString::from(chat_id.as_str()), &QString::default());
        match schedule {
            Some(ms) => self.schedule_outgoing(o, ms),
            None => self.submit_outgoing(o),
        }
    }

    /// A message to send: its arrival placed after the newest message of
    /// `timeline` (the conversation shown), sent or still being sent.
    pub(super) fn outgoing(
        &self,
        timeline: &str,
        conversation: String,
        content: String,
        mentions: String,
        quote: Option<api::messages::Quote>,
        importance: String,
    ) -> api::outbox::Outgoing {
        let chat_id = timeline.to_string();
        let content = match &quote {
            Some(q) => format!("{}{}", api::messages::quote_html(q), content),
            None => content,
        };
        let now = teams_cli::clock::now_ms();
        // The newest message in the chat, sent or still being sent.
        let last_server = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id)
            .and_then(|t| t.iter().filter_map(|m| m.id.parse::<i64>().ok()).max());
        let last_lie = outbox()
            .for_conversation(&chat_id)
            .iter()
            .map(|o| o.arrival_ms)
            .max();
        let last = last_server.max(last_lie);
        api::outbox::Outgoing {
            conversation_id: conversation,
            client_message_id: api::outbox::new_client_message_id(),
            content,
            display_name: self.rust().user_name.to_string(),
            sender_mri: self.rust().my_mri.clone().unwrap_or_default(),
            compose_time: teams_cli::clock::now_iso_ms(),
            arrival_ms: api::outbox::lie_arrival(now, last),
            created_ms: now,
            state: api::outbox::SendState::Sending,
            pipeline_status: None,
            failures: 0,
            queued: true,
            server_id: None,
            quote,
            importance,
            mentions,
            subject: String::new(),
            title: String::new(),
            banner_theme: None,
            banner_image: None,
            shared_in_main: false,
            threads_layout: false,
            ams_references: Vec::new(),
            blur_hash: Vec::new(),
            // Compose sets it before each send (none when it has none).
            url_preview: self.rust().next_url_preview.clone(),
            url_preview_on_send: self.rust().next_url_preview_on_send
                && self.rust().next_app_card.is_none(),
            app_card: self
                .rust()
                .next_app_card
                .clone()
                .map(|c| (c, api::link_unfurl::new_card_client_id())),
            bot_message_back: false,
            loop_component: None,
            reply_permission: String::new(),
            cross_post_channels: Vec::new(),
        }
    }

    pub fn copy_message_link(&self, message_json: &QString, place_json: &QString) {
        let m: serde_json::Value =
            serde_json::from_str(&message_json.to_string()).unwrap_or_default();
        let place: serde_json::Value =
            serde_json::from_str(&place_json.to_string()).unwrap_or_default();
        let field = |v: &serde_json::Value, k: &str| {
            QString::from(v.get(k).and_then(|x| x.as_str()).unwrap_or_default())
        };
        let (message_id, sender, text, root_id) = (
            field(&m, "id"),
            field(&m, "sender"),
            field(&m, "text"),
            field(&m, "root_id"),
        );
        let (team_id, team_name, channel_name) = (
            field(&place, "team_id"),
            field(&place, "team_name"),
            field(&place, "channel_name"),
        );
        // The message's conversation: the open one, unless the view names
        // its own (Discover's cards are posts of other channels).
        let named = field(&place, "conversation").to_string();
        let conv = if named.is_empty() {
            self.current_chat_id.to_string()
        } else {
            named
        };
        let id = message_id.to_string();
        let channel = conv.ends_with("@thread.tacv2");
        let (url, label) = if channel {
            let tenant = teams_cli::config::Config::load()
                .ok()
                .and_then(|c| c.tenant_id())
                .unwrap_or_default();
            let root = root_id.to_string();
            let parent = if root.is_empty() { id.clone() } else { root };
            let created: i64 = id.parse().unwrap_or(0);
            (
                api::msgactions::channel_message_link(
                    &conv,
                    &id,
                    &parent,
                    &tenant,
                    &team_id.to_string(),
                    &team_name.to_string(),
                    &channel_name.to_string(),
                    created,
                    false,
                    false,
                ),
                api::msgactions::copy_link_text(
                    &sender.to_string(),
                    &text.to_string(),
                    Some(&channel_name.to_string()),
                ),
            )
        } else {
            let oid = self.user_oid.to_string();
            (
                api::msgactions::chat_message_link(&conv, &id, None, &oid),
                api::msgactions::copy_link_text(&sender.to_string(), &text.to_string(), None),
            )
        };
        let html = api::msgactions::copy_link_html(&url, &label, channel);
        let (Ok(url), Ok(html)) = (std::ffi::CString::new(url), std::ffi::CString::new(html))
        else {
            return;
        };
        // SAFETY: two NUL-terminated strings, copied by Qt before returning.
        unsafe { ost_set_clipboard(url.as_ptr(), html.as_ptr()) };
    }

    pub fn copy_chat_link(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.clone();
        let name = self.rust().current_chat_name.clone();
        self.copy_link_of_chat(&chat_id, &name);
    }

    pub fn copy_link_of_chat(mut self: Pin<&mut Self>, chat_id: &QString, chat_name: &QString) {
        let chat_id = chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let url = api::msgactions::chat_link(&chat_id);
        let name = chat_name.to_string();
        let html = format!(
            "<a href=\"{}\">{}</a>",
            url.replace('"', "&quot;"),
            name.replace('&', "&amp;").replace('<', "&lt;")
        );
        if let (Ok(u), Ok(h)) = (std::ffi::CString::new(url), std::ffi::CString::new(html)) {
            // SAFETY: two NUL-terminated strings, copied by Qt before returning.
            unsafe { ost_set_clipboard(u.as_ptr(), h.as_ptr()) };
            self.as_mut().toast(&tr("Copied to clipboard"), "success");
        }
    }

    pub fn custom_emoji_send_url(&self, document_id: &QString) -> QString {
        let base = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.get_region_gtms())
            .and_then(|g| {
                g.get("amsV2")
                    .and_then(|v| v.as_str())
                    .map(|u| u.trim_end_matches('/').to_string())
            })
            .unwrap_or_else(|| "https://us-prod.asyncgw.teams.microsoft.com".into());
        QString::from(
            api::custom_emoji::picture_url(&base, &document_id.to_string(), true).as_str(),
        )
    }

    pub fn load_custom_emoji(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let list = api::custom_emoji::list(&client).await?;
                // Creators by name, for "Created by … on …".
                let mut out = Vec::new();
                for e in list {
                    // `creator` may be "{prefix}_{oid without dashes}" (unconfirmed);
                    // Graph takes the plain oid or MRI forms.
                    let name = if e.creator.is_empty() { String::new() } else {
                        api::user_display_name(&client, &e.creator).await.unwrap_or_default()
                    };
                    out.push(json!({"id": e.id, "shortcut": e.shortcut, "document_id": e.document_id, "creator": e.creator, "created_on": e.created_on, "creator_name": name}));
                }
                // What the policy allows (Teams: create on unless off,
                // delete off unless on).
                let policy = api::custom_emoji::messaging_policy(&client).await.unwrap_or_default();
                let can_add = api::custom_emoji::find_bool(&policy, "createCustomEmojis").unwrap_or(true);
                let can_delete = api::custom_emoji::find_bool(&policy, "deleteCustomEmojis").unwrap_or(false);
                anyhow::Ok((out, can_add, can_delete))
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok((list, can_add, can_delete)) => {
                    this.as_mut().set_custom_emoji_can_add(can_add);
                    this.as_mut().set_custom_emoji_can_delete(can_delete);
                    this.as_mut()
                        .set_custom_emoji_json(QString::from(json!(list).to_string().as_str()))
                }
                Err(e) => tracing::warn!("custom emoji unavailable: {}", short_error(&e)),
            });
        });
    }

    pub fn add_custom_emoji(mut self: Pin<&mut Self>, name: &QString, path: &QString) {
        let name = name.to_string().trim().to_string();
        let path = crate::link_gate::file_url_to_path_string(&path.to_string());
        if !api::custom_emoji::valid_name(&name) {
            return;
        }
        self.as_mut()
            .set_custom_emoji_result(QString::from("adding"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let bytes = std::fs::read(&path)
                    .map_err(|e| api::custom_emoji::AddError::Other(e.to_string()))?;
                let client = TeamsClient::new()
                    .await
                    .map_err(|e| api::custom_emoji::AddError::Other(format!("{e:#}")))?;
                api::custom_emoji::add(&client, &name, bytes).await
            }
            .await;
            let outcome = match &result {
                Ok(_) => "ok".to_string(),
                Err(api::custom_emoji::AddError::AlreadyPresent) => "duplicate".into(),
                Err(api::custom_emoji::AddError::MaxLimitReached(n)) => format!("limit:{n}"),
                Err(e) => {
                    tracing::warn!("custom emoji not added: {e:?}");
                    "error".into()
                }
            };
            let _ = qt.queue(move |mut this| {
                if outcome == "ok" {
                    this.as_mut()
                        .toast(&tr("%1 was added").replace("%1", &name), "success");
                    this.as_mut().load_custom_emoji();
                }
                this.as_mut()
                    .set_custom_emoji_result(QString::from(outcome.as_str()));
            });
        });
    }

    pub fn delete_custom_emoji(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let Some(e) = api::custom_emoji::CustomEmoji::from_id(&id) else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::custom_emoji::delete(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().toast(
                        &tr("%1 deleted for your organization.").replace("%1", &e.shortcut),
                        "success",
                    );
                    this.as_mut().load_custom_emoji();
                }
                Err(err) => {
                    tracing::warn!("custom emoji not deleted: {}", short_error(&err));
                    this.as_mut()
                        .toast(&tr("Unable to delete. Please try again."), "error");
                }
            });
        });
    }

    pub fn search_gifs(self: Pin<&mut Self>, query: &QString) {
        static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        let query = query.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // Teams' default GIPHY rating ("Moderate" → g), in the UI's language.
                api::funstuff::search_raw(
                    &client,
                    api::funstuff::FunKind::Gifs,
                    &query,
                    "g",
                    "en-us",
                )
                .await
            }
            .await;
            let json = match result {
                Ok(v) => json!({ "query": query, "items": api::funstuff::items(&v) }),
                Err(e) => json!({ "query": query, "items": [], "error": short_error(&e) }),
            };
            let _ = qt.queue(move |mut this| {
                // Only the newest search counts (typing fires several).
                if GENERATION.load(Ordering::SeqCst) == generation {
                    this.as_mut()
                        .set_fun_results_json(QString::from(json.to_string().as_str()));
                }
            });
        });
    }

    pub fn set_chat_unread(mut self: Pin<&mut Self>, chat_id: &QString, unread: bool) {
        let chat_id = chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let changed = if unread {
            self.as_mut().rust_mut().unread.insert(chat_id.clone())
        } else {
            self.as_mut().rust_mut().unread.remove(&chat_id)
        };
        if changed {
            self.as_mut().publish_chats();
        }
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                if unread {
                    api::messages::mark_chat_unread_from_latest(&client, &chat_id).await
                } else {
                    api::messages::mark_chat_read_to_latest(&client, &chat_id).await
                }
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("mark read/unread failed: {}", short_error(&e));
            }
        });
    }

    pub fn add_chat_members(mut self: Pin<&mut Self>, mris_json: &QString, days: i32) {
        let chat_id = self.rust().current_chat_id.to_string();
        let mris: Vec<String> = serde_json::from_str(&mris_json.to_string()).unwrap_or_default();
        if chat_id.is_empty() || mris.is_empty() {
            return;
        }
        let history = match days {
            d if d < 0 => api::msgactions::SharedHistory::None,
            0 => api::msgactions::SharedHistory::All,
            d => api::msgactions::SharedHistory::Days(d as u32),
        };
        self.as_mut()
            .set_status_text(QString::from(tr("Adding people…")));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::add_chat_members(&client, &chat_id, &mris, history).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().set_status_text(QString::from(""));
                    this.as_mut().load_chat_members();
                    // Its picture shows its members.
                    this.as_mut().forget_photos(&format!("chat:{chat_id}"));
                }
                Err(e) => {
                    tracing::warn!("add chat members: {}", short_error(&e));
                    this.as_mut().set_status_text(QString::from(
                        tr("We couldn't add one or more people to the chat").as_str(),
                    ))
                }
            });
        });
    }

    pub fn file_size(&self, path: &QString) -> i64 {
        // (A path or a file URL, review M3a.)
        std::fs::metadata(crate::link_gate::file_url_to_path(&path.to_string()))
            .map(|m| m.len() as i64)
            .unwrap_or(-1)
    }

    pub fn copy_text(mut self: Pin<&mut Self>, text: &QString) {
        if let Ok(t) = std::ffi::CString::new(text.to_string()) {
            // SAFETY: a NUL-terminated string (and an empty one), copied by
            // Qt before returning.
            unsafe { ost_set_clipboard(t.as_ptr(), c"".as_ptr()) };
            self.as_mut().toast(&tr("Copied to clipboard"), "success");
        }
    }

    pub fn show_toast(self: Pin<&mut Self>, text: &QString, intent: &QString) {
        self.toast(&text.to_string(), &intent.to_string());
    }

    pub fn copy_html(self: Pin<&mut Self>, html: &QString, text: &QString) {
        if let (Ok(t), Ok(h)) = (
            std::ffi::CString::new(text.to_string()),
            std::ffi::CString::new(html.to_string()),
        ) {
            // SAFETY: NUL-terminated strings, copied by Qt before returning.
            unsafe { ost_set_clipboard(t.as_ptr(), h.as_ptr()) };
        }
    }

    pub fn remove_chat_member(self: Pin<&mut Self>, mri: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        let mri = mri.to_string();
        if chat_id.is_empty() || mri.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::remove_chat_member(&client, &chat_id, &mri).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().load_chat_members();
                    this.as_mut().forget_photos(&format!("chat:{chat_id}"));
                }
                Err(e) => {
                    tracing::warn!("remove chat member: {}", short_error(&e));
                    this.as_mut().set_status_text(QString::from(
                        tr("We couldn't remove one or more people from the chat").as_str(),
                    ))
                }
            });
        });
    }

    pub fn set_chat_muted(mut self: Pin<&mut Self>, chat_id: &QString, muted: bool) {
        let chat_id = chat_id.to_string();
        if chat_id.is_empty() || chat_id.starts_with("48:") {
            return;
        }
        // Show it at once, as Teams does; the reload confirms or undoes it.
        if let Some(c) = self
            .as_mut()
            .rust_mut()
            .chats
            .iter_mut()
            .find(|c| c["id"].as_str() == Some(chat_id.as_str()))
        {
            c["muted"] = json!(muted);
        }
        self.as_mut().publish_chats();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_muted(&client, &chat_id, muted).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    this.as_mut()
                        .set_status_text(QString::from(short_error(e).as_str()));
                }
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn set_meeting_topic(self: Pin<&mut Self>, thread_id: &QString, topic: &QString) {
        let topic = topic.to_string().trim().to_string();
        let thread = thread_id.to_string();
        if topic.is_empty() || topic.chars().count() > 250 || thread.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_topic(&client, &thread, &topic).await
            }
            .await;
            match result {
                Ok(()) => {
                    let _ = qt.queue(|mut this| this.as_mut().reload_chats());
                }
                Err(e) => tracing::warn!("meeting title: {}", short_error(&e)),
            }
        });
    }

    pub fn answer_chat_request(
        self: Pin<&mut Self>,
        chat_id: &QString,
        mri: &QString,
        action: &QString,
    ) {
        let (chat_id, mri, action) = (chat_id.to_string(), mri.to_string(), action.to_string());
        let answer = match action.as_str() {
            "accept" => api::msgactions::RequestAnswer::Accept,
            "block" => api::msgactions::RequestAnswer::Block,
            _ => return,
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::answer_chat_request(&client, &chat_id, &mri, answer).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let ok = result.is_ok();
                if ok {
                    remember_request_answer(
                        &chat_id,
                        if action == "block" {
                            "Blocked"
                        } else {
                            "Accepted"
                        },
                    );
                }
                if let Err(e) = &result {
                    tracing::warn!("chat request {action}: {}", short_error(e));
                    this.as_mut()
                        .set_status_text(QString::from(short_error(e).as_str()));
                } else if let Some(c) = this
                    .as_mut()
                    .rust_mut()
                    .chats
                    .iter_mut()
                    .find(|c| c["id"].as_str() == Some(chat_id.as_str()))
                {
                    // Shown at once; the reload confirms it.
                    c["request"] = json!(false);
                    c["requestListed"] = json!(false);
                    if action == "block" {
                        c["hidden"] = json!(true);
                    }
                }
                if ok {
                    this.as_mut().publish_chats();
                }
                this.as_mut().chat_request_answered(
                    QString::from(chat_id.as_str()),
                    QString::from(action.as_str()),
                    ok,
                );
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn rename_chat(mut self: Pin<&mut Self>, topic: &QString) {
        let topic = topic.to_string().trim().to_string();
        let chat_id = self.rust().current_chat_id.to_string();
        if topic.is_empty()
            || topic.chars().count() > 250
            || topic.contains(':')
            || chat_id.is_empty()
        {
            return;
        }
        self.as_mut()
            .set_current_chat_name(QString::from(topic.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_topic(&client, &chat_id, &topic).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_chats(),
                Err(e) => this
                    .as_mut()
                    .set_status_text(QString::from(short_error(&e).as_str())),
            });
        });
    }

    /// Change a flag on a message in the open chat's last timeline, then
    /// redraw.
    pub(super) fn update_shown(
        mut self: Pin<&mut Self>,
        message_id: &str,
        f: impl Fn(&mut api::messages::MessageView),
    ) {
        let chat_id = self.chat_of(message_id);
        let channel = chat_id.split(';').next().unwrap_or_default().to_string();
        for (key, t) in server_timelines().lock().unwrap().iter_mut() {
            if *key == chat_id || window_channel(key) == channel.as_str() {
                for m in t.iter_mut().filter(|m| m.id == message_id) {
                    f(m);
                }
            }
        }
        self.as_mut().refresh_lies();
    }

    pub fn set_message_saved(mut self: Pin<&mut Self>, message_id: &QString, save: bool) {
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        // Teams flips the label at once and puts it back if the save fails.
        self.as_mut().update_shown(&id, |m| m.saved = save);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_saved(&client, &chat_id, "", &id, save).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("save failed: {}", short_error(&e));
                let _ = qt.queue(move |mut this| {
                    this.as_mut().update_shown(&id, |m| m.saved = !save);
                    let msg = if save {
                        tr("Your item couldn't be saved")
                    } else {
                        tr("Your item couldn't be unsaved")
                    };
                    this.as_mut().set_status_text(QString::from(msg));
                });
            }
        });
    }

    pub fn mark_message_unread(
        mut self: Pin<&mut Self>,
        message_id: &QString,
        client_message_id: &QString,
    ) {
        let (chat_id, id, cmid) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
            client_message_id.to_string(),
        );
        let Ok(arrival) = id.parse::<i64>() else {
            return;
        };
        // The chat shows as unread in the list (Teams' bookmark).
        if self.as_mut().rust_mut().unread.insert(chat_id.clone()) {
            self.as_mut().publish_chats();
        }
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::mark_unread(&client, &chat_id, arrival, &cmid).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("mark as unread failed: {}", short_error(&e));
            }
        });
    }

    pub fn set_message_pinned(mut self: Pin<&mut Self>, message_id: &QString, pin: bool) {
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        self.as_mut().update_shown(&id, |m| m.pinned = pin);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_pinned(&client, &chat_id, &id, pin).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(order) => {
                    // The pins kept are the open chat's.
                    if this.rust().current_chat_id.to_string() == chat_id {
                        *pinned_order().lock().unwrap() = (chat_id.clone(), order);
                    }
                    this.as_mut().reload_where(&chat_id);
                }
                Err(e) => {
                    tracing::warn!("pin failed: {}", short_error(&e));
                    this.as_mut().update_shown(&id, |m| m.pinned = !pin);
                    let msg = if pin {
                        tr("Couldn't pin message")
                    } else {
                        tr("Couldn't unpin message")
                    };
                    this.as_mut().set_status_text(QString::from(msg));
                }
            });
        });
    }

    pub fn load_message_readers(self: Pin<&mut Self>, message_id: &QString) {
        let (chat_id, id) = (
            self.rust().current_chat_id.to_string(),
            message_id.to_string(),
        );
        let Ok(arrival) = id.parse::<u64>() else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let (mris, total) = api::msgactions::readers(&client, &chat_id, arrival).await?;
                let mut readers = Vec::new();
                for mri in mris {
                    let name = api::messages::person_name(&client, &mri)
                        .await
                        .unwrap_or_else(|| tr("Unknown user"));
                    readers.push(json!({ "mri": mri, "name": name }));
                }
                anyhow::Ok(json!({ "message_id": id, "total": total, "readers": readers }))
            }
            .await;
            match result {
                Ok(v) => {
                    let text = v.to_string();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_message_readers_json(QString::from(text.as_str()))
                    });
                }
                Err(e) => tracing::warn!("read receipts unavailable: {}", short_error(&e)),
            }
        });
    }

    /// Show Teams' in-app toast.
    pub(super) fn toast(mut self: Pin<&mut Self>, text: &str, intent: &str) {
        let id = teams_cli::clock::now_ms();
        let v = json!({ "id": id, "text": text, "intent": intent }).to_string();
        self.as_mut().set_toast_json(QString::from(v.as_str()));
    }

    /// A toast with a second line and/or an action the window runs
    /// (`view`: "reminders" opens Chat ▸ Reminders).
    pub(super) fn toast_with(
        mut self: Pin<&mut Self>,
        text: &str,
        body: &str,
        intent: &str,
        view: &str,
    ) {
        let id = teams_cli::clock::now_ms();
        let v = json!({ "id": id, "text": text, "body": body, "intent": intent, "view": view })
            .to_string();
        self.as_mut().set_toast_json(QString::from(v.as_str()));
    }

    pub fn forward_message(
        self: Pin<&mut Self>,
        message_id: &QString,
        targets_json: &QString,
        note: &QString,
    ) {
        let ids = vec![message_id.to_string()];
        self.forward_ids(ids, targets_json, note);
    }

    pub fn forward_messages(
        self: Pin<&mut Self>,
        ids_json: &QString,
        targets_json: &QString,
        note: &QString,
    ) {
        let mut ids: Vec<String> = serde_json::from_str(&ids_json.to_string()).unwrap_or_default();
        // Teams sends the selection in message order.
        ids.sort_by_key(|i| i.parse::<u64>().unwrap_or(0));
        ids.dedup();
        if ids.is_empty() {
            return;
        }
        self.forward_ids(ids, targets_json, note);
    }

    pub(super) fn forward_ids(
        self: Pin<&mut Self>,
        ids: Vec<String>,
        targets_json: &QString,
        note: &QString,
    ) {
        let source = window_channel(&self.chat_of(&ids[0])).to_string();
        let note = note.to_string();
        let targets: Vec<serde_json::Value> =
            serde_json::from_str(&targets_json.to_string()).unwrap_or_default();
        let group_chats = group_chat_ids(&self.rust().chats_json.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let target = picked_conversation(&client, &targets, &group_chats).await?;
                let note_html = if note.trim().is_empty() {
                    String::new()
                } else {
                    api::outbox::plain_html(&note)
                };
                api::msgactions::forward(&client, &source, &ids, &target, &note_html).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(_) => this.as_mut().toast(&tr("Message forwarded"), "success"),
                Err(e) => {
                    tracing::warn!("forward failed: {}", short_error(&e));
                    this.as_mut().toast(&tr("Failed to forward"), "error");
                }
            });
        });
    }

    pub fn report_message(mut self: Pin<&mut Self>, message_id: &QString, comment: &QString) {
        let (chat_id, id, comment) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
            comment.to_string(),
        );
        self.as_mut().set_report_result(QString::from("sending"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::report_security(&client, &chat_id, &id, &comment).await
            }
            .await;
            if let Err(e) = &result {
                tracing::warn!("report failed: {}", short_error(e));
            }
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_report_result(QString::from(if result.is_ok() { "ok" } else { "error" }))
            });
        });
    }

    pub fn set_work_location_detection(self: Pin<&mut Self>, mode: &QString) {
        use crate::work_location::Mode;
        let m = match mode.to_string().as_str() {
            "on" => Mode::On,
            "ask" => Mode::Ask,
            _ => Mode::Off,
        };
        let qt = std::sync::Mutex::new(self.qt_thread());
        let sink: crate::work_location::Sink =
            Box::new(move |kind: &str, data: serde_json::Value| {
                let (kind, json) = (kind.to_string(), data.to_string());
                let Ok(qt) = qt.lock() else { return };
                let _ = qt.queue(move |mut this| {
                    this.as_mut().work_location_banner(
                        QString::from(kind.as_str()),
                        QString::from(json.as_str()),
                    )
                });
            });
        crate::work_location::set_mode(m, runtime(), sink);
    }

    pub fn set_work_location_today(mut self: Pin<&mut Self>, location: &QString) {
        let location = location.to_string();
        let before = self.rust().my_work_location.clone();
        let before_detail = self.rust().my_work_location_detail.clone();
        self.as_mut()
            .set_my_work_location(QString::from(location.as_str()));
        // Set by hand: no check-in's building any more.
        self.as_mut().set_my_work_location_detail(QString::from(
            json!({ "building": "", "source": "ForcedLocation" })
                .to_string()
                .as_str(),
        ));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            let loc = (!location.is_empty()).then_some(location.as_str());
            if let Err(e) = teams_cli::api::presence::set_work_location(&http, loc).await {
                tracing::warn!("set work location failed: {}", short_error(&e));
                let _ = qt.queue(move |mut this| {
                    this.as_mut().set_my_work_location(before);
                    this.as_mut().set_my_work_location_detail(before_detail);
                });
            }
        });
    }

    pub fn report_meeting_chat(
        self: Pin<&mut Self>,
        thread: &QString,
        ical_uid: &QString,
        comment: &QString,
        reported_json: &QString,
    ) {
        CALL.with(|call| {
            call.send_meeting_report(
                thread.to_string(),
                Some(ical_uid.to_string()),
                comment.to_string(),
                reported_json.to_string(),
            )
        });
    }

    pub fn editor_set_text(self: Pin<&mut Self>, doc: &QString, text: &QString) {
        editor().set_text(&doc.to_string(), &text.to_string());
    }

    pub fn editor_close(self: Pin<&mut Self>, doc: &QString) {
        editor().close(&doc.to_string());
    }

    pub fn compose_copilot_rewrite(
        self: Pin<&mut Self>,
        request: &QString,
        rewrite_json: &QString,
    ) {
        if !teams_cli::policy::current().copilot_allowed() {
            return;
        }
        let request = request.to_string();
        let mut r: api::compose_copilot::Rewrite =
            serde_json::from_str(&rewrite_json.to_string()).unwrap_or_default();
        if r.tenant_id.is_empty() {
            r.tenant_id = TENANT_ID.get().cloned().unwrap_or_default();
        }
        compose_copilot().rewrite(&request, r);
    }

    pub fn editor_add_word(self: Pin<&mut Self>, word: &QString) {
        editor().add_to_dictionary(&word.to_string());
    }

    pub fn editor_ignore_word(self: Pin<&mut Self>, word: &QString) {
        editor().ignore_all(&word.to_string());
    }

    pub fn third_party_notices_url(&self) -> QString {
        const NOTICES: &str = include_str!("../THIRD-PARTY-NOTICES.md");
        let dir = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
            .unwrap_or_else(std::env::temp_dir)
            .join("ost");
        let path = dir.join("THIRD-PARTY-NOTICES.md");
        match std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, NOTICES)) {
            Ok(()) => QString::from(format!("file://{}", path.display()).as_str()),
            Err(e) => {
                tracing::warn!("third-party notices: {e}");
                QString::default()
            }
        }
    }

    pub fn ecs_setting(&self, area: &QString, key: &QString) -> QString {
        api::ecs::setting(&area.to_string(), &key.to_string())
            .map(|v| QString::from(v.to_string().as_str()))
            .unwrap_or_default()
    }

    pub fn restart_app(self: Pin<&mut Self>) {
        RESTART.store(true, std::sync::atomic::Ordering::SeqCst);
        tracing::info!("restarting (Refresh license and restart)");
        quit_application();
    }

    pub fn rtl_flip_icons_json(self: Pin<&mut Self>) -> QString {
        QString::from(include_str!("../i18n/rtl_flip_icons.json"))
    }

    pub fn numeric_date(&self, ms: f64) -> QString {
        let Ok(t) = jiff::Timestamp::from_millisecond(ms as i64) else {
            return QString::default();
        };
        let date = t.to_zoned_datetime(jiff::tz::TimeZone::system()).date();
        QString::from(api::regional::numeric_date(&regional_in_effect().0, date).as_str())
    }

    pub fn regional_formats_json(self: Pin<&mut Self>) -> QString {
        use teams_cli::api::regional::{to_qt, without_year};
        let (culture, f) = regional_in_effect();
        QString::from(
            serde_json::json!({
                "culture": culture,
                "shortDate": to_qt(&f.short_date),
                "shortDateNoYear": to_qt(&without_year(&f.short_date, culture)),
                "longDate": to_qt(&f.long_date),
                "longDateNoYear": to_qt(&without_year(&f.long_date, culture)),
                "shortTime": to_qt(&f.short_time),
                "longTime": to_qt(&f.long_time),
                "firstDayOfWeek": f.first_day_of_week,
            })
            .to_string()
            .as_str(),
        )
    }

    pub fn regional_options_json(self: Pin<&mut Self>) -> QString {
        use teams_cli::api::regional as r;
        let c = regional_choice(&load_settings());
        let os = r::resolve(
            &r::Choice {
                follow_os: true,
                ..Default::default()
            },
            &app_locale(),
        );
        let os_language = app_locale().to_lowercase();
        let time_formats: Vec<_> = r::TIME_FORMATS
            .iter()
            .map(|(s, l)| serde_json::json!({"short": s, "long": l}))
            .collect();
        QString::from(
            serde_json::json!({
                "followOs": c.follow_os,
                "appLanguage": c.app_language,
                "dateFormat": c.date_format,
                "timeFormat": c.time_format,
                "languages": r::available_app_languages(),
                "dateFormats": r::DATE_FORMATS,
                "timeFormats": time_formats,
                "os": {"appLanguage": os_language, "dateFormat": os.short_date, "timeFormat": os.short_time},
            })
            .to_string()
            .as_str(),
        )
    }

    pub fn save_regional_and_restart(
        self: Pin<&mut Self>,
        follow_os: bool,
        app_language: &QString,
        date_format: &QString,
        time_format: &QString,
    ) {
        let saved = update_settings(|map| {
            map.insert(
                "regionalFollowOs".into(),
                serde_json::Value::String(follow_os.to_string()),
            );
            if !follow_os {
                map.insert(
                    "appLanguage".into(),
                    serde_json::Value::String(app_language.to_string()),
                );
                map.insert(
                    "regionalDateFormat".into(),
                    serde_json::Value::String(date_format.to_string()),
                );
                map.insert(
                    "regionalTimeFormat".into(),
                    serde_json::Value::String(time_format.to_string()),
                );
            }
        });
        if let Err(e) = saved {
            tracing::warn!("saving settings failed: {}", short_error(&e));
            return;
        }
        RESTART.store(true, std::sync::atomic::Ordering::SeqCst);
        tracing::info!("restarting for language and regional formats");
        quit_application();
    }

    pub fn translate_message(mut self: Pin<&mut Self>, message_id: &QString, on: bool) {
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        let key = (chat_id.clone(), id.clone());
        // See original only hides the translation; Translate re-shows a
        // cached one (Teams' TranslationJob).
        {
            let mut t = translations().lock().unwrap();
            if let Some(entry) = t.get_mut(&key) {
                entry.1 = on;
                drop(t);
                self.as_mut().refresh_lies();
                return;
            }
        }
        if !on {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // Into "Translate messages into this language".
                let lang = translation_settings().target;
                api::msgactions::translate(&client, &chat_id, &id, &lang).await
            }
            .await;
            // Done shows the translation; a failure shows Teams' "Failed to
            // translate" by the time; "not needed" changes nothing.
            let tr = match result {
                Ok(tr) => tr,
                Err(e) => {
                    tracing::warn!("translation failed: {}", short_error(&e));
                    api::msgactions::Translation {
                        status: "UnknownError".into(),
                        ..Default::default()
                    }
                }
            };
            let _ = qt.queue(move |mut this| {
                if tr.status != "TranslationNotNeeded" {
                    translations().lock().unwrap().insert(key, (tr, true));
                    this.as_mut().refresh_lies();
                }
            });
        });
    }

    pub fn set_next_importance(mut self: Pin<&mut Self>, importance: &QString) {
        let v = importance.to_string();
        self.as_mut().rust_mut().next_importance = if v == "high" || v == "urgent" {
            v
        } else {
            String::new()
        };
    }

    pub fn set_next_post(mut self: Pin<&mut Self>, post_json: &QString) {
        self.as_mut().rust_mut().next_post = NextPost::from_json(&post_json.to_string());
    }

    /// Put the post composer's fields on a new channel post.
    pub(super) fn apply_next_post(mut self: Pin<&mut Self>, o: &mut api::outbox::Outgoing) {
        let Some(p) = self.as_mut().rust_mut().next_post.take() else {
            return;
        };
        if !o.conversation_id.ends_with("@thread.tacv2")
            || o.conversation_id.contains(";messageid=")
        {
            return;
        }
        o.subject = p.subject.trim().chars().take(250).collect();
        o.threads_layout = p.threads;
        if !p.threads {
            o.reply_permission = p.reply_permission;
            o.cross_post_channels = p
                .cross_post
                .into_iter()
                .filter(|c| *c != o.conversation_id)
                .collect();
        }
        if !p.threads && !p.theme.is_empty() && p.theme.parse::<u8>().is_ok_and(|t| t < 12) {
            o.title = p.title.trim().chars().take(44).collect();
            o.banner_theme = Some(p.theme);
            if !p.image.is_empty() {
                o.banner_image = Some(api::outbox::BannerImage {
                    path: p.image,
                    width: p.image_w,
                    height: p.image_h,
                    ..Default::default()
                });
            }
        }
    }

    /// Send `o`: an announcement's picture goes to AMS first (readable in
    /// the channel), as Teams uploads it before posting.
    pub(super) fn submit_outgoing(self: Pin<&mut Self>, mut o: api::outbox::Outgoing) {
        let Some(img) = o.banner_image.clone().filter(|i| i.id.is_empty()) else {
            let _rt = runtime().enter();
            outbox().submit(o);
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let base = client.ams_url().context("No media store address")?;
                let bytes = std::fs::read(&img.path).context("Reading the banner picture")?;
                let id = client
                    .ams_upload_image(&o.conversation_id, bytes, "image.png")
                    .await?;
                anyhow::Ok((format!("{base}/v1/objects/{id}/views/imgpsh_fullsize"), id))
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok((src, id)) => {
                    if let Some(i) = o.banner_image.as_mut() {
                        i.src = src;
                        i.id = id;
                    }
                    let _rt = runtime().enter();
                    outbox().submit(o);
                }
                Err(e) => this.as_mut().set_status_text(QString::from(
                    tr("Couldn't upload the picture: %1")
                        .replace("%1", &short_error(&e))
                        .as_str(),
                )),
            });
        });
    }

    pub fn set_reply_quote(mut self: Pin<&mut Self>, quote_json: &QString) {
        self.as_mut().rust_mut().reply_quote = serde_json::from_str(&quote_json.to_string()).ok();
    }

    /// Redraw the open chat's messages being sent over its last timeline.
    pub(super) fn refresh_lies(mut self: Pin<&mut Self>) {
        self.as_mut().refresh_thread_windows();
        self.publish_open_timeline();
    }

    /// Draw the open chat's timeline as kept (`server_timelines`), with
    /// what is being sent over it; nothing when that changes nothing.
    pub(super) fn publish_open_timeline(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        // A chat whose timeline could not load still shows what is being sent.
        let timeline = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id)
            .cloned()
            .unwrap_or_default();
        let Ok(json) = serde_json::to_string(&with_lies(&chat_id, timeline)) else {
            return;
        };
        if self.rust().messages_json.to_string() != json {
            self.as_mut()
                .set_messages_json(QString::from(json.as_str()));
        }
    }

    /// Retry a failed message (Teams: same clientmessageid, sent again).
    pub fn retry_failed_message(self: Pin<&mut Self>, client_message_id: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        let last = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id)
            .and_then(|t| t.iter().filter_map(|m| m.id.parse::<i64>().ok()).max());
        let _rt = runtime().enter();
        outbox().retry(&client_message_id.to_string(), last);
    }

    /// Delete a failed message (Teams: local only).
    pub fn delete_failed_message(self: Pin<&mut Self>, client_message_id: &QString) {
        outbox().delete(&client_message_id.to_string());
    }

    /// Scrolled to the top: load the page before (Teams pages back with the
    /// syncState of the page's backwardLink), then show the merged timeline.
    pub fn load_older_messages(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        let token = older_pages()
            .lock()
            .unwrap()
            .get(&chat_id)
            .and_then(|e| e.1.clone());
        let Some(token) = token else { return };
        if self.rust().messages_loading_older {
            return;
        }
        self.as_mut().set_messages_loading_older(true);
        crate::open_timing::mark("older: asked", 0.0, 0);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                crate::open_timing::timed(
                    "req: older page",
                    api::messages::read_timeline_page(
                        &client,
                        &chat_id,
                        api::messages::PAGE_SIZE,
                        Some(&token),
                    ),
                )
                .await
            }
            .await;
            match result {
                Ok(page) => {
                    if let Some(entry) = older_pages().lock().unwrap().get_mut(&chat_id) {
                        entry.0 = api::messages::merge_pages(
                            &page.messages,
                            std::mem::take(&mut entry.0),
                        );
                        entry.1 = page.older;
                    }
                    let _ = qt.queue(|mut this| this.as_mut().reload_messages());
                }
                Err(e) => {
                    tracing::warn!("older messages: {}", short_error(&e));
                    let _ = qt.queue(|mut this| this.as_mut().set_messages_loading_older(false));
                }
            }
        });
    }

    /// Load the open chat's messages. One load of a chat runs at a time:
    /// asked again while it runs (a burst of pushes, a page of older
    /// messages), it runs once more when it's done (TASK-0457). Another
    /// chat's load starts at once.
    pub(super) fn reload_messages(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        self.start_messages_load(chat_id);
    }

    /// Load a chat's messages into the open chat's (applied only while it
    /// is the open one).
    pub(super) fn start_messages_load(mut self: Pin<&mut Self>, chat_id: String) {
        if self
            .rust()
            .messages_load
            .as_ref()
            .is_some_and(|(c, _)| *c == chat_id)
        {
            self.as_mut().rust_mut().messages_load_again = true;
            crate::open_timing::mark("reload: folded into the load running", 0.0, 0);
            return;
        }
        let seq = self.rust().messages_load_seq + 1;
        self.as_mut().rust_mut().messages_load_seq = seq;
        self.as_mut().rust_mut().messages_load = Some((chat_id.clone(), seq));
        self.as_mut().rust_mut().messages_load_again = false;
        let tombstones = channel_keeps_tombstones(&chat_id, self.channel_is_threads(&chat_id));
        let qt = self.qt_thread();
        crate::open_timing::mark("reload: spawn", 0.0, 0);
        runtime().spawn(async move {
            let wanted = chat_id.clone();
            let result = load_messages(chat_id, tombstones).await;
            tracing::info!(ok = result.is_ok(), "messages loaded");
            crate::open_timing::mark("load: done", 0.0, 0);
            let _ = qt.queue(move |mut this| {
                crate::open_timing::mark("gui: result applied", 0.0, 0);
                // A later load (of another chat) has taken over.
                if this.rust().messages_load.as_ref().map(|(_, n)| *n) != Some(seq) {
                    return;
                }
                this.as_mut().rust_mut().messages_load = None;
                let again = std::mem::take(&mut this.as_mut().rust_mut().messages_load_again);
                // Ignore a late answer for a chat the user has already left.
                if this.rust().current_chat_id.to_string() != wanted {
                    return;
                }
                if again {
                    this.as_mut().reload_messages();
                }
                if std::mem::take(&mut this.as_mut().rust_mut().scheduled_after_load) {
                    this.as_mut().load_scheduled();
                }
                match result {
                    Ok((json, last_id, has_older)) => {
                        let banner = pinned_banner_json(&wanted);
                        this.as_mut()
                            .set_pinned_json(QString::from(banner.as_str()));
                        this.as_mut().set_messages_has_older(has_older);
                        this.as_mut().set_messages_loading_older(false);
                        let watch = crate::open_timing::Watch::start();
                        let n = json.len() as i64;
                        this.as_mut()
                            .set_messages_json(QString::from(json.as_str()));
                        crate::open_timing::mark("gui: set messages_json", watch.ms(), n);
                        // (A message shown from a push after this load kept
                        // its timeline is in the kept one, not in `json`.)
                        if has_pushed(&wanted) {
                            this.as_mut().publish_open_timeline();
                        }
                        this.as_mut().set_messages_cached(false);
                        let read_to = read_at_open()
                            .lock()
                            .unwrap()
                            .get(&wanted)
                            .copied()
                            .flatten()
                            .map(|h| h.to_string())
                            .unwrap_or_default();
                        if this.rust().chat_read_to.to_string() != read_to {
                            this.as_mut()
                                .set_chat_read_to(QString::from(read_to.as_str()));
                        }
                        // (The kept timeline: newer when a message was
                        // shown from a push meanwhile.)
                        this.as_mut().rust_mut().newest_message_id =
                            kept_newest_ids(&wanted).or(last_id);
                        this.as_mut().mark_current_read();
                    }
                    Err(e) => {
                        this.as_mut().set_messages_cached(false);
                        this.as_mut()
                            .set_status_text(QString::from(short_error(&e).as_str()));
                    }
                }
            });
        });
    }

    /// Joined teams with their channels, for the chat pane.
    pub(super) fn load_teams(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // Teams' own list: which channels you show, unread, New.
                let teams = api::teams::list_teams_csa(&client).await?;
                Ok::<_, anyhow::Error>((client, teams))
            }
            .await;
            match result {
                Ok((client, teams)) => {
                    // (As JSON here, off the GUI thread, and written out once.)
                    let mut v = serde_json::to_value(&teams).unwrap_or_else(|_| json!([]));
                    // A team picture whose ETag changed is fetched again (as
                    // Teams asks for it by ETag).
                    let changed: Vec<String> = teams
                        .iter()
                        .filter(|t| team_picture_changed(&t.id, &t.picture_etag))
                        .map(|t| format!("team:{}", t.id))
                        .collect();
                    let _ = qt.queue(move |mut this| {
                        for id in &changed {
                            this.as_mut().forget_photos(id);
                        }
                        // Layouts the chat service told us the list lacks.
                        let fixes = this.rust().channel_layouts.clone();
                        let gone = this.rust().deleted_teams.clone();
                        if let Some(a) = v.as_array_mut() {
                            a.retain(|t| {
                                !gone.contains(t["thread_id"].as_str().unwrap_or_default())
                            });
                        }
                        for t in v.as_array_mut().into_iter().flatten() {
                            for c in t["channels"].as_array_mut().into_iter().flatten() {
                                if let Some(l) = c["id"].as_str().and_then(|id| fixes.get(id)) {
                                    c["layout"] = json!(l);
                                }
                            }
                        }
                        this.as_mut()
                            .set_teams_json(QString::from(v.to_string().as_str()))
                    });
                    // Every team's tags: the @ picker offers them, and a
                    // mention of a tag you are in mentions you (as Teams'
                    // currentUserTagIds).
                    // (Four teams at once, not one after another.)
                    let tagged: Vec<_> = teams.iter().filter(|t| !t.thread_id.is_empty()).collect();
                    let mut read = Vec::new();
                    for group in tagged.chunks(4) {
                        let tags = futures::future::join_all(
                            group
                                .iter()
                                .map(|t| api::teams::team_tags(&client, &t.thread_id)),
                        )
                        .await;
                        read.extend(group.iter().copied().zip(tags));
                    }
                    let mut all = serde_json::Map::new();
                    for (t, tags) in read {
                        match tags {
                            Ok(tags) => {
                                all.insert(t.thread_id.clone(), json!(tags));
                            }
                            Err(e) => tracing::warn!("tags of {}: {}", t.name, short_error(&e)),
                        }
                    }
                    let text = serde_json::Value::Object(all).to_string();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_team_tags_json(QString::from(text.as_str()))
                    });
                }
                Err(e) => tracing::warn!("teams failed: {}", short_error(&e)),
            }
        });
    }

    /// Chats Teams considers unread (newer messages than our read horizon).
    pub(super) fn load_server_unread(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::messages::unread_chat_ids(&client).await
            }
            .await;
            match result {
                Ok(ids) => {
                    let _ = qt.queue(move |mut this| {
                        let current = this.rust().current_chat_id.to_string();
                        for id in ids.into_iter().filter(|i| *i != current) {
                            this.as_mut().rust_mut().unread.insert(id);
                        }
                        this.as_mut().publish_chats();
                    });
                }
                Err(e) => tracing::warn!("unread state failed: {}", short_error(&e)),
            }
        });
    }

    /// Mark the open chat read up to its newest message, if the window has
    /// focus and we have not already done so.
    pub fn mark_current_read(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        let Some(last) = self.rust().newest_message_id.clone() else {
            return;
        };
        if chat_id.is_empty() || !self.rust().window_active {
            return;
        }
        if !self.as_mut().rust_mut().marked_read.take(&chat_id, &last.0) {
            return;
        }
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::messages::mark_read(&client, &chat_id, &last.0, &last.1).await
            }
            .await;
            match result {
                Ok(()) => tracing::info!("marked read"),
                Err(e) => tracing::warn!("mark read failed: {}", short_error(&e)),
            }
        });
    }

    /// A custom emoji's picture as a file URL, fetched (and cached) on
    /// first use; "" until then (emoticonsVersion changes when it lands).
    pub(super) fn custom_emoji_picture(self: Pin<&mut Self>, document_id: &str) -> QString {
        let key = format!("custom:{document_id}");
        match emoticon_files().begin(&key) {
            api::disk_cache::Fetch::Ready(f) => return QString::from(f.as_str()),
            api::disk_cache::Fetch::Wait => return QString::default(),
            api::disk_cache::Fetch::Start => {}
        }
        if let Some(path) = custom_emoji_cached(document_id) {
            let url = format!("file://{}", path.display());
            emoticon_files().done(&key, url.clone());
            return QString::from(url.as_str());
        }
        let doc = document_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                custom_emoji_file(&client, &doc).await
            }
            .await;
            match result {
                Ok(path) => {
                    emoticon_files().done(&key, format!("file://{}", path.display()));
                    emoticon_landed(&qt);
                }
                Err(e) => {
                    emoticon_files().failed(&key);
                    tracing::warn!("custom emoji picture failed: {}", short_error(&e))
                }
            }
        });
        QString::default()
    }

    pub fn emoticon_unicode(&self, key: &QString) -> QString {
        emoticon_catalog()
            .read()
            .unwrap()
            .as_ref()
            .map(|c| QString::from(c.unicode(&key.to_string()).as_str()))
            .unwrap_or_default()
    }

    pub fn emoticon_url(self: Pin<&mut Self>, key: &QString, size: i32) -> QString {
        // A custom emoji ("{name};{documentId}"): its cached picture.
        if let Some(e) = api::custom_emoji::CustomEmoji::from_id(&key.to_string()) {
            return self.custom_emoji_picture(&e.document_id);
        }
        let catalog = emoticon_catalog().read().unwrap().clone();
        let qt = self.qt_thread();
        let Some(catalog) = catalog else {
            static LOADING: AtomicBool = AtomicBool::new(false);
            if !LOADING.swap(true, Ordering::SeqCst) {
                runtime().spawn(async move {
                    match api::emoticons::load_catalog(&cache_base(), "en-us").await {
                        Ok(c) => {
                            *emoticon_catalog().write().unwrap() = Some(std::sync::Arc::new(c));
                            let _ = qt.queue(|mut this| {
                                let v = this.rust().emoticons_version + 1;
                                this.as_mut().set_emoticons_version(v);
                            });
                        }
                        Err(e) => {
                            tracing::warn!("emoticons unavailable: {}", short_error(&e));
                            LOADING.store(false, Ordering::SeqCst);
                        }
                    }
                });
            }
            return QString::default();
        };
        let Some(url) = catalog.image_url(&key.to_string(), size.max(16) as u32, false) else {
            return QString::default();
        };
        match emoticon_files().begin(&url) {
            api::disk_cache::Fetch::Ready(f) => return QString::from(f.as_str()),
            api::disk_cache::Fetch::Wait => return QString::default(),
            api::disk_cache::Fetch::Start => {}
        }
        runtime().spawn(async move {
            match api::emoticons::image_file(&url, &cache_base()).await {
                Ok(path) => {
                    emoticon_files().done(&url, format!("file://{}", path.display()));
                    emoticon_landed(&qt);
                }
                Err(e) => {
                    emoticon_files().failed(&url);
                    tracing::warn!("emoticon image failed: {}", short_error(&e))
                }
            }
        });
        QString::default()
    }

    pub fn set_taskbar_badge(&self, count: i32, kind: &QString) {
        if let Ok(k) = std::ffi::CString::new(kind.to_string()) {
            // SAFETY: a NUL-terminated string read during the call, on the
            // GUI thread (QML calls this).
            unsafe { ost_set_taskbar_badge(count, k.as_ptr()) };
        }
        runtime().spawn(crate::launcher_badge::update(i64::from(count)));
    }

    pub fn ubar_arrange(
        &self,
        facts: &QString,
        widths: &QString,
        divider: f64,
        available: f64,
    ) -> QString {
        use teams_cli::calling::ubar;
        let facts: ubar::Facts = serde_json::from_str(&facts.to_string()).unwrap_or_default();
        let widths: HashMap<String, f64> =
            serde_json::from_str(&widths.to_string()).unwrap_or_default();
        // "default": every other control's slot (56, or 36 on the compact bar).
        let other = widths.get("default").copied().unwrap_or(56.0);
        let arranged = ubar::arrange(
            &facts,
            &|n| widths.get(n).copied().unwrap_or(other),
            divider,
            available,
        );
        QString::from(
            serde_json::to_string(&arranged)
                .unwrap_or_default()
                .as_str(),
        )
    }

    pub fn pin_fun_image(&self, url: &QString, on: bool) {
        let url = url.to_string();
        if api::emoticons::fun_media_host(&url) {
            api::emoticons::pin_fun_media(&url, on);
            // One going may make room for a GIF that was waiting for it:
            // the pictures are asked for again (Codex on #275).
            if !on && api::emoticons::take_fun_media_waiting() {
                emoticon_landed(&self.qt_thread());
            }
        }
    }

    pub fn fun_image(self: Pin<&mut Self>, url: &QString) -> QString {
        let url = url.to_string();
        if !api::emoticons::fun_media_host(&url) {
            return QString::default();
        }
        // (Its own key: the same address as a card picture is another file.)
        let key = format!("fun\u{1f}{url}");
        match emoticon_files().begin(&key) {
            api::disk_cache::Fetch::Ready(f) => return QString::from(f.as_str()),
            api::disk_cache::Fetch::Wait => return QString::default(),
            api::disk_cache::Fetch::Start => {}
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            match api::emoticons::fun_media_file(&url, &cache_base()).await {
                Ok(path) => {
                    emoticon_files().done(&key, format!("file://{}", path.display()));
                    emoticon_landed(&qt);
                }
                // No room while the GIFs on screen fill the folder: not a
                // failure (no back-off); it's asked for again when one goes.
                Err(e) if e.is::<api::emoticons::FunMediaNoRoom>() => {
                    emoticon_files().forget(&key);
                    tracing::debug!("GIF or sticker waits for room");
                }
                Err(e) => {
                    emoticon_files().failed(&key);
                    tracing::warn!("GIF or sticker failed: {}", short_error(&e))
                }
            }
        });
        QString::default()
    }

    pub fn card_image(self: Pin<&mut Self>, url: &QString) -> QString {
        let url = url.to_string();
        // An inline picture only as a base64 raster image: an SVG (Qt's
        // own loader) or anything else is not shown.
        if url
            .get(..5)
            .is_some_and(|p| p.eq_ignore_ascii_case("data:"))
        {
            if api::emoticons::raster_data_url(&url) {
                return QString::from(url.as_str());
            }
            return QString::default();
        }
        // https only: Teams doesn't load a card's plain-http pictures
        // (mixed content), and nothing goes over plain http.
        if !url.starts_with("https://") {
            return QString::default();
        }
        self.remote_picture(url, false)
    }

    pub fn picture(self: Pin<&mut Self>, url: &QString) -> QString {
        match picture_source(&url.to_string()) {
            PictureSource::Remote(u) => self.remote_picture(u, false),
            PictureSource::Refused => QString::default(),
            PictureSource::Local => url.clone(),
        }
    }

    pub fn app_picture(self: Pin<&mut Self>, url: &QString) -> QString {
        match picture_source(&url.to_string()) {
            // Microsoft's app catalog icons may be SVG (as a bot's icon).
            PictureSource::Remote(u) => self.remote_picture(u, true),
            PictureSource::Refused => QString::default(),
            PictureSource::Local => url.clone(),
        }
    }

    /// An https picture through the engine's checked fetch (no credentials
    /// but for Teams' own picture services, public addresses only, a size
    /// and time cap, raster formats or an SVG where `svg` or Microsoft's
    /// static content allows one), kept in the disk cache: its file URL,
    /// or "" until it lands (emoticonsVersion then changes). A copy kept
    /// by an earlier run is found at once, without waiting a turn.
    fn remote_picture(self: Pin<&mut Self>, url: String, svg: bool) -> QString {
        // (Its own key with `svg`: the same address may be kept as an SVG
        // for an app icon and refused as one for a card.)
        let key = if svg {
            format!("app\u{1f}{url}")
        } else {
            url.clone()
        };
        match emoticon_files().begin(&key) {
            api::disk_cache::Fetch::Ready(f) => return QString::from(f.as_str()),
            api::disk_cache::Fetch::Wait => return QString::default(),
            api::disk_cache::Fetch::Start => {}
        }
        if let Some(path) = api::emoticons::kept_remote_image(&url, &cache_base(), svg) {
            let file = format!("file://{}", path.display());
            emoticon_files().done(&key, file.clone());
            return QString::from(file.as_str());
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let client = TeamsClient::new().await.ok();
            match api::emoticons::remote_image_file(&url, &cache_base(), client.as_ref(), svg).await
            {
                Ok(path) => {
                    emoticon_files().done(&key, format!("file://{}", path.display()));
                    emoticon_landed(&qt);
                }
                Err(e) => {
                    emoticon_files().failed(&key);
                    tracing::warn!("picture failed: {}", short_error(&e))
                }
            }
        });
        QString::default()
    }

    pub fn emoticon_category_icon(self: Pin<&mut Self>, category_id: &QString) -> QString {
        let id: String = category_id
            .to_string()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        if id.is_empty() {
            return QString::default();
        }
        let url = format!(
            "{}/evergreen-assets/personal-expressions/v2/assets/categories/{id}/thumbnail.svg",
            api::emoticons::STATICS
        );
        match emoticon_files().begin(&url) {
            api::disk_cache::Fetch::Ready(f) => return QString::from(f.as_str()),
            api::disk_cache::Fetch::Wait => return QString::default(),
            api::disk_cache::Fetch::Start => {}
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let file = cache_base()
                .join("emoticons")
                .join(format!("category-{id}.svg"));
            let result = async {
                if !file.exists() {
                    let bytes = reqwest::get(&url)
                        .await?
                        .error_for_status()?
                        .bytes()
                        .await?;
                    std::fs::create_dir_all(file.parent().unwrap())?;
                    std::fs::write(&file, &bytes)?;
                }
                anyhow::Ok(())
            }
            .await;
            match result {
                Ok(()) => {
                    emoticon_files().done(&url, format!("file://{}", file.display()));
                    emoticon_landed(&qt);
                }
                Err(e) => {
                    emoticon_files().failed(&url);
                    tracing::warn!("emoticon category icon failed: {}", short_error(&e))
                }
            }
        });
        QString::default()
    }

    pub fn emoticon_catalog_json(self: Pin<&mut Self>) -> QString {
        let Some(c) = emoticon_catalog().read().unwrap().clone() else {
            // Starts the download; emoticonsVersion changes when it lands.
            let _ = self.emoticon_url(&QString::from("yes"), 20);
            return QString::default();
        };
        let list: Vec<_> = c
            .categories
            .iter()
            .map(|cat| {
                json!({
                    "id": cat.id,
                    "title": cat.title,
                    "emoticons": cat.emoticons.iter().map(|e| json!({"id": e.id, "description": e.description, "diverse": e.diverse, "keywords": e.keywords, "shortcuts": e.shortcuts})).collect::<Vec<_>>(),
                })
            })
            .collect();
        QString::from(serde_json::to_string(&list).unwrap_or_default().as_str())
    }

    /// Load the Recent emoticons (roamed, else Teams' defaults).
    pub(super) fn load_recent_reactions(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let prefs = match TeamsClient::new().await {
                Ok(c) => api::emoticons::reaction_prefs(&c).await,
                Err(_) => api::emoticons::ReactionPrefs::from_properties(&serde_json::Value::Null),
            };
            let recent = serde_json::to_string(&prefs.recent).unwrap_or_default();
            let quick = serde_json::to_string(&prefs.quick).unwrap_or_default();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_recent_reactions_json(QString::from(recent.as_str()));
                this.as_mut()
                    .set_quick_reactions_json(QString::from(quick.as_str()));
                this.as_mut().set_skin_tone(prefs.tone as i32);
            });
            if let Ok(c) = TeamsClient::new().await
                && let Ok(settings) = api::preferences::personal_settings(&c).await
            {
                let video = api::preferences::header_call_is_video(&settings);
                let _ = qt.queue(move |_| calling::set_header_call_video(video));
            }
            if let Ok(c) = TeamsClient::new().await
                && let Ok(bottom) = api::channels::new_posts_at_bottom(&c).await
            {
                let _ = qt.queue(move |mut this| this.as_mut().set_channel_posts_at_top(!bottom));
            }
        });
    }

    pub fn emoticon_in_tone(&self, key: &QString, tone: i32) -> QString {
        let out = api::emoticons::with_tone(
            emoticon_catalog().read().unwrap().as_deref(),
            &key.to_string(),
            tone.clamp(0, 5) as u8,
        );
        QString::from(out.as_str())
    }

    pub fn save_reaction_prefs(mut self: Pin<&mut Self>, slots_json: &QString, tone: i32) {
        let slots: Vec<String> = serde_json::from_str(&slots_json.to_string()).unwrap_or_default();
        let tone = tone.clamp(0, 5) as u8;
        let tone_changed = tone as i32 != self.rust().skin_tone;
        self.as_mut()
            .set_reaction_prefs_result(QString::from("saving"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::emoticons::set_default_reactions(&client, &slots).await?;
                if tone_changed {
                    api::emoticons::set_skin_tone(&client, tone).await?;
                }
                anyhow::Ok(())
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    let quick = serde_json::to_string(&slots).unwrap_or_default();
                    this.as_mut()
                        .set_quick_reactions_json(QString::from(quick.as_str()));
                    this.as_mut().set_skin_tone(tone as i32);
                    this.as_mut().set_reaction_prefs_result(QString::from("ok"));
                }
                Err(e) => {
                    tracing::warn!("reaction preferences not saved: {}", short_error(&e));
                    this.as_mut()
                        .set_reaction_prefs_result(QString::from("error"));
                }
            });
        });
    }

    pub fn emoticon_toned(&self, key: &QString) -> QString {
        let tone = self.rust().skin_tone.clamp(0, 5) as u8;
        let out = api::emoticons::with_tone(
            emoticon_catalog().read().unwrap().as_deref(),
            &key.to_string(),
            tone,
        );
        QString::from(out.as_str())
    }

    pub fn emoticon_name(&self, key: &QString) -> QString {
        let key = key.to_string();
        // A custom emoji's name is its shortcut (763654 `vt`).
        if let Some(e) = api::custom_emoji::CustomEmoji::from_id(&key) {
            return QString::from(e.shortcut.as_str());
        }
        let name = match emoticon_catalog().read().unwrap().as_ref() {
            Some(c) => c.reaction_name(&key),
            None => api::emoticons::parse_key(&key).0,
        };
        QString::from(name.as_str())
    }

    pub fn emoticon_size(&self, named: &QString, hidpi: bool) -> i32 {
        api::emoticons::asset_size(&named.to_string(), hidpi) as i32
    }

    /// Forget a picture (memory and disk) so the next photo_for fetches it
    /// again, and tell the views (a team picture changed from OST).
    pub(super) fn forget_photos(mut self: Pin<&mut Self>, id: &str) {
        let prefix = format!("{id}\u{1f}");
        self.as_mut()
            .rust_mut()
            .photos
            .retain(|k, _| !k.starts_with(&prefix));
        if let Some((owner, oid)) = photo_target(id, None)
            && let Some(dir) = photo_dir()
            && let Ok(entries) = std::fs::read_dir(&dir)
        {
            let oid_key = if matches!(
                owner,
                api::directory::PhotoOwner::Chat
                    | api::directory::PhotoOwner::Mail
                    | api::directory::PhotoOwner::Consumer
            ) {
                format!(
                    "{:08x}",
                    oid.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32)
                        .wrapping_mul(0x01000193))
                )
            } else {
                oid.clone()
            };
            let lead = format!(
                "{}-{oid_key}-",
                match owner {
                    api::directory::PhotoOwner::Team => "team",
                    api::directory::PhotoOwner::Named => "named",
                    api::directory::PhotoOwner::User => "user",
                    api::directory::PhotoOwner::Chat => "chat",
                    api::directory::PhotoOwner::Mail => "mail",
                    api::directory::PhotoOwner::Consumer => "tfl",
                }
            );
            for e in entries.flatten() {
                if e.file_name().to_string_lossy().starts_with(&lead) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        self.as_mut().photo_ready(QString::from(id));
    }

    pub fn photo_for(mut self: Pin<&mut Self>, id: &QString, name: &QString) -> QString {
        let id = id.to_string();
        let name = name.to_string();
        let id_key = format!("{id}\u{1f}{name}");
        if let Some(known) = self.rust().photos.get(&id_key) {
            return QString::from(known.as_deref().unwrap_or(""));
        }
        // A bot (28:…): Teams shows its app's icon.
        if id.starts_with("28:") {
            if self
                .as_mut()
                .rust_mut()
                .photo_fetching
                .insert(id_key.clone())
            {
                let qt = self.qt_thread();
                let id2 = id.clone();
                runtime().spawn(async move {
                    let result = async {
                        let client = TeamsClient::new().await?;
                        // "28:<bot>#<app>": a bot speaking for an app of its
                        // own (a Channel Agent): Teams reads that app's
                        // definition (its fromAppMetadata.id) for the icon.
                        let (bot, app) = id2.split_once('#').unwrap_or((id2.as_str(), ""));
                        let own = if app.is_empty() {
                            None
                        } else {
                            api::app_details::definition(&client, app)
                                .await
                                .ok()
                                .map(|d| {
                                    d.get("largeImageUrl")
                                        .and_then(|v| v.as_str())
                                        .filter(|u| u.starts_with("https://"))
                                        .unwrap_or_default()
                                        .to_string()
                                })
                        };
                        let icon = match own.filter(|i| !i.is_empty()) {
                            Some(i) => i,
                            None => {
                                api::app_details::app_for_bot(&client, bot)
                                    .await
                                    .ok_or_else(|| anyhow::anyhow!("no app for {bot}"))?
                                    .2
                            }
                        };
                        let icon = api::app_details::evergreen_asset_url(&icon);
                        anyhow::ensure!(!icon.is_empty(), "no icon");
                        // Microsoft's app catalog icons may be SVG.
                        let path =
                            api::emoticons::remote_image_file(&icon, &cache_base(), None, true)
                                .await?;
                        anyhow::Ok(format!("file://{}", path.display()))
                    }
                    .await;
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().rust_mut().photo_fetching.remove(&id_key);
                        let url = result
                            .map_err(|e| {
                                tracing::debug!("bot icon unavailable: {}", short_error(&e))
                            })
                            .ok();
                        this.as_mut().rust_mut().photos.insert(id_key, url);
                        this.as_mut().photo_ready(QString::from(id2.as_str()));
                    });
                });
            }
            return QString::default();
        }
        let my_oid = Some(self.rust().user_oid.to_string())
            .filter(|o| !o.is_empty())
            .or_else(|| {
                teams_cli::config::Config::load()
                    .ok()
                    .and_then(|c| c.object_id())
            });
        let Some((owner, oid)) = photo_target(&id, my_oid.as_deref()) else {
            self.as_mut().rust_mut().photos.insert(id_key, None);
            return QString::default();
        };
        // The name is part of the key: Teams draws initials pictures from it.
        let name_hash = name.bytes().fold(0x811c9dc5u32, |h, b| {
            (h ^ b as u32).wrapping_mul(0x01000193)
        });
        // Thread ids (and Teams free ids) aren't file names: they're keyed
        // by their hash.
        let oid_key = if matches!(
            owner,
            api::directory::PhotoOwner::Chat
                | api::directory::PhotoOwner::Mail
                | api::directory::PhotoOwner::Consumer
        ) {
            format!(
                "{:08x}",
                oid.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32)
                    .wrapping_mul(0x01000193))
            )
        } else {
            oid.clone()
        };
        let key = format!(
            "{}-{oid_key}-{name_hash:08x}",
            match owner {
                api::directory::PhotoOwner::Team => "team",
                api::directory::PhotoOwner::Named => "named",
                api::directory::PhotoOwner::User => "user",
                api::directory::PhotoOwner::Chat => "chat",
                api::directory::PhotoOwner::Mail => "mail",
                api::directory::PhotoOwner::Consumer => "tfl",
            }
        );
        let (cached, fresh) = photo_from_disk(&key);
        if let Some(c) = &cached {
            self.as_mut()
                .rust_mut()
                .photos
                .insert(id_key.clone(), c.clone());
        }
        if !fresh
            && self
                .as_mut()
                .rust_mut()
                .photo_fetching
                .insert(id_key.clone())
        {
            let qt = self.qt_thread();
            let id2 = id.clone();
            runtime().spawn(async move {
                let result = fetch_photo(owner, &oid, &name, &key).await;
                let _ = qt.queue(move |mut this| {
                    this.as_mut().rust_mut().photo_fetching.remove(&id_key);
                    match result {
                        Ok(url) => {
                            this.as_mut().rust_mut().photos.insert(id_key, url);
                            this.as_mut().photo_ready(QString::from(id2.as_str()));
                        }
                        Err(e) => tracing::debug!("photo unavailable: {}", short_error(&e)),
                    }
                });
            });
        }
        QString::from(cached.flatten().as_deref().unwrap_or(""))
    }

    pub fn file_thumbnail(mut self: Pin<&mut Self>, url: &QString) -> QString {
        let url = url.to_string();
        if let Some(known) = self.rust().thumbnails.get(&url) {
            return QString::from(known.as_deref().unwrap_or(""));
        }
        if url.is_empty()
            || !self
                .as_mut()
                .rust_mut()
                .thumbnail_fetching
                .insert(url.clone())
        {
            return QString::default();
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let Some(bytes) = api::files::thumbnail(&client, &url).await? else {
                    return anyhow::Ok(None);
                };
                let dir = photo_dir()
                    .ok_or_else(|| anyhow::anyhow!("No cache directory"))?
                    .with_file_name("thumbnails");
                std::fs::create_dir_all(&dir)?;
                let name = url.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                    (h ^ b as u64).wrapping_mul(0x100000001b3)
                });
                let path = dir.join(format!("{name:016x}.jpg"));
                write_private(&path, &bytes)?;
                anyhow::Ok(Some(format!("file://{}", path.display())))
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().thumbnail_fetching.remove(&url);
                let found = result.unwrap_or_else(|e| {
                    tracing::debug!("thumbnail unavailable: {}", short_error(&e));
                    None
                });
                this.as_mut()
                    .rust_mut()
                    .thumbnails
                    .insert(url.clone(), found);
                this.as_mut().thumbnail_ready(QString::from(url.as_str()));
            });
        });
        QString::default()
    }

    pub(super) fn drafts_mut(self: Pin<&mut Self>) -> &mut HashMap<String, Draft> {
        self.rust_mut().get_mut().drafts.get_or_insert_with(|| {
            let all = load_drafts();
            // The roaming tasks start from the ids kept with the drafts.
            let mut slots = roam_slots().lock().unwrap();
            for (chat, d) in &all {
                if let Some(r) = d.roam.as_ref().filter(|r| !r.id.is_empty()) {
                    slots
                        .entry(chat.clone())
                        .or_default()
                        .id
                        .get_or_insert_with(|| r.id.clone());
                }
            }
            all
        })
    }

    pub fn set_draft(self: Pin<&mut Self>, chat_id: &QString, text: &QString) {
        self.store_draft(
            chat_id.to_string(),
            text.to_string(),
            String::new(),
            Vec::new(),
        );
    }

    pub fn save_draft(
        self: Pin<&mut Self>,
        chat_id: &QString,
        text: &QString,
        html: &QString,
        media_json: &QString,
    ) {
        let media = serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        self.store_draft(
            chat_id.to_string(),
            text.to_string(),
            html.to_string(),
            media,
        );
    }

    pub(super) fn store_draft(
        mut self: Pin<&mut Self>,
        id: String,
        text: String,
        html: String,
        media: Vec<serde_json::Value>,
    ) {
        if id.is_empty() {
            return;
        }
        let drafts = self.as_mut().drafts_mut();
        let changed = if text.trim().is_empty() {
            drafts.remove(&id).is_some()
        } else if drafts
            .get(&id)
            .is_none_or(|d| d.text != text || d.html != html || d.media != media)
        {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or_default();
            // Its roaming place and any other device's draft stay; the
            // box's own form replaces one taken from another device.
            let old = drafts.remove(&id).unwrap_or_default();
            drafts.insert(
                id.clone(),
                Draft {
                    text,
                    html,
                    media,
                    time: now,
                    roam: old.roam,
                    conflict: old.conflict,
                    ..Default::default()
                },
            );
            true
        } else {
            false
        };
        if changed {
            if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                tracing::warn!("saving drafts failed: {}", short_error(&e));
            }
            self.as_mut().publish_drafts();
            self.as_mut().roam_draft(id);
        }
    }

    /// Teams' roamed drafts: after a save (400 ms later, Teams' compose
    /// debounce), the chat's draft goes to the chat service: POST when it
    /// has no id there yet, PUT when it has, DELETE once it is sent or
    /// cleared. Only where enableRoamMessageDraft is on, as in Teams.
    pub(super) fn roam_draft(mut self: Pin<&mut Self>, chat: String) {
        if !api::drafts::roaming_enabled() || chat.starts_with("48:") {
            return;
        }
        let now = teams_cli::clock::now_ms();
        let name = self.rust().user_name.to_string();
        let draft = self.as_mut().drafts_mut().get(&chat).cloned();
        // A stable clientmessageid for the draft's life.
        let cmid = match draft
            .as_ref()
            .and_then(|d| d.roam.as_ref())
            .map(|r| r.client_message_id.clone())
            .filter(|c| !c.is_empty())
        {
            Some(c) => c,
            None => (uuid::Uuid::new_v4().as_u128() as u64 % 9_000_000_000_000_000_000
                + 1_000_000_000_000_000_000)
                .to_string(),
        };
        if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
            let r = d.roam.get_or_insert_with(Default::default);
            r.client_message_id = cmid.clone();
        }
        let form = draft.as_ref().map(draft_teams_form);
        let (generation, busy) = {
            let mut slots = roam_slots().lock().unwrap();
            let slot = slots.entry(chat.clone()).or_default();
            slot.generation += 1;
            (slot.generation, slot.busy.clone())
        };
        let current = move |chat: &str| {
            roam_slots().lock().unwrap().get(chat).map(|s| s.generation) == Some(generation)
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            if !current(&chat) {
                return;
            }
            let _turn = busy.lock().await;
            if !current(&chat) {
                return;
            }
            let id = roam_slots()
                .lock()
                .unwrap()
                .get(&chat)
                .and_then(|s| s.id.clone());
            let result: anyhow::Result<Option<String>> = async {
                let client = TeamsClient::new().await?;
                match (&form, &id) {
                    (None, None) => Ok(None),
                    (None, Some(id)) => {
                        api::drafts::delete(&client, id).await?;
                        tracing::info!("DRAFT roam deleted {id} for {chat}");
                        Ok(None)
                    }
                    (Some((content, mentions)), id) => {
                        // A thread view's draft: the channel and its post.
                        let (conv, reply_to) = chat
                            .split_once(";messageid=")
                            .unwrap_or((chat.as_str(), ""));
                        let o = api::drafts::Outgoing {
                            chat: conv,
                            reply_to,
                            client_message_id: &cmid,
                            content,
                            mentions,
                            display_name: &name,
                            now_ms: now,
                            id: id.as_deref(),
                        };
                        let id = match id {
                            Some(id) => {
                                api::drafts::update(&client, &o).await?;
                                id.clone()
                            }
                            None => api::drafts::create(&client, &o).await?,
                        };
                        tracing::info!("DRAFT roam saved {id} for {chat}");
                        Ok(Some(id))
                    }
                }
            }
            .await;
            match result {
                Ok(id) => {
                    if let Some(slot) = roam_slots().lock().unwrap().get_mut(&chat) {
                        slot.id = id.clone();
                    }
                    let _ = qt.queue(move |mut this| {
                        let synced = teams_cli::clock::now_ms() as u64;
                        let drafts = this.as_mut().drafts_mut();
                        if let (Some(d), Some(id)) = (drafts.get_mut(&chat), id) {
                            let r = d.roam.get_or_insert_with(Default::default);
                            r.id = id;
                            r.synced = synced;
                            if let Err(e) = save_drafts(this.as_mut().drafts_mut()) {
                                tracing::warn!("saving drafts failed: {}", short_error(&e));
                            }
                        }
                    });
                }
                Err(e) => tracing::warn!("DRAFT roam failed for {chat}: {}", short_error(&e)),
            }
        });
    }

    /// Other devices' drafts from the chat service's drafts list, taken in
    /// as Teams does: one for a chat with no draft here becomes its draft;
    /// a change or a delete of the one this device shares replaces it
    /// unless it was edited here since; a different draft next to this
    /// device's own becomes its conflict ("There's a draft saved from
    /// another platform").
    pub(super) fn apply_roamed(mut self: Pin<&mut Self>, page: &serde_json::Value) {
        if !api::drafts::roaming_enabled() {
            return;
        }
        let me = self.rust().my_mri.clone().unwrap_or_default();
        let name = self.rust().user_name.to_string();
        let raw: HashMap<String, serde_json::Value> = page["drafts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| Some((m["id"].as_str()?.to_string(), m.clone())))
            .collect();
        let mut roamed = api::drafts::roamed_from(page);
        // A channel reply's draft is kept as "{channel};messageid={post}"
        // (Teams' -4.{post} reply chain), as the thread view keeps it.
        for r in roamed.iter_mut().filter(|r| !r.reply_to.is_empty()) {
            r.chat = format!("{};messageid={}", r.chat, r.reply_to);
        }
        roamed.sort_by_key(|r| std::cmp::Reverse(r.time_ms));
        let now = teams_cli::clock::now_ms() as u64;
        let view = |r: &api::drafts::Roamed| -> Option<RemoteDraft> {
            let v = api::messages::message_view(raw.get(&r.id)?, &me, &name)?;
            Some(RemoteDraft {
                id: r.id.clone(),
                client_message_id: r.client_message_id.clone(),
                text: v.text.clone(),
                edit_html: v.edit_html.clone(),
                edit_media: v
                    .edit_media
                    .iter()
                    .filter_map(|m| serde_json::to_value(m).ok())
                    .collect(),
                time: r.time_ms.max(0) as u64,
            })
        };
        let mut chats: Vec<String> = roamed.iter().map(|r| r.chat.clone()).collect();
        chats.sort();
        chats.dedup();
        let mut arrived = Vec::new();
        for chat in chats {
            let known = roam_slots()
                .lock()
                .unwrap()
                .get(&chat)
                .and_then(|s| s.id.clone());
            let local = self.as_mut().drafts_mut().get(&chat).cloned();
            let untouched = local.as_ref().is_some_and(|d| {
                d.roam
                    .as_ref()
                    .is_some_and(|r| r.synced > 0 && d.time <= r.synced)
            });
            let mine = known
                .as_ref()
                .and_then(|k| roamed.iter().find(|r| &r.id == k && r.chat == chat));
            let adopt = |this: &mut Pin<&mut Self>, rd: RemoteDraft| {
                roam_slots()
                    .lock()
                    .unwrap()
                    .entry(chat.clone())
                    .or_default()
                    .id = Some(rd.id.clone());
                let old = this.as_mut().drafts_mut().remove(&chat).unwrap_or_default();
                this.as_mut().drafts_mut().insert(
                    chat.clone(),
                    Draft {
                        text: rd.text.clone(),
                        time: rd.time.min(now),
                        roam: Some(RoamState {
                            id: rd.id.clone(),
                            client_message_id: rd.client_message_id.clone(),
                            synced: now,
                        }),
                        edit_html: rd.edit_html.clone(),
                        edit_media: rd.edit_media.clone(),
                        conflict: old.conflict.filter(|c| c.id != rd.id),
                        ..Default::default()
                    },
                );
            };
            // The draft this device shares: deleted or changed elsewhere.
            if let Some(r) = mine {
                let synced = local
                    .as_ref()
                    .and_then(|d| d.roam.as_ref())
                    .map(|r| r.synced)
                    .unwrap_or_default();
                if r.deleted {
                    roam_slots()
                        .lock()
                        .unwrap()
                        .entry(chat.clone())
                        .or_default()
                        .id = None;
                    if local.is_some() && untouched {
                        self.as_mut().drafts_mut().remove(&chat);
                        tracing::info!("DRAFT cleared on another device: {chat}");
                        arrived.push(chat.clone());
                    }
                    continue;
                }
                let ours = local
                    .as_ref()
                    .map(|d| draft_teams_form(d).0)
                    .unwrap_or_default();
                if r.time_ms as u64 > synced
                    && !same_draft_html(&ours, &r.content)
                    && let Some(rd) = view(r)
                {
                    if local.is_none() || untouched {
                        adopt(&mut self, rd);
                        tracing::info!("DRAFT changed on another device: {chat}");
                    } else if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
                        d.conflict = Some(rd);
                    }
                    arrived.push(chat.clone());
                    continue;
                }
            }
            // Another device's own draft for this chat (a different id).
            let local = self.as_mut().drafts_mut().get(&chat).cloned();
            let Some(r) = roamed
                .iter()
                .find(|r| r.chat == chat && !r.deleted && Some(&r.id) != known.as_ref())
            else {
                continue;
            };
            let Some(rd) = view(r) else { continue };
            match &local {
                None => {
                    adopt(&mut self, rd);
                    tracing::info!("DRAFT from another device: {chat}");
                    arrived.push(chat.clone());
                }
                Some(d) if same_draft_html(&draft_teams_form(d).0, &r.content) => {
                    if known.is_none() {
                        roam_slots()
                            .lock()
                            .unwrap()
                            .entry(chat.clone())
                            .or_default()
                            .id = Some(r.id.clone());
                        if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
                            d.roam = Some(RoamState {
                                id: r.id.clone(),
                                client_message_id: r.client_message_id.clone(),
                                synced: now,
                            });
                        }
                    }
                }
                Some(d) => {
                    if d.conflict.as_ref().map(|c| (&c.id, c.time)) != Some((&rd.id, rd.time)) {
                        if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
                            d.conflict = Some(rd);
                        }
                        tracing::info!("DRAFT conflict from another device: {chat}");
                        arrived.push(chat.clone());
                    }
                }
            }
        }
        if !arrived.is_empty() {
            if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                tracing::warn!("saving drafts failed: {}", short_error(&e));
            }
            self.as_mut().publish_drafts();
            for chat in arrived {
                self.as_mut().draft_arrived(QString::from(chat.as_str()));
            }
        }
    }

    /// Read the chat service's drafts and take in other devices' (startup,
    /// and each time a chat opens, as Teams' drafts sync).
    pub(super) fn sync_roamed_drafts(self: Pin<&mut Self>) {
        if !api::drafts::roaming_enabled() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::drafts::page(&client).await
            }
            .await;
            let _ = qt.queue(move |this| match result {
                Ok(page) => this.apply_roamed(&page),
                Err(e) => tracing::debug!("drafts unavailable: {}", short_error(&e)),
            });
        });
    }

    pub fn resolve_draft_conflict(mut self: Pin<&mut Self>, chat_id: &QString, use_it: bool) {
        let chat = chat_id.to_string();
        let Some(conflict) = self
            .as_mut()
            .drafts_mut()
            .get_mut(&chat)
            .and_then(|d| d.conflict.take())
        else {
            return;
        };
        // Teams: "Use this version" makes the other device's draft this
        // chat's and deletes the one it replaces; Discard deletes it.
        let gone = if use_it {
            let old = roam_slots()
                .lock()
                .unwrap()
                .entry(chat.clone())
                .or_default()
                .id
                .replace(conflict.id.clone());
            let now = teams_cli::clock::now_ms() as u64;
            self.as_mut().drafts_mut().insert(
                chat.clone(),
                Draft {
                    text: conflict.text.clone(),
                    time: now,
                    roam: Some(RoamState {
                        id: conflict.id.clone(),
                        client_message_id: conflict.client_message_id.clone(),
                        synced: now,
                    }),
                    edit_html: conflict.edit_html.clone(),
                    edit_media: conflict.edit_media.clone(),
                    ..Default::default()
                },
            );
            old.filter(|o| *o != conflict.id)
        } else {
            Some(conflict.id.clone())
        };
        if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        self.as_mut().publish_drafts();
        self.as_mut().draft_arrived(QString::from(chat.as_str()));
        if let Some(id) = gone {
            runtime().spawn(async move {
                let result = async {
                    let client = TeamsClient::new().await?;
                    api::drafts::delete(&client, &id).await
                }
                .await;
                match result {
                    Ok(()) => tracing::info!("DRAFT roam deleted {id} (conflict resolved)"),
                    Err(e) => tracing::warn!("DRAFT conflict delete failed: {}", short_error(&e)),
                }
            });
        }
    }

    pub fn compose_too_large(&self, editor_html: &QString, media_json: &QString) -> bool {
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, _) = api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        html.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE
    }

    pub fn draft_for(mut self: Pin<&mut Self>, chat_id: &QString) -> QString {
        let id = chat_id.to_string();
        let text = self
            .as_mut()
            .drafts_mut()
            .get(&id)
            .map(|d| d.text.clone())
            .unwrap_or_default();
        QString::from(text.as_str())
    }

    pub fn draft_json(mut self: Pin<&mut Self>, chat_id: &QString) -> QString {
        let id = chat_id.to_string();
        let json = self
            .as_mut()
            .drafts_mut()
            .get(&id)
            .map(|d| {
                // (A GIF in a draft isn't loaded from Giphy while the
                // organization's policy turns connected experiences off.)
                let (html, media) = without_giphy(&d.html, &d.media);
                let (edit_html, edit_media) = without_giphy(&d.edit_html, &d.edit_media);
                json!({
                    "text": d.text, "html": html, "media": media,
                    "editHtml": edit_html, "editMedia": edit_media,
                    "conflict": d.conflict.as_ref().map(|c| json!({
                        "text": c.text, "editHtml": c.edit_html, "editMedia": c.edit_media, "time": c.time,
                    })),
                })
                .to_string()
            })
            .unwrap_or_default();
        QString::from(json.as_str())
    }

    /// The drafts list for Quick views > Drafts, newest first.
    pub(super) fn publish_drafts(mut self: Pin<&mut Self>) {
        let mut list: Vec<(String, String, u64)> = self
            .as_mut()
            .drafts_mut()
            .iter()
            .map(|(id, d)| (id.clone(), draft_preview(&d.text), d.time))
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.2));
        let chats = &self.rust().chats;
        let json: Vec<serde_json::Value> = list
            .into_iter()
            .map(|(id, text, t)| {
                let chat = chats.iter().find(|c| c["id"].as_str() == Some(id.as_str()));
                json!({
                    "id": id,
                    "name": chat.and_then(|c| c["name"].as_str()).unwrap_or(""),
                    "peerMri": chat.and_then(|c| c["peerMri"].as_str()).unwrap_or(""),
                    "text": text,
                    "time": t,
                })
            })
            .collect();
        let text = serde_json::to_string(&json).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_drafts_json(QString::from(text.as_str()));
    }

    pub fn load_message_action_usage(self: Pin<&mut Self>) {
        if self.rust().personal_account {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::compose_apps::action_usage(&client).await
            }
            .await;
            match result {
                Ok(keys) => {
                    let json = serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into());
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_message_action_usage_json(QString::from(json.as_str()));
                    });
                }
                Err(e) => tracing::debug!("message action usage unavailable: {}", short_error(&e)),
            }
        });
    }

    pub fn record_message_action(mut self: Pin<&mut Self>, action_id: &QString) {
        let id = action_id.to_string();
        if id.is_empty() || self.rust().personal_account {
            return;
        }
        // Shown at once: the picked action first.
        let mut keys: Vec<String> =
            serde_json::from_str(&self.rust().message_action_usage_json.to_string())
                .unwrap_or_default();
        keys.retain(|k| k != &id);
        keys.insert(0, id.clone());
        keys.truncate(75);
        let json = serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_message_action_usage_json(QString::from(json.as_str()));
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::compose_apps::record_action_usage(&client, &id).await
            }
            .await;
            if let Err(e) = result {
                tracing::debug!("message action usage not recorded: {}", short_error(&e));
            }
        });
    }

    pub fn tenant_id(&self) -> QString {
        QString::from(
            teams_cli::config::Config::load()
                .ok()
                .and_then(|c| c.tenant_id())
                .unwrap_or_default()
                .as_str(),
        )
    }

    /// Which of Teams' engagement actions you've done.
    pub(super) fn load_engagement(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result =
                async { api::engagement::load_completed_actions(&TeamsClient::new().await?).await }
                    .await;
            match result {
                Ok(list) => {
                    let text = json!(list).to_string();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_esp_actions_json(QString::from(text.as_str()))
                    });
                }
                Err(e) => tracing::info!("engagement state: {}", short_error(&e)),
            }
        });
    }

    pub fn record_engagement_action(mut self: Pin<&mut Self>, action: &QString) {
        let action = action.to_string();
        let mut done: Vec<String> =
            serde_json::from_str(&self.rust().esp_actions_json.to_string()).unwrap_or_default();
        if done.contains(&action) {
            return;
        }
        done.push(action.clone());
        self.as_mut()
            .set_esp_actions_json(QString::from(json!(done).to_string().as_str()));
        runtime().spawn(async move {
            let result =
                async { api::engagement::record_action(&TeamsClient::new().await?, &action).await }
                    .await;
            if let Err(e) = result {
                tracing::warn!("engagement action {action}: {}", short_error(&e));
            }
        });
    }

    /// Your e-mail and organisation name, for the profile menu.
    pub(super) fn load_profile(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::whoami_data(&client).await?;
                let org = match client.graph_get("/organization?$select=displayName").await {
                    Ok(r) => r
                        .json::<serde_json::Value>()
                        .await
                        .ok()
                        .and_then(|v| {
                            v.pointer("/value/0/displayName")
                                .and_then(|n| n.as_str())
                                .map(str::to_string)
                        })
                        .unwrap_or_default(),
                    Err(_) => String::new(),
                };
                anyhow::Ok((me.mail.unwrap_or_default(), org))
            }
            .await;
            if let Ok((mail, org)) = result {
                let _ = qt.queue(move |mut this| {
                    this.as_mut().set_user_mail(QString::from(mail.as_str()));
                    this.as_mut().set_org_name(QString::from(org.as_str()));
                    // Kept with this account in the device's list (other
                    // accounts' Accounts and orgs show it).
                    let me = teams_cli::config::profile().unwrap_or_default();
                    if !org.is_empty()
                        && let Some(a) = teams_cli::config::accounts()
                            .into_iter()
                            .find(|a| a.profile == me)
                        && a.org != org
                    {
                        let _ =
                            teams_cli::config::record_account(Some(teams_cli::config::Account {
                                org: org.clone(),
                                ..a
                            }));
                    }
                });
            }
        });
    }

    pub fn create_group_chat(
        mut self: Pin<&mut Self>,
        oids: &QString,
        topic: &QString,
        first_message: &QString,
    ) {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            return;
        };
        let mut members = vec![me];
        members.extend(
            oids.to_string()
                .split(',')
                .map(str::trim)
                .filter(|o| !o.is_empty())
                .map(teams_cli::identity::user_mri),
        );
        let (topic, text) = (topic.to_string(), first_message.to_string());
        self.as_mut().set_busy(true);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let id = api::create_group_chat(&client, &members, &topic).await?;
                if !text.trim().is_empty() {
                    api::send_message_with_client(&client, &id, &text).await?;
                }
                anyhow::Ok(id)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_busy(false);
                match result {
                    Ok(id) => {
                        tracing::info!("group chat created");
                        let name = if topic.trim().is_empty() {
                            tr("New group chat")
                        } else {
                            topic
                        };
                        this.as_mut().select_chat(
                            &QString::from(id.as_str()),
                            &QString::from(name.as_str()),
                        );
                        this.as_mut().group_chat_created(QString::from(id.as_str()));
                        this.as_mut().reload_chats();
                    }
                    Err(e) if api::is_chat_refused(&e) => this.as_mut().new_chat_refused(),
                    Err(e) => this
                        .as_mut()
                        .set_status_text(QString::from(short_error(&e).as_str())),
                }
            });
        });
    }

    pub fn script_json(&self, json: &QString) -> QString {
        let v: serde_json::Value = serde_json::from_str(&json.to_string()).unwrap_or_default();
        QString::from(api::app_host::script_json(&v).as_str())
    }

    pub fn loop_clipboard_allowed(&self, origin: &QString) -> bool {
        teams_cli::auth::token_hosts::loop_clipboard_allowed(&origin.to_string())
    }

    pub fn sync_call_presence(&self) {
        use teams_cli::api::presence::CallState;
        let state = match (
            calling::call_state().to_string().as_str(),
            calling::call_sharing(),
        ) {
            ("connected", true) => CallState::Presenting,
            ("connected", false) => CallState::InCall,
            _ => CallState::NotInCall,
        };
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            teams_cli::api::presence::set_call_state(&http, state).await;
        });
    }

    pub fn collect_support_files(&self) {
        // Off the GUI thread (review H-4): the xdg-user-dir lookup and the
        // log copies (large with extended diagnostics).
        runtime().spawn_blocking(collect_support_files_now);
    }

    pub fn meeting_tab_moves(
        &self,
        count: i32,
        shown: &QString,
        active: i32,
        index: i32,
    ) -> QString {
        let shown: Vec<usize> = serde_json::from_str::<Vec<i64>>(&shown.to_string())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|i| usize::try_from(i).ok())
            .collect();
        let (left, right) = match (usize::try_from(count), usize::try_from(index)) {
            (Ok(count), Ok(index)) => {
                api::tab_add::meeting_tab_moves(count, &shown, usize::try_from(active).ok(), index)
            }
            _ => (None, None),
        };
        QString::from(json!({ "left": left, "right": right }).to_string().as_str())
    }

    pub fn meeting_board_frame_url(&self, stored: &QString, params: &QString) -> QString {
        let p: serde_json::Value = serde_json::from_str(&params.to_string()).unwrap_or_default();
        let s = |k: &str| {
            p.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string()
        };
        let url = api::app_host::board_frame_url(
            &stored.to_string(),
            p.get("tabStart")
                .and_then(|v| v.as_i64())
                .unwrap_or_else(teams_cli::clock::now_ms),
            &s("correlation"),
            p.get("initiator")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            &s("meetingId"),
            &s("user"),
            &s("tenant"),
        );
        QString::from(url.unwrap_or_else(|| stored.to_string()).as_str())
    }

    pub fn set_chat_hidden(mut self: Pin<&mut Self>, chat_id: &QString, hidden: bool) {
        let id = chat_id.to_string();
        // Show it at once, as Teams does.
        if let Some(c) = self
            .as_mut()
            .rust_mut()
            .chats
            .iter_mut()
            .find(|c| c["id"].as_str() == Some(id.as_str()))
        {
            c["hidden"] = json!(hidden);
        }
        self.as_mut().publish_chats();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_hidden(&client, &id, hidden).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("hide chat failed: {}", short_error(e));
                }
                this.as_mut().reload_chats_soon();
            });
        });
    }

    pub fn remove_chat_history(mut self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        if let Some(c) = self
            .as_mut()
            .rust_mut()
            .chats
            .iter_mut()
            .find(|c| c["id"].as_str() == Some(id.as_str()))
        {
            c["hidden"] = json!(true);
        }
        self.as_mut().publish_chats();
        // Teams opens the next chat in the list.
        if self.rust().current_chat_id.to_string() == id {
            let next = self
                .rust()
                .chats
                .iter()
                .find(|c| {
                    let cid = c["id"].as_str().unwrap_or_default();
                    cid != id
                        && !cid.starts_with("48:")
                        && !c["hidden"].as_bool().unwrap_or(false)
                        && !c["empty"].as_bool().unwrap_or(false)
                })
                .map(|c| {
                    (
                        c["id"].as_str().unwrap_or_default().to_string(),
                        c["name"].as_str().unwrap_or_default().to_string(),
                    )
                });
            if let Some((nid, name)) = next {
                self.as_mut()
                    .select_chat(&QString::from(nid.as_str()), &QString::from(name.as_str()));
            }
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::clear_chat_history(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("remove chat history failed: {}", short_error(e));
                    this.as_mut().toast(
                        &tr("Something went wrong on our end. Please try again."),
                        "error",
                    );
                }
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn leave_chat(self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = client.self_mri().context("not signed in")?;
                api::msgactions::leave_chat(&client, &id, &me).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                // Teams keeps a chat you left in your list ("This chat will
                // stay in your list"), read-only; its roster no longer has you.
                Ok(()) => {
                    this.as_mut().reload_chats();
                    if this.rust().current_chat_id.to_string() == id {
                        this.as_mut().load_chat_members();
                    }
                }
                Err(e) => {
                    tracing::warn!("leave chat failed: {}", short_error(&e));
                    this.as_mut()
                        .toast(&tr("Unable to leave the chat"), "error");
                }
            });
        });
    }

    pub fn chat_member_counts_load(self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::thread_member_ids(&client, &id).await
            }
            .await;
            if let Ok(members) = result {
                let n = members.len();
                let _ = qt.queue(move |mut this| {
                    let mut map: serde_json::Map<String, serde_json::Value> =
                        serde_json::from_str(&this.rust().chat_member_counts_json.to_string())
                            .unwrap_or_default();
                    map.insert(id, json!(n));
                    this.as_mut().set_chat_member_counts_json(QString::from(
                        serde_json::Value::Object(map).to_string().as_str(),
                    ));
                });
            }
        });
    }

    pub fn folders_load(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async { api::folders::folders(&TeamsClient::new().await?).await }.await;
            let _ = qt.queue(move |mut this| match result {
                Ok(f) => {
                    let text = serde_json::to_string(&f).unwrap_or_default();
                    this.as_mut().rust_mut().folders = f;
                    this.as_mut().set_folders_json(QString::from(text.as_str()));
                }
                Err(e) => tracing::warn!("folders: {}", short_error(&e)),
            });
        });
    }

    pub fn communities_load(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async { api::engage_communities(&TeamsClient::new().await?).await }.await;
            let _ = qt.queue(move |mut this| match result {
                Ok(list) => {
                    let text = serde_json::to_string(&list).unwrap_or_default();
                    if this.rust().communities_json.to_string() != text {
                        this.as_mut()
                            .set_communities_json(QString::from(text.as_str()));
                    }
                }
                Err(e) => tracing::warn!("communities: {}", short_error(&e)),
            });
        });
    }

    pub fn community_mark_read(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        // Read in the list at once (Teams' optimistic horizon).
        let mut list: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        for c in list
            .iter_mut()
            .filter(|c| c["id"].as_str() == Some(id.as_str()))
        {
            c["unread"] = json!(false);
        }
        let text = serde_json::Value::Array(list).to_string();
        self.as_mut()
            .set_communities_json(QString::from(text.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result =
                async { api::mark_community_read(&TeamsClient::new().await?, &id).await }.await;
            if let Err(e) = result {
                tracing::warn!("community read: {}", short_error(&e));
            }
            // The list as the backend now keeps it (read either way).
            let list = api::known_communities();
            if !list.is_empty() {
                let _ = qt.queue(move |mut this| {
                    let text = serde_json::to_string(&list).unwrap_or_default();
                    if this.rust().communities_json.to_string() != text {
                        this.as_mut()
                            .set_communities_json(QString::from(text.as_str()));
                    }
                });
            }
        });
    }

    pub fn folder_action(mut self: Pin<&mut Self>, action: &QString, args: &QString) {
        use api::folders;
        let action = action.to_string();
        let args: serde_json::Value = serde_json::from_str(&args.to_string()).unwrap_or_default();
        let arg = |args: &serde_json::Value, k: &str| {
            args.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string()
        };
        let current = self.rust().folders.clone();
        let version = current.version;
        // Expanding and collapsing show at once (Teams' optimistic update).
        if action == "expand"
            || action == "collapse"
            || action == "expandAll"
            || action == "collapseAll"
        {
            let open = action.starts_with("expand");
            let ids: Vec<String> = if action.ends_with("All") {
                current.folders.iter().map(|f| f.id.clone()).collect()
            } else {
                vec![arg(&args, "id")]
            };
            let mut next = current.clone();
            for f in next.folders.iter_mut().filter(|f| ids.contains(&f.id)) {
                f.expanded = open;
            }
            let text = serde_json::to_string(&next).unwrap_or_default();
            self.as_mut().rust_mut().folders = next;
            self.as_mut().set_folders_json(QString::from(text.as_str()));
        }
        // A new order shows at once too.
        let order: Vec<String> = args
            .get("order")
            .and_then(|o| o.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        if action == "reorder" {
            let mut next = current.clone();
            if let Some(f) = next.folders.iter_mut().find(|f| f.id == arg(&args, "id")) {
                f.items = order.clone();
            }
            let text = serde_json::to_string(&next).unwrap_or_default();
            self.as_mut().rust_mut().folders = next;
            self.as_mut().set_folders_json(QString::from(text.as_str()));
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let a = |k: &str| arg(&args, k);
            let find = |id: &str| current.folders.iter().find(|f| f.id == id).cloned();
            let result = async {
                let client = TeamsClient::new().await?;
                match action.as_str() {
                    "expand" | "collapse" => {
                        let f = find(&a("id")).context("No such section")?;
                        folders::set_expanded(&client, version, &f, action == "expand").await
                    }
                    "expandAll" | "collapseAll" => {
                        let ids: Vec<String> =
                            current.folders.iter().map(|f| f.id.clone()).collect();
                        folders::set_all_expanded(&client, version, &ids, action == "expandAll")
                            .await
                    }
                    "create" => {
                        let item = a("item");
                        let from = a("from");
                        folders::create(
                            &client,
                            version,
                            &a("name"),
                            (!item.is_empty()).then_some(item.as_str()),
                            (!from.is_empty()).then_some(from.as_str()),
                        )
                        .await
                    }
                    "rename" => {
                        let f = find(&a("id")).context("No such section")?;
                        folders::rename(&client, version, &f, &a("name")).await
                    }
                    "delete" => folders::delete(&client, version, &a("id")).await,
                    "move" => {
                        let from = a("from");
                        folders::move_item(
                            &client,
                            version,
                            &a("item"),
                            &a("to"),
                            (!from.is_empty()).then_some(from.as_str()),
                        )
                        .await
                    }
                    "remove" => {
                        folders::remove_item(&client, version, &a("item"), &a("from")).await
                    }
                    "reorder" => folders::reorder_items(&client, version, &a("id"), &order).await,
                    _ => anyhow::bail!("Unknown section action"),
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("section action failed: {}", short_error(e));
                }
                // The server's state wins (and the next change needs its version).
                this.as_mut().folders_load();
            });
        });
    }

    pub fn reorder_teams(mut self: Pin<&mut Self>, thread_ids: &QString) {
        let order: Vec<String> = serde_json::from_str(&thread_ids.to_string()).unwrap_or_default();
        if order.is_empty() {
            return;
        }
        // Shown at once (Teams' optimistic update), the rest after them.
        let mut teams: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let rank = |t: &serde_json::Value| {
            order
                .iter()
                .position(|o| Some(o.as_str()) == t["thread_id"].as_str())
                .unwrap_or(usize::MAX)
        };
        teams.sort_by_key(rank);
        let all: Vec<String> = teams
            .iter()
            .filter_map(|t| t["thread_id"].as_str().map(str::to_string))
            .collect();
        self.as_mut().set_teams_json(QString::from(
            serde_json::Value::Array(teams).to_string().as_str(),
        ));
        runtime().spawn(async move {
            let result =
                async { api::teams::set_teams_order(&TeamsClient::new().await?, &all).await }.await;
            match result {
                Ok(()) => tracing::info!("team order saved"),
                Err(e) => tracing::warn!("team order failed: {}", short_error(&e)),
            }
        });
    }

    pub fn share_app(
        mut self: Pin<&mut Self>,
        app_id: &QString,
        targets_json: &QString,
        note: &QString,
        card: bool,
    ) {
        let app = app_id.to_string();
        let note = note.to_string();
        let targets: Vec<serde_json::Value> =
            serde_json::from_str(&targets_json.to_string()).unwrap_or_default();
        let group_chats = group_chat_ids(&self.rust().chats_json.to_string());
        self.as_mut().set_share_state(QString::from("sharing"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let details = api::app_details::details(&client, &app).await?;
                let target = picked_conversation(&client, &targets, &group_chats).await?;
                api::app_details::share(&client, &target, &note, &details, card).await?;
                anyhow::Ok(target)
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(target) => {
                    this.as_mut().rust_mut().shared_to = target;
                    this.as_mut().set_share_state(QString::from("shared"));
                }
                Err(e) => {
                    tracing::warn!("share app failed: {}", short_error(&e));
                    this.as_mut().set_share_state(QString::from("error"));
                }
            });
        });
    }

    pub fn shared_conversation(&self) -> QString {
        QString::from(self.shared_to.as_str())
    }

    pub fn channel_action(
        self: Pin<&mut Self>,
        op: &QString,
        team_id: &QString,
        channel_id: &QString,
        arg: &QString,
    ) {
        let (op, team, channel, arg) = (
            op.to_string(),
            team_id.to_string(),
            channel_id.to_string(),
            arg.to_string(),
        );
        // Your teams and channels' ops are about all your teams.
        if !channel.ends_with("@thread.tacv2")
            && !op.starts_with("chat-notify")
            && !matches!(
                op.as_str(),
                "quick-saved"
                    | "quick-followed"
                    | "quick-mentions"
                    | "quick-mention-read"
                    | "quick-unsave"
                    | "quick-unfollow"
                    | "notify-tagged"
                    | "notify-on"
                    | "notify-off"
                    | "people-list"
                    | "people-list-add"
                    | "people-list-remove"
                    | "meeting-chat-report-info"
                    | "chat-apps"
                    | "chat-app-remove"
                    | "cross-team-analytics"
                    | "invitations"
                    | "invitation-answer"
                    | "create-team"
                    | "channel-agent-offered"
                    | "channel-agent-add"
                    | "channel-agent-wait"
                    | "group-people"
                    | "team-templates"
                    | "team-template"
                    | "my-groups"
                    | "teams-suggested"
                    | "teams-find"
                    | "team-join"
                    | "team-join-code"
                    | "discover-feed"
                    | "discover-feedback"
                    | "discover-exclude"
                    | "discover-include"
                    | "discover-excluded"
            )
        {
            return;
        }
        // The team's thread id and the channel's facts, from the list.
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let team_entry = teams
            .as_array()
            .into_iter()
            .flatten()
            .find(|t| t["id"].as_str() == Some(team.as_str()))
            .cloned()
            .unwrap_or_default();
        let team_thread = team_entry["thread_id"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let general = team_entry["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|c| {
                c["id"].as_str() == Some(channel.as_str()) && c["general"].as_bool() == Some(true)
            });
        if op == "copy-link" || op == "team-link" {
            let tenant = teams_cli::config::Config::load()
                .ok()
                .and_then(|c| c.tenant_id())
                .unwrap_or_default();
            let (url, html) = if op == "team-link" {
                // The team's thread (its General) and Teams' anchor text.
                let general = team_entry["channels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|c| c["general"].as_bool() == Some(true))
                    .and_then(|c| c["name"].as_str())
                    .unwrap_or("General")
                    .to_string();
                api::channels::team_link(
                    &team_thread,
                    &general,
                    team_entry["name"].as_str().unwrap_or_default(),
                    &team,
                    &tenant,
                )
            } else {
                api::channels::channel_link(&channel, &arg, &team, &tenant)
            };
            if let (Ok(u), Ok(h)) = (std::ffi::CString::new(url), std::ffi::CString::new(html)) {
                // SAFETY: two NUL-terminated strings, copied by Qt before returning.
                unsafe { ost_set_clipboard(u.as_ptr(), h.as_ptr()) };
                let mut this = self;
                this.as_mut().toast(&tr("Copied to clipboard"), "success");
            }
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result: anyhow::Result<serde_json::Value> = async {
                let client = TeamsClient::new().await?;
                use api::channels::{Notify, NotifyMode};
                let mode = |m: &str| match m {
                    "all" => NotifyMode::All,
                    "mute" => NotifyMode::Mute,
                    _ => NotifyMode::Mentions,
                };
                match op.as_str() {
                    "notify-load" => {
                        let props = api::channels::properties(&client, &channel).await?;
                        Ok(serde_json::to_value(api::channels::notify_state_from(&props))?)
                    }
                    "notify" => {
                        let props = api::channels::properties(&client, &channel).await.unwrap_or_default();
                        let dsk = api::channels::notify_state_from(&props).notify.dsk;
                        api::channels::set_notify(&client, &channel, &Notify::for_mode(mode(&arg), dsk)).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A group chat's Manage notifications (`channel` = the
                    // chat): its state; a preset from the flyout (arg
                    // all|mute: Everyone back to your global setting, the
                    // follow and desktop choices kept); Customize's Save (arg
                    // JSON {preset, follow, everyone, dsk: "On"|"Off"|null}).
                    "chat-notify-load" | "chat-notify" | "chat-notify-customize" => {
                        let ups = api::preferences::personal_settings(&client).await.unwrap_or_default();
                        let t = ups["toastSettings"]["MentionInChat_Everyone"].as_bool();
                        let a = ups["activityGenerationSettings"]["MentionInChat_Everyone"].as_bool();
                        let global_everyone = t == Some(true) || a != Some(false);
                        let desktop_off = ups["toastSettings"]["muteGenericNotifications"].as_str() == Some("On");
                        let conv = api::channels::chat_conversation(&client, &channel).await?;
                        let props = conv.get("properties").cloned().unwrap_or_default();
                        let state = api::channels::chat_notify_from(&props, global_everyone, desktop_off);
                        if op == "chat-notify-load" {
                            return Ok(serde_json::to_value(&state)?);
                        }
                        let existing = props["conversationNotificationSettings"].as_str().unwrap_or_default();
                        let rc = props["followAllRc"].as_str().unwrap_or_default();
                        let (preset, follow, everyone, dsk): (String, bool, bool, Option<Option<String>>) = if op == "chat-notify" {
                            (arg.clone(), state.follow_threads, global_everyone, None)
                        } else {
                            let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                            (
                                a["preset"].as_str().unwrap_or("all").to_string(),
                                a["follow"].as_bool().unwrap_or(false),
                                a["everyone"].as_bool().unwrap_or(global_everyone),
                                Some(a["dsk"].as_str().map(str::to_string)),
                            )
                        };
                        let follow = follow && preset != "mute";
                        let (settings, alerts) = api::channels::chat_notify_write(existing, &preset, Some(everyone), dsk.as_ref().map(|d| d.as_deref()));
                        let rc_new = api::channels::follow_all_rc_change(rc, &api::channels::follow_mark(&conv), follow);
                        api::channels::set_chat_notify(&client, &channel, &settings, alerts, rc_new.as_deref()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "customize" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let m = mode(a["mode"].as_str().unwrap_or("mentions"));
                        let n = Notify {
                            mode: m,
                            tag: a["tag"].as_bool().unwrap_or(true),
                            channel_team: a["channel_team"].as_bool().unwrap_or(true),
                            dsk: a["dsk"].as_str().map(str::to_string),
                        };
                        api::channels::set_notify(&client, &channel, &n).await?;
                        if let Some(follow) = a["follow_all"].as_bool() {
                            let props = api::channels::properties(&client, &channel).await.unwrap_or_default();
                            if api::channels::notify_state_from(&props).follow_all != follow {
                                let newest = a["newest"].as_str().filter(|s| !s.is_empty());
                                api::channels::set_follow_all(&client, &channel, if follow { newest.or(Some("0")) } else { None }).await?;
                            }
                        }
                        Ok(serde_json::Value::Null)
                    }
                    "hide" | "show" => {
                        api::channels::set_hidden(&client, &channel, general, op == "hide").await?;
                        Ok(serde_json::Value::Null)
                    }
                    "edit" => {
                        let change: api::channels::Edit = serde_json::from_str(&arg).context("Edit")?;
                        api::channels::edit(&client, &team_thread, &channel, &change).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "email" => Ok(serde_json::to_value(api::channels::email(&client, &channel).await?)?),
                    "email-senders" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let domains: Vec<String> = a["domains"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|d| d.as_str().map(str::to_string))
                            .collect();
                        let e = api::channels::set_email_senders(&client, &channel, a["allowed"].as_str().unwrap_or("members"), &domains).await?;
                        Ok(serde_json::to_value(e)?)
                    }
                    "email-remove" => {
                        api::channels::remove_email(&client, &channel).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "posts-at-top" | "posts-at-bottom" => {
                        api::channels::set_new_posts_at_bottom(&client, op == "posts-at-bottom").await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Create a channel: arg {name, description, type, layout, recommend}.
                    "create-channel" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let id = api::channels::create_channel(
                            &client,
                            &team_thread,
                            &team,
                            &f("name"),
                            &f("description"),
                            if f("type").is_empty() { "Standard" } else { a["type"].as_str().unwrap_or("Standard") },
                            if f("layout") == "PostReply" { "PostReply" } else { "Conversational" },
                            a["recommend"].as_bool().unwrap_or(false),
                        )
                        .await?;
                        Ok(json!({ "id": id, "name": f("name").trim(), "type": a["type"] }))
                    }
                    // A channel's Archive / Restore / Delete / Recommend.
                    "archive" | "restore" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        api::channels::archive_channel(&client, &team, &channel, op == "restore", a["readOnly"].as_bool().unwrap_or(false)).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "delete-channel" => {
                        api::channels::delete_channel(&client, &team_thread, &team, &channel).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "recommend" | "unrecommend" => {
                        api::channels::recommend_channel(&client, &channel, op == "recommend").await?;
                        Ok(serde_json::Value::Null)
                    }
                    // The team row's Hide all channels.
                    "hide-all" => {
                        api::channels::hide_all_channels(&client, &team_thread).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage channel ▸ Settings ▸ Moderation (General).
                    "moderation-load" => {
                        let s = api::channels::space_admin_settings(&client, &team_thread).await?;
                        Ok(json!({ "general": api::channels::general_channel_setting(&s) }))
                    }
                    "moderation" => {
                        let value: u8 = arg.parse().context("Moderation")?;
                        api::channels::set_general_channel_setting(&client, &team_thread, value).await?;
                        Ok(json!({ "general": value }))
                    }
                    // Moderation for other channels: the settings, the team's
                    // owners and the added moderators.
                    "channel-settings-load" => {
                        let s = api::channels::channel_settings(&client, &channel).await?;
                        let owners = api::channels::team_owners(&client, &team_thread).await.unwrap_or_default();
                        let moderators = if s.moderated() {
                            api::channels::channel_moderators(&client, &channel).await.unwrap_or_default()
                        } else {
                            Vec::new()
                        };
                        Ok(json!({ "settings": s, "owners": owners, "moderators": moderators }))
                    }
                    // arg {post?, replies?, pins?, bots?, connectors?, reset}:
                    // the change on the channel's current settings, or on
                    // Teams' defaults when `reset` (turning moderation On or
                    // Off), written back whole.
                    "channel-settings" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Settings")?;
                        let mut s = if a["reset"].as_bool() == Some(true) {
                            api::channels::ChannelSettings::default()
                        } else {
                            api::channels::channel_settings(&client, &channel).await?
                        };
                        if let Some(p) = a["post"].as_u64() {
                            s.post = p.min(2) as u8;
                        }
                        for (key, field) in [("replies", &mut s.replies), ("pins", &mut s.pins), ("bots", &mut s.bots), ("connectors", &mut s.connectors)] {
                            if let Some(b) = a[key].as_bool() {
                                *field = b;
                            }
                        }
                        api::channels::set_channel_settings(&client, &channel, &s).await?;
                        let moderators = if s.moderated() {
                            api::channels::channel_moderators(&client, &channel).await.unwrap_or_default()
                        } else {
                            Vec::new()
                        };
                        Ok(json!({ "settings": s, "moderators": moderators }))
                    }
                    // The team menu's Archive (arg {readOnly}) / Restore team,
                    // Leave and Delete.
                    "team-archive" | "team-restore" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        api::channels::archive_team(&client, &team, op == "team-restore", a["readOnly"].as_bool().unwrap_or(false)).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "team-leave" => {
                        let code = api::channels::leave_team(&client, &team_thread, &team).await?;
                        Ok(json!({ "code": code }))
                    }
                    // Manage team ▸ Members.
                    "team-roster" => {
                        let r = api::channels::team_roster(&client, &team_thread).await?;
                        Ok(json!({ "members": r }))
                    }
                    // arg {mri, update: Promoted | Demoted | Left}.
                    "team-membership" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Member")?;
                        let update = a["update"].as_str().unwrap_or_default();
                        anyhow::ensure!(matches!(update, "Promoted" | "Demoted" | "Left"), "Unknown change");
                        let code = api::channels::update_membership(&client, &team_thread, &team, a["mri"].as_str().unwrap_or_default(), update).await?;
                        Ok(json!({ "code": code, "mri": a["mri"], "update": update }))
                    }
                    // Manage team ▸ Settings: the team's admin settings, its
                    // tag settings and its code.
                    "team-settings-load" => {
                        let s = api::channels::space_admin_settings(&client, &team_thread).await?;
                        let settings: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
                        let tags = api::teams::tag_settings(&client, &team_thread).await.ok();
                        let code = api::channels::team_join_code(&client, &team_thread, reqwest::Method::GET).await.ok().flatten();
                        Ok(json!({ "settings": settings, "tags": tags, "code": code }))
                    }
                    // arg {userSettings: {…}, guestSettings: {…}}.
                    "team-settings" => {
                        let changes: serde_json::Value = serde_json::from_str(&arg).context("Settings")?;
                        let s = api::channels::set_team_settings(&client, &team_thread, &changes).await?;
                        let settings: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
                        Ok(json!({ "settings": settings }))
                    }
                    // arg {onlyOwners?, shifts?}.
                    "team-tag-settings" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tags")?;
                        let mut t = api::teams::tag_settings(&client, &team_thread).await?;
                        if let Some(o) = a["onlyOwners"].as_bool() {
                            t.only_owners = o;
                        }
                        if let Some(on) = a["shifts"].as_bool() {
                            t.disallowed_sources.retain(|x| x != "Shifts");
                            if !on {
                                t.disallowed_sources.push("Shifts".into());
                            }
                        }
                        api::teams::set_tag_settings(&client, &team_thread, &t).await?;
                        let t = api::teams::tag_settings(&client, &team_thread).await?;
                        Ok(json!({ "tags": t }))
                    }
                    // arg {name?, description?, public?}.
                    "team-edit" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Team")?;
                        api::channels::edit_team(&client, &team_thread, a["name"].as_str(), a["description"].as_str(), a["public"].as_bool()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // arg {path}: a picture file, or none for Teams' default
                    // (Remove).
                    "team-picture" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let image = match a["path"].as_str().filter(|p| !p.is_empty()) {
                            Some(p) => std::fs::read(crate::link_gate::file_url_to_path(p)).context("Picture")?,
                            None => {
                                let name = team_entry["name"].as_str().unwrap_or_default().to_string();
                                api::channels::team_default_picture(&client, &name).await?
                            }
                        };
                        api::channels::set_team_picture(&client, &team, &team_thread, image).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // arg generate | remove.
                    "team-code" => {
                        let method = if arg == "remove" { reqwest::Method::DELETE } else { reqwest::Method::PUT };
                        let mut code = api::channels::team_join_code(&client, &team_thread, method).await?;
                        if arg != "remove" && code.is_none() {
                            code = api::channels::team_join_code(&client, &team_thread, reqwest::Method::GET).await?;
                        }
                        Ok(json!({ "code": if arg == "remove" { None } else { code } }))
                    }
                    // A private channel's member step: arg {channel, users: [{mri, owner}]}.
                    "channel-add-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Members")?;
                        let users: Vec<(String, bool)> = a["users"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|u| Some((u["mri"].as_str()?.to_string(), u["owner"].as_bool().unwrap_or(false))))
                            .collect();
                        let ch = a["channel"].as_str().unwrap_or_default().to_string();
                        api::channels::add_private_channel_members(&client, &team, &ch, &users).await?;
                        Ok(json!({ "added": users.len() }))
                    }
                    // Share channel ▸ Share with a team: arg {users: [owner mri]}.
                    "share-team-owner" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Invite")?;
                        let owners: Vec<String> = a["users"].as_array().into_iter().flatten().filter_map(|u| u.as_str().map(str::to_string)).collect();
                        let errors = api::channels::share_with_team_owner(&client, &channel, &owners).await?;
                        Ok(json!({ "errors": errors }))
                    }
                    // Share channel ▸ Share with a team you own: arg {team, thread}.
                    "share-own-team" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Team")?;
                        api::channels::share_with_own_team(&client, &channel, a["team"].as_str().unwrap_or_default(), a["thread"].as_str().unwrap_or_default()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "channel-members" => Ok(json!({ "members": api::channels::channel_members(&client, &team, &channel).await? })),
                    // The channel header's View meetings (Teams' Meetings
                    // pane): arg {from?, to? (UTC ms), organizer? (MRI)}.
                    "channel-meetings" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = api::channel_meetings::Filters {
                            from_ms: a["from"].as_i64(),
                            to_ms: a["to"].as_i64(),
                            organizer: a["organizer"].as_str().unwrap_or_default().to_string(),
                        };
                        let m = api::channel_meetings::channel_meetings(&client, &team, &channel, &f).await?;
                        // The pane's request number comes back, so a slower
                        // earlier answer can be told apart.
                        let mut out = json!(m);
                        out["gen"] = a["gen"].clone();
                        out["pane"] = a["pane"].clone();
                        Ok(out)
                    }
                    // The channel header's people button (Teams' channel
                    // audience): the channel's recent contributors (then
                    // its members) as People, the team's agents and bots
                    // as Teams lists them, and the team. arg {own: a
                    // private or shared channel, whose roster is its own}.
                    "channel-audience" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let own = a["own"].as_bool().unwrap_or(false);
                        let (people, apps) = tokio::join!(
                            api::channels::channel_people(&client, &team_thread, &channel, own),
                            api::store_content::team_apps(&client, &team_thread)
                        );
                        let people: Vec<serde_json::Value> = people?
                            .into_iter()
                            .map(|(mri, name)| json!({ "mri": mri, "name": name }))
                            .collect();
                        let mut bots = Vec::new();
                        for mut a in api::store_content::channel_agents(apps.unwrap_or_default()) {
                            // An https icon (from the cache when it loads);
                            // any other shows none.
                            a.icon = https_icon(&a.icon);
                            if !a.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &a.icon).await
                            {
                                a.icon = format!("file://{}", path.display());
                            }
                            bots.push(json!({ "id": a.id, "name": a.name, "icon": a.icon }));
                        }
                        Ok(json!({ "people": people, "bots": bots }))
                    }
                    // The Meetings pane's Organizer: the team's members in
                    // the roster's order (Teams reads 50), named, with
                    // their addresses.
                    "channel-organizers" => {
                        let mris = api::channels::thread_members_in_order(&client, &team_thread, 50).await?;
                        let records = api::directory::short_profile_records(&client, &mris).await.unwrap_or_default();
                        let people: Vec<serde_json::Value> = mris
                            .iter()
                            .map(|m| {
                                let r = records.iter().find(|r| r["mri"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(m)));
                                let s = |k: &str| r.and_then(|r| r[k].as_str()).unwrap_or_default().to_string();
                                let mail = Some(s("email")).filter(|x| !x.is_empty()).unwrap_or_else(|| s("userPrincipalName"));
                                json!({ "mri": m, "name": s("displayName"), "mail": mail })
                            })
                            .collect();
                        Ok(json!({ "people": people }))
                    }
                    // The channel header's Mark as unread / Mark as read
                    // (Teams' change read status: the bookmark at the
                    // channel's latest message).
                    "unread" => api::messages::mark_chat_unread_from_latest(&client, &channel).await.map(|_| serde_json::Value::Null),
                    "read" => api::messages::mark_chat_read_to_latest(&client, &channel).await.map(|_| serde_json::Value::Null),
                    "shared-with" => Ok(json!({
                        "teams": api::channels::shared_with_teams(&client, &channel).await?,
                        "invitations": api::channels::channel_invitations(&client, &channel).await.unwrap_or_default(),
                    })),
                    // arg: the team's group id.
                    "stop-sharing" => {
                        api::channels::stop_sharing_with_team(&client, &channel, &arg).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A sent invite: arg {id, action: approve | deny | remove}.
                    "channel-invitation" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Invite")?;
                        api::channels::answer_channel_invitation(&client, &channel, a["id"].as_str().unwrap_or_default(), a["action"].as_str().unwrap_or_default()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Pending invites: arg {id, thread} accepts for that team, {id} declines.
                    "invitation-answer" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Invite")?;
                        let thread = a["thread"].as_str().filter(|t| !t.is_empty());
                        api::channels::answer_invitation(&client, a["id"].as_str().unwrap_or_default(), thread).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage team ▸ Apps.
                    "team-apps" => {
                        let mut apps = api::store_content::team_apps(&client, &team_thread).await?;
                        // The app CDN sends icons as application/octet-stream,
                        // which Qt's network image loader won't decode: keep
                        // them in the private image cache and show the files.
                        // (Https icons only; any other shows none.)
                        for a in apps.iter_mut() {
                            a.icon = https_icon(&a.icon);
                            if !a.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &a.icon).await
                            {
                                a.icon = format!("file://{}", path.display());
                            }
                        }
                        Ok(json!({ "apps": apps }))
                    }
                    // Notify when available (Teams' contacts v3 "Tagged"):
                    // who is tagged, tag {mri}, untag {id, mri, email}.
                    "notify-tagged" => {
                        let t = api::contacts::tagged(&client).await?;
                        Ok(json!(t.iter().map(|(mri, id, email)| json!({ "mri": mri, "id": id, "email": email })).collect::<Vec<_>>()))
                    }
                    "notify-on" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let mri = a["mri"].as_str().unwrap_or_default();
                        let id = api::contacts::notify_when_available(&client, mri).await?;
                        Ok(json!({ "mri": mri.to_lowercase(), "id": id }))
                    }
                    // Settings ▸ Privacy: blocked people and priority access
                    // ({list: "blocked"|"priority", mri}).
                    "people-list" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let list = if a["list"] == "blocked" { api::contacts::PeopleList::Blocked } else { api::contacts::PeopleList::Priority };
                        let mris = api::contacts::people_list(&client, list).await?;
                        Ok(json!({ "list": a["list"], "mris": mris }))
                    }
                    "people-list-add" | "people-list-remove" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let list = if a["list"] == "blocked" { api::contacts::PeopleList::Blocked } else { api::contacts::PeopleList::Priority };
                        api::contacts::manage_people_list(&client, list, a["mri"].as_str().unwrap_or_default(), op == "people-list-add").await?;
                        Ok(json!({ "list": a["list"] }))
                    }
                    "notify-off" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::contacts::stop_notify(&client, &f("id"), &f("mri"), &f("email")).await?;
                        Ok(json!({ "mri": f("mri").to_lowercase() }))
                    }
                    // Remove chat history (Teams' chat menu; it affects you
                    // only): `DELETE {chatsvc}/v1/threads/{chat}`.
                    // A meeting chat's Report a concern: its meeting
                    // {title, start, organizer, ical} and who can be
                    // reported (its members but you).
                    "meeting-chat-report-info" => {
                        let m = api::chat_meeting(&client, &channel).await?.unwrap_or_default();
                        let members = api::chat_members(&client, &channel).await.unwrap_or_default();
                        let org_mri = teams_cli::identity::user_mri(&m.organizer_id).to_ascii_lowercase();
                        let mut organizer = members
                            .iter()
                            .find(|p| p.mri.to_ascii_lowercase() == org_mri)
                            .map(|p| p.name.clone())
                            .unwrap_or_default();
                        if organizer.is_empty()
                            && m.organizer_id.len() == 36 && m.organizer_id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
                            && let Ok(resp) = client.graph_get(&format!("/users/{}?$select=displayName", m.organizer_id)).await
                            && let Ok(v) = resp.json::<serde_json::Value>().await
                        {
                            organizer = v["displayName"].as_str().unwrap_or_default().to_string();
                        }
                        let people: Vec<_> = members
                            .iter()
                            .filter(|p| !p.me && !p.mri.starts_with("28:"))
                            .map(|p| serde_json::json!({ "id": p.mri, "name": p.name }))
                            .collect();
                        Ok(serde_json::json!({ "title": m.subject, "start": m.start, "organizer": organizer, "ical": m.ical_uid, "people": people }))
                    }
                    // Quick views ▸ Saved and Followed threads (Teams'
                    // 48:saved / 48:threads); unsave {thread, chain, message};
                    // unfollow {thread, chain}.
                    "quick-saved" => Ok(serde_json::to_value(api::quick_views::saved(&client).await?)?),
                    "quick-followed" => Ok(serde_json::to_value(api::quick_views::followed(&client).await?)?),
                    // Quick views ▸ Discover (Teams' discover surface over
                    // CSA): a page of suggested posts (arg: the next page's
                    // token), "Is this useful?", and what's left out.
                    // (arg: {continuation, req}; the answer echoes req so the
                    // view can tell its own load from an older one. Channel
                    // "poll": Teams' New updates poll of the first page.)
                    "discover-feed" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let page = if channel == "poll" {
                            api::discover::feed_poll(&client).await?
                        } else {
                            api::discover::feed(&client, a["continuation"].as_str().unwrap_or_default()).await?
                        };
                        let mut v = serde_json::to_value(page)?;
                        v["req"] = a["req"].clone();
                        Ok(v)
                    }
                    "discover-feedback" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let item: api::discover::DiscoverItem = serde_json::from_value(a["item"].clone()).unwrap_or_default();
                        let page = api::discover::DiscoverPage {
                            trace_id: a["trace_id"].as_str().unwrap_or_default().to_string(),
                            logical_id: a["logical_id"].as_str().unwrap_or_default().to_string(),
                            ..Default::default()
                        };
                        let position = u32::try_from(a["position"].as_u64().unwrap_or(0)).unwrap_or(0);
                        let body = api::discover::feedback_body(&item, &page, a["useful"].as_bool().unwrap_or(false), position, &teams_cli::clock::now_iso_ms());
                        api::discover::feedback(&client, &body).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "discover-exclude" | "discover-include" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let body = api::discover::preference_body(&f("kind"), &f("id"), &f("name"), &f("feedback_id"));
                        api::discover::set_excluded(&client, &body, op == "discover-exclude").await?;
                        // (Echoed so each answer is told apart from the last.)
                        Ok(serde_json::json!({ "req": a["req"] }))
                    }
                    "discover-excluded" => Ok(serde_json::to_value(api::discover::excluded(&client).await?)?),
                    "quick-unsave" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::msgactions::set_saved(&client, &f("thread"), &f("chain"), &f("message"), false).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Quick views ▸ Mentions (Teams' 48:mentions); read
                    // {record, activity, read}: the record's isread and its
                    // Activity record's, as Teams keeps them in step.
                    "quick-mentions" => Ok(serde_json::to_value(api::quick_views::mentions(&client).await?)?),
                    "quick-mention-read" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::quick_views::set_mention_read(&client, &f("record"), &f("activity"), a["read"].as_bool().unwrap_or(true)).await?;
                        Ok(serde_json::json!({ "record": f("record"), "read": a["read"] }))
                    }
                    "quick-unfollow" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::msgactions::set_following(&client, &f("thread"), &f("chain"), false).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A chat's Manage apps: its installed apps with names,
                    // publishers and pictures from their definitions.
                    "chat-apps" => {
                        let ents = api::store_content::chat_apps(&client, &channel).await?;
                        // Teams lists the apps added to the chat (Installed),
                        // not the built-in permanent ones.
                        let installed = ["Installed"];
                        let ids: Vec<String> = ents.iter().filter(|(_, st)| installed.contains(&st.as_str())).map(|(id, _)| id.clone()).collect();
                        let defs = api::team_create::definitions(&client, &ids).await.unwrap_or_default();
                        let mut apps = Vec::new();
                        for (id, state) in ents.iter().filter(|(_, st)| installed.contains(&st.as_str())) {
                            let Some(d) = defs.iter().find(|d| d["id"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(id))) else { continue };
                            let found = [d["largeImageUrl"].as_str(), d["smallImageUrl"].as_str()].into_iter().flatten().find(|u| !u.is_empty()).unwrap_or_default();
                            // Only an https icon, from the cache; any other
                            // shows none.
                            let mut icon = String::new();
                            if !https_icon(found).is_empty()
                                && let Ok(path) = public_image_file(&client, found).await
                            {
                                icon = format!("file://{}", path.display());
                            }
                            apps.push(json!({ "id": id, "name": d["name"], "publisher": d["developerName"], "icon": icon, "state": state }));
                        }
                        apps.sort_by_key(|a| a["name"].as_str().unwrap_or_default().to_lowercase());
                        Ok(json!({ "apps": apps }))
                    }
                    "chat-app-remove" => {
                        api::store_content::remove_from_chat(&client, &channel, arg.trim()).await?;
                        Ok(json!({ "id": arg }))
                    }
                    "team-app-remove" => {
                        api::store_content::remove_from_team(&client, &team_thread, arg.trim()).await?;
                        Ok(json!({ "id": arg }))
                    }
                    // arg {name, description, url, icon}: icon a PNG file path.
                    "team-webhook" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Webhook")?;
                        let icon = a["icon"].as_str().filter(|p| !p.is_empty()).map(crate::link_gate::file_url_to_path_string);
                        api::store_content::create_outgoing_webhook(&client, &team_thread, a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default(), a["url"].as_str().unwrap_or_default(), icon.as_deref()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage team ▸ Pending requests.
                    "join-requests" => {
                        let r = api::channels::join_requests(&client, &team).await?;
                        Ok(json!({ "requests": r }))
                    }
                    // arg {mris, accept}.
                    "join-answer" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Requests")?;
                        let mris: Vec<String> = a["mris"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        let accept = a["accept"].as_bool().unwrap_or(false);
                        api::channels::answer_join_requests(&client, &team, &mris, accept).await?;
                        Ok(json!({ "mris": mris, "accept": accept }))
                    }
                    "team-delete" => {
                        api::channels::delete_team(&client, &team_thread).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage team ▸ Tags.
                    "tags-load" => {
                        let list = api::teams::tag_list(&client, &team_thread).await?;
                        Ok(json!(list))
                    }
                    // arg: the tag id → its people.
                    "tag-members" => {
                        let mris = api::teams::tag_members(&client, &team_thread, arg.trim()).await?;
                        let people = api::teams::tag_people(&client, &mris).await;
                        Ok(json!({ "tag": arg, "people": people }))
                    }
                    "tag-member-search" => {
                        let people = api::channels::search_team_members(&client, &team_thread, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": people }))
                    }
                    // arg {name, description, members}.
                    "tag-create" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        let members: Vec<String> = a["members"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        api::teams::create_tag(&client, &team_thread, a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default(), &members).await?;
                        Ok(json!({ "name": a["name"] }))
                    }
                    // arg {id, version, name, description}.
                    "tag-update" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        api::teams::update_tag(&client, &team_thread, a["id"].as_str().unwrap_or_default(), a["version"].as_u64().unwrap_or(0), a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default()).await?;
                        Ok(json!({ "id": a["id"] }))
                    }
                    "tag-delete" | "tag-restore" => {
                        api::teams::delete_tag(&client, &team_thread, arg.trim(), op == "tag-restore").await?;
                        Ok(json!({ "id": arg }))
                    }
                    // arg {id, name, members}.
                    "tag-add-members" | "tag-remove-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        let members: Vec<String> = a["members"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        api::teams::change_tag_members(&client, &team_thread, a["id"].as_str().unwrap_or_default(), a["name"].as_str().unwrap_or_default(), &members, op == "tag-add-members").await?;
                        Ok(json!({ "id": a["id"] }))
                    }
                    // Add members to {team}: who is in it already.
                    "team-members-load" => {
                        let mris = api::channels::team_member_mris(&client, &team_thread).await?;
                        Ok(json!({ "members": mris }))
                    }
                    // Its search (people, groups, lists).
                    "add-member-search" => {
                        let found = api::channels::search_add_candidates(&client, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": found }))
                    }
                    // A picked group's people (arg: its object id).
                    "group-people" => {
                        let people = api::channels::group_people(&client, arg.trim()).await?;
                        Ok(json!({ "group": arg, "people": people }))
                    }
                    // arg {users: [{mri, owner}], guests: [{email, name}]}.
                    "add-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Members")?;
                        let group_id = team.clone();
                        let users: Vec<(String, u8)> = a["users"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|u| {
                                let role = api::channels::member_role(u["owner"].as_bool().unwrap_or(false), u["guest"].as_bool().unwrap_or(false));
                                Some((u["mri"].as_str()?.to_string(), role))
                            })
                            .collect();
                        let requested = users.len() + a["guests"].as_array().map(|g| g.len()).unwrap_or(0);
                        let mut outcome = match api::channels::add_team_members(&client, &team_thread, &group_id, &users).await {
                            Ok(o) => o,
                            Err(e) => {
                                tracing::warn!("add members failed: {e:#}");
                                api::channels::AddOutcome { added: 0, failed: users.len() }
                            }
                        };
                        for g in a["guests"].as_array().into_iter().flatten() {
                            let email = g["email"].as_str().unwrap_or_default();
                            match api::channels::invite_guest(&client, &team_thread, &group_id, email, g["name"].as_str().unwrap_or_default()).await {
                                Ok(()) => outcome.added += 1,
                                Err(e) => {
                                    tracing::warn!("guest invite failed: {e:#}");
                                    outcome.failed += 1;
                                }
                            }
                        }
                        Ok(json!({ "requested": requested, "added": outcome.added, "failed": outcome.failed }))
                    }
                    // Add or remove moderators: search the team's members.
                    "moderator-search" => {
                        let people = api::channels::search_team_members(&client, &team_thread, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": people }))
                    }
                    // arg {add: [mri], remove: [mri]}.
                    "moderators" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Moderators")?;
                        let list = |k: &str| -> Vec<String> {
                            a[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect()
                        };
                        let (add, remove) = (list("add"), list("remove"));
                        let changed = api::channels::set_moderators(&client, &channel, &add, &remove).await;
                        let moderators = api::channels::channel_moderators(&client, &channel).await.unwrap_or_default();
                        match changed {
                            Ok(()) => Ok(json!({ "moderators": moderators })),
                            // Teams' toast for what failed.
                            Err(e) => {
                                tracing::warn!("moderators failed: {e:#}");
                                let msg = match (add.is_empty(), remove.is_empty()) {
                                    (false, false) => tr("There was an error adding or removing moderators."),
                                    (true, false) => tr("There was an error removing moderators."),
                                    _ => tr("There was an error adding moderators."),
                                };
                                Ok(json!({ "moderators": moderators, "error": msg }))
                            }
                        }
                    }
                    // Manage channel ▸ Analytics: arg {"period", "team": bool}.
                    "analytics" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let period = a["period"].as_str().unwrap_or("last-seven-days");
                        let scope = if a["team"].as_bool() == Some(true) { None } else { Some(channel.as_str()) };
                        let r = api::channels::analytics(&client, &team, scope, period).await?;
                        Ok(json!({ "period": api::channels::analytics_period(period), "team": scope.is_none(), "analytics": r }))
                    }
                    // Your teams and channels ▸ Analytics: arg {period, cursor}.
                    "cross-team-analytics" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let period = a["period"].as_str().unwrap_or("last-seven-days");
                        let cursor = a["cursor"].as_str().unwrap_or_default();
                        let r = api::channels::cross_team_analytics(&client, period, cursor).await?;
                        Ok(json!({ "period": api::channels::analytics_period(period), "cursor": cursor, "analytics": r }))
                    }
                    // Your teams and channels ▸ Pending invites.
                    "invitations" => Ok(serde_json::to_value(api::channels::invitations(&client).await?)?),
                    // Create team: arg {mode: scratch | template | clone |
                    // group, name, description, public, firstChannel,
                    // template: {id, locale, channels, appIds}, groupId,
                    // pick: {tabs, settings, members}, group: {…}}.
                    "create-team" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Create team")?;
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let public = a["public"].as_bool().unwrap_or(false);
                        let created = match a["mode"].as_str().unwrap_or("scratch") {
                            "template" => {
                                let t = &a["template"];
                                let channels: Vec<serde_json::Value> = t["channels"].as_array().cloned().unwrap_or_default();
                                let apps: Vec<String> = t["appIds"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect();
                                let body = api::team_create::template_body(
                                    t["id"].as_str().unwrap_or_default(),
                                    t["locale"].as_str().unwrap_or("en-US"),
                                    &f("name"),
                                    &f("description"),
                                    public,
                                    &channels,
                                    &apps,
                                );
                                api::team_create::create_from_template(&client, &body).await?
                            }
                            "clone" => {
                                let pick = api::team_create::ClonePick {
                                    tabs: a["pick"]["tabs"].as_bool().unwrap_or(true),
                                    settings: a["pick"]["settings"].as_bool().unwrap_or(true),
                                    members: a["pick"]["members"].as_bool().unwrap_or(false),
                                };
                                let owner = client.object_id().unwrap_or_default();
                                let body = api::team_create::clone_body(&f("groupId"), &owner, &f("name"), &f("description"), public, pick);
                                api::team_create::clone_team(&client, &f("groupId"), &body).await?
                            }
                            "group" => {
                                let g = &a["group"];
                                let group = api::team_create::Group {
                                    id: g["id"].as_str().unwrap_or_default().to_string(),
                                    name: g["name"].as_str().unwrap_or_default().to_string(),
                                    description: g["description"].as_str().unwrap_or_default().to_string(),
                                    mail: g["mail"].as_str().unwrap_or_default().to_string(),
                                    members: g["members"].as_u64().unwrap_or(0),
                                };
                                api::team_create::create_from_group(&client, &group).await?
                            }
                            _ => {
                                let body = api::team_create::scratch_body(&f("name"), &f("description"), public, &f("firstChannel"));
                                api::team_create::create_from_scratch(&client, &body).await?
                            }
                        };
                        Ok(serde_json::to_value(created)?)
                    }
                    // Create team's "Add Channel Agent": whether it is
                    // offered (ECS and a Copilot licence), and adding the
                    // agent to a new team's first channel as Teams does.
                    "channel-agent-offered" => {
                        let copilot = api::ecs::license(&client).await.and_then(|l| l["isCopilot"].as_bool()).unwrap_or(false);
                        let offered = api::project_agent::offered(|k| api::ecs::setting("messaging", k), copilot, &app_locale());
                        Ok(json!({ "offered": offered }))
                    }
                    "channel-agent-add" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Channel Agent")?;
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let prompt = channel_agent_prompt();
                        let added = api::project_agent::add_to_new_team(&client, &f("channel"), &f("thread"), &f("group"), &prompt).await?;
                        Ok(json!({ "added": added, "channel": f("channel"), "thread": f("thread") }))
                    }
                    "channel-agent-wait" => {
                        let welcomed = api::project_agent::wait_for_welcome(&client, &arg).await?;
                        Ok(json!({ "welcomed": welcomed, "thread": arg }))
                    }
                    // Template and app pictures go through the private image
                    // cache (the CDN's content types don't suit Qt's loader).
                    "team-templates" => {
                        let mut list = api::team_create::templates(&client, "en-us").await?;
                        // (Https icons only; any other shows none.)
                        for t in list.iter_mut() {
                            t.icon = https_icon(&t.icon);
                            if !t.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &t.icon).await
                            {
                                t.icon = format!("file://{}", path.display());
                            }
                        }
                        Ok(serde_json::to_value(list)?)
                    }
                    "team-template" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let mut d = api::team_create::template_details(&client, a["path"].as_str().unwrap_or_default(), "en-US").await?;
                        for app in d.apps.iter_mut() {
                            // (Https icons only; any other shows none.)
                            let url = https_icon(app["icon"].as_str().unwrap_or_default());
                            if app.get("icon").is_some() {
                                app["icon"] = json!(url);
                            }
                            if !url.is_empty()
                                && let Ok(path) = public_image_file(&client, &url).await
                            {
                                app["icon"] = json!(format!("file://{}", path.display()));
                            }
                        }
                        Ok(serde_json::to_value(d)?)
                    }
                    "my-groups" => Ok(serde_json::to_value(api::team_create::my_groups(&client).await?)?),
                    // Join a team: suggestions, search {q, skip}, join
                    // {groupId}, join with a code {code}.
                    "teams-suggested" => Ok(serde_json::to_value(api::team_create::suggested(&client).await?)?),
                    "teams-find" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let q = a["q"].as_str().unwrap_or_default();
                        let (teams, skip) = api::team_create::find(&client, q, a["skip"].as_str().unwrap_or_default()).await?;
                        Ok(json!({ "q": q, "teams": teams, "skip": skip }))
                    }
                    "team-join" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let g = a["groupId"].as_str().unwrap_or_default();
                        let r = api::team_create::join(&client, g).await?;
                        Ok(json!({ "groupId": g, "reply": r }))
                    }
                    "team-join-code" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        Ok(api::team_create::join_by_code(&client, a["code"].as_str().unwrap_or_default()).await?)
                    }
                    // A cross-posted post's channels (its post composer's
                    // chips): {crossPostId, channels}.
                    "cross-post-channels" => {
                        let channels = api::messages::cross_post_channels(&client, &arg).await?;
                        Ok(json!({ "crossPostId": arg, "channels": channels }))
                    }
                    _ => anyhow::bail!("Unknown channel action"),
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("channel {op} failed: {e:#}");
                }
                let outcome = channel_action_outcome(&op, &channel, &arg, &result);
                this.as_mut()
                    .set_channel_action_result(QString::from(outcome.to_string().as_str()));
                if result.is_ok() && op == "team-picture" {
                    this.as_mut().forget_photos(&format!("team:{team}"));
                }
                if result.is_ok() && op == "team-delete" {
                    this.as_mut().rust_mut().deleted_teams.insert(team_thread.clone());
                    let mut teams: serde_json::Value = serde_json::from_str(&this.rust().teams_json.to_string()).unwrap_or_default();
                    if let Some(a) = teams.as_array_mut() {
                        a.retain(|t| t["thread_id"].as_str() != Some(team_thread.as_str()));
                    }
                    this.as_mut().set_teams_json(QString::from(teams.to_string().as_str()));
                }
                if result.is_ok() && (op == "posts-at-top" || op == "posts-at-bottom") {
                    this.as_mut().set_channel_posts_at_top(op == "posts-at-top");
                }
                if op.starts_with("chat-notify") {
                    if op != "chat-notify-load" {
                        this.as_mut().reload_chats();
                    }
                    return;
                }
                if !matches!(op.as_str(), "notify-load" | "email" | "email-senders" | "email-remove" | "posts-at-top" | "posts-at-bottom" | "moderation-load" | "moderation" | "channel-settings-load" | "channel-settings" | "moderator-search" | "moderators" | "team-members-load" | "add-member-search" | "group-people" | "add-members" | "tags-load" | "tag-members" | "tag-member-search" | "tag-create" | "tag-update" | "tag-delete" | "tag-restore" | "tag-add-members" | "tag-remove-members" | "team-roster" | "team-membership" | "join-requests" | "join-answer" | "team-settings-load" | "team-settings" | "team-tag-settings" | "team-code" | "team-apps" | "team-app-remove" | "team-webhook" | "channel-add-members" | "analytics" | "cross-team-analytics" | "invitations" | "chat-apps" | "chat-app-remove" | "meeting-chat-report-info" | "notify-tagged" | "notify-on" | "notify-off" | "quick-saved" | "quick-followed" | "quick-mentions" | "quick-mention-read" | "quick-unsave" | "quick-unfollow" | "team-templates" | "team-template" | "my-groups" | "teams-suggested" | "teams-find" | "channel-meetings" | "channel-audience" | "channel-organizers") {
                    this.as_mut().load_teams();
                }
            });
        });
    }

    pub fn events_request(self: Pin<&mut Self>, kind: &QString, id: &QString, payload: &QString) {
        let (kind, id, payload) = (kind.to_string(), id.to_string(), payload.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let p: serde_json::Value = serde_json::from_str(&payload).unwrap_or_default();
            let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let r = async {
                let client = TeamsClient::new().await?;
                match kind.as_str() {
                    "discover" => {
                        let f = api::events::DiscoverFilter {
                            my_events: p.get("myEvents").and_then(|v| v.as_bool()).unwrap_or(false),
                            from: s("from"),
                            to: s("to"),
                        };
                        api::events::discover(&client, &f).await
                    }
                    "manage" => api::events::manage(&client).await,
                    "features" => api::events::feature_details(&client).await,
                    "create" => {
                        let e: api::events::NewEvent = serde_json::from_value(p.clone()).unwrap_or_default();
                        let r = api::events::create_draft(&client, &e).await?;
                        tracing::info!(state = %r["state"], "events: draft saved");
                        Ok(r)
                    }
                    "overview" => api::events::overview(&client, &s("id")).await,
                    // A town hall's Manage apps card and its Uninstall.
                    // The Store's quick-start dialog: your Teams meetings as
                    // places to use an app.
                    "appPlaceMeetings" => {
                        Ok(json!({ "meetings": api::app_places::meetings(&client).await? }))
                    }
                    // Its chats' external access marks (Teams offers no app
                    // in a `cfet` thread; the chat list doesn't carry it).
                    "appPlaceChats" => {
                        let ids: Vec<String> = p["chats"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|c| c.as_str().map(str::to_string))
                            .take(200)
                            .collect();
                        Ok(json!({ "cfet": api::cfet_threads(&client, &ids).await }))
                    }
                    // Its search (more than three letters): the chats and
                    // people Teams' powerbar suggests, which the dialog adds
                    // to its chats as Teams does.
                    "appPlaceSearch" => {
                        let me = api::autosuggest::Me { oid: client.object_id().unwrap_or_default(), ..Default::default() };
                        let tenant = client.tenant_id().unwrap_or_default();
                        let reply = api::autosuggest::app_places_fetch(&s("query"), &me, &tenant).await?;
                        let (people, chats) = api::autosuggest::app_place_hits(&reply);
                        Ok(json!({ "query": s("query"), "people": people, "chats": chats }))
                    }
                    // Its meeting search (any text): the meetings
                    // Substrate's search finds, which the dialog adds as
                    // Teams' `searchMeetings` step does.
                    "appPlaceMeetingSearch" => {
                        let (oid, tenant) = (client.object_id().unwrap_or_default(), client.tenant_id().unwrap_or_default());
                        let anchor = if oid.is_empty() || tenant.is_empty() { String::new() } else { format!("OID:{oid}@{tenant}") };
                        let hits = api::app_places::meeting_search(&s("query"), &anchor).await?;
                        Ok(json!({ "query": s("query"), "meetings": hits }))
                    }
                    "townhallApps" => api::events::townhall_apps(&client, &s("thread")).await,
                    "townhallAppInstall" => api::events::townhall_app_install(&client, &s("thread"), &s("app")).await,
                    "townhallAppRemove" => api::events::townhall_app_remove(&client, &s("thread"), &s("app")).await,
                    "people" => api::events::people(&client, &s("id")).await,
                    "publish" => {
                        let r = api::events::publish(&client, &s("id")).await?;
                        tracing::info!(state = %r["state"], "events: event published");
                        Ok(r)
                    }
                    "cancel" => {
                        api::events::cancel(&client, &s("id")).await?;
                        tracing::info!("events: event cancelled");
                        Ok(json!({ "ok": true }))
                    }
                    "discoverable" => {
                        let on = p.get("on").and_then(|v| v.as_bool()).unwrap_or(false);
                        let now = api::events::set_discoverable(&client, &s("id"), on).await?;
                        tracing::info!(discoverable = now, "events: Show event in Events app");
                        Ok(json!({ "isDiscoverable": now }))
                    }
                    // Discover's Register (Teams' registration dialog): your
                    // names and email as the dialog shows them, the local
                    // time zone, the form's answers (`values` by question
                    // id, sent as Teams sends them) and, where the
                    // organizer set terms of use, whether you accepted
                    // them.
                    "register" => {
                        let iana = std::env::var("TZ").ok().filter(|z| z.contains('/')).or_else(|| {
                            std::fs::read_link("/etc/localtime").ok().and_then(|p| p.to_string_lossy().split("zoneinfo/").nth(1).map(str::to_string))
                        });
                        let iana = iana.unwrap_or_else(|| "UTC".into());
                        let offset = teams_cli::clock::local_offset_seconds() as i64 / 60;
                        let questions: Vec<serde_json::Value> = p.get("questions").and_then(|q| q.as_array()).cloned().unwrap_or_default();
                        let answers = api::events::registration_answers(&questions, p.get("values").unwrap_or(&serde_json::Value::Null));
                        let terms = (!s("termsUrl").is_empty()).then(|| p.get("terms").and_then(|v| v.as_bool()).unwrap_or(false));
                        let body = api::events::register_body(&iana, offset, &s("firstName"), &s("lastName"), &s("email"), &answers, terms);
                        tracing::info!(answers = answers.len(), "events: registering");
                        let r = api::events::register(&client, &s("id"), &body).await?;
                        tracing::info!(status = %r["status"], "events: registered");
                        Ok(r)
                    }
                    // The registration dialog's names and email (your
                    // profile, as Teams fills them in).
                    "me" => {
                        let v: serde_json::Value = client.graph_get("/me?$select=givenName,surname,mail,userPrincipalName").await?.json().await?;
                        Ok(json!({
                            "firstName": v["givenName"], "lastName": v["surname"],
                            "email": v["mail"].as_str().filter(|m| !m.is_empty()).or(v["userPrincipalName"].as_str()).unwrap_or_default(),
                        }))
                    }
                    "unregister" => {
                        let reg = api::events::my_registration(&client, &s("id")).await?;
                        let rid = reg.get("registrationId").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                        api::events::unregister(&client, &s("id"), &rid).await?;
                        tracing::info!("events: registration cancelled");
                        Ok(json!({ "ok": true }))
                    }
                    // Share's Copy embed code for a published town hall.
                    "embedCode" => Ok(json!({ "code": api::events::embed_code(&s("id")) })),
                    "seeMore" => api::events::see_more(&client, &s("section"), &s("skip")).await,
                    "event" => api::events::event_form(&client, &s("id")).await,
                    "update" => {
                        let e: api::events::NewEvent = serde_json::from_value(p.clone()).unwrap_or_default();
                        api::events::update(&client, &s("id"), &e).await?;
                        tracing::info!("events: event updated");
                        Ok(json!({ "ok": true }))
                    }
                    "patch" => {
                        api::events::patch(&client, &s("id"), &p["body"]).await?;
                        Ok(json!({ "ok": true }))
                    }
                    "duplicate" => {
                        let e: api::events::NewEvent = serde_json::from_value(p.clone()).unwrap_or_default();
                        let r = api::events::duplicate(&client, &s("sourceId"), &e).await?;
                        tracing::info!(state = %r["state"], "events: event duplicated");
                        Ok(r)
                    }
                    "saveTemplate" => {
                        let e: api::events::NewEvent = serde_json::from_value(p["event"].clone()).unwrap_or_default();
                        let r = api::events::save_as_template(&client, &s("id"), &e, &s("name"), &s("templateDescription")).await?;
                        tracing::info!("events: template saved");
                        Ok(r)
                    }
                    "updateTemplate" => {
                        let e: api::events::NewEvent = serde_json::from_value(p["event"].clone()).unwrap_or_default();
                        api::events::update_template(&client, &s("id"), &e, &s("name"), &s("templateDescription")).await?;
                        Ok(json!({ "ok": true }))
                    }
                    "templates" => api::events::templates(&client).await,
                    "deleteTemplate" => {
                        api::events::delete_template(&client, &s("id")).await?;
                        tracing::info!("events: template deleted");
                        Ok(json!({ "ok": true }))
                    }
                    "options" => api::events::template_options(&client, p.get("townHall").and_then(|v| v.as_bool()).unwrap_or(false)).await,
                    "searchPeople" => Ok(json!({ "query": s("query"), "kind": s("kind"),
                                                 "people": api::events::search_people(&client, &s("kind"), &s("query")).await? })),
                    "searchRooms" => Ok(json!({ "query": s("query"),
                                                "rooms": api::events::search_rooms(&client, &s("query"), &s("start"), &s("end"), &s("zone")).await? })),
                    "joinDetails" => Ok(json!({ "html": api::events::join_details(&s("link")).await? })),
                    "integrations" => Ok(json!({ "items": api::events::integrations() })),
                    "zones" => Ok(json!({ "zones": api::events::zones(), "local": api::events::local_zone_key() })),
                    "pinned" => Ok(json!({ "pinned": api::events::is_pinned(&client).await? })),
                    "pin" => {
                        let on = p.get("on").and_then(|v| v.as_bool()).unwrap_or(false);
                        api::events::set_pinned(&client, on).await?;
                        tracing::info!(on, "events: app bar pin synced");
                        Ok(json!({ "pinned": on }))
                    }
                    "emailTemplates" => api::events::email_templates(&client, &s("id")).await,
                    "emailTemplate" => api::events::email_template(&client, &s("id"), &s("templateId")).await,
                    "saveEmailTemplate" => {
                        api::events::update_email_template(&client, &s("id"), &s("templateId"), p.get("template").unwrap_or(&json!({}))).await
                    }
                    // Your events policy and Events' ECS gates (email
                    // editing, immersive collections).
                    "policy" => {
                        let pol = api::custom_emoji::effective_policies(&client, &["teamsEventsPolicy"]).await.unwrap_or_default();
                        let find = |k: &str| -> Option<serde_json::Value> {
                            fn walk(v: &serde_json::Value, k: &str) -> Option<serde_json::Value> {
                                match v {
                                    serde_json::Value::Object(o) => o.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, x)| x.clone())
                                        .or_else(|| o.values().find_map(|x| walk(x, k))),
                                    serde_json::Value::Array(a) => a.iter().find_map(|x| walk(x, k)),
                                    _ => None,
                                }
                            }
                            walk(&pol, k)
                        };
                        let flag = api::ecs::setting("virtualEvents", "enableImmersiveContentManagementInMeetApp");
                        let immersive = find("immersiveEvents");
                        let editing = find("allowEmailEditing");
                        tracing::info!(?flag, ?immersive, ?editing, "events: policy");
                        Ok(json!({ "immersiveCollections": api::immersive::management_enabled(flag.as_ref(), immersive.as_ref()),
                                   "emailEditing": editing.as_ref().and_then(|v| v.as_str()).is_some_and(|v| v.eq_ignore_ascii_case("enabled")) }))
                    }
                    "theme" => api::events::theme(&client, &s("id")).await,
                    "setThemeColor" => api::events::set_theme_color(&client, &s("id"), &s("eTag"), &s("color")).await,
                    "setThemeImage" => {
                        let path = s("path");
                        let path = crate::link_gate::file_url_to_path_string(&path);
                        let bytes = std::fs::read(&path).context("The image")?;
                        api::events::set_theme_image(&client, &s("id"), &s("eTag"), &s("which"), &s("current"), &bytes).await
                    }
                    "collections" => api::immersive::list(&client).await,
                    "collection" => api::immersive::get(&s("id")).await,
                    "createCollection" => api::immersive::create(&s("name"), &s("description")).await,
                    "updateCollection" => api::immersive::update(&s("id"), &s("name"), &s("description")).await,
                    "deleteCollection" => api::immersive::delete(&s("id")).await.map(|_| json!({ "deleted": true })),
                    "collectionPeople" => api::immersive::people(&client, &s("id")).await,
                    "addCollectionPeople" => {
                        let ids = |k: &str| -> Vec<String> {
                            p.get(k).and_then(|v| v.as_array()).into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect()
                        };
                        api::immersive::add_people(&s("id"), &ids("owners"), &ids("members")).await.map(|_| json!({ "added": true }))
                    }
                    "changeCollectionPerson" => {
                        api::immersive::change_person(&s("id"), &s("user"), &s("what")).await.map(|_| json!({ "changed": true }))
                    }
                    // Meeting Recaps (Events' View audio recaps).
                    "podcasts" => api::recaps::podcasts(&notes_region(&client)).await,
                    "recapMeetings" => {
                        let from = p.get("from").and_then(|v| v.as_i64()).unwrap_or(0);
                        let days = p.get("days").and_then(|v| v.as_i64()).unwrap_or(14).clamp(1, 14);
                        api::recaps::meetings(&notes_region(&client), from, days).await
                    }
                    // An audio recap's transcript: its caption file read with
                    // the file's own site token (Teams' useTranscriptData).
                    "podcastCaptions" => {
                        let url = s("url");
                        let origin = teams_cli::auth::token_hosts::ensure_sharepoint(&url).context("Not a file address")?;
                        let u = reqwest::Url::parse(url.trim())?;
                        let token = teams_cli::auth::oauth::access_token_for(&format!("{origin}/.default")).await?;
                        let r = teams_cli::auth::token_hosts::http_client().get(u).bearer_auth(token).send().await?;
                        anyhow::ensure!(r.status().is_success(), "The transcript answered {}", r.status());
                        Ok(json!({ "text": r.text().await? }))
                    }
                    // Listen on mobile's QR code (Teams' audio recap
                    // dialog: qrcode-svg of the recap's meetingpodcast link,
                    // error correction L, 4 modules of quiet zone).
                    "podcastQr" => {
                        let id = s("id");
                        anyhow::ensure!(!id.is_empty(), "No audio recap");
                        let link = api::podcast::mobile_link(&id);
                        Ok(json!({ "link": link, "rows": crate::room_host::qr_rows_at(&link, qrcode::EcLevel::L) }))
                    }
                    // Whether you have Copilot (Teams' recapEntitlement
                    // COPILOT): Home's checkboxes and audio recaps.
                    "recapEntitlement" => {
                        let copilot = api::ecs::license(&client).await.and_then(|l| l["isCopilot"].as_bool()).unwrap_or(false);
                        Ok(json!({ "copilot": copilot }))
                    }
                    // How many attendance reports a meeting has (a recap
                    // window's Shared files list Attendance when it has
                    // one; Teams' meetingThreadProperties.hasAttendanceReport).
                    "recapAttendance" => {
                        let reports = api::attendance::history(&client, &s("thread"), &s("organizer"), None).await?;
                        Ok(json!({ "reports": reports.len() }))
                    }
                    // A meeting chat's meeting for a chat shown in a window
                    // of its own (the main window's chat_meeting_json is
                    // the chat shown there): null when the thread has none.
                    "chatMeeting" => {
                        let thread = s("thread");
                        anyhow::ensure!(thread.starts_with("19:meeting_"), "Not a meeting chat");
                        let m = retry_throttled(|| async { api::chat_meeting(&client, &thread).await }).await?;
                        Ok(serde_json::to_value(m)?)
                    }
                    // Its members with their presence (as chat_members_json
                    // for the main window's chat): the header's roster count.
                    "chatMembers" => {
                        let thread = s("thread");
                        anyhow::ensure!(thread.starts_with("19:") && !thread.ends_with("@thread.tacv2"), "Not a chat");
                        let text = retry_throttled(|| members_with_presence(&thread)).await?;
                        Ok(serde_json::from_str(&text)?)
                    }
                    // The people a channel's @ suggests (TASK-0413): its
                    // roster thread's first members with nothing typed,
                    // else the profile service's search of it.
                    "mentionPeople" => {
                        let (thread, query) = (s("thread"), s("query"));
                        let people = retry_throttled(|| api::channels::mention_people(&client, &thread, &query)).await?;
                        Ok(json!({ "thread": thread, "query": query, "people": people }))
                    }
                    // The team and channels a channel's @ offers (TASK-0416):
                    // from the team's thread (a private or shared channel's
                    // own), whether you may mention them and its channels.
                    "mentionChannels" => {
                        let thread = s("thread");
                        let owner = p.get("owner").and_then(|v| v.as_bool()).unwrap_or(false);
                        let v = retry_throttled(|| api::channels::mention_channels(&client, &thread, owner)).await?;
                        Ok(json!({ "thread": thread, "result": v }))
                    }
                    // The team's bots a channel's @ offers (TASK-0422,
                    // TASK-0426), or a group chat's (`chat`, TASK-0427), in
                    // Teams' order with their states and commands, and their
                    // pictures as local files (the app CDN's octet-stream
                    // icons).
                    "mentionBots" => {
                        let thread = s("thread");
                        let chat = p.get("chat").and_then(|v| v.as_bool()).unwrap_or(false);
                        let preconsented = p.get("preconsented").and_then(|v| v.as_bool()).unwrap_or(true);
                        let bots = if chat {
                            retry_throttled(|| api::store_content::mention_chat_bots(&client, &thread, preconsented)).await?
                        } else {
                            retry_throttled(|| api::store_content::mention_bots(&client, &thread)).await?
                        };
                        let mut out = Vec::new();
                        // Bots whose app the organization's policy blocks,
                        // and Copilot's chat agents while it turns Copilot
                        // off, aren't offered.
                        let policy = teams_cli::policy::current();
                        let copilot_agents = api::store_content::chat_agent_copilot_ids();
                        let is_copilot = |b: &api::store_content::MentionBot| {
                            copilot_agents.iter().any(|c| c.eq_ignore_ascii_case(&b.app_id) || c.eq_ignore_ascii_case(&b.bot_id))
                        };
                        for mut b in bots.into_iter().filter(|b| policy.app_allowed(&b.app_id, false) && (policy.copilot_allowed() || !is_copilot(b))) {
                            // (As the channel's agents: https only.)
                            b.icon = https_icon(&b.icon);
                            if !b.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &b.icon).await
                            {
                                b.icon = format!("file://{}", path.display());
                            }
                            out.push(mention_bot_json(&b));
                        }
                        Ok(json!({ "thread": thread, "bots": out }))
                    }
                    // A recording's 126 x 72 thumbnail (Teams' Graph
                    // `drives/{d}/items/{i}/thumbnails/0/c126x72/content`),
                    // cached; its local path.
                    "recordingThumb" => {
                        let (d, i) = (s("driveId"), s("itemId"));
                        let ok = |x: &str| !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || "!-_".contains(c));
                        anyhow::ensure!(ok(&d) && ok(&i), "Not a drive file");
                        let base = std::env::var_os("XDG_CACHE_HOME")
                            .map(std::path::PathBuf::from)
                            .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache")))
                            .ok_or_else(|| anyhow::anyhow!("No cache directory"))?;
                        let dir = base.join("ost").join("images");
                        let path = dir.join(format!("recthumb-{}.jpg", i.replace('!', "_")));
                        if !path.exists() {
                            let r = client.graph_get(&format!("/drives/{d}/items/{i}/thumbnails/0/c126x72/content")).await?;
                            anyhow::ensure!(r.status().is_success(), "The thumbnail answered {}", r.status());
                            let bytes = r.bytes().await?;
                            std::fs::create_dir_all(&dir)?;
                            std::fs::write(&path, &bytes)?;
                        }
                        Ok(json!({ "path": path.display().to_string() }))
                    }
                    // A recap card's recap: the meeting it belongs to, the
                    // recording's player and its transcript.
                    "recapOpen" => {
                        let mut r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        if r.tenant_id.is_empty() {
                            r.tenant_id = client.tenant_id().unwrap_or_default();
                        }
                        // (A meeting with only a transcript: its recap is the
                        // transcript's file, which the artifacts service names.)
                        if (r.thread_id.is_empty() || r.organizer_id.is_empty() || (r.item_id.is_empty() && r.recap_id.is_empty()))
                            && let Err(e) = api::recaps::resolve(&notes_region(&client), &mut r).await
                        {
                            tracing::warn!("recap's meeting: {}", short_error(&e));
                        }
                        r.recap_id = r.recap_id();
                        // What the card didn't carry (a transcript-only
                        // recap's card has no organizer or times): Teams reads
                        // the organizer, subject and times from the catch-up.
                        if (r.organizer_id.is_empty() || r.start_ms == 0 || r.subject.is_empty()) && !r.recap_id.is_empty() {
                            let oid = client.object_id().unwrap_or_default();
                            if let Ok(v) = api::recaps::catch_up(&oid, &r.tenant_id, &r.recap_id).await {
                                api::recaps::fill_from_catch_up(&mut r, &v);
                            }
                        }
                        let recording = api::recaps::has_recording(&r);
                        tracing::info!(recording, file = !r.item_id.is_empty(), recap_id = !r.recap_id.is_empty(), "recap opened");
                        // A transcript-only recap has no player (Teams shows
                        // no recording card then).
                        let player = if recording { api::recaps::player_url(&client, &r.drive_id, &r.item_id).await } else { Err(anyhow::anyhow!("No recording")) };
                        let transcript = api::recaps::transcript(&client, &r.drive_id, &r.item_id).await.unwrap_or_default();
                        // Teams' Audio recap button (991291 AudioRecapButton):
                        // podcasts on (ECS calling enablePodcastEntry and a
                        // Copilot licence), a recording-and-transcript or
                        // ODSP-transcript recap with its meeting and transcripts.
                        let podcasts_on = api::ecs::setting("calling", "enablePodcastEntry").and_then(|v| v.as_bool()).unwrap_or(false)
                            && !api::ecs::setting("meetingRecap", "forceDisableIntelligentRecap").and_then(|v| v.as_bool()).unwrap_or(false)
                            && api::ecs::license(&client).await.and_then(|l| l["isCopilot"].as_bool()).unwrap_or(false);
                        let audio = podcasts_on
                            && matches!(r.recap_type.as_str(), "RecordingAndTranscript" | "ODSPTranscript" | "Transcript")
                            && (!r.ical_uid.is_empty() || !r.call_id.is_empty())
                            && !transcript.is_empty();
                        // The meeting's notes, when it has them (Teams' Notes
                        // shows them; otherwise its Add notes).
                        let notes = api::meeting_notes::read_notes(&notes_region(&client), &r.organizer_id, &r.tenant_id, &r.ical_uid, &r.thread_id).await.unwrap_or_else(|e| {
                            tracing::info!("recap notes: {}", short_error(&e));
                            String::new()
                        });
                        Ok(json!({
                            "recap": r, "link": api::recaps::recap_link(&r), "recording": recording, "audioRecap": audio, "notesUrl": notes,
                            "player": player.as_ref().map(String::as_str).unwrap_or_default(),
                            "playerError": player.as_ref().err().map(short_error).unwrap_or_default(),
                            "transcript": transcript,
                        }))
                    }
                    // Audio recap (Teams' AudioRecapButton): an audio recap
                    // of the meeting already made for these transcripts, or a
                    // new one made over AugLoop; answers once it's done or
                    // failed.
                    "recapAudio" => {
                        let mut r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        let region = notes_region(&client);
                        let (_, found) = api::recaps::resolve_contents(&region, &mut r).await?;
                        let c = found.ok_or_else(|| anyhow::anyhow!("The meeting's artifacts weren't found"))?;
                        let event_id = api::calendar::event_id_by_ical_uid(&client, &r.ical_uid).await.unwrap_or_default();
                        let m = api::podcast::Meeting {
                            event_id, subject: r.subject.clone(), organizer_name: c.organizer_name.clone(), organizer_id: r.organizer_id.clone(),
                            thread_id: r.thread_id.clone(), ical_uid: r.ical_uid.clone(), start_ms: r.start_ms, end_ms: r.end_ms, transcripts: c.transcripts.clone(),
                        };
                        anyhow::ensure!(!m.transcripts.is_empty(), "No transcripts");
                        if let Some(existing) = api::recaps::podcast_consume(&region, &api::podcast::consume_query(&m, "en-US", "formal")).await? {
                            tracing::info!("audio recap: existing");
                            return Ok(json!({ "status": "COMPLETED", "message": "", "podcast": existing, "existing": true }));
                        }
                        let g = api::podcast::generate(&m, &app_locale()).await?;
                        tracing::info!(status = %g.status, message = %g.message, "audio recap generated");
                        Ok(json!({ "status": g.status, "message": g.message, "noInsight": api::podcast::no_insight(&g.message), "podcast": g.podcast }))
                    }
                    // The event page's Highlights (api::event_highlights): the
                    // meeting's recordings and highlights file; with
                    // "create", the highlights file made when it has none
                    // (Teams' createHighlights on opening the tab).
                    "highlights" => {
                        let region = notes_region(&client);
                        let (oid, tid) = (client.object_id().unwrap_or_default(), client.tenant_id().unwrap_or_default());
                        let thread = s("threadId");
                        let start_ms = teams_cli::clock::parse_instant(&s("start")).map(teams_cli::clock::millis).unwrap_or_else(teams_cli::clock::now_ms);
                        // The recordings from the day's contents; the
                        // highlights file from the meeting's own (V3) list.
                        let read = || async {
                            let mut v = api::event_highlights::artifacts(&region, start_ms).await?;
                            // The meeting's iCalUid and organizer as the day's
                            // contents name them (the V3 list wants both).
                            let info = v["value"].as_array().into_iter().flatten().find(|m| m.pointer("/threadInfo/threadId").and_then(|t| t.as_str()) == Some(thread.as_str())).map(|m| m["threadInfo"].clone()).unwrap_or_default();
                            let ical = info["iCalUid"].as_str().unwrap_or_default().to_string();
                            let org = info.pointer("/organizer/id").or_else(|| info.pointer("/organizerId")).and_then(|o| o.as_str()).unwrap_or(&oid).split('@').next().unwrap_or_default().to_string();
                            match api::event_highlights::artifacts_v3(&region, &thread, &ical, &org, &tid).await {
                                Ok(v3) => {
                                    if let (Some(list), Some(extra)) = (v.get_mut("value").and_then(|l| l.as_array_mut()), v3["value"].as_array()) {
                                        // Only its Highlights: the recordings are already there.
                                        for e in extra {
                                            let hl: Vec<serde_json::Value> = e["resources"].as_array().into_iter().flatten().filter(|r| r["type"].as_str().is_some_and(|t| t.eq_ignore_ascii_case("highlights"))).cloned().collect();
                                            list.push(json!({ "threadInfo": e["threadInfo"].clone(), "resources": hl }));
                                        }
                                    }
                                }
                                Err(e) => tracing::info!("event highlights: meeting contents: {}", short_error(&e)),
                            }
                            anyhow::Ok(v)
                        };
                        let mut v = read().await?;
                        let (mut recs, mut lf, mut transcripts) = api::event_highlights::artifacts_with_transcripts(&v, &thread);
                        let mut created = 0u16;
                        if lf.is_none() && p.get("create").and_then(|c| c.as_bool()).unwrap_or(false) {
                            created = api::event_highlights::create(&region, &thread, &format!("{oid}@{tid}"), &s("title")).await?;
                            tracing::info!(created, "event highlights: file made");
                            v = read().await?;
                            (recs, lf, transcripts) = api::event_highlights::artifacts_with_transcripts(&v, &thread);
                        }
                        tracing::info!(recordings = recs.len(), highlights = lf.is_some(), loop_location = %lf.as_ref().map(|l| l.location.split('?').next().unwrap_or_default().to_string()).unwrap_or_default(), "event highlights: artifacts");
                        // The picked recording's player (Teams' OnePlayer
                        // preview of the file), else the latest one's.
                        let want = s("recordingItem");
                        // A video picked from OneDrive (not one of the
                        // meeting's recordings) plays as itself.
                        let picked_file = (!want.is_empty() && !s("recordingDrive").is_empty() && !recs.iter().any(|r| r.item_id == want))
                            .then(|| api::event_highlights::Recording { drive_id: s("recordingDrive"), item_id: want.clone(), ..Default::default() });
                        let pick = picked_file.as_ref().or_else(|| recs.iter().find(|r| !want.is_empty() && r.item_id == want)).or(recs.first());
                        let player = match pick {
                            Some(r) => api::recaps::player_url(&client, &r.drive_id, &r.item_id).await.unwrap_or_else(|e| {
                                tracing::info!("event highlights player: {}", short_error(&e));
                                String::new()
                            }),
                            None => String::new(),
                        };
                        // The highlights page's link as Loop opens it: the
                        // file's organization edit link with its nav.
                        let loop_url = match &lf {
                            // A highlights file is kept in Teams' own storage
                            // and named by its sharing link (`/:fl:/g/
                            // contentstorage/…`): Loop opens that as it is.
                            Some(l) if l.location.contains("/:fl:/") => l.location.clone(),
                            Some(l) if !l.drive_id.is_empty() => {
                                let edit = api::meeting_notes::edit_link(&client, &l.drive_id, &l.item_id).await.unwrap_or_default();
                                if edit.is_empty() { l.location.clone() } else { api::meeting_notes::shared_link(&edit, &l.location) }
                            }
                            _ => String::new(),
                        };
                        // The session's published (or draft) recording, as
                        // Teams' HighlightsOrganizerSessionsQuery reads it.
                        let (session, active) = match s("eventId") {
                            id if id.is_empty() => (String::new(), None),
                            id => match api::events::sessions(&client, &id).await {
                                Ok(v) => api::event_highlights::active_recording(&v),
                                Err(e) => {
                                    tracing::info!("event highlights: sessions: {}", short_error(&e));
                                    (String::new(), None)
                                }
                            },
                        };
                        tracing::info!(session = !session.is_empty(), active = %active.as_ref().and_then(|a| a.pointer("/publishProgress/status")).and_then(|x| x.as_str()).unwrap_or("none"), "event highlights: session recording");
                        Ok(json!({ "recordings": recs, "loop": lf, "created": created, "player": player, "loopUrl": loop_url, "transcripts": transcripts,
                                   "sessionId": session, "active": active }))
                    }
                    // Highlights' draft and Publish (Teams' saveDraft and
                    // addVirtualEventSessionRecording): the picked file
                    // `{id, driveId, name, objectUrl}` sent to the event's
                    // session, a draft or published (with the Loop page's
                    // serialized content when the highlights go with it).
                    // "highlightsReset" is Remove highlights / Cancel publish
                    // (Teams' resetVirtualEventSessionRecordingToDraft: the
                    // recording deleted and added again as a draft).
                    "highlightsSaveDraft" | "highlightsPublish" | "highlightsReset" => {
                        let mut f = p.get("file").cloned().unwrap_or_default();
                        if (f["id"].as_str().unwrap_or_default().is_empty() || f["driveId"].as_str().unwrap_or_default().is_empty())
                            && let Some(url) = f["objectUrl"].as_str().filter(|u| !u.is_empty()).map(str::to_string)
                        {
                            let (drive, item) = api::event_highlights::resolve_file(&client, &url).await?;
                            f["driveId"] = json!(drive);
                            f["id"] = json!(item);
                        }
                        let g = |k: &str| f[k].as_str().unwrap_or_default().to_string();
                        let (event, session) = (s("eventId"), s("sessionId"));
                        anyhow::ensure!(!session.is_empty(), "The event has no session");
                        let duration = api::event_highlights::video_duration(&g("objectUrl"), &g("driveId"), &g("id")).await.unwrap_or_else(|e| {
                            tracing::warn!("event highlights: video length: {}", short_error(&e));
                            None
                        });
                        if kind == "highlightsReset" {
                            api::events::delete_session_recording(&client, &event, &session, &s("recordingId")).await?;
                        }
                        let content = p.get("content").and_then(|c| c.as_str()).filter(|_| kind == "highlightsPublish");
                        let body = api::event_highlights::recording_body(&g("name"), &g("objectUrl"), duration, &g("driveId"), &g("id"), content, kind != "highlightsPublish");
                        tracing::warn!(kind = %kind, name = %g("name"), url = %g("objectUrl").split('?').next().unwrap_or_default(), drive = !g("driveId").is_empty(), item = !g("id").is_empty(), duration = ?duration, "event highlights: sending recording");
                        let v = api::events::add_session_recording(&client, &event, &session, &body).await?;
                        tracing::info!(kind = %kind, content = content.map(str::len).unwrap_or(0), status = %v.pointer("/publishProgress/status").and_then(|x| x.as_str()).unwrap_or_default(), "event highlights: recording sent");
                        Ok(json!({ "recording": v, "file": f }))
                    }
                    "highlightsExtend" => {
                        let v = api::events::extend_session_recording(&client, &s("eventId"), &s("sessionId"), &s("recordingId"), api::event_highlights::EXTENSION_DAYS).await?;
                        Ok(json!({ "recording": v }))
                    }
                    // Highlights' Download: the recording's video, or its
                    // transcript as a Word document, into Downloads.
                    "highlightsDownload" => {
                        let dir = download_dir().ok_or_else(|| anyhow::anyhow!("No Downloads folder"))?;
                        let docx = p.get("docx").and_then(|d| d.as_bool()).unwrap_or(false);
                        let path = api::event_highlights::download(&s("location"), docx, &s("name"), &dir).await?;
                        tracing::info!(path = %path.display(), "event highlights: downloaded");
                        Ok(json!({ "path": path.display().to_string() }))
                    }
                    "highlightsGenerate" => {
                        let r = p.get("recording").cloned().unwrap_or_default();
                        let l = p.get("loop").cloned().unwrap_or_default();
                        let g = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
                        let site = api::event_highlights::site_url(&g(&l, "location"));
                        let sig = api::event_highlights::signal(&s("eventId"), &s("threadId"), &s("language"), (&g(&r, "drive_id"), &g(&r, "item_id")), (&g(&l, "drive_id"), &g(&l, "item_id"), &site));
                        let out = api::event_highlights::generate(sig, &app_locale()).await?;
                        tracing::info!(succeeded = out.succeeded, error = %out.error_code, steps = ?out.steps, "event highlights: generated");
                        Ok(serde_json::to_value(out)?)
                    }
                    // Generate audio recap's Generate (Teams' RecapHome
                    // generateAndPopoutPodcast): the picked meetings (rows of
                    // recapMeetings), the style and language, made over
                    // AugLoop; answers once it's done or failed.
                    "podcastGenerate" => {
                        let rows = p.get("meetings").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                        let ms = |r: &serde_json::Value, k: &str| r[k].as_str().and_then(teams_cli::clock::parse_instant).map(teams_cli::clock::millis).unwrap_or_default();
                        let mut meetings = Vec::new();
                        for r in &rows {
                            let ical = r["iCalUid"].as_str().unwrap_or_default().to_string();
                            let event_id = if ical.is_empty() { String::new() } else { api::calendar::event_id_by_ical_uid(&client, &ical).await.unwrap_or_default() };
                            meetings.push(api::podcast::Meeting {
                                event_id, subject: r["subject"].as_str().unwrap_or_default().into(), organizer_name: r["organizer"].as_str().unwrap_or_default().into(),
                                organizer_id: r["organizerId"].as_str().unwrap_or_default().into(), thread_id: r["threadId"].as_str().unwrap_or_default().into(), ical_uid: ical,
                                start_ms: ms(r, "start"), end_ms: ms(r, "end"),
                                transcripts: serde_json::from_value(r["transcripts"].clone()).unwrap_or_default(),
                            });
                        }
                        anyhow::ensure!(meetings.iter().all(|m| !m.transcripts.is_empty()), "No transcripts");
                        tracing::info!(meetings = meetings.len(), style = %s("style"), "audio recap: generate");
                        let language = Some(s("language")).filter(|l| !l.is_empty()).unwrap_or_else(|| "en-US".into());
                        // Each update while it's made goes to the view (its
                        // chapters, with their audio, come one by one).
                        let (progress_qt, progress_id) = (qt.clone(), format!("{id}:progress"));
                        let progress = move |g: &api::podcast::Generation| {
                            let answer = json!({ "status": g.status, "podcast": g.podcast, "hasChapters": api::podcast::has_chapters(&g.podcast) }).to_string();
                            let id = progress_id.clone();
                            let _ = progress_qt.queue(move |mut this| this.as_mut().events_reply(QString::from(id.as_str()), QString::from(answer.as_str())));
                        };
                        let g = api::podcast::generate_multi(&meetings, &s("style"), &language, &app_locale(), &progress).await?;
                        tracing::info!(status = %g.status, message = %g.message, "audio recap generated");
                        Ok(json!({ "status": g.status, "message": g.message, "noInsight": api::podcast::no_insight(&g.message), "podcast": g.podcast }))
                    }
                    // The harness's clean-up (--podcast-cleanup): your audio
                    // recaps made from "OST TEST …" meetings deleted as Teams'
                    // deletePodcasts does.
                    // ··· ▸ Delete (Teams' deletePodcasts of the one recap).
                    "podcastDelete" => {
                        let ids: Vec<String> = p.get("ids").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect();
                        anyhow::ensure!(!ids.is_empty(), "No audio recap");
                        let deleted = api::podcast::delete(&ids, &app_locale()).await?;
                        anyhow::ensure!(deleted.len() == ids.len(), "Couldn't delete the audio recap");
                        Ok(json!({ "deleted": deleted.len() }))
                    }
                    "podcastCleanup" => {
                        let list = api::recaps::podcasts(&notes_region(&client)).await?;
                        let ids: Vec<String> = list["items"].as_array().into_iter().flatten()
                            // (A meeting can be named "Recording of OST TEST … is now available".)
                            .filter(|p| p.pointer("/params/eventsWithTranscripts/0/event/subject").and_then(|s| s.as_str()).is_some_and(|s| s.starts_with("OST TEST") || s.starts_with("Recording of OST TEST")))
                            .filter_map(|p| p["id"].as_str().map(str::to_string))
                            .collect();
                        let deleted = if ids.is_empty() { Vec::new() } else { api::podcast::delete(&ids, &app_locale()).await? };
                        Ok(json!({ "found": ids.len(), "deleted": deleted.len() }))
                    }
                    // An audio recap's audio (its fullAudioFile, an ODSP
                    // `…/drives/{d}/items/{i}/…/content` address) as a
                    // short-lived download address the player can stream.
                    // An audio recap chapter's audio (an HLS stream of the
                    // recap's file, growing while the chapter is made), served
                    // to the player through a loopback proxy that adds the
                    // site's token as Teams' HLS loader does.
                    "recapChapterAudio" => {
                        let proxy = teams_cli::calling::live_stream::StreamProxy::site(&s("url")).await?;
                        let url = proxy.url.clone();
                        if let Ok(mut p) = RECAP_AUDIO_PROXY.lock() {
                            *p = Some(proxy);
                        }
                        Ok(json!({ "url": url }))
                    }
                    "driveStreamUrl" => {
                        let u = s("url");
                        let part = |k: &str| u.split(k).nth(1).and_then(|r| r.split('/').next()).unwrap_or_default().to_string();
                        let (d, i) = (part("/drives/"), part("/items/"));
                        let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "!-_".contains(c));
                        anyhow::ensure!(ok(&d) && ok(&i), "Not a drive file");
                        // (Graph leaves the download address out under $select.)
                        let r = client.graph_get(&format!("/drives/{d}/items/{i}")).await?;
                        let status = r.status();
                        let v: serde_json::Value = r.json().await.unwrap_or_default();
                        let url = v.get("@microsoft.graph.downloadUrl").and_then(|x| x.as_str()).unwrap_or_default();
                        anyhow::ensure!(!url.is_empty(), "The audio answered {status}");
                        Ok(json!({ "url": url }))
                    }
                    // The recap window's extras: the recording's file facts
                    // (Open in Clipchamp's address, Manage's download and
                    // expiration) and whether Copilot is offered.
                    "recapExtras" => {
                        let r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        let info = api::recaps::file_info(&client, &r.drive_id, &r.item_id).await?;
                        let web = info["webUrl"].as_str().unwrap_or_default();
                        let days = api::recaps::remaining_days(info["expiration"].as_str().unwrap_or_default(), jiff::Timestamp::now());
                        let copilot = api::ecs::license(&client).await.and_then(|l| l["isCopilot"].as_bool()).unwrap_or(false);
                        Ok(json!({
                            "file": info, "clipchamp": if web.is_empty() { String::new() } else { api::recaps::clipchamp_url(web) },
                            "remainingDays": days, "copilot": copilot,
                        }))
                    }
                    // Manage ▸ Expires in ▸ Extend by 60 days (from the
                    // current expiration) / Remove expiration.
                    "recapExpiry" => {
                        let site = s("site");
                        let path = s("path");
                        let date = if p.get("remove").and_then(|v| v.as_bool()).unwrap_or(false) {
                            None
                        } else {
                            let from = teams_cli::clock::parse_instant(&s("expiration")).unwrap_or_else(jiff::Timestamp::now);
                            Some(teams_cli::clock::iso_ms(from + teams_cli::clock::days(60)))
                        };
                        api::recaps::set_expiration(&site, &path, date.as_deref()).await?;
                        Ok(json!({ "expiration": date }))
                    }
                    // Mentions: the catch-up service's mentions of you.
                    "recapMentions" => {
                        let r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        let oid = client.object_id().unwrap_or_default();
                        let tid = client.tenant_id().unwrap_or_default();
                        // Teams' EntityId: the recap id.
                        api::recaps::mentions(&oid, &tid, &r.recap_id()).await
                    }
                    // AI summary: the catch-up service's meeting notes and
                    // follow-up tasks.
                    "recapAINotes" => {
                        let r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        let oid = client.object_id().unwrap_or_default();
                        let tid = client.tenant_id().unwrap_or_default();
                        api::recaps::ai_notes(&oid, &tid, &r.recap_id()).await
                    }
                    // Custom summary: your templates ({id, name}), and a
                    // summary in a template's format: a built-in's key, one
                    // of yours (`templateId`: its text, fetched as Teams
                    // does, in Teams' recap prompt), or Create template's
                    // Preview (`text`, put in the same prompt).
                    // ECS meetingRecap: Teams hides Project update
                    // (hideCustomSummaryProjectUpdate) and offers Create
                    // template (enableCreateTemplateInRecap).
                    "recapTemplates" => {
                        let flag = |k: &str| api::ecs::setting("meetingRecap", k).and_then(|v| v.as_bool());
                        Ok(json!({ "templates": api::recaps::summary_templates(&client).await?,
                                   "hideProjectUpdate": flag("hideCustomSummaryProjectUpdate").unwrap_or(false),
                                   "createTemplate": flag("enableCreateTemplateInRecap").unwrap_or(true) }))
                    }
                    "recapSummary" => {
                        let mut r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        if r.tenant_id.is_empty() {
                            r.tenant_id = client.tenant_id().unwrap_or_default();
                        }
                        let oid = client.object_id().unwrap_or_default();
                        let recap_id = r.recap_id();
                        // The meeting summary's language (Teams reads it from
                        // the recap's catch-up), for the prompts and the locale.
                        let language = match api::recaps::catch_up(&oid, &r.tenant_id, &recap_id).await {
                            Ok(v) => api::recaps::summary_language(&v),
                            Err(_) => String::new(),
                        };
                        let message = if !s("templateId").is_empty() {
                            let t = api::recaps::template_content(&client, &s("templateId")).await?;
                            anyhow::ensure!(!t.is_empty(), "The template is empty");
                            api::recaps::saved_template_prompt(&t)
                        } else if p.get("text").and_then(|v| v.as_str()).is_some() {
                            api::recaps::saved_template_prompt(&s("text"))
                        } else {
                            api::recaps::catalyst_message(&s("key"), &language)
                        };
                        // ECS meetingRecap enableCustomSummaryCurrentCallGrounding:
                        // no iCalUid (grounded on the call); else it in capitals.
                        let current_call = api::ecs::setting("meetingRecap", "enableCustomSummaryCurrentCallGrounding").and_then(|v| v.as_bool()).unwrap_or(false);
                        let ical = if current_call { String::new() } else { r.ical_uid.to_uppercase() };
                        // Teams' vroomId: the recap id.
                        let text = api::recaps::custom_summary(&r, &recap_id, &ical, &message, &language, &oid, &r.tenant_id).await?;
                        Ok(json!({ "text": text }))
                    }
                    // Your templates' Edit, Share, Save and Apply, Rename and
                    // Delete (Teams' OneDrive template calls).
                    "recapTemplateContent" => Ok(json!({ "content": api::recaps::template_content(&client, &s("id")).await? })),
                    "recapTemplateCreate" => Ok(json!({ "id": api::recaps::create_template(&client, &s("name"), &s("template")).await? })),
                    "recapTemplateUpdate" => {
                        let name = p.get("name").and_then(|v| v.as_str());
                        let template = p.get("template").and_then(|v| v.as_str());
                        api::recaps::update_template(&client, &s("id"), name, template).await?;
                        Ok(json!({ "updated": true }))
                    }
                    "recapTemplateDelete" => api::recaps::delete_template(&client, &s("id")).await.map(|_| json!({ "deleted": true })),
                    // Notes ▸ Add notes: Teams' meeting-notes service makes
                    // (or gives) the meeting's Loop notes.
                    "recapNotes" => {
                        let r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        let tid = if r.tenant_id.is_empty() { client.tenant_id().unwrap_or_default() } else { r.tenant_id.clone() };
                        let mut m = api::meeting_notes::Meeting {
                            thread_id: r.thread_id.clone(),
                            organizer: if r.organizer_id.is_empty() { String::new() } else { format!("{}@{tid}", r.organizer_id) },
                            meeting_title: r.subject.clone(),
                            meeting_url: String::new(),
                            i_cal_uid: r.ical_uid.clone(),
                        };
                        api::meeting_notes::fill_from_chat(&client, &mut m).await;
                        let url = api::meeting_notes::get_or_create(&m).await?;
                        Ok(json!({ "url": url }))
                    }
                    // Copilot asked from search ("Ask Copilot about …"): the
                    // Microsoft 365 Copilot app in the results' right pane,
                    // with the query as its prompt (TASK-0165).
                    // People ▸ Add contact: Teams' picker (the directory's
                    // people, and the number the text reads as).
                    "contactsSearch" => {
                        let q = s("q");
                        let people = api::contacts::search_people(&client, &q).await?;
                        Ok(json!({ "q": q, "people": people, "number": api::contacts::typed_number(&q) }))
                    }
                    // A call's People picker: the Teams user the typed
                    // number belongs to, shown in the number's place as
                    // Teams' pstnLookupHelper does (TASK-0568); none when
                    // it's no one's.
                    "pickerNumberPerson" => {
                        let (q, mri) = (s("q"), s("mri"));
                        let person = match mri.strip_prefix("4:").filter(|n| is_e164(n)) {
                            Some(number) => api::directory::phone_person(&client, number).await?,
                            None => None,
                        };
                        Ok(json!({ "q": q, "mri": mri, "person": person }))
                    }
                    // OneDrive ▸ For you ▸ Summarize: the file as OneDrive's
                    // Copilot pane takes it (updateDataSources), and where
                    // its chat page is (your OneDrive's site).
                    "odspChatSource" => {
                        // OneDrive's Copilot pane: not while the
                        // organization's policy turns Copilot off.
                        anyhow::ensure!(
                            teams_cli::policy::current().copilot_allowed(),
                            tr("Copilot is turned off by your organization.")
                        );
                        let site = api::app_host::sharepoint_host(&client).await;
                        let my_site = site.strip_suffix(".sharepoint.com").map(|t| format!("{t}-my.sharepoint.com")).unwrap_or_default();
                        // (No item: the folder header's Copilot ▸ Ask a
                        // question, a chat about your files with none picked.)
                        let source = if s("item_id").is_empty() {
                            serde_json::Value::Null
                        } else {
                            api::drive::copilot_source(&client, &s("drive_id"), &s("item_id")).await?
                        };
                        let web_url = api::drive::personal_web_url(&client).await.unwrap_or_default();
                        // Teams' OneDrive's configure options for the page
                        // (its chat settings and Fluent theme, captured on
                        // winpc 2026-11-26), and what the pane needs to host
                        // OneDrive's knowledge agent (TASK-0379) when the
                        // chat page's context turns it on (the pane then
                        // sets chatConfig.isKnowledgeAgent, as Teams' host).
                        let configure: serde_json::Value = serde_json::from_str(include_str!("odsp_chat_configure.json")).unwrap_or_default();
                        let ka = odsp_ka_setup(&client).await;
                        Ok(json!({ "my_site": my_site, "source": source, "web_url": web_url, "configure": configure, "ka": ka }))
                    }
                    // OneDrive's knowledge agent (TASK-0379): its state and
                    // the tools to register; and Copilot's execute_plan, run in the
                    // sandbox (progress goes out as `{id}#progress`).
                    "odspKaSetup" => Ok(odsp_ka_setup(&client).await),
                    "odspKaRun" => odsp_ka_run(&client, &id, &s("args"), &s("conversationId"), qt.clone()).await,
                    "searchCopilot" => {
                        let oid = client.object_id().unwrap_or_default();
                        let tid = client.tenant_id().unwrap_or_default();
                        let site = api::app_host::sharepoint_host(&client).await;
                        let m = api::meeting_copilot::Meeting {
                            user_oid: oid,
                            tenant_id: tid,
                            my_site: site.strip_suffix(".sharepoint.com").map(|t| format!("{t}-my.sharepoint.com")).unwrap_or_default(),
                            culture: "en-us".into(),
                            theme: s("theme"),
                            app_session: uuid::Uuid::new_v4().to_string(),
                            host_session: uuid::Uuid::new_v4().to_string(),
                            ..Default::default()
                        };
                        let cmmid = api::ecs::setting("Copilot", "copilotEntryPointsCMMIds")
                            .and_then(|v| v.get("searchAutosuggestAskCopilot").and_then(|x| x.as_str()).map(str::to_string))
                            .unwrap_or_else(|| "cmmi7lmhneb".into());
                        Ok(api::meeting_copilot::launch_search(&m, &s("session"), &s("query"), &cmmid))
                    }
                    // Open Copilot in a chat's or a channel thread's header
                    // (TASK-0260): the Microsoft 365 Copilot app beside the
                    // conversation, told the chat, the thread or (a meeting
                    // chat) the meeting.
                    "chatCopilot" => {
                        let oid = client.object_id().unwrap_or_default();
                        let tid = client.tenant_id().unwrap_or_default();
                        let site = api::app_host::sharepoint_host(&client).await;
                        let mut m = api::meeting_copilot::Meeting {
                            user_oid: oid.clone(),
                            tenant_id: tid.clone(),
                            my_site: site.strip_suffix(".sharepoint.com").map(|t| format!("{t}-my.sharepoint.com")).unwrap_or_default(),
                            culture: "en-us".into(),
                            theme: s("theme"),
                            app_session: uuid::Uuid::new_v4().to_string(),
                            host_session: uuid::Uuid::new_v4().to_string(),
                            ..Default::default()
                        };
                        let cmm = |key: &str, dflt: &str| {
                            ["copilot", "Copilot"]
                                .iter()
                                .find_map(|ns| api::ecs::setting(ns, "copilotEntryPointsCMMIds"))
                                .and_then(|v| v.get(key).and_then(|x| x.as_str()).map(str::to_string))
                                .unwrap_or_else(|| dflt.to_string())
                        };
                        let variants = |key: &str| -> Vec<String> {
                            api::ecs::setting("copilot", key)
                                .and_then(|v| v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()))
                                .unwrap_or_default()
                        };
                        match s("kind").as_str() {
                            "channel" => {
                                let mut t: api::meeting_copilot::ChannelThread =
                                    serde_json::from_value(p.get("thread").cloned().unwrap_or_default()).unwrap_or_default();
                                if t.tenant_id.is_empty() {
                                    t.tenant_id = tid;
                                }
                                Ok(api::meeting_copilot::launch_channel(
                                    &m,
                                    &t,
                                    &cmm("channelL2", api::meeting_copilot::CHANNEL_L2_CMMID),
                                    &variants("sydneyChannelVariants"),
                                ))
                            }
                            "meeting" => {
                                let mut r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                                let transcript = p.get("transcript").and_then(|v| v.as_bool()).unwrap_or(false);
                                let live = p.get("live").and_then(|v| v.as_bool()).unwrap_or(false);
                                // (A meeting with only a transcript: its recap,
                                // Copilot's vroomId, is the transcript's file,
                                // which the artifacts service names.)
                                if r.start_ms > 0
                                    && r.item_id.is_empty()
                                    && r.recap_id.is_empty()
                                    && let Err(e) = api::recaps::resolve(&notes_region(&client), &mut r).await
                                {
                                    tracing::info!("meeting chat Copilot's recap: {}", short_error(&e));
                                }
                                m.thread_id = if r.thread_id.is_empty() { s("chat") } else { r.thread_id.clone() };
                                // (Teams falls back on the thread for a meeting
                                // it has no call of.)
                                m.call_id = if r.call_id.is_empty() { m.thread_id.clone() } else { r.call_id.clone() };
                                m.organizer_id = if r.organizer_id.is_empty() { oid } else { r.organizer_id.clone() };
                                m.organizer_tenant = if r.tenant_id.is_empty() { tid } else { r.tenant_id.clone() };
                                m.ical_uid = r.ical_uid.clone();
                                m.subject = r.subject.clone();
                                let vroom = r.recap_id();
                                let cmmid = if transcript {
                                    cmm("meetingChatPanel", api::meeting_copilot::MEETING_CHAT_PANEL_CMMID)
                                } else {
                                    cmm("chatMeetingChatNoTranscript", api::meeting_copilot::MEETING_CHAT_NO_TRANSCRIPT_CMMID)
                                };
                                Ok(api::meeting_copilot::launch_meeting_chat(&m, &vroom, live, transcript, &cmmid, &[]))
                            }
                            _ => {
                                let unread = p.get("unread").and_then(|v| v.as_i64());
                                Ok(api::meeting_copilot::launch_chat(
                                    &m,
                                    &s("chat"),
                                    unread,
                                    &cmm("chatChatPanel", api::meeting_copilot::CHAT_PANEL_CMMID),
                                    &variants("sydneyChatVariants"),
                                ))
                            }
                        }
                    }
                    // Copilot in the recap: the Microsoft 365 Copilot app as
                    // a side pane (Teams' bizChat variant from a recap card:
                    // entryPoint "Recap", session "Recap").
                    "recapCopilot" => {
                        let r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        let oid = client.object_id().unwrap_or_default();
                        let tid = client.tenant_id().unwrap_or_default();
                        let site = api::app_host::sharepoint_host(&client).await;
                        let m = api::meeting_copilot::Meeting {
                            call_id: r.call_id.clone(),
                            thread_id: r.thread_id.clone(),
                            organizer_id: r.organizer_id.clone(),
                            organizer_tenant: if r.tenant_id.is_empty() { tid.clone() } else { r.tenant_id.clone() },
                            ical_uid: r.ical_uid.clone(),
                            message_id: "0".into(),
                            subject: r.subject.clone(),
                            transcript_running: false,
                            user_oid: oid,
                            tenant_id: tid,
                            my_site: site.strip_suffix(".sharepoint.com").map(|t| format!("{t}-my.sharepoint.com")).unwrap_or_default(),
                            culture: "en-us".into(),
                            theme: s("theme"),
                            app_session: uuid::Uuid::new_v4().to_string(),
                            host_session: uuid::Uuid::new_v4().to_string(),
                        };
                        let cmmid = api::ecs::setting("Copilot", "copilotEntryPointsCMMIds")
                            .and_then(|v| v.get("meetingRecap").and_then(|x| x.as_str()).map(str::to_string))
                            .unwrap_or_default();
                        Ok(api::meeting_copilot::launch_recap(&m, &r.item_id, &cmmid))
                    }
                    // A Loop page's See who has access (people, groups and the
                    // widest link of the component's file).
                    "loopAccess" => api::loop_page::access(&client, &s("url")).await,
                    // Shared locations (Teams' Loop control): where the
                    // component was shared, and Add to Loop workspace's page.
                    "loopPlaces" => {
                        let mut v = api::loop_page::shared_locations(&client, &s("url")).await.unwrap_or_else(|e| {
                            tracing::info!("loop shared locations: {}", short_error(&e));
                            json!({ "places": [] })
                        });
                        v["workspace"] = json!(api::loop_page::add_to_workspace_url(&s("url")));
                        Ok(v)
                    }
                    // Share > Copy link: Teams' recap link.
                    "recapLink" => {
                        let mut r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        if r.tenant_id.is_empty() {
                            r.tenant_id = client.tenant_id().unwrap_or_default();
                        }
                        if (r.thread_id.is_empty() || r.organizer_id.is_empty())
                            && let Err(e) = api::recaps::resolve(&notes_region(&client), &mut r).await
                        {
                            tracing::warn!("recap's meeting: {}", short_error(&e));
                        }
                        Ok(json!({ "link": api::recaps::recap_link(&r), "recap": r }))
                    }
                    // Share recap access's Give access, and (Notify them in
                    // chat) the message in each one's 1:1 chat.
                    "recapShare" => {
                        let mut r: api::recaps::RecapRef = serde_json::from_value(p.get("recap").cloned().unwrap_or_default()).unwrap_or_default();
                        if r.tenant_id.is_empty() {
                            r.tenant_id = client.tenant_id().unwrap_or_default();
                        }
                        if r.thread_id.is_empty() || r.organizer_id.is_empty() {
                            api::recaps::resolve(&notes_region(&client), &mut r).await?;
                        }
                        let oids: Vec<String> = p.get("people").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect();
                        let given = api::recaps::share_access(&notes_region(&client), &r, &oids).await?;
                        if p.get("notify").and_then(|v| v.as_bool()).unwrap_or(false) {
                            let me = client.object_id().unwrap_or_default();
                            let (content, links) = api::recaps::share_message(&r, &s("day"), &s("when"));
                            for oid in &given {
                                let mut pair = [me.clone(), oid.clone()];
                                pair.sort();
                                let chat = format!("19:{}_{}@unq.gbl.spaces", pair[0], pair[1]);
                                let url = format!("{}/v1/users/ME/conversations/{}/messages", client.chat_service_url(), chat);
                                let body = json!({
                                    "type": "Message", "conversationid": chat, "content": content,
                                    "messagetype": "RichText/Html", "contenttype": "Text",
                                    "imdisplayname": client.display_name().unwrap_or_default(),
                                    "clientmessageid": api::outbox::new_client_message_id(),
                                    "properties": { "importance": "", "subject": "", "title": "", "cards": "[]", "links": links, "mentions": "[]", "files": "[]", "formatVariant": "TEAMS" },
                                });
                                if let Err(e) = client.chat_post(&url, &body).await {
                                    tracing::warn!("recap share message: {}", short_error(&e));
                                }
                            }
                        }
                        Ok(json!({ "given": given }))
                    }
                    // A personal account's Your profile ▸ Change profile
                    // picture ▸ Save (Teams free's "Profile picture"
                    // dialog): the chosen PNG or JPEG, or Remove's DELETE.
                    "tflSetPicture" => {
                        // (A file URL, its escapes decoded: "My%20Pictures".)
                        let path = crate::link_gate::file_url_to_path(&s("path"));
                        let bytes = std::fs::read(&path).context("The image")?;
                        if let Err(e) = api::personal_settings::picture_check(&bytes) {
                            let code = if bytes.len() > api::personal_settings::PICTURE_MAX_BYTES { "tooBig" } else { "format" };
                            return Ok(json!({ "error": e.to_string(), "code": code }));
                        }
                        api::personal_settings::set_picture(&client, &bytes).await?;
                        Ok(json!({ "ok": true, "me": client.self_mri().unwrap_or_default(), "oid": client.object_id().unwrap_or_default() }))
                    }
                    "tflRemovePicture" => {
                        api::personal_settings::remove_picture(&client).await?;
                        Ok(json!({ "ok": true, "me": client.self_mri().unwrap_or_default(), "oid": client.object_id().unwrap_or_default() }))
                    }
                    // A picture's size and type before it's shown (Teams
                    // says so as soon as it's chosen).
                    "tflCheckPicture" => {
                        // (A file URL, its escapes decoded: "My%20Pictures".)
                        let path = crate::link_gate::file_url_to_path(&s("path"));
                        let bytes = std::fs::read(&path).context("The image")?;
                        Ok(match api::personal_settings::picture_check(&bytes) {
                            Ok(()) => json!({ "ok": true }),
                            Err(_) if bytes.len() > api::personal_settings::PICTURE_MAX_BYTES => json!({ "code": "tooBig" }),
                            Err(_) => json!({ "code": "format" }),
                        })
                    }
                    // The card's More options ▸ Report a concern ▸ Send
                    // (someone on Teams free).
                    "tflReportUser" => {
                        api::tfl_people::report_user(&client, &s("mri"), &s("category"), &s("notes")).await?;
                        Ok(json!({ "ok": true }))
                    }
                    // Synced contacts ▸ From your mobile device: the
                    // contact-sync link and its QR code (Teams'
                    // qrcode.react: error correction Q, 4 modules of quiet
                    // zone; the dialog draws it 213 px in #5B5FC7 with
                    // Teams' logo over the middle).
                    "tflContactSyncQr" => {
                        let v = api::personal_settings::contact_sync_link(&client).await?;
                        let link = v["link"].as_str().unwrap_or_default().to_string();
                        let qr = format!("{link}&laEntry=qrcodeauth");
                        Ok(json!({ "link": format!("{link}&laEntry=copyLink"), "rows": crate::room_host::qr_rows_at(&qr, qrcode::EcLevel::Q) }))
                    }
                    _ => anyhow::bail!("unknown"),
                }
            }
            .await;
            let answer = match r {
                Ok(v) => v.to_string(),
                Err(e) => {
                    tracing::warn!("events {kind}: {}", short_error(&e));
                    json!({ "error": short_error(&e) }).to_string()
                }
            };
            let _ = qt.queue(move |mut this| {
                // Your new picture everywhere it shows.
                if matches!(kind.as_str(), "tflSetPicture" | "tflRemovePicture")
                    && let Ok(v) = serde_json::from_str::<serde_json::Value>(&answer)
                    && let Some(me) = v["me"].as_str().filter(|m| !m.is_empty())
                {
                    this.as_mut().forget_photos(me);
                    // (The title bar asks for "me", cached by your object ID.)
                    if let Some(oid) = v["oid"].as_str().filter(|o| !o.is_empty()) {
                        this.as_mut().forget_photos(oid);
                    }
                    this.as_mut().forget_photos("me");
                }
                this.as_mut().events_reply(QString::from(id.as_str()), QString::from(answer.as_str()))
            });
        });
    }

    pub fn call_notes_request(
        self: Pin<&mut Self>,
        kind: &QString,
        id: &QString,
        payload: &QString,
    ) {
        let (kind, id, payload) = (kind.to_string(), id.to_string(), payload.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let p: serde_json::Value = serde_json::from_str(&payload).unwrap_or_default();
            let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let r: anyhow::Result<serde_json::Value> = async {
                match kind.as_str() {
                    "resolve" => {
                        NOTES_OPEN.store(true, Ordering::Relaxed);
                        // 1. A link the call already shares.
                        let (shared, leader, ctx) = {
                            let slot = call_slot().lock().await;
                            let call = slot.outgoing.as_ref().context("Not in a call")?;
                            (call.notes().resource_uri.clone(), call.notes().leader, call.notes_context())
                        };
                        if !shared.is_empty() {
                            return Ok(json!({ "url": shared, "source": "call" }));
                        }
                        // The meeting (its chat thread, organizer, title, calendar id).
                        let mut m: api::meeting_notes::Meeting = serde_json::from_value(ctx.clone()).unwrap_or_default();
                        let titled = !m.meeting_title.is_empty();
                        if let Ok(client) = TeamsClient::new().await {
                            api::meeting_notes::fill_from_chat(&client, &mut m).await;
                        }
                        tracing::info!(from_join = titled, titled = !m.meeting_title.is_empty(), "meeting notes: the meeting's title");
                        // 2. A scheduled meeting (it has a calendar id): Teams'
                        // collab object service gives the notes made, or the
                        // claim to make them.
                        if !m.i_cal_uid.is_empty()
                            && let Ok(client) = TeamsClient::new().await {
                                let region = notes_region(&client);
                                let caller = api::meeting_notes::CollabCaller {
                                    user: format!("{}@{}", client.object_id().unwrap_or_default(), client.tenant_id().unwrap_or_default()),
                                    organizer_upn: api::meeting_notes::organizer_upn(&client, &m.organizer).await,
                                };
                                match api::meeting_notes::reserve(&region, &m, &caller).await {
                                    Ok(r) if !r.location.is_empty() => return Ok(json!({ "url": r.location, "source": "collab" })),
                                    Ok(r) if r.is_leader => {
                                        *notes_claim().lock().await = Some((m.clone(), caller, r.secret, region));
                                        return Ok(json!({ "create": true, "title": m.meeting_title, "via": "collab" }));
                                    }
                                    Ok(r) => {
                                        tracing::info!(state = %r.state, "meeting notes: someone else is making them");
                                        return Ok(json!({ "waiting": true }));
                                    }
                                    Err(e) => tracing::info!("meeting notes collab: {}", short_error(&e)),
                                }
                            }
                        // 3. A Meet now (no calendar id): as Teams does (its
                        // meeting-notes service only answers its Copilot bot's
                        // ping and the meeting chat's notes), claim making
                        // them, unless someone already did; the page made is
                        // then shared with the call (collabResources.notes).
                        if m.i_cal_uid.is_empty() {
                            // Teams' createFlow: the call elects who makes
                            // them (collabDetails.collabLeaders); you
                            // acknowledge when nobody is or you were picked,
                            // make them once elected, else wait for the link.
                            let step = {
                                let slot = call_slot().lock().await;
                                let call = slot.outgoing.as_ref().context("Not in a call")?;
                                let me = call.my_endpoint().0;
                                let step = call.notes().meet_now_step(&me);
                                tracing::info!(?step, leaders = ?call.notes().leaders, claimed = leader, "meeting notes: meet now");
                                step
                            };
                            use teams_cli::calling::meeting_notes::MeetNowStep;
                            match step {
                                MeetNowStep::Wait if s("force").is_empty() => return Ok(json!({ "waiting": true })),
                                MeetNowStep::Make => return Ok(json!({ "create": true, "title": m.meeting_title })),
                                _ => {}
                            }
                            let claimed = outgoing_request(|call| call.publish_meeting_states_request(call.notes().claim(), "Meeting notes claim"))
                                .await
                                .unwrap_or_else(|| Err(anyhow::anyhow!("Not in a call")));
                            match claimed {
                                Ok(()) => return Ok(json!({ "create": true, "title": m.meeting_title })),
                                Err(e) => tracing::info!("meeting notes claim: {}", short_error(&e)),
                            }
                        }
                        // 4. Teams' meeting-notes service.
                        match api::meeting_notes::get_or_create(&m).await {
                            Ok(url) => Ok(json!({ "url": url, "source": "service" })),
                            Err(e) => {
                                tracing::info!("meeting notes service: {}", short_error(&e));
                                Err(e)
                            }
                        }
                    }
                    "made" => {
                        let client = TeamsClient::new().await?;
                        let link = api::meeting_notes::edit_link(&client, &s("driveId"), &s("itemId")).await?;
                        let uri = api::meeting_notes::shared_link(&link, &s("componentUrl"));
                        // A scheduled meeting's notes: commit them to the
                        // collab object (Teams' commitresource).
                        if let Some((m, caller, secret, region)) = notes_claim().lock().await.take() {
                            api::meeting_notes::commit(&region, &m, &caller, &secret, &uri).await?;
                            tracing::info!("meeting notes: committed to the collab object");
                            // As Teams: the call refreshes its collab
                            // details, so every participant's meeting
                            // details carry the notes.
                            match outgoing_op(|call| call.update_meeting_settings_op(teams_cli::calling::meeting_notes::refresh_collab_details())).await {
                                Some(Ok(())) => tracing::info!("meeting notes: collab details refresh sent"),
                                Some(Err(e)) => tracing::warn!("meeting notes: collab details refresh: {}", short_error(&e)),
                                None => {}
                            }
                            return Ok(json!({ "url": uri, "source": "made" }));
                        }
                        outgoing_request(|call| {
                            // As Teams' compose container: no secret (OST_NOTES_SECRET=1
                            // adds the call's id, as its leader-ack helper does).
                            let secret = (std::env::var("OST_NOTES_SECRET").as_deref() == Ok("1")).then(|| call.call_id().to_string());
                            call.publish_meeting_states_request(call.notes().share(&uri, secret.as_deref()), "Meeting notes link")
                        })
                        .await
                        .context("Not in a call")??;
                        Ok(json!({ "url": uri, "source": "made" }))
                    }
                    // More actions: See who has access needs the file's ids;
                    // Add to Loop workspace opens Loop's page for it.
                    "item" => {
                        let client = TeamsClient::new().await?;
                        api::meeting_notes::notes_item(&client, &s("url")).await
                    }
                    "workspace" => Ok(json!({ "url": api::meeting_notes::add_to_workspace_url(&s("url")) })),
                    // The harness's cleanup of the notes it made.
                    "cleanup" => {
                        let client = TeamsClient::new().await?;
                        Ok(json!({ "deleted": api::meeting_notes::delete_test_notes(&client, &s("prefix")).await? }))
                    }
                    _ => anyhow::bail!("unknown"),
                }
            }
            .await;
            let answer = match r {
                Ok(v) => v.to_string(),
                Err(e) => {
                    tracing::warn!("meeting notes {kind}: {}", short_error(&e));
                    json!({ "error": short_error(&e) }).to_string()
                }
            };
            let _ = qt.queue(move |mut this| this.as_mut().call_notes_reply(QString::from(id.as_str()), QString::from(answer.as_str())));
        });
    }

    pub fn website_url_error(&self, url: &QString) -> QString {
        QString::from(api::tab_add::website_url_error(&url.to_string()).unwrap_or_default())
    }

    pub fn open_web_link(&self, url: &cxx_qt_lib::QUrl) {
        let url = url.to_string();
        match crate::link_gate::classify(&url) {
            Some(crate::link_gate::LinkKind::Web) => open_web_address(&url),
            _ => tracing::warn!("links: {}", crate::link_gate::refusal_note(&url)),
        }
    }

    pub fn take_teams_link(&self) -> QString {
        let link = TEAMS_LINK.lock().ok().and_then(|mut p| p.take());
        let Some(link) = link else {
            return QString::default();
        };
        match crate::teams_link::parse(&link) {
            Some(l) => {
                let json = l.to_json();
                tracing::info!(kind = %json["kind"], "links: opening a Teams link");
                QString::from(json.to_string().as_str())
            }
            None => {
                tracing::warn!("links: {}", crate::link_gate::refusal_note(&link));
                QString::default()
            }
        }
    }

    pub fn deliver_teams_link(self: Pin<&mut Self>) {
        if TEAMS_LINK.lock().map(|p| p.is_none()).unwrap_or(true) {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            for _ in 0..TEAMS_LINK_PUSH_WAIT_STEPS {
                if teams_cli::trouter::current_endpoint().is_some() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            }
            let _ = qt.queue(|mut this| this.as_mut().teams_link_requested());
        });
    }

    pub fn teams_link_json(&self, url: &QString) -> QString {
        crate::teams_link::parse(&url.to_string())
            .map(|l| QString::from(l.to_json().to_string().as_str()))
            .unwrap_or_default()
    }

    pub fn refuse_link(&self, url: &cxx_qt_lib::QUrl) {
        tracing::warn!(
            "links: {} (desktop handler)",
            crate::link_gate::refusal_note(&url.to_string())
        );
    }

    pub fn install_link_handler(mut self: Pin<&mut Self>) {
        let refused = crate::link_gate::desktop_schemes().join("\n");
        let refused = std::ffi::CString::new(refused).unwrap_or_default();
        // SAFETY: only the address is taken; nothing moves out of the pin.
        let ptr =
            unsafe { self.as_mut().get_unchecked_mut() } as *mut Self as *mut core::ffi::c_void;
        // SAFETY: Backend's QObject base is its primary base, at its address
        // (cxx-qt: `class Backend : public QObject, ...`), so native.cpp's
        // QObject * is this live Backend, on the GUI thread (QML calls
        // this). Qt calls the invokables it registers by name through the
        // QObject, and drops the handler when that object is destroyed;
        // the Backend lives as long as the app. `refused` is copied during
        // the call.
        unsafe { ost_install_link_handler(ptr, refused.as_ptr()) };
    }

    pub fn open_external(&self, url: &QString) -> bool {
        let url = url.to_string();
        let url = url.trim();
        match crate::link_gate::classify(url) {
            Some(crate::link_gate::LinkKind::Web) => open_web_address(url),
            Some(crate::link_gate::LinkKind::System) => {
                let _ = open_with("xdg-open", url);
            }
            None => {
                tracing::warn!("links: {}", crate::link_gate::refusal_note(url));
                return false;
            }
        }
        true
    }

    pub fn link_href(&self, url: &QString) -> QString {
        QString::from(crate::link_gate::link_href(&url.to_string()).as_str())
    }

    pub fn preview_picture_allowed(&self, url: &QString) -> bool {
        api::url_preview::thumbnail_allowed(&url.to_string())
    }

    pub fn safe_card_html(&self, html: &QString) -> QString {
        QString::from(teams_cli::html_safe::sanitize_card(&html.to_string()).as_str())
    }

    pub fn safe_rich_html(&self, html: &QString) -> QString {
        QString::from(teams_cli::html_safe::sanitize(&html.to_string()).as_str())
    }

    pub fn open_local_path(&self, path: &QString) -> bool {
        let Some(p) = crate::link_gate::local_path(&path.to_string(), &local_open_roots()) else {
            tracing::warn!("links: refused a local path outside OST's folders");
            return false;
        };
        open_with("xdg-open", p).is_ok()
    }

    pub fn web_browsers(&self) -> QString {
        let mut list = vec![json!({ "key": "default", "label": tr("Default browser") })];
        if edge_command().is_some() {
            list.push(json!({ "key": "edge", "label": "Microsoft Edge" }));
        }
        QString::from(json!(list).to_string().as_str())
    }

    pub fn update_event(
        mut self: Pin<&mut Self>,
        id: &QString,
        subject: &QString,
        start_utc: &QString,
        end_utc: &QString,
    ) {
        let (id, subject, start, end) = (
            id.to_string(),
            subject.to_string(),
            start_utc.to_string(),
            end_utc.to_string(),
        );
        self.as_mut().set_status_text(QString::from(tr("Saving…")));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::calendar::update_event(&client, &id, &subject, &start, &end).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().set_status_text(QString::default());
                    calendar::refresh();
                }
                Err(e) => this
                    .as_mut()
                    .set_status_text(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn delete_event(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.as_mut()
            .set_status_text(QString::from(tr("Deleting…")));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::calendar::delete_event(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().set_status_text(QString::default());
                    calendar::refresh();
                }
                Err(e) => this
                    .as_mut()
                    .set_status_text(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn create_event(
        mut self: Pin<&mut Self>,
        subject: &QString,
        start_utc: &QString,
        end_utc: &QString,
        attendees: &QString,
        teams_meeting: bool,
    ) {
        let (subject, start, end) = (
            subject.to_string(),
            start_utc.to_string(),
            end_utc.to_string(),
        );
        let attendees: Vec<String> = attendees
            .to_string()
            .split([',', ';'])
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        self.as_mut()
            .set_status_text(QString::from(tr("Scheduling...")));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::calendar::create_event(
                    &client,
                    &subject,
                    &start,
                    &end,
                    &attendees,
                    teams_meeting,
                )
                .await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(ev) => {
                    this.as_mut().set_status_text(QString::from(
                        tr("Scheduled %1").replace("%1", &ev.subject).as_str(),
                    ));
                    calendar::refresh();
                }
                Err(e) => this
                    .as_mut()
                    .set_status_text(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn reload_teams(self: Pin<&mut Self>) {
        self.load_teams();
    }

    pub fn mark_all_read(mut self: Pin<&mut Self>, app_type: &QString) {
        let app_type = app_type.to_string();
        // Channels: the teams list's unread flags, and channel threads in
        // the unread set.
        let mut teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let channel_ids: HashSet<String> = teams
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|t| t["channels"].as_array().into_iter().flatten())
            .filter_map(|c| c["id"].as_str().map(String::from))
            .collect();
        let mut unread: Vec<String> = self.rust().unread.iter().cloned().collect();
        for t in teams.as_array().into_iter().flatten() {
            for c in t["channels"].as_array().into_iter().flatten() {
                if c["unread"] == json!(true)
                    && let Some(id) = c["id"].as_str()
                    && !unread.iter().any(|u| u == id)
                {
                    unread.push(id.to_string());
                }
            }
        }
        let ids = mark_all_targets(&app_type, &unread, &channel_ids);
        // Communities: All, the Teams list's All and All communities mark
        // the unread ones read too (Teams' markAsReadEngageCommunity each).
        let mut communities: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        let community_ids: Vec<String> = if marks_communities(&app_type) {
            communities
                .iter()
                .filter(|c| c["unread"] == json!(true))
                .filter_map(|c| c["id"].as_str().map(String::from))
                .collect()
        } else {
            Vec::new()
        };
        if !community_ids.is_empty() {
            for c in communities.iter_mut() {
                c["unread"] = json!(false);
            }
            let text = serde_json::Value::Array(communities).to_string();
            self.as_mut()
                .set_communities_json(QString::from(text.as_str()));
            runtime().spawn(async move {
                let Ok(client) = TeamsClient::new().await else {
                    return;
                };
                for id in community_ids {
                    if let Err(e) = api::mark_community_read(&client, &id).await {
                        tracing::debug!("community read failed: {}", short_error(&e));
                    }
                }
            });
        }
        if ids.is_empty() {
            return;
        }
        let mut teams_changed = false;
        for t in teams.as_array_mut().into_iter().flatten() {
            for c in t["channels"].as_array_mut().into_iter().flatten() {
                if c["unread"] == json!(true)
                    && c["id"]
                        .as_str()
                        .is_some_and(|id| ids.iter().any(|i| i == id))
                {
                    c["unread"] = json!(false);
                    teams_changed = true;
                }
            }
        }
        if teams_changed {
            self.as_mut()
                .set_teams_json(QString::from(teams.to_string().as_str()));
        }
        for id in &ids {
            self.as_mut().rust_mut().unread.remove(id);
        }
        self.as_mut().publish_chats();
        tracing::info!(%app_type, count = ids.len(), "mark all as read");
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            for id in ids {
                if let Err(e) = api::messages::mark_chat_read_to_latest(&client, &id).await {
                    tracing::debug!("mark read failed: {}", short_error(&e));
                }
            }
            tracing::info!("marked all read");
        });
    }

    pub fn set_my_status(self: Pin<&mut Self>, status: &QString) {
        // Teams' default duration is Today (Reset has none).
        self.set_my_status_until(status, &QString::from("Today"), &QString::default());
    }

    /// Set your status as Teams does (forceavailability with
    /// desiredExpirationTime from the Duration choice; Custom takes an ISO
    /// local time), dropping repeats as Teams' manager does.
    pub fn set_my_status_until(
        mut self: Pin<&mut Self>,
        status: &QString,
        duration: &QString,
        custom: &QString,
    ) {
        use std::sync::Mutex;
        // The last request (cleared when it failed).
        static LAST: Mutex<Option<StatusRequest>> = Mutex::new(None);
        let status = status.to_string();
        let duration = duration.to_string();
        let custom = custom.to_string();
        // A custom end is part of the choice (Pause notifications' 10
        // minutes twice is two different ends).
        let choice = format!("{duration}|{custom}");
        {
            let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
            if status_request_dropped(last.as_ref(), &status, &choice, std::time::Instant::now()) {
                return;
            }
            *last = Some(StatusRequest {
                status: status.clone(),
                choice,
                at: std::time::Instant::now(),
                pending: true,
            });
        }
        let forced = (status != "Reset").then(|| status.clone());
        if let (Some(f), Some(me)) = (forced.clone(), self.rust().my_mri.clone()) {
            self.as_mut().rust_mut().presence.insert(me, f);
            self.as_mut().publish_chats();
        }
        let until = if duration == "Custom" {
            teams_cli::clock::parse_instant(&custom).map(teams_cli::clock::local)
        } else {
            teams_cli::api::presence::expiry_for(&duration, &teams_cli::clock::local_now())
        };
        let until = forced.as_ref().and(until);
        let until_iso = until
            .as_ref()
            .map(|t| teams_cli::clock::iso_ms(t.timestamp()))
            .unwrap_or_default();
        self.as_mut()
            .set_my_status_ends(QString::from(until_iso.as_str()));
        let me = self.rust().my_mri.clone();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            let sent =
                teams_cli::api::presence::force_availability_until(&http, forced.as_deref(), until)
                    .await;
            {
                let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
                match &sent {
                    // Not set: choosing it again sends it again.
                    Err(e) => {
                        tracing::warn!("set status failed: {}", short_error(e));
                        *last = None;
                    }
                    Ok(_) => {
                        if let Some(l) = last.as_mut() {
                            l.pending = false;
                        }
                    }
                }
            }
            // Reset: your status is what your activity says again; failed:
            // it is what it was, not the one shown at once. Either way read
            // it back now rather than at the next refresh.
            if (sent.is_err() || forced.is_none())
                && let Some(me) = me
                && let Ok(list) =
                    teams_cli::api::presence::get_presences(&http, std::slice::from_ref(&me)).await
                && let Some(p) = list.into_iter().next()
            {
                let _ = qt.queue(move |mut this| {
                    this.as_mut()
                        .set_my_status_ends(QString::from(p.forced_until.as_str()));
                    this.as_mut()
                        .rust_mut()
                        .presence
                        .insert(p.mri, p.availability);
                    this.as_mut().publish_chats();
                });
            }
        });
    }

    /// Set your status message (Teams' publishnote): `message`, shown when
    /// people message you if `pinned`, cleared after `clear_after` (Never,
    /// Today, OneHour, FourHours, ThisWeek, or Custom with `custom`).
    pub fn set_status_note(
        self: Pin<&mut Self>,
        message: &QString,
        pinned: bool,
        clear_after: &QString,
        custom: &QString,
    ) {
        let (message, choice, custom) = (
            message.to_string(),
            clear_after.to_string(),
            custom.to_string(),
        );
        let until = if choice == "Custom" {
            teams_cli::clock::parse_instant(&custom).map(teams_cli::clock::local)
        } else {
            teams_cli::api::presence::expiry_for(&choice, &teams_cli::clock::local_now())
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            let result =
                teams_cli::api::presence::publish_note(&http, &message, pinned, until.clone()).await;
            let _ = qt.queue(move |mut this| {
                // Yours as the presence service will now say (Never is the
                // year 9999).
                if result.is_ok() {
                    let cleared = message.trim().is_empty();
                    let note = json!({
                        "text": if cleared { String::new() } else { teams_cli::api::presence::note_plain(&message) },
                        "html": if cleared { String::new() } else { teams_cli::api::messages::sanitize_note_html(&teams_cli::api::presence::note_html_any(&message)) },
                        "pinned": pinned && !cleared,
                        "expiry": if cleared { String::new() } else { until.map(|t| teams_cli::clock::iso_ms(t.timestamp())).unwrap_or_else(|| "9999-12-31T23:59:59.999Z".into()) },
                    })
                    .to_string();
                    this.as_mut().set_my_note_json(QString::from(note.as_str()));
                }
                let text = match &result {
                    Ok(()) => json!({
                        "ok": true,
                        "message": teams_cli::api::presence::note_plain(&message),
                        "html": if message.trim().is_empty() { String::new() } else { teams_cli::api::messages::sanitize_note_html(&teams_cli::api::presence::note_html_any(&message)) },
                        "pinned": pinned,
                    }),
                    Err(e) => json!({ "ok": false, "error": short_error(e) }),
                };
                this.as_mut()
                    .set_status_note_result(QString::from(text.to_string().as_str()));
            });
        });
    }

    pub fn request_profile(self: Pin<&mut Self>, mri: &QString) {
        self.profile_requested(mri.clone());
    }

    pub fn load_profile_card(mut self: Pin<&mut Self>, who: &QString) {
        let who = who.to_string();
        let mri = teams_cli::identity::user_mri(&who);
        let oid = teams_cli::identity::mri_id(&mri).to_string();
        let generation = PROFILE_CARD_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        self.as_mut().set_profile_card_json(QString::from(
            json!({ "id": oid, "for": who, "loading": true })
                .to_string()
                .as_str(),
        ));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // Someone on Teams free (8:live:…): Teams' consumer card,
                // from their short profile and presence.
                // (A personal account reads work users' too: Graph's
                // /users isn't open to it; Teams free's fetchFederated is.)
                if teams_cli::identity::is_consumer_mri(&mri) || client.is_personal() {
                    return tfl_profile_card(&client, &mri).await;
                }
                let mut card = api::profile::profile_card(&client, &oid).await?;
                let http = teams_cli::auth::token_hosts::http_client();
                if let Ok(list) = teams_cli::api::presence::get_presences(&http, &[mri]).await
                    && let Some(p) = list.into_iter().next()
                {
                    card["presence"] = json!({
                        "availability": p.availability, "activity": p.activity, "lastActive": p.last_active,
                        "note": p.note_text, "noteHtml": p.note_html, "outOfOffice": p.out_of_office, "workLocation": p.work_location,
                    });
                }
                // Teams' org chart (Loki); the Graph manager and reports stay
                // for Overview when Loki can't answer.
                let smtp = card["mail"].as_str().or(card["userPrincipalName"].as_str()).unwrap_or_default().to_string();
                // Its schedule (Loki, as Teams' card reads it) alongside.
                let (org, loki) = tokio::join!(api::profile::org_chart(&client, &oid, &smtp), api::profile::loki_schedule(&client, &oid, &smtp));
                match org {
                    Ok(org) => card["org"] = org,
                    Err(e) => tracing::warn!("org chart: {}", short_error(&e)),
                }
                if let Some(start) = card["schedule"]["start"].as_str().and_then(teams_cli::clock::parse_instant)
                    && let Some(view) = card["schedule"]["view"].as_str()
                {
                    card["schedule"]["nextFree"] = json!(api::profile::next_free(view, start).map(teams_cli::clock::rfc3339));
                }
                match loki {
                    Ok(s) => {
                        let ooo = card["presence"]["outOfOffice"].as_bool().unwrap_or(false);
                        let now = teams_cli::clock::local_now();
                        if let Some((kind, at)) = api::profile::next_availability(&now, &s, ooo) {
                            card["schedule"]["next"] = json!({ "kind": kind, "at": at.map(teams_cli::clock::rfc3339) });
                        }
                        let wh = &s["workingHoursCalendar"];
                        if wh["startTime"].is_string() {
                            card["schedule"]["workingHours"] = wh.clone();
                        }
                        // Their offset from yours, in hours (Teams' "Same
                        // time zone as you" when 0).
                        if let Some(o) = wh["timeZone"]["offset"].as_f64() {
                            card["schedule"]["offset"] = json!(o);
                            card["schedule"]["myOffset"] = json!(f64::from(now.offset().seconds()) / 3600.0);
                        }
                    }
                    Err(e) => tracing::warn!("schedule: {}", short_error(&e)),
                }
                anyhow::Ok(card)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let Some(v) = profile_card_answer(result.map_err(|e| short_error(&e)), &oid, &who, generation)
                else {
                    tracing::info!("profile card: a late answer for an earlier card dropped");
                    return;
                };
                this.as_mut().set_profile_card_json(QString::from(v.to_string().as_str()));
            });
        });
    }

    pub fn banner_support(&self) -> i32 {
        if banners_available() {
            // SAFETY: on the Qt thread.
            unsafe { ost_banner_support() }
        } else {
            0
        }
    }

    pub fn prepare_banner_window(&self) -> bool {
        // SAFETY: on the Qt thread; the title is a C string.
        unsafe { ost_banner_prepare(BANNER_WINDOW_TITLE.as_ptr()) }
    }

    pub fn prepare_annotation_overlay(&self, title: &QString) -> bool {
        let t = std::ffi::CString::new(title.to_string()).unwrap_or_default();
        // SAFETY: on the Qt thread; the title is a C string.
        unsafe { ost_overlay_prepare(t.as_ptr()) }
    }

    pub fn set_window_input_region(&self, title: &QString, x: i32, y: i32, w: i32, h: i32) {
        let t = std::ffi::CString::new(title.to_string()).unwrap_or_default();
        // SAFETY: on the Qt thread; the title is a C string.
        unsafe { ost_window_input_region(t.as_ptr(), x, y, w, h) }
    }

    pub fn exclude_window_from_capture(&self, title: &QString) {
        let title = title.to_string();
        // Not from inside the Flatpak: it has no KWin access (no
        // --talk-name=org.kde.KWin, so the sandbox can't run scripts in the
        // compositor), and a script path in the sandbox's runtime folder
        // isn't one KWin, outside it, would read.
        if in_flatpak() {
            tracing::info!(%title, "in the Flatpak: not asking KWin to keep it out of screen shares");
            return;
        }
        runtime().spawn(async move {
            match exclude_from_capture(&title).await {
                Ok(()) => tracing::info!(%title, "kept out of screen shares"),
                Err(e) => {
                    tracing::warn!("keeping {title} out of screen shares: {}", short_error(&e))
                }
            }
        });
    }

    pub fn place_banner_window(&self, corner: &QString) {
        let corner = match corner.to_string().as_str() {
            c @ ("BR" | "TR" | "BL" | "TL") => std::ffi::CString::new(c).unwrap_or_default(),
            _ => c"BR".to_owned(),
        };
        // SAFETY: on the Qt thread; both are C strings.
        unsafe {
            ost_banner_place(
                BANNER_WINDOW_TITLE.as_ptr(),
                corner.as_ptr(),
                BANNER_EDGE_MARGIN,
            )
        }
    }

    pub fn banner_reply(self: Pin<&mut Self>, chat_id: &QString, text: &QString) {
        let (chat, body) = (chat_id.to_string(), text.to_string());
        if chat.is_empty() || body.trim().is_empty() {
            return;
        }
        self.enqueue(chat, api::outbox::plain_html(&body));
    }

    pub fn banner_react(
        self: Pin<&mut Self>,
        chat_id: &QString,
        message_id: &QString,
        key: &QString,
    ) {
        let (chat, message, key) = (chat_id.to_string(), message_id.to_string(), key.to_string());
        if chat.is_empty() || message.is_empty() || key.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let wire = api::emoticons::server_key(&key);
                api::messages::set_reaction(&client, &chat, &message, wire, true).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&chat),
                Err(e) => {
                    tracing::warn!("reaction from a notification not sent: {}", short_error(&e))
                }
            });
        });
    }

    pub fn open_from_notification(
        mut self: Pin<&mut Self>,
        chat_id: &QString,
        chat_name: &QString,
    ) {
        if chat_id.is_empty() {
            return;
        }
        if load_settings()
            .get("openContentIn")
            .and_then(|v| v.as_str())
            == Some("popout")
        {
            self.as_mut()
                .open_chat_window_requested(chat_id.clone(), chat_name.clone());
            return;
        }
        self.as_mut().select_chat(chat_id, chat_name);
        self.as_mut().activate_requested();
    }

    pub fn join_from_notification(
        mut self: Pin<&mut Self>,
        chat_id: &QString,
        chat_name: &QString,
    ) {
        if chat_id.is_empty() {
            return;
        }
        self.as_mut().select_chat(chat_id, chat_name);
        self.as_mut().activate_requested();
        CALL.with(|call| call.join_group_call());
    }

    /// Voice isolation's voice profile (TASK-0181): with a voice profile in
    /// Teams' Recognition service, its recording (the service's voice
    /// export) becomes the embedding OST's isolator holds the mic to; the
    /// choice (Teams' device-local noiseSuppressionMode: "Pns" for Voice
    /// isolation, "Auto" for Background noise only; unset means Voice
    /// isolation once there is a profile) applies with noise suppression on.
    /// OST_VOICE_PROFILE_WAV=<file> uses that recording as the profile
    /// instead (tests).
    pub fn load_voice_isolation(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                if let Some(path) = std::env::var_os("OST_VOICE_PROFILE_WAV")
                    .filter(|p| cfg!(feature = "test-harness") && !p.is_empty())
                {
                    return anyhow::Ok(Some(std::fs::read(path)?));
                }
                let client = TeamsClient::new().await?;
                let bio = api::biometric::Biometric::new(&client).await?;
                if !bio.status().await?.voice {
                    return anyhow::Ok(None);
                }
                let zip = bio.export("voice").await?;
                let wav = teams_cli::calling::voice_isolation::profile_recording_from_export(&zip)?;
                anyhow::Ok(Some(wav))
            }
            .await;
            let profile = match result {
                Ok(p) => p,
                Err(e) => {
                    tracing::warn!("voice isolation profile: {}", short_error(&e));
                    None
                }
            };
            tracing::info!(profile = profile.is_some(), "voice isolation profile");
            teams_cli::calling::voice_isolation::set_profile_recording(profile);
            let _ = qt.queue(|mut this| this.as_mut().apply_voice_isolation());
        });
    }

    pub fn voice_isolation_stats(&self) -> QString {
        match teams_cli::calling::voice_isolation::stats() {
            Some(s) => QString::from(format!("{s:?}").as_str()),
            None => QString::default(),
        }
    }

    /// Settings' noise suppression choice → the isolator. Voice isolation
    /// chosen with a profile gets its model ready first (downloaded on
    /// first need, as Teams downloads its own); meanwhile calls get
    /// standard noise suppression.
    pub fn apply_voice_isolation(self: Pin<&mut Self>) {
        use teams_cli::calling::voice_isolation as vi;
        let has = vi::has_profile();
        let noise = settings::setting("noiseSuppression") != "off";
        let mode = settings::setting("noiseSuppressionMode");
        let on = has && noise && (mode == "Pns" || mode.is_empty());
        vi::set_enabled(on);
        let ready = vi::ready();
        if on && !ready {
            let qt = self.qt_thread();
            runtime().spawn(async move {
                match vi::prepare(&cache_base()).await {
                    Ok(()) => {
                        let _ = qt.queue(|mut this| this.as_mut().apply_voice_isolation());
                    }
                    Err(e) => {
                        tracing::warn!(
                            "voice isolation not ready, standard noise suppression: {}",
                            short_error(&e)
                        );
                        // A recording the model can't use is no profile.
                        if !vi::has_profile() {
                            let _ = qt.queue(|mut this| this.as_mut().apply_voice_isolation());
                        }
                    }
                }
            });
        }
        let v = json!({ "profile": has, "on": on, "ready": ready, "mode": if mode.is_empty() { if has { "Pns" } else { "Auto" } } else { mode.as_str() } });
        calling::set_voice_isolation_json(QString::from(v.to_string().as_str()));
    }

    pub fn fetch_url_preview(self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let found = async {
                let client = TeamsClient::new().await?;
                api::url_preview::fetch(&client, &url).await
            }
            .await;
            let json = match found {
                Ok(Some(p)) => serde_json::to_string(&p).unwrap_or_default(),
                Ok(None) => String::new(),
                Err(e) => {
                    tracing::info!("no link preview: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .url_preview_fetched(QString::from(url.as_str()), QString::from(json.as_str()))
            });
        });
    }

    pub fn app_link_action(
        self: Pin<&mut Self>,
        op: &QString,
        url: &QString,
        chat_id: &QString,
        arg: &QString,
    ) {
        let (op, url, chat, arg) = (
            op.to_string(),
            url.to_string(),
            chat_id.to_string(),
            arg.to_string(),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let found = async {
                let client = TeamsClient::new().await?;
                if op == "install" {
                    // Teams' Show Preview: the app for you (Personal scope),
                    // then the link asked again.
                    api::store_content::add_app(&client, &arg, None).await?;
                    api::link_unfurl::forget_entitlements();
                    api::link_unfurl::unfurl(&client, &url, &chat).await
                } else {
                    api::link_unfurl::unfurl_with(&client, &url, &chat, Some(&arg)).await
                }
            }
            .await;
            let json = match found {
                Ok(Some(card)) => serde_json::to_string(&card).unwrap_or_default(),
                Ok(None) => String::new(),
                Err(e) => {
                    tracing::info!("app link {op}: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().app_link_card_fetched(
                    QString::from(url.as_str()),
                    QString::from(json.as_str()),
                )
            });
        });
    }

    pub fn fetch_link_preview(self: Pin<&mut Self>, url: &QString, chat_id: &QString) {
        // Link previews are an optional connected experience: none while
        // the organization's policy turns them off (no app, no preview
        // service asked).
        if !teams_cli::policy::current().connected_experiences_allowed() {
            return;
        }
        let url = url.to_string();
        let chat = chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            // Teams asks the link's app first and makes a URL preview only
            // when no app unfurls it.
            match api::link_unfurl::unfurl(&client, &url, &chat).await {
                Ok(Some(card)) => {
                    let json = serde_json::to_string(&card).unwrap_or_default();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().app_link_card_fetched(
                            QString::from(url.as_str()),
                            QString::from(json.as_str()),
                        )
                    });
                    return;
                }
                Ok(None) => {}
                Err(e) => tracing::info!("no app link card: {}", short_error(&e)),
            }
            let json = match api::url_preview::fetch(&client, &url).await {
                Ok(Some(p)) => serde_json::to_string(&p).unwrap_or_default(),
                Ok(None) => String::new(),
                Err(e) => {
                    tracing::info!("no link preview: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .url_preview_fetched(QString::from(url.as_str()), QString::from(json.as_str()))
            });
        });
    }

    pub fn set_next_app_card(mut self: Pin<&mut Self>, json: &QString) {
        self.as_mut().rust_mut().next_app_card = serde_json::from_str(&json.to_string()).ok();
    }

    pub fn set_next_loop(mut self: Pin<&mut Self>, json: &QString) {
        self.as_mut().rust_mut().next_loop = serde_json::from_str(&json.to_string()).ok();
    }

    pub fn set_next_url_preview(mut self: Pin<&mut Self>, json: &QString) {
        let json = json.to_string();
        self.as_mut().rust_mut().next_url_preview_on_send = json == "fetch";
        self.as_mut().rust_mut().next_url_preview = serde_json::from_str(&json).ok();
    }

    pub fn remove_url_preview(self: Pin<&mut Self>, message_json: &QString) {
        let m: serde_json::Value =
            serde_json::from_str(&message_json.to_string()).unwrap_or_default();
        let Some(preview) = m
            .get("url_preview")
            .cloned()
            .and_then(|p| serde_json::from_value::<api::url_preview::UrlPreview>(p).ok())
        else {
            return;
        };
        let id = m
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let message_id = id.clone();
        self.message_action(&message_id, move |client, chat| {
            Box::pin(async move {
                api::url_preview::remove_from_message(&client, &chat, &id, &preview).await
            })
        });
    }

    pub fn load_work_location_policy(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            let policy = api::custom_emoji::effective_policies(
                &client,
                &["teamsWorkLocationDetectionPolicy"],
            )
            .await
            .unwrap_or_default();
            let p = &policy["teamsWorkLocationDetectionPolicy"]["value"];
            let v = json!({
                "detection": p["enableWorkLocationDetection"].as_bool().unwrap_or(false),
                "userDefault": p["userSettingsDefault"].as_str().unwrap_or_default(),
            });
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_work_location_policy_json(QString::from(v.to_string().as_str()))
            });
        });
    }

    pub fn load_buildings(mut self: Pin<&mut Self>, suggested_id: &QString) {
        self.as_mut().set_buildings_json(QString::from(
            json!({ "loading": true, "buildings": [], "suggested": null })
                .to_string()
                .as_str(),
        ));
        let suggested_id = suggested_id.to_string();
        // Teams' places worker: getBuildings with the flight, else
        // findPlaces; the banner's building by id (buildingById).
        let new_api = api::ecs::setting("places", "enableNewGetBuildingsAPIInMeControl")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            // --stationary-test's --stationary-fixture=<file>: Places
            // records (a JSON array) in place of the tenant's.
            if let Some(path) = std::env::args()
                .filter(|_| cfg!(feature = "test-harness"))
                .find_map(|a| a.strip_prefix("--stationary-fixture=").map(String::from))
            {
                let places: Vec<serde_json::Value> = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
                let list = api::places::sorted(places.iter().filter_map(api::places::building_from).collect());
                let suggested = list.iter().find(|b| b.id == suggested_id).cloned();
                let v = json!({ "loading": false, "buildings": list, "suggested": suggested.as_ref().map(|s| json!({ "id": s.id, "name": s.name })) });
                let _ = qt.queue(move |mut this| {
                    this.as_mut().rust_mut().buildings = list;
                    this.as_mut().rust_mut().buildings_suggested = suggested;
                    this.as_mut().set_buildings_json(QString::from(v.to_string().as_str()))
                });
                return;
            }
            let result = async {
                let client = TeamsClient::new().await?;
                let list = api::places::buildings(&client, new_api).await?;
                let suggested = if suggested_id.is_empty() {
                    None
                } else {
                    api::places::building_by_id(&client, &suggested_id).await.unwrap_or_else(|e| {
                        tracing::warn!("building by id: {}", short_error(&e));
                        None
                    })
                };
                anyhow::Ok((list, suggested))
            }
            .await;
            let (list, suggested, v) = match result {
                Ok((b, s)) => {
                    tracing::info!("buildings: {} (getBuildings {new_api}), suggested {:?}", b.len(), s.as_ref().map(|s| &s.name));
                    let v = json!({ "loading": false, "buildings": b, "suggested": s.as_ref().map(|s| json!({ "id": s.id, "name": s.name })) });
                    (b, s, v)
                }
                Err(e) => {
                    tracing::warn!("buildings: {}", short_error(&e));
                    (Vec::new(), None, json!({ "loading": false, "buildings": [], "suggested": null, "error": short_error(&e) }))
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().buildings = list;
                this.as_mut().rust_mut().buildings_suggested = suggested;
                this.as_mut().set_buildings_json(QString::from(v.to_string().as_str()))
            });
        });
    }

    pub fn building_options(
        &self,
        query: &QString,
        office_id: &QString,
        office_name: &QString,
    ) -> QString {
        use teams_cli::api::places::{Building, matching, suggested};
        let all = matching(&query.to_string(), &self.rust().buildings);
        let office = Building {
            id: office_id.to_string(),
            name: office_name.to_string(),
            ..Default::default()
        };
        let pick = |b: &&Building| json!({ "id": b.id, "name": b.name });
        let sug: Vec<_> = suggested(
            self.rust().buildings_suggested.as_ref(),
            Some(&office),
            &all,
        )
        .iter()
        .map(pick)
        .collect();
        QString::from(
            json!({ "suggested": sug, "all": all.iter().map(pick).collect::<Vec<_>>() })
                .to_string()
                .as_str(),
        )
    }

    pub fn load_premium(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let (v, user, marks) = premium_view(&teams_cli::auth::token_hosts::http_client()).await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().keep_premium_marks(user, marks);
                this.as_mut()
                    .set_premium_json(QString::from(v.to_string().as_str()))
            });
        });
    }

    /// The marks Teams would write for the pill now computed: kept once
    /// QML shows the pill (Teams' TeamsPremiumTitleBar writes them when it
    /// renders, which it doesn't in a narrow window or in its first two
    /// minutes).
    pub(super) fn keep_premium_marks(
        mut self: Pin<&mut Self>,
        user: String,
        marks: api::premium::EntryMarks,
    ) {
        let pending = (!user.is_empty() && marks != premium_marks(&user)).then_some((user, marks));
        self.as_mut().rust_mut().premium_pending_marks = pending;
    }

    pub fn premium_pill_shown(mut self: Pin<&mut Self>) {
        if let Some((user, mut marks)) = self.as_mut().rust_mut().premium_pending_marks.take() {
            // A promo's first view is when the pill shows (Teams writes it
            // as it renders), not when the entry was read.
            let saved = premium_marks(&user);
            let now = jiff::Timestamp::now().to_string();
            if saved.first_view_post.is_none() && marks.first_view_post.is_some() {
                marks.first_view_post = Some(now.clone());
            }
            if saved.first_view_pre.is_none() && marks.first_view_pre.is_some() {
                marks.first_view_pre = Some(now);
            }
            save_premium_marks(&user, &marks);
        }
    }

    pub fn start_premium_trial(mut self: Pin<&mut Self>) {
        let mut v: serde_json::Value = serde_json::from_str(&self.rust().premium_json.to_string())
            .unwrap_or_else(|_| json!({}));
        v["starting"] = json!(true);
        v["error"] = serde_json::Value::Null;
        self.as_mut()
            .set_premium_json(QString::from(v.to_string().as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            // Teams: acquire (the trial comes back setting up, state 0),
            // then ask for it until it is active (state 1), then refresh
            // the licence (authz).
            let result = async {
                let first = api::premium::acquire(&http).await?;
                let mut entity = first
                    .get("lowFrictionEntityDetails")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null);
                for _ in 0..60 {
                    if api::premium::entity_state(&entity) == Some(1) {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                    if let Some(e) = api::premium::entity(&http).await? {
                        entity = e;
                    }
                }
                anyhow::ensure!(
                    api::premium::entity_state(&entity) == Some(1),
                    "The trial didn't become active"
                );
                let _ = api::ecs::refresh_license().await;
                anyhow::Ok(premium_view(&http).await)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let mut v: serde_json::Value =
                    serde_json::from_str(&this.rust().premium_json.to_string())
                        .unwrap_or_else(|_| json!({}));
                v["starting"] = json!(false);
                match result {
                    Ok((view, user, marks)) => {
                        this.as_mut().keep_premium_marks(user, marks);
                        v = view;
                        v["started"] = json!(true);
                    }
                    Err(e) => v["error"] = json!(short_error(&e)),
                }
                this.as_mut()
                    .set_premium_json(QString::from(v.to_string().as_str()));
            });
        });
    }

    pub fn cancel_premium_trial(mut self: Pin<&mut Self>) {
        let mut v: serde_json::Value = serde_json::from_str(&self.rust().premium_json.to_string())
            .unwrap_or_else(|_| json!({}));
        v["canceling"] = json!(true);
        v["error"] = serde_json::Value::Null;
        self.as_mut()
            .set_premium_json(QString::from(v.to_string().as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            // Then Teams' entry as it now stands (the licence asked again).
            let result = match api::premium::cancel(&http).await {
                Ok(()) => {
                    let _ = api::ecs::refresh_license().await;
                    Ok(premium_view(&http).await)
                }
                Err(e) => Err(e),
            };
            let _ = qt.queue(move |mut this| {
                let mut v: serde_json::Value =
                    serde_json::from_str(&this.rust().premium_json.to_string())
                        .unwrap_or_else(|_| json!({}));
                v["canceling"] = json!(false);
                match result {
                    Ok((view, user, marks)) => {
                        this.as_mut().keep_premium_marks(user, marks);
                        v = view;
                        v["canceled"] = json!(true);
                    }
                    Err(e) => v["cancelError"] = json!(short_error(&e)),
                }
                this.as_mut()
                    .set_premium_json(QString::from(v.to_string().as_str()));
            });
        });
    }

    pub fn capture_path(&self, name: &QString) -> QString {
        let name = name.to_string();
        if name.contains('/') || name.starts_with('.') {
            return QString::default();
        }
        capture_dir()
            .map(|d| QString::from(d.join(name).to_string_lossy().as_ref()))
            .unwrap_or_default()
    }

    pub fn office_app_name(self: Pin<&mut Self>) -> QString {
        QString::from(
            office_app()
                .map(|(_, name)| name)
                .unwrap_or_default()
                .as_str(),
        )
    }

    pub fn send_files(self: Pin<&mut Self>, paths: &QString, text: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.send_files_in(chat_id.clone(), chat_id, paths, text, None);
    }

    pub fn send_files_html(self: Pin<&mut Self>, paths: &QString, editor_html: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        let html = editor_html.to_string();
        self.send_files_in(
            chat_id.clone(),
            chat_id,
            paths,
            &QString::default(),
            Some(FilesText {
                html,
                media: Vec::new(),
                quote: None,
            }),
        );
    }

    /// Files into a thread window's thread: uploaded to the channel's
    /// folder, sent as a reply.
    pub fn send_thread_files(
        self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        paths: &QString,
        text: &QString,
    ) {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let thread = format!("{channel};messageid={root}");
        self.send_files_in(channel, thread, paths, text, None);
    }

    /// Files into a post's thread with the reply box's formatted text (its
    /// mentions, emoticons and pictures too), as Teams' Reply in thread
    /// sends them.
    pub fn send_thread_files_html(
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        paths: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        // Pasted pictures and captioned stickers go to the media store first.
        let (paths_in, html_in) = (paths.to_string(), editor_html.to_string());
        let (channel_in, root_in, quote_in) =
            (channel.clone(), root.clone(), quote_json.to_string());
        // (Its delivery option waits with it.)
        let importance = self.rust().next_importance.clone();
        if self.as_mut().upload_compose_pictures(
            channel.clone(),
            media.clone(),
            move |mut this, media| {
                let json = serde_json::to_string(&media).unwrap_or_default();
                this.as_mut().rust_mut().next_importance = importance;
                this.send_thread_files_html(
                    &QString::from(channel_in.as_str()),
                    &QString::from(root_in.as_str()),
                    &QString::from(paths_in.as_str()),
                    &QString::from(html_in.as_str()),
                    &QString::from(json.as_str()),
                    &QString::from(quote_in.as_str()),
                );
            },
        ) {
            return;
        }
        // (A message with files carries its pictures in its HTML only; the
        // references set for them mustn't go with the next message.)
        self.as_mut().rust_mut().next_ams_refs.clear();
        self.as_mut().rust_mut().next_blur_hash.clear();
        let thread = format!("{channel};messageid={root}");
        self.send_files_in(
            channel,
            thread,
            paths,
            &QString::default(),
            Some(FilesText {
                html: editor_html.to_string(),
                media,
                quote: serde_json::from_str(&quote_json.to_string()).ok(),
            }),
        );
    }

    /// Upload `paths` for `chat_id`'s files and send them, with `text`, to
    /// `conversation`.
    pub(super) fn send_files_in(
        mut self: Pin<&mut Self>,
        chat_id: String,
        conversation: String,
        paths: &QString,
        text: &QString,
        editor_html: Option<FilesText>,
    ) {
        let text = text.to_string();
        // Formatted text (the compose box's HTML) goes as Teams HTML, with
        // its mentions and the delivery option set for this message.
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        // (A quoted message goes first, as Teams' reply with a quote.)
        let rich = editor_html
            .filter(|t| !t.html.trim().is_empty() || t.quote.is_some())
            .map(|t| {
                let (html, mentions) = api::messages::teams_html_with_media(&t.html, &t.media);
                let html = match &t.quote {
                    Some(q) => format!("{}{html}", api::messages::quote_html(q)),
                    None => html,
                };
                let mentions = if mentions.is_empty() {
                    String::new()
                } else {
                    serde_json::to_string(&mentions).unwrap_or_default()
                };
                (html, mentions)
            });
        // Each line is a local path (file:// tolerated) or, for a file
        // picked from OneDrive or SharePoint, "cloud:" and its CloudFile.
        #[allow(
            clippy::large_enum_variant,
            reason = "a short list of picked files, read once"
        )]
        enum Part {
            Local(std::path::PathBuf),
            Cloud(api::cloud_attach::CloudFile),
            // A personal account's Reshare older file instead: the older
            // file of that name in its chat files, by Graph id.
            Reshare(String),
        }
        let parts: Vec<Part> = paths
            .to_string()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .filter_map(|l| {
                if let Some(j) = l.strip_prefix("cloud:") {
                    return serde_json::from_str(j).ok().map(Part::Cloud);
                }
                if let Some(j) = l.strip_prefix("reshare:") {
                    let v: serde_json::Value = serde_json::from_str(j).ok()?;
                    return v["id"]
                        .as_str()
                        .filter(|i| !i.is_empty())
                        .map(|i| Part::Reshare(i.to_string()));
                }
                Some(Part::Local(crate::link_gate::file_url_to_path(l)))
            })
            .collect();
        if chat_id.is_empty() || parts.is_empty() {
            return;
        }
        self.as_mut().set_busy(true);
        let names: Vec<String> = parts
            .iter()
            .filter_map(|p| match p {
                Part::Local(p) => p.file_name().and_then(|n| n.to_str()).map(str::to_string),
                Part::Cloud(_) | Part::Reshare(_) => None,
            })
            .collect();
        let shared: Vec<String> = parts
            .iter()
            .filter_map(|p| {
                if let Part::Cloud(f) = p {
                    Some(f.name.clone())
                } else {
                    None
                }
            })
            .collect();
        if !names.is_empty() {
            self.as_mut().set_status_text(QString::from(
                tr("Uploading %1").replace("%1", &names.join(", ")).as_str(),
            ));
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let mut files = Vec::new();
                for p in &parts {
                    files.push(match p {
                        Part::Local(p) => api::files::upload_for_chat(&client, &chat_id, p).await?,
                        // Shared with the chat as Teams does (a channel
                        // post invites no one).
                        Part::Cloud(f) => {
                            api::cloud_attach::send_record(&client, &conversation, f).await?
                        }
                        Part::Reshare(id) => {
                            api::personal_files::reshare_record(&client, id).await?
                        }
                    });
                }
                match &rich {
                    Some((html, mentions)) => {
                        api::files::send_html_with_files_as(
                            &client,
                            &conversation,
                            html,
                            files,
                            &importance,
                            mentions,
                        )
                        .await
                    }
                    None if !importance.is_empty() => {
                        api::files::send_with_files_marked(
                            &client,
                            &conversation,
                            &text,
                            files,
                            &importance,
                        )
                        .await
                    }
                    None => api::files::send_with_files(&client, &conversation, &text, files).await,
                }
            }
            .await;
            let sent_to = chat_id.clone();
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_busy(false);
                match result {
                    Ok(()) => {
                        this.as_mut().set_status_text(QString::default());
                        this.as_mut().reload_where(&sent_to);
                        // Teams' toast after sending a cloud file.
                        if let Some(name) = shared.first() {
                            this.as_mut()
                                .toast(&tr("You've shared %1").replace("%1", name), "success");
                        }
                    }
                    // A full OneDrive: Teams free's compose banner.
                    Err(e) if api::personal_files::is_storage_full(&e) => {
                        this.as_mut().set_status_text(QString::default());
                        FILES.with(|f| {
                            f.drive_action_done(
                                QString::from("personal-storage-full"),
                                QString::from(json!({ "chat": sent_to }).to_string().as_str()),
                                QString::default(),
                            )
                        });
                    }
                    Err(e) => this
                        .as_mut()
                        .set_status_text(QString::from(short_error(&e).as_str())),
                }
            });
        });
    }

    pub fn send_rich(self: Pin<&mut Self>, editor_html: &QString) {
        self.send_rich_media(editor_html, &QString::default());
    }

    /// Captioned stickers are pictures we drew, and pasted pictures are the
    /// clipboard's: they go to the media store (for `chat_id`) before the
    /// message. When the box holds any, they are uploaded and `then` runs
    /// with them resolved (Teams' amsreferences and BlurHash set for the
    /// next message), and this answers true; else false and the caller
    /// sends at once.
    pub(super) fn upload_compose_pictures<F>(
        self: Pin<&mut Self>,
        chat_id: String,
        mut media: Vec<api::messages::ComposeMedia>,
        then: F,
    ) -> bool
    where
        F: FnOnce(Pin<&mut Self>, Vec<api::messages::ComposeMedia>) + Send + 'static,
    {
        let pending = |m: &api::messages::ComposeMedia| {
            (m.kind == "image" || m.kind == "pasted") && m.id.is_empty()
        };
        if !media.iter().any(pending) {
            return false;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let base = client.ams_url().context("No media store address")?;
                let mut hashes = Vec::new();
                for m in media.iter_mut().filter(|m| pending(m)) {
                    let path = crate::link_gate::file_url_to_path_string(&m.path);
                    let bytes = std::fs::read(&path).context("Reading the picture")?;
                    m.file_size = bytes.len() as u64;
                    let pasted = m.kind == "pasted";
                    let id = client
                        .ams_upload_image(
                            &chat_id,
                            bytes,
                            if pasted { "image.png" } else { "sticker.png" },
                        )
                        .await?;
                    m.url = format!("{base}/v1/objects/{id}/views/imgo");
                    if pasted && let Some(h) = picture_blur_hash(&path) {
                        hashes.push((h, id.clone()));
                    }
                    m.id = id;
                    let _ = std::fs::remove_file(&path);
                }
                anyhow::Ok((media, hashes))
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok((media, hashes)) => {
                    // Teams lists the pasted pictures in amsreferences
                    // with their BlurHash.
                    let pasted: Vec<String> = media
                        .iter()
                        .filter(|m| m.kind == "pasted")
                        .map(|m| m.id.clone())
                        .collect();
                    if !pasted.is_empty() {
                        this.as_mut().rust_mut().next_ams_refs = pasted;
                        this.as_mut().rust_mut().next_blur_hash = hashes;
                    }
                    then(this, media);
                }
                Err(e) => this.as_mut().set_status_text(QString::from(
                    tr("Couldn't send the picture: %1")
                        .replace("%1", &short_error(&e))
                        .as_str(),
                )),
            });
        });
        true
    }

    pub fn send_rich_media(mut self: Pin<&mut Self>, editor_html: &QString, media_json: &QString) {
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let chat_id = self.rust().current_chat_id.to_string();
        let html_in = editor_html.to_string();
        if self
            .as_mut()
            .upload_compose_pictures(chat_id, media.clone(), move |this, media| {
                let json = serde_json::to_string(&media).unwrap_or_default();
                this.send_rich_media(
                    &QString::from(html_in.as_str()),
                    &QString::from(json.as_str()),
                );
            })
        {
            return;
        }
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let chat_id = self.rust().current_chat_id.to_string();
        // A Loop component goes even without text.
        if chat_id.is_empty() || (html.trim().is_empty() && self.rust().next_loop.is_none()) {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        self.enqueue_with(chat_id, html, mentions);
    }

    pub fn refresh_receipts(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let shown = self.rust().messages_json.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let horizon = async {
                let client = TeamsClient::new().await?;
                api::messages::peer_read_horizon(&client, &chat_id).await
            }
            .await;
            let horizon = match horizon {
                Ok(h) => h,
                Err(e) => {
                    tracing::debug!("read horizons unavailable: {}", short_error(&e));
                    return;
                }
            };
            let Ok(mut timeline) = serde_json::from_str::<Vec<api::messages::MessageView>>(&shown)
            else {
                return;
            };
            api::messages::apply_seen(&mut timeline, horizon);
            let Ok(json) = serde_json::to_string(&timeline) else {
                return;
            };
            if json == shown {
                return;
            }
            tracing::info!("read receipts changed");
            let _ = qt.queue(move |mut this| {
                // The kept timeline too: a message shown from a push
                // redraws from it (TASK-0546).
                if let Some(t) = server_timelines().lock().unwrap().get_mut(&chat_id) {
                    api::messages::apply_seen(t, horizon);
                }
                // Only if the same chat is still open and unchanged meanwhile.
                if this.rust().current_chat_id.to_string() == chat_id
                    && this.rust().messages_json.to_string() == shown
                {
                    this.as_mut()
                        .set_messages_json(QString::from(json.as_str()));
                }
            });
        });
    }

    pub fn resolve_names(self: Pin<&mut Self>, mris_json: &QString) {
        let known: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&core_people_names_json()).unwrap_or_default();
        let mris: Vec<String> = serde_json::from_str::<Vec<String>>(&mris_json.to_string())
            .unwrap_or_default()
            .into_iter()
            .filter(|m| !known.contains_key(m))
            .collect();
        if mris.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let found = async {
                let client = TeamsClient::new().await?;
                api::directory::short_profiles(&client, &mris).await
            }
            .await;
            match found {
                Ok(found) if !found.is_empty() => {
                    let _ = qt.queue(move |mut this| {
                        let mut map: serde_json::Map<String, serde_json::Value> =
                            serde_json::from_str(&core_people_names_json()).unwrap_or_default();
                        for (mri, name) in found {
                            map.insert(mri, json!(name));
                        }
                        let text = serde_json::Value::Object(map).to_string();
                        this.as_mut()
                            .set_people_names_json(QString::from(text.as_str()));
                        // A recording's starter who isn't in the meeting.
                        CALL.with(|mut c| {
                            if !c.rust().processing.indicator_state().is_empty() {
                                c.as_mut().show_recording_indicator();
                            }
                        });
                    });
                }
                Ok(_) => {}
                Err(e) => tracing::warn!("names: {}", short_error(&e)),
            }
        });
    }

    pub fn recorder_file(self: Pin<&mut Self>, name: &QString) -> QString {
        let name = name.to_string();
        let safe = std::path::Path::new(&name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("recording")
            .to_string();
        let Some(base) = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
        else {
            return QString::default();
        };
        let dir = base.join("ost").join("recordings");
        if std::fs::create_dir_all(&dir).is_err() {
            return QString::default();
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
        }
        QString::from(dir.join(safe).display().to_string().as_str())
    }

    pub fn remove_recorder_file(self: Pin<&mut Self>, path: &QString) {
        // Only the recorder's own files (as the file system resolves the
        // path: no `..` or link out of its folder).
        if let Some(path) = file_inside(&path.to_string(), recordings_dir()) {
            let _ = std::fs::remove_file(path);
        }
    }

    pub fn save_recording(self: Pin<&mut Self>, path: &QString) {
        // Only a recording of the recorder's own.
        let Some(src) = file_inside(&path.to_string(), recordings_dir()) else {
            tracing::warn!("save recording: not one of the recorder's files");
            return;
        };
        let Some(dir) = download_dir() else { return };
        // Opened here, read and written on a worker (review H-4: tens of
        // MB on the GUI thread): the recorder may remove its file right
        // after this call, and the open file stays readable.
        let file = std::fs::File::open(&src);
        let qt = self.qt_thread();
        runtime().spawn_blocking(move || {
            let msg = match file
                .and_then(|mut f| {
                    let mut b = Vec::new();
                    std::io::Read::read_to_end(&mut f, &mut b).map(|_| b)
                })
                .map_err(anyhow::Error::from)
                .and_then(|b| api::files::save_unique(&dir, RECORDING_DOWNLOAD_NAME, &b))
            {
                Ok(p) => tr("Saved %1 to %2")
                    .replace(
                        "%1",
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or(RECORDING_DOWNLOAD_NAME),
                    )
                    .replace("%2", &dir.display().to_string()),
                Err(e) => short_error(&e),
            };
            let _ = qt.queue(move |_| core_status(QString::from(msg.as_str())));
        });
    }
}
