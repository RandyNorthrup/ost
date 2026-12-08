//! The Chat domain (docs/desktop-backend.md): search (the top box's
//! suggestions, the results page, find in a chat), people (pickers, the
//! new chat's suggestions, Go to, contacts). QML: `chatBackend` (Main.qml).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// Find in chat's results: {key, loading, error, total, more,
        /// terms, hits: [{id, parent_id, sender_mri, sender_name,
        /// sender_mail, time, text, file_name, file_type, url}]}.
        #[qproperty(QString, find_json)]
        /// The search results page: {key, tab, loading, error, page:
        /// {order, terms, messages, files, images, chats, channels, people,
        /// events, …}} (api::search::Page).
        #[qproperty(QString, search_page_json)]
        /// The search page's In ▾ suggestions: {keyword, groups: [{type,
        /// items: [{name, thread, group, team, kind}]}]}.
        #[qproperty(QString, search_in_json)]
        /// Find in channel's From filter matches: {keyword, people: [{mri,
        /// name, mail}]}.
        #[qproperty(QString, find_people_json)]
        #[qproperty(QString, contacts_json)]
        #[qproperty(bool, contacts_busy)]
        /// People search results for the new-chat picker, as JSON.
        #[qproperty(QString, people_json)]
        /// The new chat form's suggestions, as Teams' people picker lists
        /// them: {query, items: [{id, name, sub, guest, upn}]} (Teams' top-N
        /// people before anything is typed, else its search).
        #[qproperty(QString, new_chat_people_json)]
        /// The title bar search's suggestions (Teams' powerbar): {query,
        /// groups: [{id, title, items}]} (teams_cli::api::autosuggest).
        #[qproperty(QString, suggest_json)]
        /// Your affinity with your chats, channels and teams, for Teams'
        /// go-to ranking: {scores: {thread: 0…1}, means: {UCMean, UGCMean,
        /// UTMean}} (api::autosuggest::affinity_scores).
        #[qproperty(QString, goto_affinity_json)]
        /// Go-to's top people: Teams' stored top-N in ItemRank order
        /// (api::search::goto_people), [{kind, oid, mri, name, sub, upn, rank}].
        #[qproperty(QString, goto_people_json)]
        /// Chat ▸ Reminders: your reminders (quick_views::ReminderItem
        /// rows, open ones first), "" until read.
        #[qproperty(QString, reminders_json)]
        /// The Activity feed (ActivityItem list, newest first).
        #[qproperty(QString, activity_json)]
        /// Unread Activity items, for the rail badge.
        #[qproperty(i32, activity_unread)]
        type ChatBackend = super::ChatRust;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        /// Search a chat or channel as Teams' Find in chat: `filters_json`
        /// is {files, start, end, attachment, mentions, from_mail,
        /// from_oid}; `from` the first result (25 a page, appended).
        /// Results land in find_json under `key`.
        #[qinvokable]
        fn find_in_chat(
            self: Pin<&mut ChatBackend>,
            key: &QString,
            thread: &QString,
            keywords: &QString,
            filters_json: &QString,
            from: i32,
        );
        /// Search as Teams' results page: `tab` (api::search::TABS),
        /// `filters_json` (api::search::Filters); `from` pages Messages and
        /// Files (appended). Results land in search_page_json under `key`.
        #[qinvokable]
        fn search_page(
            self: Pin<&mut ChatBackend>,
            key: &QString,
            tab: &QString,
            keywords: &QString,
            filters_json: &QString,
            from: i32,
        );
        /// In ▾'s suggestions (chats, channels, teams) for `keyword`.
        #[qinvokable]
        fn search_in_suggest(self: Pin<&mut ChatBackend>, keyword: &QString);
        /// Find in channel's From filter: the channel's people matching
        /// `keyword`, into find_people_json ([{mri, name, mail}]).
        #[qinvokable]
        fn find_people(self: Pin<&mut ChatBackend>, channel: &QString, keyword: &QString);
        /// Search the directory for the new-chat picker.
        #[qinvokable]
        fn search_people(self: Pin<&mut ChatBackend>, query: &QString);
        /// The title bar search's suggestions for `query` ("" when the box
        /// is focused with nothing typed) into suggest_json.
        #[qinvokable]
        fn search_suggest(self: Pin<&mut ChatBackend>, query: &QString);
        /// The suggestions for a scoped or KQL box, or go-to mode
        /// (api::autosuggest::kql_request's spec as JSON, with `key`, the
        /// answer's `query`) into suggest_json.
        #[qinvokable]
        fn search_suggest_kql(self: Pin<&mut ChatBackend>, spec: &QString);
        /// Read your affinity scores into goto_affinity_json (go-to mode;
        /// once a day, as Teams keeps them).
        #[qinvokable]
        fn load_goto_affinity(self: Pin<&mut ChatBackend>);
        /// Read Teams' stored top-N people into goto_people_json (go-to
        /// mode; the store is read again once it is a day old).
        #[qinvokable]
        fn load_goto_people(self: Pin<&mut ChatBackend>);
        /// As search_people, with you among the results (the status
        /// message picker).
        #[qinvokable]
        fn search_people_with_me(self: Pin<&mut ChatBackend>, query: &QString);
        /// The new chat form's suggestions for `query` ("" before anything
        /// is typed) into new_chat_people_json.
        #[qinvokable]
        fn new_chat_people(self: Pin<&mut ChatBackend>, query: &QString);
        /// People: load your contacts and categories into contacts_json.
        #[qinvokable]
        fn contacts_load(self: Pin<&mut ChatBackend>);
        /// People: add a contact (NewContact as JSON).
        #[qinvokable]
        fn contacts_add(self: Pin<&mut ChatBackend>, contact_json: &QString);
        /// People: mark a contact as a favorite, or not (the contact as
        /// JSON: its id, mri and email).
        #[qinvokable]
        fn contacts_favorite(self: Pin<&mut ChatBackend>, contact_json: &QString, on: bool);
        /// People: delete a contact.
        #[qinvokable]
        fn contacts_delete(self: Pin<&mut ChatBackend>, id: &QString);
        /// People: one of the People app's changes, as Teams makes them
        /// ("add" a picked person or number, "edit", "favorite",
        /// "speedDial", "category"); the list reloads with Teams' notice.
        #[qinvokable]
        fn contacts_op(self: Pin<&mut ChatBackend>, op: &QString, json: &QString);
        /// People (a personal account): copy your Invite to Teams link.
        #[qinvokable]
        fn people_invite_link(self: Pin<&mut ChatBackend>);
        /// Set (or move) your reminder on a message, due at `due_ms` (Teams'
        /// Remind me); `reply_chain` is a channel reply's post ("" else).
        #[qinvokable]
        fn set_message_reminder(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            reply_chain: &QString,
            due_ms: f64,
        );
        /// Remove your reminder on a message (Teams' Remove reminder).
        #[qinvokable]
        fn remove_message_reminder(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            reply_chain: &QString,
        );
        /// Load the Activity feed.
        #[qinvokable]
        fn load_activity(self: Pin<&mut ChatBackend>);
        /// Read your reminders (Chat ▸ Reminders) into remindersJson; a
        /// reminder that has come due since shows Teams' "Reminder due"
        /// banner.
        #[qinvokable]
        fn load_reminders(self: Pin<&mut ChatBackend>);
        /// A Reminders row's actions, by its message: set (or move) the
        /// due time, mark it completed, or remove it.
        #[qinvokable]
        fn set_reminder_at(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
            due_ms: f64,
        );
        #[qinvokable]
        fn complete_reminder(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
        );
        #[qinvokable]
        fn remove_reminder_at(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
        );
        /// A Reminders row's Save / Unsave this message (by its message,
        /// which need not be loaded): the row and any shown copy flip at
        /// once and go back if the save fails.
        #[qinvokable]
        fn set_saved_at(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
            save: bool,
        );
        /// The Activity view is showing: mark the feed read, as Teams does.
        #[qinvokable]
        fn mark_activity_read(self: Pin<&mut ChatBackend>);
        /// An Activity item was opened: it stops being bold.
        #[qinvokable]
        fn mark_activity_item_read(self: Pin<&mut ChatBackend>, id: &QString);
        /// A Reminder due notification was clicked: open Chat ▸ Reminders.
        #[qsignal]
        fn reminders_requested(self: Pin<&mut ChatBackend>);
    }

    impl cxx_qt::Threading for ChatBackend {}
    impl cxx_qt::Constructor<()> for ChatBackend {}
}

use super::*;

domain::domain_slot!(CHAT, qobject::ChatBackend);

// Plain accessors for code outside the domain (Qt thread).
pub(crate) fn activity_json() -> QString {
    CHAT.with(|o| o.activity_json().clone()).unwrap_or_default()
}
pub(crate) fn reminders_requested() {
    CHAT.with(|o| o.reminders_requested());
}

#[derive(Default)]
pub struct ChatRust {
    find_json: QString,
    search_page_json: QString,
    search_in_json: QString,
    search_page_key: String,
    find_people_json: QString,
    /// The search Find in chat shows (newer searches drop older replies).
    find_key: String,
    contacts_json: QString,
    contacts_busy: bool,
    people_json: QString,
    new_chat_people_json: QString,
    new_chat_people_generation: u64,
    suggest_json: QString,
    suggest_generation: u64,
    goto_affinity_json: QString,
    goto_people_json: QString,
    /// When goto_affinity_json was last asked for.
    goto_affinity_at: Option<std::time::Instant>,
    people_query_generation: u64,
    reminders_json: QString,
    /// Reminders already due at the last read (no second banner), and
    /// when each was last set here (Teams skips a banner within 60 s).
    reminders_due_seen: HashSet<String>,
    /// Reminders rows' saves still on their way (message id → saved), so
    /// a read of the reminders meanwhile doesn't put the old mark back.
    reminders_saving: HashMap<String, bool>,
    activity_json: QString,
    activity_unread: i32,
    reminders_set_at: HashMap<String, i64>,
}

impl Drop for ChatRust {
    fn drop(&mut self) {
        CHAT.unregister();
    }
}

impl cxx_qt::Constructor<()> for qobject::ChatBackend {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> ChatRust {
        ChatRust::default()
    }

    fn initialize(self: Pin<&mut Self>, _: ()) {
        CHAT.register(self);
    }
}

impl qobject::ChatBackend {
    pub fn search_suggest(mut self: Pin<&mut Self>, query: &QString) {
        let q = query.to_string();
        let generation = self.rust().suggest_generation + 1;
        self.as_mut().rust_mut().suggest_generation = generation;
        let me = api::autosuggest::Me {
            oid: String::new(),
            mri: core_get(|b| b.user_mri().clone()).to_string(),
            mail: core_get(|b| b.user_mail().clone()).to_string(),
            name: core_get(|b| b.user_name().clone()).to_string(),
        };
        let qt = self.qt_thread();
        // Show what's in hand (a newer query since drops it).
        let publish = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                            q: String,
                            groups: Vec<serde_json::Value>| {
            let _ = qt.queue(move |mut this| {
                if this.rust().suggest_generation == generation {
                    let v = json!({ "query": q, "groups": groups });
                    this.as_mut()
                        .set_suggest_json(QString::from(v.to_string().as_str()));
                }
            });
        };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::autosuggest::Me {
                    oid: client.object_id().unwrap_or_default(),
                    ..me
                };
                let tenant = client.tenant_id().unwrap_or_default();
                let empty = q.trim().is_empty();
                // Nothing typed: the People row is Teams' top-N people.
                let (reply, people) = if empty {
                    let (r, p) = tokio::join!(
                        api::autosuggest::fetch("", &me, &tenant),
                        api::search::zero_state_people(&me.oid, &me.mail, &me.name)
                    );
                    (r?, p.unwrap_or_default())
                } else {
                    (
                        api::autosuggest::fetch(q.trim(), &me, &tenant).await?,
                        Vec::new(),
                    )
                };
                let names = suggest_names(&client, &reply).await;
                let mut groups = api::autosuggest::arrange(&reply, q.trim(), &me, people, &names);
                // The service's groups at once; the pictures and Viva
                // Engage's communities follow.
                publish(&qt, q.clone(), groups.clone());
                if empty {
                    return anyhow::Ok(());
                }
                let ams = client
                    .ams_url()
                    .unwrap_or_else(|| "https://us-api.asm.skype.com".into());
                for g in groups.iter_mut().filter(|g| g["id"] == "IMAGES") {
                    for it in g["items"].as_array_mut().into_iter().flatten() {
                        let id = it["ams"].as_str().unwrap_or_default().to_string();
                        if !image_cache_id_ok(&id) {
                            continue;
                        }
                        let img = api::messages::InlineImage {
                            url: format!("{ams}/v1/objects/{id}/views/imgo"),
                            id,
                            width: 0,
                            height: 0,
                            local_path: String::new(),
                        };
                        if let Ok(Ok(path)) = tokio::time::timeout(
                            std::time::Duration::from_secs(5),
                            cached_image(&client, &img),
                        )
                        .await
                        {
                            it["src"] = json!(format!("file://{}", path.display()));
                        }
                    }
                }
                // Communities last, as Teams lists them.
                if let Ok(Ok(hits)) = tokio::time::timeout(
                    std::time::Duration::from_secs(5),
                    api::search::communities(q.trim()),
                )
                .await
                    && let Some(g) = api::autosuggest::communities_group(&hits)
                {
                    groups.push(g);
                }
                publish(&qt, q.clone(), groups);
                anyhow::Ok(())
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("search suggestions failed: {}", short_error(&e));
            }
        });
    }

    pub fn search_suggest_kql(mut self: Pin<&mut Self>, spec: &QString) {
        let spec: serde_json::Value = serde_json::from_str(&spec.to_string()).unwrap_or_default();
        let key = spec["key"].as_str().unwrap_or_default().to_string();
        let generation = self.rust().suggest_generation + 1;
        self.as_mut().rust_mut().suggest_generation = generation;
        let me = api::autosuggest::Me {
            oid: String::new(),
            mri: core_get(|b| b.user_mri().clone()).to_string(),
            mail: core_get(|b| b.user_mail().clone()).to_string(),
            name: core_get(|b| b.user_name().clone()).to_string(),
        };
        let qt = self.qt_thread();
        // Show what's in hand (a newer box since drops it).
        let publish = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                            v: serde_json::Value| {
            let _ = qt.queue(move |mut this| {
                if this.rust().suggest_generation == generation {
                    this.as_mut()
                        .set_suggest_json(QString::from(v.to_string().as_str()));
                }
            });
        };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::autosuggest::Me {
                    oid: client.object_id().unwrap_or_default(),
                    ..me
                };
                let tenant = client.tenant_id().unwrap_or_default();
                let reply = api::autosuggest::fetch_kql(&spec, &me, &tenant).await?;
                let names = suggest_names(&client, &reply).await;
                let mut v = api::autosuggest::arrange_kql(&reply, &spec, &me, &names);
                v["query"] = json!(key);
                // The suggestions at once; a scoped Images answer's pictures
                // follow (as Recent images').
                publish(&qt, v.clone());
                // Fewer than the Messages pill's ten: the search service's
                // messages after them, as Teams backfills.
                if api::autosuggest::wants_backfill(&spec, &v) {
                    let reply = api::autosuggest::fetch_backfill(
                        &spec,
                        &me.oid,
                        &tenant,
                        &api::find::local_timezone(),
                    )
                    .await?;
                    let extra = api::autosuggest::backfill_messages(&reply, &me, &names);
                    tracing::debug!(
                        "message backfill: {} from the search service ({})",
                        extra.len(),
                        reply["EntitySets"][0]["ResultSets"][0]["Total"]
                    );
                    api::autosuggest::merge_backfill(&mut v, extra);
                    publish(&qt, v.clone());
                }
                if spec["scope"] == "images" {
                    let ams = client
                        .ams_url()
                        .unwrap_or_else(|| "https://us-api.asm.skype.com".into());
                    for g in v["groups"].as_array_mut().into_iter().flatten() {
                        for it in g["items"].as_array_mut().into_iter().flatten() {
                            let id = it["ams"].as_str().unwrap_or_default().to_string();
                            if !image_cache_id_ok(&id) {
                                continue;
                            }
                            let img = api::messages::InlineImage {
                                url: format!("{ams}/v1/objects/{id}/views/imgo"),
                                id,
                                width: 0,
                                height: 0,
                                local_path: String::new(),
                            };
                            if let Ok(Ok(path)) = tokio::time::timeout(
                                std::time::Duration::from_secs(5),
                                cached_image(&client, &img),
                            )
                            .await
                            {
                                it["src"] = json!(format!("file://{}", path.display()));
                            }
                        }
                    }
                    publish(&qt, v);
                }
                anyhow::Ok(())
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("search suggestions failed: {}", short_error(&e));
            }
        });
    }

    pub fn load_goto_affinity(mut self: Pin<&mut Self>) {
        // Teams keeps the scores a day (its cache expiry).
        if self
            .rust()
            .goto_affinity_at
            .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(86_400))
        {
            return;
        }
        self.as_mut().rust_mut().goto_affinity_at = Some(std::time::Instant::now());
        let upn = core_get(|b| b.user_mail().clone()).to_string();
        let me = api::autosuggest::Me {
            oid: String::new(),
            mri: core_get(|b| b.user_mri().clone()).to_string(),
            mail: upn.clone(),
            name: core_get(|b| b.user_name().clone()).to_string(),
        };
        if upn.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::autosuggest::Me {
                    oid: client.object_id().unwrap_or_default(),
                    ..me
                };
                let tenant = client.tenant_id().unwrap_or_default();
                let reply = api::autosuggest::fetch_affinity(&upn, &me, &tenant).await?;
                tracing::debug!(
                    "go-to affinity reply: {}",
                    reply.to_string().chars().take(600).collect::<String>()
                );
                anyhow::Ok(api::autosuggest::affinity_scores(&reply))
            }
            .await;
            match result {
                Ok(v) => {
                    tracing::info!(
                        "go-to affinity: {} scores",
                        v["scores"].as_object().map_or(0, |o| o.len())
                    );
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_goto_affinity_json(QString::from(v.to_string().as_str()));
                    });
                }
                // (Not asked again today: go-to ranks without them.)
                Err(e) => tracing::warn!("go-to affinity scores failed: {}", short_error(&e)),
            }
        });
    }

    pub fn load_goto_people(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let reply = api::search::top_n_reply(&oid).await?;
                anyhow::Ok(api::search::goto_people(&reply, &oid))
            }
            .await;
            match result {
                Ok(people) => {
                    let v = serde_json::Value::Array(people).to_string();
                    let _ = qt.queue(move |mut this| {
                        if this.rust().goto_people_json.to_string() != v {
                            this.as_mut()
                                .set_goto_people_json(QString::from(v.as_str()));
                        }
                    });
                }
                Err(e) => tracing::warn!("go-to top people failed: {}", short_error(&e)),
            }
        });
    }

    pub fn search_people(self: Pin<&mut Self>, query: &QString) {
        self.search_people_impl(query, false)
    }

    pub fn search_people_with_me(self: Pin<&mut Self>, query: &QString) {
        self.search_people_impl(query, true)
    }

    pub(super) fn search_people_impl(mut self: Pin<&mut Self>, query: &QString, include_me: bool) {
        let q = query.to_string();
        let generation = self.rust().people_query_generation + 1;
        self.as_mut().rust_mut().people_query_generation = generation;
        if q.trim().len() < 2 {
            self.as_mut().set_people_json(QString::from("[]"));
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::directory::search_directory(&client, &q, include_me).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // A newer query has been typed since.
                if this.rust().people_query_generation != generation {
                    return;
                }
                match result {
                    Ok(people) => {
                        let text = serde_json::to_string(&people).unwrap_or_else(|_| "[]".into());
                        this.as_mut().set_people_json(QString::from(text.as_str()));
                    }
                    Err(e) => tracing::warn!("people search failed: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn new_chat_people(mut self: Pin<&mut Self>, query: &QString) {
        let q = query.to_string().trim().to_string();
        let generation = self.rust().new_chat_people_generation + 1;
        self.as_mut().rust_mut().new_chat_people_generation = generation;
        let (my_mail, my_name) = (
            core_get(|b| b.user_mail().clone()).to_string(),
            core_get(|b| b.user_name().clone()).to_string(),
        );
        // Your chats, for Teams' local chat search.
        let mut local: Vec<api::search::LocalChat> = core_get(|b| {
            b.rust()
                .chats
                .iter()
                .map(|c| api::search::LocalChat {
                    id: c["id"].as_str().unwrap_or_default().to_string(),
                    // A named group chat's own name (Teams leaves unnamed ones out).
                    topic: if c["named"].as_bool().unwrap_or(false) {
                        c["name"].as_str().unwrap_or_default().to_string()
                    } else {
                        String::new()
                    },
                    group: c["isGroup"].as_bool().unwrap_or(false),
                    meeting: c["meeting"].as_bool().unwrap_or(false),
                    time: c["time"]
                        .as_str()
                        .and_then(teams_cli::clock::parse_instant)
                        .map(teams_cli::clock::millis)
                        .unwrap_or(0),
                    channel_team: String::new(),
                })
                .collect()
        });
        // And your teams' channels (Teams searches its teams store too).
        let teams: serde_json::Value =
            serde_json::from_str(&core_get(|b| b.teams_json().clone()).to_string())
                .unwrap_or_default();
        let activity = CHANNEL_ACTIVITY
            .lock()
            .map(|m| m.clone())
            .unwrap_or_default();
        for t in teams.as_array().into_iter().flatten() {
            for ch in t["channels"].as_array().into_iter().flatten() {
                let id = ch["id"].as_str().unwrap_or_default().to_string();
                local.push(api::search::LocalChat {
                    time: activity.get(&id).copied().unwrap_or(0),
                    id,
                    topic: ch["name"].as_str().unwrap_or_default().to_string(),
                    channel_team: t["name"].as_str().unwrap_or_default().to_string(),
                    ..Default::default()
                });
            }
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await.ok();
                // A personal account's picker: Teams free's people search
                // and your named group chats (Teams free has no
                // directory, channels or teams).
                if let Some(c) = client.as_ref().filter(|c| c.is_personal()) {
                    let mut items = api::search::personal_people(c, &q).await?;
                    let needle = q.to_lowercase();
                    if !needle.is_empty() {
                        items.extend(
                            local
                                .iter()
                                .filter(|l| l.group && !l.meeting && l.channel_team.is_empty() && l.topic.to_lowercase().contains(&needle))
                                .map(|l| json!({ "kind": "chat", "id": l.id, "name": l.topic, "group": true })),
                        );
                    }
                    return anyhow::Ok(items);
                }
                let me = client.and_then(|c| c.object_id()).unwrap_or_default();
                let items: Vec<serde_json::Value> = if q.is_empty() {
                    api::search::zero_state_people(&me, &my_mail, &my_name).await?
                        .into_iter()
                        .map(|mut p| { p["id"] = p["oid"].clone(); p["kind"] = "person".into(); p })
                        .collect()
                } else {
                    api::search::new_chat_suggestions(&q, &me, &local).await?
                };
                anyhow::Ok(items)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().new_chat_people_generation != generation {
                    return;
                }
                match result {
                    Ok(items) => {
                        // Chats, channels and teams open; people (and lists)
                        // are picked.
                        let items: Vec<serde_json::Value> = items
                            .into_iter()
                            .map(|p| {
                                let kind = p["kind"].as_str().unwrap_or("person").to_string();
                                json!({ "id": p["id"], "name": p["name"], "plain_name": p["plain_name"], "sub": p["sub"], "guest": p["guest"], "upn": p["upn"], "external": p["external"],
                                        "kind": kind, "chat": matches!(kind.as_str(), "chat" | "channel" | "team"), "group": p["group"] })
                            })
                            .collect();
                        let v = json!({ "query": q, "items": items });
                        this.as_mut().set_new_chat_people_json(QString::from(v.to_string().as_str()));
                    }
                    Err(e) => tracing::warn!("new chat suggestions failed: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn find_in_chat(
        mut self: Pin<&mut Self>,
        key: &QString,
        thread: &QString,
        keywords: &QString,
        filters_json: &QString,
        from: i32,
    ) {
        let key = key.to_string();
        let thread = thread.to_string();
        let keywords = keywords.to_string().trim().to_string();
        let filters: api::find::Filters =
            serde_json::from_str(&filters_json.to_string()).unwrap_or_default();
        let from = from.max(0) as usize;
        // Earlier pages stay while the next one loads.
        let mut shown: serde_json::Value =
            serde_json::from_str(&self.rust().find_json.to_string()).unwrap_or_default();
        if from == 0 || shown["key"] != key.as_str() {
            shown = json!({ "key": key, "hits": [], "terms": [], "total": 0, "more": false });
        }
        shown["loading"] = true.into();
        shown["error"] = "".into();
        self.as_mut().rust_mut().find_key = key.clone();
        self.as_mut()
            .set_find_json(QString::from(shown.to_string().as_str()));
        if thread.is_empty()
            || (keywords.is_empty()
                && filters.from_mail.is_empty()
                && filters.start.is_empty()
                && !filters.attachment
                && !filters.mentions)
        {
            shown["loading"] = false.into();
            self.as_mut()
                .set_find_json(QString::from(shown.to_string().as_str()));
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let tenant = client.tenant_id().unwrap_or_default();
                let mut filters = filters;
                // A channel's Files search names its folder.
                if filters.files
                    && thread.ends_with("@thread.tacv2")
                    && filters.channel_path.is_empty()
                {
                    let folder =
                        api::drive::channel_folder(&client, &filters.channel_group, &thread)
                            .await?;
                    filters.channel_path = api::find::folder_path(&folder.web_url);
                }
                api::find::search(
                    &client,
                    &thread,
                    &keywords,
                    &filters,
                    from,
                    &api::find::local_timezone(),
                    &oid,
                    &tenant,
                )
                .await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().find_key != key {
                    return;
                }
                let mut shown = shown;
                shown["loading"] = false.into();
                match result {
                    Ok(found) => {
                        let mut hits = shown["hits"].as_array().cloned().unwrap_or_default();
                        hits.extend(found.hits.iter().map(|h| json!(h)));
                        shown["hits"] = hits.into();
                        shown["total"] = found.total.into();
                        shown["more"] = found.more.into();
                        shown["terms"] = json!(found.terms);
                    }
                    Err(e) => {
                        tracing::warn!("find in chat failed: {}", short_error(&e));
                        shown["error"] = short_error(&e).into();
                    }
                }
                this.as_mut()
                    .set_find_json(QString::from(shown.to_string().as_str()));
            });
        });
    }

    pub fn search_page(
        mut self: Pin<&mut Self>,
        key: &QString,
        tab: &QString,
        keywords: &QString,
        filters_json: &QString,
        from: i32,
    ) {
        let key = key.to_string();
        let tab = tab.to_string();
        let keywords = keywords.to_string().trim().to_string();
        let filters: api::search::Filters =
            serde_json::from_str(&filters_json.to_string()).unwrap_or_default();
        let from = from.max(0) as usize;
        let mut shown: serde_json::Value =
            serde_json::from_str(&self.rust().search_page_json.to_string()).unwrap_or_default();
        if from == 0 || shown["key"] != key.as_str() {
            shown = json!({ "key": key, "tab": tab, "page": null });
        }
        shown["loading"] = true.into();
        shown["error"] = "".into();
        self.as_mut().rust_mut().search_page_key = key.clone();
        self.as_mut()
            .set_search_page_json(QString::from(shown.to_string().as_str()));
        // Nothing typed but the search box's filters (Press Enter to view
        // all files after a from: or filetype: pill): the filters alone.
        let filtered = !filters.person_mail.is_empty()
            || !filters.in_thread.is_empty()
            || !filters.file_type.is_empty()
            || filters.mentions
            || filters.attachment;
        if keywords.is_empty() && !filtered {
            shown["loading"] = false.into();
            self.as_mut()
                .set_search_page_json(QString::from(shown.to_string().as_str()));
            return;
        }
        let qt = self.qt_thread();
        // The service's rows show at once (TASK-0496); the whole messages
        // and pictures replace those rows in place once read, so a later
        // page loaded meanwhile stays.
        let fill_key = key.clone();
        let show = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                         result: anyhow::Result<api::search::Page>| {
            let (key, mut shown) = (key.clone(), shown.clone());
            let _ = qt.queue(move |mut this| {
                if this.rust().search_page_key != key {
                    return;
                }
                shown["loading"] = false.into();
                match result {
                    Ok(page) => {
                        let mut p = json!(page);
                        // More results: the earlier pages stay, the next appended.
                        if from > 0 {
                            for k in ["messages", "files", "images"] {
                                let mut hits = shown["page"][k]["hits"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                hits.extend(p[k]["hits"].as_array().cloned().unwrap_or_default());
                                p[k]["hits"] = hits.into();
                            }
                        }
                        shown["page"] = p;
                    }
                    Err(e) => {
                        tracing::warn!("search failed: {}", short_error(&e));
                        shown["error"] = short_error(&e).into();
                    }
                }
                this.as_mut()
                    .set_search_page_json(QString::from(shown.to_string().as_str()));
            });
        };
        let show_filled = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                                page: api::search::Page| {
            let key = fill_key.clone();
            let _ = qt.queue(move |mut this| {
                if this.rust().search_page_key != key {
                    return;
                }
                let mut shown: serde_json::Value =
                    serde_json::from_str(&this.rust().search_page_json.to_string())
                        .unwrap_or_default();
                if !fill_search_rows(&mut shown, &json!(page)) {
                    return;
                }
                this.as_mut()
                    .set_search_page_json(QString::from(shown.to_string().as_str()));
            });
        };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let tenant = client.tenant_id().unwrap_or_default();
                let page = api::search::search(
                    &tab,
                    &keywords,
                    &filters,
                    from,
                    &api::find::local_timezone(),
                    &oid,
                    &tenant,
                )
                .await?;
                anyhow::Ok((client, page))
            }
            .await;
            let (client, mut page) = match result {
                Ok(r) => r,
                Err(e) => {
                    show(&qt, Err(e));
                    return;
                }
            };
            show(&qt, Ok(page.clone()));
            api::search::fill(&client, &mut page).await;
            // Images: the pictures, cached as the chat caches them.
            for h in page
                .images
                .hits
                .iter_mut()
                .filter(|h| !h.image_ams.is_empty())
            {
                let img = api::messages::InlineImage {
                    id: h.image_id.clone(),
                    url: h.image_ams.clone(),
                    width: 0,
                    height: 0,
                    local_path: String::new(),
                };
                if let Ok(path) = cached_image(&client, &img).await {
                    h.image_url = format!("file://{}", path.display());
                }
            }
            show_filled(&qt, page);
        });
    }

    pub fn search_in_suggest(self: Pin<&mut Self>, keyword: &QString) {
        let keyword = keyword.to_string().trim().to_string();
        if keyword.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = api::search::in_suggestions(&keyword).await;
            let groups: Vec<serde_json::Value> = match result {
                Ok(v) => v["Groups"].as_array().into_iter().flatten().map(|g| {
                    let items: Vec<serde_json::Value> = g["Suggestions"].as_array().into_iter().flatten().map(|x| json!({
                        "name": x["Name"], "thread": x["ThreadId"], "group": x["GroupId"], "team": x["TeamName"],
                        "kind": match x["EntityType"].as_str().unwrap_or_default() { "TeamSuggestion" => "team", "ChannelSuggestion" => "channel", _ => "chat" },
                    })).collect();
                    json!({ "type": g["Type"], "items": items })
                }).collect(),
                Err(e) => {
                    tracing::warn!("search In suggestions: {}", short_error(&e));
                    Vec::new()
                }
            };
            let v = json!({ "keyword": keyword, "groups": groups });
            let _ = qt.queue(move |mut this| this.as_mut().set_search_in_json(QString::from(v.to_string().as_str())));
        });
    }

    pub fn find_people(self: Pin<&mut Self>, channel: &QString, keyword: &QString) {
        let (channel, keyword) = (channel.to_string(), keyword.to_string().trim().to_string());
        if channel.is_empty() || keyword.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::channels::profile_search(&client, &channel, &keyword, 15, true).await
            }
            .await;
            let people: Vec<serde_json::Value> = match result {
                Ok(p) => p
                    .iter()
                    .map(|p| json!({ "mri": p.mri, "name": p.name, "mail": p.mail }))
                    .collect(),
                Err(e) => {
                    tracing::warn!("find people: {}", short_error(&e));
                    Vec::new()
                }
            };
            let v = json!({ "keyword": keyword, "people": people });
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_find_people_json(QString::from(v.to_string().as_str()))
            });
        });
    }

    pub fn contacts_load(self: Pin<&mut Self>) {
        self.contacts_reload(String::new());
    }

    /// Load the contacts, with the notice Teams shows for the change just
    /// made ("Contact saved.", …) when there is one.
    pub(super) fn contacts_reload(mut self: Pin<&mut Self>, notice: String) {
        self.as_mut().set_contacts_busy(true);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // A personal account: Teams free's buddy list and block list.
                if client.is_personal() {
                    return personal_people_json(&client, notice).await;
                }
                // Teams' contacts service: the contacts and their categories.
                let (contacts, categories) = api::contacts::list(&client).await?;
                anyhow::Ok(
                    json!({ "contacts": contacts, "categories": categories, "notice": notice,
                                   "at": teams_cli::clock::now_ms() }),
                )
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_contacts_busy(false);
                let text = match result {
                    Ok(v) => v.to_string(),
                    Err(e) => {
                        tracing::warn!("contacts: {}", short_error(&e));
                        json!({ "error": short_error(&e) }).to_string()
                    }
                };
                this.as_mut()
                    .set_contacts_json(QString::from(text.as_str()));
            });
        });
    }

    /// Run a contacts change, then reload.
    pub(super) fn contacts_change<F, Fut>(mut self: Pin<&mut Self>, notice: &str, f: F)
    where
        F: FnOnce(TeamsClient) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<()>> + Send,
    {
        self.as_mut().set_contacts_busy(true);
        let qt = self.qt_thread();
        let notice = notice.to_string();
        runtime().spawn(async move {
            let result = async { f(TeamsClient::new().await?).await }.await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().contacts_reload(notice),
                Err(e) => {
                    tracing::warn!("Contacts change: {}", short_error(&e));
                    this.as_mut().set_contacts_busy(false);
                    core_status(QString::from(short_error(&e).as_str()));
                }
            });
        });
    }

    pub fn contacts_add(self: Pin<&mut Self>, contact_json: &QString) {
        let text = contact_json.to_string();
        self.contacts_change("Contact saved.", move |c| async move {
            let new: api::contacts::NewContact = serde_json::from_str(&text)?;
            api::contacts::create(&c, &new).await.map(|_| ())
        });
    }

    pub fn contacts_favorite(self: Pin<&mut Self>, contact_json: &QString, on: bool) {
        let v: serde_json::Value =
            serde_json::from_str(&contact_json.to_string()).unwrap_or_default();
        let f = move |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let (id, mri, email) = (f("id"), f("mri"), f("email"));
        self.contacts_change("", move |c| async move {
            api::contacts::set_favorite(&c, &id, &mri, &email, on).await
        });
    }

    pub fn contacts_delete(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.contacts_change("Contact deleted.", move |c| async move {
            api::contacts::delete(&c, &id).await
        });
    }

    pub fn contacts_op(self: Pin<&mut Self>, op: &QString, json: &QString) {
        let (op, text) = (op.to_string(), json.to_string());
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        let on = v["on"].as_bool().unwrap_or(false);
        let contact: api::contacts::Contact =
            serde_json::from_value(v["contact"].clone()).unwrap_or_default();
        // Teams' notices (its People app's toasts and calling's speed dial
        // strings).
        let notice = match op.as_str() {
            "add" | "edit" => "Contact saved.",
            // A personal account's People app (Teams free shows no toast
            // for these).
            "tflBlock" | "tflDelete" | "tflForget" | "tflAdd" => "",
            "speedDial" if on => "Added to speed dial.",
            "speedDial" => "Removed from speed dial.",
            _ => "",
        };
        self.contacts_change(notice, move |c| async move {
            match op.as_str() {
                "add" => {
                    let p: api::contacts::PickedContact =
                        serde_json::from_value(v["form"].clone())?;
                    api::contacts::add_picked(&c, &p).await
                }
                "edit" => {
                    let e: api::contacts::ContactEdit = serde_json::from_value(v["form"].clone())?;
                    api::contacts::edit(&c, &contact, &e).await
                }
                "favorite" => {
                    api::contacts::set_favorite(&c, &contact.id, &contact.mri, &contact.email, on)
                        .await
                }
                "speedDial" => {
                    api::contacts::set_speed_dial(&c, &contact.id, &contact.mri, &contact.email, on)
                        .await
                }
                "tflBlock" => {
                    api::tfl_people::set_blocked(&c, v["mri"].as_str().unwrap_or_default(), on)
                        .await
                }
                "tflDelete" => {
                    api::tfl_people::delete(&c, v["mri"].as_str().unwrap_or_default()).await
                }
                "tflForget" => {
                    api::tfl_people::forget(&c, v["mri"].as_str().unwrap_or_default()).await
                }
                "tflAdd" => api::tfl_people::add(&c, v["mri"].as_str().unwrap_or_default()).await,
                "category" => {
                    api::contacts::set_category(
                        &c,
                        &contact,
                        v["name"].as_str().unwrap_or_default(),
                        v["color"].as_str().unwrap_or_default(),
                        on,
                    )
                    .await
                }
                _ => anyhow::bail!("Unknown contacts change"),
            }
        });
    }

    /// Teams free's Invite to Teams: your invite link, copied ("Link
    /// copied to clipboard", or "Failed to copy the link").
    pub fn people_invite_link(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::tfl_people::invite_link(&client).await
            }
            .await;
            let _ = qt.queue(move |_| match result {
                Ok(link) => {
                    if let Ok(t) = std::ffi::CString::new(link) {
                        // SAFETY: a NUL-terminated string, copied by Qt
                        // before returning.
                        unsafe { ost_set_clipboard(t.as_ptr(), c"".as_ptr()) };
                    }
                    core_toast(&tr("Link copied to clipboard"), "success");
                }
                Err(e) => {
                    tracing::warn!("Invite link: {}", short_error(&e));
                    core_toast(&tr("Failed to copy the link"), "error");
                }
            });
        });
    }

    pub fn set_message_reminder(
        mut self: Pin<&mut Self>,
        message_id: &QString,
        reply_chain: &QString,
        due_ms: f64,
    ) {
        let id = message_id.to_string();
        let conv = window_channel(&core_get(|b| b.chat_of(&id))).to_string();
        let chain = reply_chain.to_string();
        let due = due_ms as i64;
        if due <= 0 {
            return;
        }
        // Teams writes the due time on the message at once (its optimistic
        // response) and puts it back if the call fails.
        let before = self.shown_reminder(&id);
        self.as_mut()
            .rust_mut()
            .reminders_set_at
            .insert(id.clone(), teams_cli::clock::now_ms());
        with_core(|b| b.update_shown(&id, |m| m.reminder_due = due));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_reminder(&client, &conv, &chain, &id, due).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().reminder_toast();
                    this.as_mut().load_reminders_soon();
                }
                Err(e) => {
                    tracing::warn!("reminder not set: {}", short_error(&e));
                    with_core(|b| b.update_shown(&id, |m| m.reminder_due = before));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be set."),
                            &tr("Try again later."),
                            "error",
                            "",
                        )
                    });
                }
            });
        });
    }

    pub fn remove_message_reminder(
        self: Pin<&mut Self>,
        message_id: &QString,
        reply_chain: &QString,
    ) {
        let id = message_id.to_string();
        let conv = window_channel(&core_get(|b| b.chat_of(&id))).to_string();
        let chain = reply_chain.to_string();
        let before = self.shown_reminder(&id);
        with_core(|b| b.update_shown(&id, |m| m.reminder_due = 0));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::remove_reminder(&client, &conv, &chain, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().load_reminders_soon(),
                Err(e) => {
                    tracing::warn!("reminder not removed: {}", short_error(&e));
                    with_core(|b| b.update_shown(&id, |m| m.reminder_due = before));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be removed."),
                            &tr("Try again later."),
                            "error",
                            "",
                        )
                    });
                }
            });
        });
    }

    /// A shown message's reminder due time (0: none).
    pub(super) fn shown_reminder(&self, message_id: &str) -> i64 {
        server_timelines()
            .lock()
            .unwrap()
            .values()
            .flat_map(|t| t.iter())
            .find(|m| m.id == message_id)
            .map(|m| m.reminder_due)
            .unwrap_or(0)
    }

    /// Teams' "A reminder has been set." with View (the Reminders view).
    pub(super) fn reminder_toast(self: Pin<&mut Self>) {
        with_core(|b| b.toast_with(&tr("A reminder has been set."), "", "success", "reminders"));
    }

    pub fn load_activity(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let items = api::activity::feed(&client, ACTIVITY_LIMIT).await?;
                // The badge counts what arrived since Activity was last
                // opened (the feed's read position), as in Teams; each
                // item's own bold state is separate.
                // (a personal account's feed is a thread of its own,
                // known once the feed is read)
                let seen = match api::activity::feed_conversation(&client) {
                    Some(feed) => api::messages::my_read_horizon(&client, &feed)
                        .await
                        .unwrap_or(None)
                        .unwrap_or(0),
                    None => 0,
                };
                anyhow::Ok((items, seen))
            }
            .await;
            match result {
                Ok((items, seen)) => {
                    let unread = items
                        .iter()
                        .filter(|i| i.id.parse::<u64>().is_ok_and(|id| id > seen))
                        .count() as i32;
                    let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                    let _ = qt.queue(move |mut this| {
                        // Count first, so anything reacting to the feed sees it.
                        this.as_mut().set_activity_unread(unread);
                        this.as_mut()
                            .set_activity_json(QString::from(json.as_str()));
                    });
                }
                Err(e) => tracing::warn!("activity failed: {}", short_error(&e)),
            }
        });
    }

    /// Read the reminders now and again shortly: the service writes the
    /// 48:reminders record a second or so after a change, and an edit or
    /// removal comes with no push.
    pub(super) fn load_reminders_soon(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        self.load_reminders();
        runtime().spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            let _ = qt.queue(|this| this.load_reminders());
        });
    }

    pub fn load_reminders(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::quick_views::reminders(&client, teams_cli::clock::now_ms()).await
            }
            .await;
            match result {
                Ok((items, whole)) => {
                    let _ = qt.queue(move |mut this| this.as_mut().publish_reminders(items, whole));
                }
                Err(e) => tracing::warn!("reminders unavailable: {}", short_error(&e)),
            }
        });
    }

    /// Show the reminders, and Teams' "Reminder due" banner for each that
    /// came due since the last read (none on the first read, none for one
    /// set here in the last minute; several at once: "{n} reminders due").
    pub(super) fn publish_reminders(
        mut self: Pin<&mut Self>,
        items: Vec<api::quick_views::ReminderItem>,
        whole: bool,
    ) {
        let now = teams_cli::clock::now_ms();
        let first = self.rust().reminders_json.is_empty();
        let due: Vec<&api::quick_views::ReminderItem> = items.iter().filter(|r| r.is_due).collect();
        let fresh: Vec<&api::quick_views::ReminderItem> = due
            .iter()
            .copied()
            .filter(|r| r.banner && !self.rust().reminders_due_seen.contains(&r.item.message_id))
            .filter(|r| {
                self.rust()
                    .reminders_set_at
                    .get(&r.item.message_id)
                    .is_none_or(|t| now - t > 60_000)
            })
            .collect();
        if !first && !fresh.is_empty() {
            let prefs = notify_prefs(&settings::settings_json(), &load_settings());
            if prefs.reminder_banners && !prefs.mute_all {
                let one = fresh[0];
                let (title, text) = if fresh.len() > 1 {
                    (
                        tr("%1 reminders due").replace("%1", &fresh.len().to_string()),
                        tr("View your reminders"),
                    )
                } else {
                    let place = if one.item.topic.is_empty() {
                        one.item.sender.clone()
                    } else if one.item.sender.is_empty() {
                        one.item.topic.clone()
                    } else {
                        format!("{} > {}", one.item.topic, one.item.sender)
                    };
                    (
                        tr("Reminder due"),
                        if place.is_empty() {
                            tr("View your reminders")
                        } else {
                            place
                        },
                    )
                };
                let banner = serde_json::json!({
                    "id": format!("reminder:{}", one.stream_id),
                    "kind": "standard",
                    "title": &title, "subtitle": "", "text": &text,
                    "view": "reminders",
                    "senderMri": if fresh.len() > 1 { "" } else { one.item.sender_mri.as_str() },
                    "senderName": if fresh.len() > 1 { "" } else { one.item.sender.as_str() },
                    "badge": "reminder",
                    "seconds": prefs.seconds,
                    "silent": !prefs.sound,
                    "sound": prefs.sound_file,
                });
                if banners_available() {
                    with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
                } else {
                    // No banner window here (GNOME Wayland, or
                    // OST_SYSTEM_NOTIFICATIONS=1): the desktop's notification,
                    // whose click opens Chat ▸ Reminders.
                    let qt = self.qt_thread();
                    crate::notify_bus::spawn_show(
                        crate::notify_bus::Toast::new(title, text).action("default", &tr("Open")),
                        Some(Box::new(move |action| {
                            if action == "default" {
                                let _ = qt.queue(|mut this| {
                                    with_core(|b| b.activate_requested());
                                    this.as_mut().reminders_requested();
                                });
                            }
                        })),
                    );
                }
            }
        }
        let seen: HashSet<String> = due.iter().map(|r| r.item.message_id.clone()).collect();
        self.as_mut().rust_mut().reminders_due_seen = seen;
        // The shown messages' markers follow the list (clearing only when
        // the whole stream was read: under one page of 100 records).
        let dues: HashMap<String, i64> = items
            .iter()
            .filter(|r| r.completed == 0)
            .map(|r| (r.item.message_id.clone(), r.due))
            .collect();
        for t in server_timelines().lock().unwrap().values_mut() {
            for m in t.iter_mut() {
                let d = dues.get(&m.id).copied().unwrap_or(0);
                if m.reminder_due != d && (d > 0 || whole) {
                    m.reminder_due = d;
                }
            }
        }
        // A save from a row that is still on its way wins over what was
        // read (the read may have started before it).
        let mut items = items;
        for r in items.iter_mut() {
            if let Some(&save) = self.rust().reminders_saving.get(&r.item.message_id) {
                r.saved = save;
            }
        }
        with_core(|b| b.refresh_lies());
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_reminders_json(QString::from(json.as_str()));
    }

    /// Flip a Reminders row's saved mark (remindersJson) by its message.
    pub(super) fn mark_reminder_saved(
        mut self: Pin<&mut Self>,
        thread: &str,
        id: &str,
        save: bool,
    ) {
        let mut v: serde_json::Value =
            serde_json::from_str(&self.rust().reminders_json.to_string()).unwrap_or_default();
        let mut changed = false;
        for r in v.as_array_mut().into_iter().flatten() {
            if r["thread_id"].as_str() == Some(thread) && r["message_id"].as_str() == Some(id) {
                r["saved"] = serde_json::Value::Bool(save);
                changed = true;
            }
        }
        if changed {
            self.as_mut()
                .set_reminders_json(QString::from(v.to_string().as_str()));
        }
    }

    pub fn set_saved_at(
        mut self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
        save: bool,
    ) {
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        // A chat's message is its own reply chain.
        let chain = if chain == id { String::new() } else { chain };
        self.as_mut().mark_reminder_saved(&conv, &id, save);
        with_core(|b| b.update_shown(&id, |m| m.saved = save));
        self.as_mut()
            .rust_mut()
            .reminders_saving
            .insert(id.clone(), save);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_saved(&client, &conv, &chain, &id, save).await
            }
            .await;
            let done = id.clone();
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().reminders_saving.remove(&done);
            });
            if let Err(e) = result {
                tracing::warn!("save failed: {}", short_error(&e));
                let _ = qt.queue(move |mut this| {
                    this.as_mut().mark_reminder_saved(&conv, &id, !save);
                    with_core(|b| b.update_shown(&id, |m| m.saved = !save));
                    let msg = if save {
                        tr("Your item couldn't be saved")
                    } else {
                        tr("Your item couldn't be unsaved")
                    };
                    core_status(QString::from(msg));
                });
            }
        });
    }

    pub fn set_reminder_at(
        mut self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
        due_ms: f64,
    ) {
        let (conv, id, chain, due) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
            due_ms as i64,
        );
        if due <= 0 {
            return;
        }
        self.as_mut()
            .rust_mut()
            .reminders_set_at
            .insert(id.clone(), teams_cli::clock::now_ms());
        with_core(|b| b.update_shown(&id, |m| m.reminder_due = due));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_reminder(&client, &conv, &chain, &id, due).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().reminder_toast();
                    this.as_mut().load_reminders_soon();
                }
                Err(e) => {
                    tracing::warn!("reminder not set: {}", short_error(&e));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be set."),
                            &tr("Try again later."),
                            "error",
                            "",
                        )
                    });
                    this.as_mut().load_reminders_soon();
                }
            });
        });
    }

    pub fn complete_reminder(
        self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
    ) {
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_reminder(&client, &conv, &chain, &id, 0).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                match result {
                    Ok(()) => core_toast(&tr("Reminder marked as completed."), "success"),
                    Err(e) => {
                        tracing::warn!("reminder not completed: {}", short_error(&e));
                        core_toast(&tr("Reminder could not be marked as completed."), "error");
                    }
                }
                with_core(|b| b.update_shown(&id, |m| m.reminder_due = 0));
                this.as_mut().load_reminders_soon();
            });
        });
    }

    pub fn remove_reminder_at(
        self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
    ) {
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        with_core(|b| b.update_shown(&id, |m| m.reminder_due = 0));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::remove_reminder(&client, &conv, &chain, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                match result {
                    Ok(()) => core_toast(&tr("Reminder removed."), "success"),
                    Err(e) => {
                        tracing::warn!("reminder not removed: {}", short_error(&e));
                        with_core(|b| {
                            b.toast_with(
                                &tr("A reminder could not be removed."),
                                &tr("Try again later."),
                                "error",
                                "",
                            )
                        });
                    }
                }
                this.as_mut().load_reminders_soon();
            });
        });
    }

    pub fn mark_activity_read(mut self: Pin<&mut Self>) {
        let json = self.rust().activity_json.to_string();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        if self.rust().activity_unread == 0 {
            return;
        }
        // Teams clears the badge when Activity opens; the items stay bold
        // until each is opened, so only the count goes.
        self.as_mut().set_activity_unread(0);
        let newest = items
            .iter_mut()
            .filter_map(|i| i["id"].as_str().map(str::to_string))
            .max_by_key(|id| id.parse::<u64>().unwrap_or(0));
        let Some(newest) = newest else { return };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::mark_read(&client, &newest).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("activity mark read failed: {}", short_error(&e));
            }
        });
    }

    pub fn mark_activity_item_read(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let json = self.rust().activity_json.to_string();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        let Some(item) = items
            .iter_mut()
            .find(|i| i["id"].as_str() == Some(id.as_str()))
        else {
            return;
        };
        if item["unread"] != json!(true) {
            return;
        }
        item["unread"] = json!(false);
        // A mention: its Mentions record is read too (Teams' read coherence).
        let mention = (item["kind"].as_str() == Some("mention")
            && !core_get(|b| *b.personal_account()))
        .then(|| {
            (
                item["thread_id"].as_str().unwrap_or_default().to_string(),
                item["message_id"].as_str().unwrap_or_default().to_string(),
            )
        })
        .filter(|(t, m)| !t.is_empty() && !m.is_empty());
        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_activity_json(QString::from(text.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::mark_item_read(&client, &id).await?;
                match mention {
                    Some((thread, message)) => {
                        api::quick_views::mark_mention_read_for(&client, &thread, &message).await
                    }
                    None => Ok(false),
                }
            }
            .await;
            match result {
                // (Quick views ▸ Mentions reads its records again.)
                Ok(true) => {
                    let _ = qt.queue(|_| {
                        with_core(|mut b| {
                            let v = b.rust().quick_views_version.wrapping_add(1);
                            b.as_mut().set_quick_views_version(v);
                        });
                    });
                }
                Ok(false) => {}
                Err(e) => tracing::warn!("activity item read failed: {}", short_error(&e)),
            }
        });
    }
}
