// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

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
        /// Compose boxes' file uploads: {"{chat}\n{path}": {progress 0-1,
        /// done, error}}.
        #[qproperty(QString, attach_uploads_json)]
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
        /// The feed and its badge are the ones kept from the last run, not
        /// read yet (TASK-0909): shown, never announced (the missed count
        /// leaves them out).
        #[qproperty(bool, activity_kept)]
        /// Older Activity is there to load (within Teams' 30 days).
        #[qproperty(bool, activity_more)]
        #[qproperty(QString, chats_json)]
        #[qproperty(QString, messages_json)]
        /// Where you had read the open chat or channel to when it opened
        /// (its consumption horizon's arrival time, ms; "" if never read):
        /// a channel's replies line is bold from it (Teams' L1 horizon).
        #[qproperty(QString, chat_read_to)]
        #[qproperty(QString, current_chat_id)]
        #[qproperty(QString, current_chat_name)]
        /// The chat list's sections from the server (Teams' conversation
        /// folders): {version, folders: [{id, kind, title, sort, expanded, items}]}.
        #[qproperty(QString, folders_json)]
        /// The Viva Engage communities you belong to, for the chat list's
        /// Communities section (newest activity first): [{id, community_id,
        /// name, group_id, official, admin, all_company, picture, last,
        /// last_ms, unread}].
        #[qproperty(QString, communities_json)]
        /// Group chats' member counts: {chatId: n}.
        #[qproperty(QString, chat_member_counts_json)]
        /// Each team's tags by its General thread id:
        /// {threadId: [{id, name, count, mine}]}.
        #[qproperty(QString, team_tags_json)]
        /// Share form: "" (idle), "sharing", "shared", or "error".
        #[qproperty(QString, share_state)]
        /// The open chat's scheduled messages, soonest first:
        /// [{id, conversation, send_at_ms, message}].
        #[qproperty(QString, scheduled_json)]
        /// Your scheduled messages in the channels shown in windows of
        /// their own (thread windows and channel pop-outs), as
        /// scheduled_json (TASK-0424).
        #[qproperty(QString, window_scheduled_json)]
        /// Your posts for several channels that didn't reach each of them:
        /// [{id (the cross-post's), channel, post, edit, channels,
        /// can_retry}]; none that is being asked for again (TASK-1335).
        #[qproperty(QString, missed_channels_json)]
        /// The messages whose edit or delete was kept over a quit and then
        /// dropped, by id: {"<message id>": "edit" | "delete"} (TASK-1204).
        #[qproperty(QString, failed_actions_json)]
        /// Teams' Write with Copilot in compose: {"allowed": a Microsoft 365
        /// Copilot licence and Teams' compose Copilot settings,
        /// "proofread": Proofread offered}.
        #[qproperty(QString, compose_copilot_json)]
        /// The channel threads open in windows of their own:
        /// {"<channel>;messageid=<post>": [messages, oldest first]}.
        #[qproperty(QString, thread_windows_json)]
        /// A channel menu action's outcome: {op, channel, ok, error?, data?}.
        #[qproperty(QString, channel_action_result)]
        /// New channel posts show at the top (Teams' See new posts at top;
        /// off by default).
        #[qproperty(bool, channel_posts_at_top)]
        /// The open chat has older messages to load (scroll up).
        #[qproperty(bool, messages_has_older)]
        /// Older messages are being fetched.
        #[qproperty(bool, messages_loading_older)]
        /// The open chat shows the messages loaded on its last visit while
        /// they load again (TASK-0457).
        #[qproperty(bool, messages_cached)]
        /// The open chat's messages are being read (also while the read
        /// waits out the chat service's hold): the pane shows that it's
        /// loading instead of nothing (TASK-1029).
        #[qproperty(bool, messages_loading)]
        /// Why the open chat's messages couldn't load (its cause first,
        /// short_error); empty once they have. The pane keeps what it shows
        /// and offers Retry (issue #671).
        #[qproperty(QString, messages_error)]
        /// When the open chat's messages are asked for again by themselves
        /// (ms since the epoch; 0: not scheduled): as the chat-service gate
        /// opens after a throttle, or after a backoff for a network error.
        #[qproperty(i64, messages_retry_at)]
        /// Presence of people asked for by MRI ({mri: availability}),
        /// fetched on request (load_presences).
        #[qproperty(QString, people_presence_json)]
        /// `{message_id, total, readers: [{mri, name}]}` for Read by N of M.
        #[qproperty(QString, message_readers_json)]
        /// The message actions you used, most recent first (Teams' usage
        /// keys from the apps usage's appActions): a JSON array, "" until
        /// read. The message menus sort their secondary items by it.
        #[qproperty(QString, message_action_usage_json)]
        /// The open chat's newest pinned message for Teams' pinned banner:
        /// `{id, sender, sender_mri, text, time, count}`, or "".
        #[qproperty(QString, pinned_json)]
        /// The last report's outcome: "", "sending", "ok" or "error".
        #[qproperty(QString, report_result)]
        #[qproperty(QString, typing_text)]
        /// The typer whose avatar the typing indicator shows (the latest).
        #[qproperty(QString, typing_avatar)]
        /// That typer's user id (object id), for their photo.
        #[qproperty(QString, typing_avatar_id)]
        /// The chats someone is typing in (a JSON array of chat ids), for
        /// the chat list's rows (Teams' enableSimpleCollabLeftRailTypingIndicator).
        #[qproperty(QString, typing_chats_json)]
        /// The chat list's last reload failed with nothing to show (Teams:
        /// "We ran into a problem getting your chats and channels." with
        /// Retry).
        #[qproperty(bool, chats_failed)]
        /// A section change the service refused for a limit, "{n}|{code}"
        /// (n counts up so the same code toasts again): MaxFolderThreshold
        /// or MaxItemsPerFolderThreshold.
        #[qproperty(QString, folder_limit)]
        /// Unsent drafts, newest first: [{id, name, text, time, peerMri}].
        #[qproperty(QString, drafts_json)]
        /// Bumped when Teams pushes a change to your followed threads
        /// (48:threads), saved messages (48:saved) or mentions (48:mentions):
        /// the chat list's Quick views count them again.
        #[qproperty(i32, quick_views_version)]
        // Bumped whenever a meeting's masking changes (TASK-0642): what
        // QML kept of earlier answers (who reacted, Read by) is let go.
        #[qproperty(i32, masking_generation)]
        /// The open chat's members (Teams' roster): [{mri, name, mail, me}].
        #[qproperty(QString, chat_members_json)]
        /// The open meeting chat's meeting: {subject, join_url, ical_uid,
        /// cancelled, start, end, organizer_id, co_organizer_ids,
        /// meeting_type}, or "" for other chats.
        #[qproperty(QString, chat_meeting_json)]
        /// A chat's Notes tab (docs/spec/chat-tabs.md): {chat, state:
        /// "ready" (with url, the Loop file), "preparing", "deleted",
        /// "failed" or "error", busy} ("" before any).
        #[qproperty(QString, chat_notes_json)]
        /// The fun picker's GIF results: {query, items: [{url, preview,
        /// width, height, title}], error}.
        #[qproperty(QString, fun_results_json)]
        /// The org's custom emoji: [{id, shortcut, document_id, creator,
        /// created_on, creator_name}], newest first.
        #[qproperty(QString, custom_emoji_json)]
        /// The Add emoji dialog's outcome: "" | "adding" | "ok" |
        /// "duplicate" | "limit:{n}" | "error".
        #[qproperty(QString, custom_emoji_result)]
        /// Your messaging policy lets you add / delete custom emoji
        /// (createCustomEmojis / deleteCustomEmojis).
        #[qproperty(bool, custom_emoji_can_add)]
        #[qproperty(bool, custom_emoji_can_delete)]
        /// Joined teams and their channels, as JSON.
        #[qproperty(QString, teams_json)]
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
        /// The feed scrolled to its end: its next older page (Teams pages
        /// back through 30 days).
        #[qinvokable]
        fn load_older_activity(self: Pin<&mut ChatBackend>);
        /// An Activity item's ··· Mark as unread / Mark as read.
        #[qinvokable]
        fn set_activity_item_unread(self: Pin<&mut ChatBackend>, id: &QString, unread: bool);
        /// An Activity item's ··· Remove: gone from the feed.
        #[qinvokable]
        fn remove_activity_item(self: Pin<&mut ChatBackend>, id: &QString);
        /// A Reminder due notification was clicked: open Chat ▸ Reminders.
        #[qsignal]
        fn reminders_requested(self: Pin<&mut ChatBackend>);
        /// An Activity notification was clicked (no banner window): open
        /// that item in Activity.
        #[qsignal]
        fn activity_item_requested(self: Pin<&mut ChatBackend>, id: QString);
        /// A message that couldn't go, back to its chat's box (shown now):
        /// its draft (draftJson's form, with quote, scheduleAt, importance).
        #[qsignal]
        fn compose_returned(self: Pin<&mut ChatBackend>, chat_id: QString, draft_json: QString);
        /// An edit that wasn't saved (TASK-1012): what the edit box held is
        /// kept as that message's edit draft (`edit_draft_json`).
        #[qsignal]
        fn edit_not_saved(self: Pin<&mut ChatBackend>, chat_id: QString, message_id: QString);
        /// A held message's files went (TASK-1083: files go without the
        /// outbox, so its item is let go once they're posted). Or one
        /// whose pictures had to go up first is in the outbox, or back in
        /// its box or draft (held_let_go).
        #[qsignal]
        fn held_files_sent(self: Pin<&mut ChatBackend>, id: QString);
        /// A held message's files couldn't go (TASK-1083): `place` is where
        /// its message is now (give_back_to), "box" (a box showing its chat
        /// took it), "draft" (its chat's kept draft) or "" (nowhere: another
        /// sign-in; it stays held).
        #[qsignal]
        fn held_files_back(self: Pin<&mut ChatBackend>, id: QString, place: QString);
        /// The edit draft kept for a message shown here whose edit wasn't
        /// saved (TASK-1012): {html, quote, media, importance}, or "" for
        /// none. (By the message's chat, as the edit found it.)
        #[qinvokable]
        fn edit_draft_json(self: &ChatBackend, message_id: &QString) -> QString;
        /// Forget a message's edit draft (the edit cancelled).
        #[qinvokable]
        fn drop_edit_draft(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// The box showing `chat_id` took the message compose_returned
        /// handed back (else it goes to that chat's kept draft): false when
        /// another box took it first, which this one leaves (TASK-1014).
        #[qinvokable]
        fn take_returned(self: Pin<&mut ChatBackend>, chat_id: &QString, clip_taken: bool) -> bool;
        /// The draft of `chat_id`'s box `from` moved whole to its other box
        /// `to` (the main window's: the chat's id; its own window's:
        /// "{chat};window"), as that window opens or closes: only where that
        /// box has none (TASK-1112). Whether it moved.
        #[qinvokable]
        fn move_draft(self: Pin<&mut ChatBackend>, from: &QString, to: &QString) -> bool;
        /// The files of messages to `chat_id` that didn't go while no box
        /// showed it, taken out (a JSON list of the box's file lines).
        #[qinvokable]
        fn take_returned_files(self: Pin<&mut ChatBackend>, chat_id: &QString) -> QString;
        /// Open a chat and load its messages.
        #[qinvokable]
        fn select_chat(self: Pin<&mut ChatBackend>, chat_id: &QString, chat_name: &QString);
        /// Teams' Ctrl+Shift+J / Ctrl+Shift+R for a meeting-started
        /// notification shown by the system (no in-app banner): join it
        /// (`kind` "join") or open its chat, while it's on screen (20 s).
        /// False when there is none.
        #[qinvokable]
        fn meeting_toast_action(self: Pin<&mut ChatBackend>, kind: &QString) -> bool;
        /// Send a message to the open chat, then reload it.
        #[qinvokable]
        fn send_message(self: Pin<&mut ChatBackend>, text: &QString);
        /// Quote a message in the next send (Teams' Reply with quote):
        /// `{message_id, sender_mri, sender_name, preview}`, or "" to drop it.
        #[qinvokable]
        fn set_reply_quote(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// The compose box's quote for its next send, as the box holds it
        /// (`{message_id, sender_mri, sender_name, preview}`, or "" for
        /// none): rebuilt by quote_from_view, so a quote kept in the chat's
        /// draft (TASK-0978) whose message isn't loaded any more still goes.
        #[qinvokable]
        fn set_reply_quote_from_box(self: Pin<&mut ChatBackend>, quote_json: &QString);
        /// The next message's delivery option: "", "high" or "urgent".
        #[qinvokable]
        fn set_next_importance(self: Pin<&mut ChatBackend>, importance: &QString);
        /// The next channel post's fields from Teams' post composer:
        /// {"subject", "title", "theme"} (theme "0".."11" for an
        /// announcement, "" otherwise); "" clears them.
        #[qinvokable]
        fn set_next_post(self: Pin<&mut ChatBackend>, post_json: &QString);
        /// The next message sent from the compose is scheduled for `ms`
        /// (epoch ms; "" for none), as Teams' Schedule message.
        #[qinvokable]
        fn set_next_schedule(self: Pin<&mut ChatBackend>, ms: &QString);
        /// The next message sent isn't its chat's draft (New chat's first
        /// message into a chat that has one): the draft stays as it is.
        #[qinvokable]
        fn set_next_keeps_draft(self: Pin<&mut ChatBackend>, keeps: bool);
        /// Cancel a scheduled message (Teams' Delete on it).
        #[qinvokable]
        fn cancel_scheduled(self: Pin<&mut ChatBackend>, id: &QString);
        /// A scheduled message's row note is read: its cancel failed, or
        /// it was sent before the cancel could go (TASK-1178).
        #[qinvokable]
        fn dismiss_cancel_note(self: Pin<&mut ChatBackend>, id: &QString);
        /// A Find in chat file result's ··· action: "download" or
        /// "favorite" (Teams' Download and Favorite), by its address.
        #[qinvokable]
        fn find_file_action(self: Pin<&mut ChatBackend>, op: &QString, url: &QString);
        /// Paste the clipboard's picture into `dir`; its path, or "".
        #[qinvokable]
        fn paste_clipboard_image(self: &ChatBackend, dir: &QString) -> QString;
        /// A picture pasted into the compose box (Ctrl+V with a picture and
        /// no text on the clipboard): `{path, width, height}`, `{failed}`
        /// when it can't be read, or "" when there's no picture to paste.
        #[qinvokable]
        fn paste_compose_picture(self: &ChatBackend) -> QString;
        /// Where a picture OST draws goes (a captioned sticker, a cropped
        /// banner, a custom emoji): a new owner-only `<uuid>.png` in this
        /// profile's pasted pictures folder, as a path, or "" when it can't
        /// be made. Sending removes it, and the start and sign-out
        /// clean-ups know it, as a pasted picture.
        #[qinvokable]
        fn new_picture_path(self: &ChatBackend) -> QString;
        /// A picture picked with Teams free's Attach media, copied where
        /// pasted pictures go (the upload removes its copy, never the
        /// picked file): `{path}`, or "" when it can't be read.
        #[qinvokable]
        fn compose_picture_copy(self: &ChatBackend, path: &QString) -> QString;
        /// Save an edited scheduled message (its text, media and time).
        #[qinvokable]
        fn edit_scheduled(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            client_message_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            send_at_ms: &QString,
            quote_json: &QString,
            extras_json: &QString,
        );
        /// Copy a message's link as Teams does (text: the URL; HTML: Teams'
        /// copy-link anchor). `message_json`: {id, sender, text, root_id};
        /// `place_json`: {team_id, team_name, channel_name} for a channel.
        #[qinvokable]
        fn copy_message_link(self: &ChatBackend, message_json: &QString, place_json: &QString);
        /// Rename the group chat `chat_id` (Teams' Name group chat): the
        /// one its view shows, which in a chat's own window isn't the open
        /// one.
        #[qinvokable]
        fn rename_chat(self: Pin<&mut ChatBackend>, chat_id: &QString, topic: &QString);
        /// A rename of `chat` wasn't saved: the name typed,
        /// for the rename box again, and why, naming the rename; `named`
        /// says it with the name, for a box with another name being typed
        /// (TASK-1013).
        #[qsignal]
        fn rename_failed(
            self: Pin<&mut ChatBackend>,
            chat: QString,
            typed: QString,
            why: QString,
            named: QString,
        );
        /// Name a Meet now you started (its pre-join's title field, as
        /// Teams: "<you> named the meeting <title>.").
        #[qinvokable]
        fn set_meeting_topic(self: Pin<&mut ChatBackend>, thread_id: &QString, topic: &QString);
        /// A set_meeting_topic that wasn't saved (refused, throttled, no
        /// network, too long): the meeting goes on untitled, so the person
        /// is told, with the title they typed (TASK-1012).
        #[qsignal]
        fn meeting_topic_not_saved(self: Pin<&mut ChatBackend>, thread_id: QString, topic: QString);
        /// The chat list's Mark as read / Mark as unread for any chat.
        #[qinvokable]
        fn set_chat_unread(self: Pin<&mut ChatBackend>, chat_id: &QString, unread: bool);
        /// Copy a chat's link as Teams does (rich text named after the
        /// chat), with Teams' toast: Copy link in its menu in the list and
        /// in its header's.
        #[qinvokable]
        fn copy_link_of_chat(self: Pin<&mut ChatBackend>, chat_id: &QString, chat_name: &QString);
        /// A custom emoji's picture URL as messages carry it (the asyncgw
        /// imgt2_anim view).
        #[qinvokable]
        fn custom_emoji_send_url(self: &ChatBackend, document_id: &QString) -> QString;
        /// Load the org's custom emoji into customEmojiJson.
        #[qinvokable]
        fn load_custom_emoji(self: Pin<&mut ChatBackend>);
        /// Add a custom emoji for the org from a picture file (Teams' Add
        /// emoji); the outcome lands in customEmojiResult.
        #[qinvokable]
        fn add_custom_emoji(self: Pin<&mut ChatBackend>, name: &QString, path: &QString);
        /// Delete a custom emoji for the org (by its "{name};{documentId}").
        #[qinvokable]
        fn delete_custom_emoji(self: Pin<&mut ChatBackend>, id: &QString);
        /// Search GIFs for the fun picker; an empty query is GIPHY's
        /// trending list. The result lands in funResultsJson.
        #[qinvokable]
        fn search_gifs(self: Pin<&mut ChatBackend>, query: &QString);
        /// Mute or unmute a chat (Teams' Mute / Unmute).
        #[qinvokable]
        fn set_chat_muted(self: Pin<&mut ChatBackend>, chat_id: &QString, muted: bool);
        /// Answer a chat request from `mri` (someone on Teams free):
        /// `action` "accept" or "block" (Teams' Accept / Block).
        /// chat_request_answered tells how it went.
        #[qinvokable]
        fn answer_chat_request(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            mri: &QString,
            action: &QString,
        );
        /// Add people (`mris_json`, a JSON array of MRIs) to the group chat
        /// `chat_id` (the one its view shows, as rename_chat's) with Teams'
        /// history choice: `days` < 0 none, 0 all, else the past `days`
        /// days. The roster reloads after.
        #[qinvokable]
        fn add_chat_members(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            mris_json: &QString,
            days: i32,
        );
        /// Remove someone from the group chat `chat_id` (as
        /// add_chat_members'); the roster reloads after.
        #[qinvokable]
        fn remove_chat_member(self: Pin<&mut ChatBackend>, chat_id: &QString, mri: &QString);
        /// Save or unsave a message (Teams' Save this message).
        #[qinvokable]
        fn set_message_saved(self: Pin<&mut ChatBackend>, message_id: &QString, save: bool);
        /// Mark a message unread (Teams' bookmark behind the horizon).
        #[qinvokable]
        fn mark_message_unread(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            client_message_id: &QString,
        );
        /// Pin or unpin a message for everyone.
        #[qinvokable]
        fn set_message_pinned(self: Pin<&mut ChatBackend>, message_id: &QString, pin: bool);
        /// Load who has read one of your messages into messageReadersJson.
        #[qinvokable]
        fn load_message_readers(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// Forward a message of the open chat (Teams' Forward): `targets_json`
        /// `[{kind: "person", oid, name} | {kind: "chat", id}]`, an optional
        /// note. The outcome lands in toastJson.
        #[qinvokable]
        fn forward_message(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            targets_json: &QString,
            note: &QString,
        );
        /// Forward several messages of the open chat together (Teams'
        /// Forward ▸ Multiple messages): `ids_json` a JSON list of ids.
        #[qinvokable]
        fn forward_messages(
            self: Pin<&mut ChatBackend>,
            ids_json: &QString,
            targets_json: &QString,
            note: &QString,
        );
        /// Report someone's message as a security concern (Teams' Report this
        /// message); the outcome lands in reportResult ("ok" or "error").
        #[qinvokable]
        fn report_message(self: Pin<&mut ChatBackend>, message_id: &QString, comment: &QString);
        /// A meeting chat's Report a concern (its thread and meeting, no
        /// call).
        #[qinvokable]
        fn report_meeting_chat(
            self: Pin<&mut ChatBackend>,
            thread: &QString,
            ical_uid: &QString,
            comment: &QString,
            reported_json: &QString,
        );
        /// Translate a message (Teams' Translate) or show its original.
        #[qinvokable]
        fn translate_message(self: Pin<&mut ChatBackend>, message_id: &QString, on: bool);
        /// Teams' Editor: the compose box `doc` now reads `text` (its
        /// spelling is checked; editor_critiques follows).
        #[qinvokable]
        fn editor_set_text(self: Pin<&mut ChatBackend>, doc: &QString, text: &QString);
        /// The compose box is gone.
        #[qinvokable]
        fn editor_close(self: Pin<&mut ChatBackend>, doc: &QString);
        /// Teams' Add to Dictionary and Ignore all.
        #[qinvokable]
        fn editor_add_word(self: Pin<&mut ChatBackend>, word: &QString);
        #[qinvokable]
        fn editor_ignore_word(self: Pin<&mut ChatBackend>, word: &QString);
        /// Write with Copilot: ask Copilot to rewrite a draft ({user_text,
        /// tone, length, thread_id, context_type}); compose_copilot_update
        /// follows with `request`.
        #[qinvokable]
        fn compose_copilot_rewrite(
            self: Pin<&mut ChatBackend>,
            request: &QString,
            rewrite_json: &QString,
        );
        /// Retry a failed message, by its clientmessageid.
        #[qinvokable]
        fn retry_failed_message(self: Pin<&mut ChatBackend>, client_message_id: &QString);
        /// Delete a failed message (local only, as Teams).
        #[qinvokable]
        fn delete_failed_message(self: Pin<&mut ChatBackend>, client_message_id: &QString);
        /// Fetch these MRIs' presence (a JSON list) into
        /// people_presence_json.
        #[qinvokable]
        fn load_presences(self: Pin<&mut ChatBackend>, mris_json: &QString);
        /// A chat's Notes, as opening Teams' Notes tab: makes them when the
        /// chat has none (`create`), or again after they were deleted
        /// (`recreate`); without `create` only reads them (to follow a file
        /// being made). The answer comes in chat_notes_json.
        #[qinvokable]
        fn chat_notes_load(
            self: Pin<&mut ChatBackend>,
            chat: &QString,
            create: bool,
            recreate: bool,
        );
        /// A bot card's action as Teams sends it (api::bot_invoke): the
        /// message ({thread_id, server_message_id, client_message_id,
        /// bot_mri, app_id, message_type}), the action (an invoke
        /// Action.Submit, an Action.Execute or a card's refresh action) and
        /// the card's inputs; `automatic` for a refresh. The outcome
        /// ({kind: sent | card | message | error, card?, message?}) comes
        /// back in card_invoke_done.
        /// Teams' suggested replies for a chat (api::smart_replies): the
        /// newest set, or null, in smart_replies_ready.
        #[qinvokable]
        fn load_smart_replies(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// A message's video clip as Teams' player plays it
        /// (api::video_clips): `quality` "" for Auto (Teams' MP4) or a
        /// rendition id ("video_480p"). The cached file and the clip's
        /// qualities come back in video_clip_ready.
        #[qinvokable]
        fn video_clip_load(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            url: &QString,
            quality: &QString,
        );
        /// A video shared in a personal account's chat (Teams free plays
        /// it in OneDrive's player): downloaded through its link and
        /// cached; the file comes back in video_clip_ready under `id`.
        #[qinvokable]
        fn personal_video_load(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            share_url: &QString,
            name: &QString,
        );
        /// The clip's ··· ▸ Download video: Teams' MP4 saved as
        /// "MicrosoftTeams-video.mp4".
        #[qinvokable]
        fn video_clip_download(self: Pin<&mut ChatBackend>, url: &QString);
        /// The picture viewer's Download: a message's picture (its cached
        /// copy, `file://…`) saved in the download folder under `name`.
        #[qinvokable]
        fn image_download(self: Pin<&mut ChatBackend>, local_path: &QString, name: &QString);
        /// Store a recorded clip (`path`, its poster `thumb`) in the media
        /// store for `chat_id`'s members, as Teams does once the recorder
        /// is done; video_clip_uploaded(path, {id, error}) follows.
        #[qinvokable]
        fn video_clip_upload(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            path: &QString,
            thumb: &QString,
        );
        /// Send the compose box with a recorded clip before its text
        /// (`clip_json`: {id, duration (ms), width, height}), as Teams'
        /// message carries it. False when it didn't go (refused as Send
        /// refuses: a schedule in the past, too large; the refusal is
        /// shown), so the box keeps it.
        #[qinvokable]
        fn send_with_clip(
            self: Pin<&mut ChatBackend>,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
        ) -> bool;
        /// A new chat's first message whose clip was stored after you'd
        /// moved to another chat (TASK-0953): that message as its box held
        /// it when you left (its HTML, pictures and `options_json`: {quote,
        /// importance, scheduleAt}) with the clip, into `chat`; nothing of
        /// the open chat's box, and its draft left to the caller (only the
        /// draft that is this message goes). False when it didn't go (as
        /// its box's Send refuses: a schedule in the past, too large).
        #[qinvokable]
        fn send_with_clip_to(
            self: Pin<&mut ChatBackend>,
            chat: &QString,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
            options_json: &QString,
        ) -> bool;
        /// A card's or suggested action's item (an imBack button, a
        /// suggested imBack) as the bot gave it, from the masked view's
        /// copy (its JSON; `shown_key` the card version the view shows, or
        /// empty): what an imBack sends as you (TASK-0642, Codex).
        #[qinvokable]
        fn item_as_sent(
            self: Pin<&mut ChatBackend>,
            target_json: &QString,
            shown_key: &QString,
            item_json: &QString,
        ) -> QString;
        #[qinvokable]
        fn card_invoke(
            self: Pin<&mut ChatBackend>,
            op: &QString,
            target_json: &QString,
            action_json: &QString,
            inputs_json: &QString,
            automatic: bool,
        );
        /// A bot message's Action.Submit suggested action: Teams' invoke
        /// (its name, the value's JSON as the invoke value) for the message.
        #[qinvokable]
        fn suggested_invoke(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            target_json: &QString,
            name: &QString,
            value: &QString,
        );
        /// The window gained focus: mark the open chat read.
        #[qinvokable]
        fn mark_current_read(self: Pin<&mut ChatBackend>);
        /// Open (or start) the 1:1 chat with a person by object id.
        #[qinvokable]
        fn open_chat_with(self: Pin<&mut ChatBackend>, oid: &QString, name: &QString);
        /// Your 1:1 chat's id with this person (object id), without
        /// opening it (Teams' meeting chat tabs).
        #[qinvokable]
        fn one_on_one_chat_id(self: &ChatBackend, oid: &QString) -> QString;
        /// A group chat with these people (comma-separated object ids) for
        /// a meeting chat tab (Teams' Add a chat as a tab with several
        /// people), made without opening it: meeting_private_chat_created.
        #[qinvokable]
        fn create_meeting_private_chat(self: Pin<&mut ChatBackend>, oids: &QString);
        /// Start the 1:1 chat with someone on Teams free (`mri`, found by
        /// their address in the new chat form), as Teams does with the
        /// first message: the chat is made, opened, and group_chat_created
        /// says so (the form's message then goes into it).
        #[qinvokable]
        fn start_external_chat(self: Pin<&mut ChatBackend>, mri: &QString, name: &QString);
        /// Send a quick message (a call's Details, a profile card) to a
        /// person (MRI) or a chat (thread id), leaving the compose box and
        /// its draft alone.
        #[qinvokable]
        fn send_quick_message(self: Pin<&mut ChatBackend>, target: &QString, text: &QString);
        /// A send_quick_message finished: named by what was asked (`target`
        /// as given, `text` trimmed), so each sender takes only its own
        /// send's answer (TASK-0951; callActionDone("quick", ok) names none).
        #[qsignal]
        fn quick_message_done(
            self: Pin<&mut ChatBackend>,
            target: QString,
            text: QString,
            ok: bool,
        );
        /// Add or remove our reaction on a message in the open chat.
        #[qinvokable]
        fn toggle_reaction(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            key: &QString,
            on: bool,
        );
        /// Everyone who reacted with `key` to a message whose pill counts
        /// more than its message lists (Teams' Unlimited Reactions):
        /// answered with `reaction_users_loaded`.
        #[qinvokable]
        fn load_reaction_users(self: Pin<&mut ChatBackend>, message_id: &QString, key: &QString);
        /// Replace the text of one of our messages in the open chat.
        #[qinvokable]
        fn edit_message(self: Pin<&mut ChatBackend>, message_id: &QString, text: &QString);
        /// Follow or unfollow a channel thread (Teams' Follow thread).
        #[qinvokable]
        fn set_thread_following(self: Pin<&mut ChatBackend>, root_id: &QString, follow: bool);
        /// A Threads-layout thread's read state in the open channel, as
        /// Teams changes it: `change` "read" (to `newest_reply`), "clear"
        /// (the Mark as unread bookmark) or "unread" (from `newest_reply`).
        #[qinvokable]
        fn set_thread_read(
            self: Pin<&mut ChatBackend>,
            root_id: &QString,
            change: &QString,
            newest_reply: &QString,
        );
        /// Edit one of our messages in place, as Teams does: the editor's
        /// rich text (formatting kept) and the quote it keeps (JSON, or
        /// empty for none).
        #[qinvokable]
        fn edit_message_rich(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            editor_html: &QString,
            quote_json: &QString,
            media_json: &QString,
        );
        /// As edit_message_rich, with what Teams' edit box adds (TASK-0263):
        /// `extras_json` {importance ("high", "urgent", "" or absent to
        /// keep), removedFiles [objectUrl], files (send_files' lines: local
        /// paths and "cloud:" files), loop {component_url,
        /// card_client_id}, clip {id, url, duration, width, height}}.
        #[qinvokable]
        fn edit_message_with(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            editor_html: &QString,
            quote_json: &QString,
            media_json: &QString,
            extras_json: &QString,
        );
        /// Delete one of our messages in the open chat.
        #[qinvokable]
        fn delete_message(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// Undo a delete made in this session.
        #[qinvokable]
        fn undo_delete_message(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// The user is typing in the open chat; tells the others (at most
        /// every few seconds).
        #[qinvokable]
        fn user_typing(self: Pin<&mut ChatBackend>);
        /// Keep (or, when empty, drop) the unsent text for a chat.
        #[qinvokable]
        fn set_draft(self: Pin<&mut ChatBackend>, chat_id: &QString, text: &QString);
        /// Keep (or, when `text` is empty, drop) a chat's unsent draft with
        /// its formatting: the compose box's text, its RichText HTML and
        /// the fun picker's pictures in it (JSON).
        #[qinvokable]
        fn save_draft(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            text: &QString,
            html: &QString,
            media_json: &QString,
        );
        /// The box's quote, delivery option and schedule now (JSON {quote,
        /// importance, scheduleAt}), for a returned message's kept draft:
        /// those the user cleared go from it too (0.6.1).
        #[qinvokable]
        fn set_draft_options(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            options_json: &QString,
        );
        /// A refused sign-in (draftsDue, Codex on #976): what a box holds
        /// (JSON {text, html, media, quote, importance, scheduleAt, post,
        /// took}) kept under `key` beside the draft kept there
        /// (box_beside_kept). "" when nothing was kept (sealed, or nothing
        /// in the box), "own" when the draft is the box's alone, "joined"
        /// when another's is kept with it.
        #[qinvokable]
        fn keep_box_beside(
            self: Pin<&mut ChatBackend>,
            key: &QString,
            box_json: &QString,
        ) -> QString;
        /// A message kept in its box (refused at Send, or held with its
        /// clip): its quote, delivery option and schedule (JSON {quote,
        /// importance, scheduleAt}) into its chat's draft, whatever it
        /// carried, so switching chats or a restart keeps them
        /// (TASK-0978). False when the chat has no draft to keep them in.
        #[qinvokable]
        fn keep_draft_options(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            options_json: &QString,
        ) -> bool;
        /// The unsent text kept for a chat, or "".
        #[qinvokable]
        fn draft_for(self: Pin<&mut ChatBackend>, chat_id: &QString) -> QString;
        /// The draft kept for a chat as JSON {text, html, media, editHtml,
        /// editMedia, conflict}, or "" for none (a draft from before
        /// formatting was kept has no html; one taken from another device
        /// has its edit form; conflict is another device's different draft:
        /// {text, editHtml, editMedia, time}).
        #[qinvokable]
        fn draft_json(self: Pin<&mut ChatBackend>, chat_id: &QString) -> QString;
        /// A kept compose box's quote (JSON) back in its box, as the chat's
        /// meeting allows now (identity_mask::shown_quote_json); null for
        /// what isn't a quote.
        #[qinvokable]
        fn shown_quote(self: &ChatBackend, chat_id: &QString, quote_json: &QString) -> QString;
        /// Messages you pressed Send on that hadn't gone when OST closed
        /// (TASK-1083): the account's held file as a JSON list, without
        /// those the outbox already has under their id. "[]" for none.
        #[qinvokable]
        fn held_json(self: Pin<&mut ChatBackend>) -> QString;
        /// Keep the account's held messages (a JSON list, each with an
        /// id), whole; "[]" removes the file. False when not kept (signed
        /// out, or this sign-in's file couldn't be read and stays as it is).
        #[qinvokable]
        fn set_held(self: Pin<&mut ChatBackend>, json: &QString) -> bool;
        /// A new held message's id: a client message id, which the message
        /// takes when it goes (`send_next_as`).
        #[qinvokable]
        fn new_held_id(self: Pin<&mut ChatBackend>) -> QString;
        /// The next message sent into `chat_id` takes `id` (a held
        /// message's) as its client message id; "" clears it. Set right
        /// before a held message's Send and cleared right after.
        #[qinvokable]
        fn send_next_as(self: Pin<&mut ChatBackend>, chat_id: &QString, id: &QString);
        /// Of `paths_json` (a JSON list of local paths, the held message
        /// `id`'s files and recording), those no longer there, or leading
        /// to another file than when it was held, as a JSON list.
        #[qinvokable]
        fn missing_files(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            paths_json: &QString,
        ) -> QString;
        /// Another device's draft for this chat (Teams' "Saved draft"):
        /// `use_it` puts it in place of this one, else it is discarded.
        #[qinvokable]
        fn resolve_draft_conflict(self: Pin<&mut ChatBackend>, chat_id: &QString, use_it: bool);
        /// Teams' size check before sending: whether the compose box's HTML
        /// (with its pictures, JSON) is past maxMessageContentSize once in
        /// Teams' form.
        #[qinvokable]
        fn compose_too_large(
            self: &ChatBackend,
            editor_html: &QString,
            media_json: &QString,
        ) -> bool;
        /// Why Send would refuse this message, asked before a box lets go
        /// of anything (0.6.2): Teams' words, or "" when it goes. `kind`
        /// names the send path and what it measures: "message" (sendMessage,
        /// a quick message: the text), "rich" (sendRich, sendRichMedia: the
        /// quote and the editor HTML with its pictures), else ("reply",
        /// "post", "window" and the rest) the editor HTML with its pictures.
        /// `schedule_ms` is the time it's scheduled for ("" for none), and
        /// `clip_json` a recorded clip that goes with it (the recorder's
        /// `{id, url, duration, width, height}`, "" for none): its card
        /// counts. The same check those paths make (`refusal` over
        /// `sent_len`).
        #[qinvokable]
        fn send_refusal(
            self: &ChatBackend,
            kind: &QString,
            body: &QString,
            media_json: &QString,
            quote_json: &QString,
            schedule_ms: &QString,
            clip_json: &QString,
        ) -> QString;
        /// Read which message actions you used (messageActionUsageJson).
        #[qinvokable]
        fn load_message_action_usage(self: Pin<&mut ChatBackend>);
        /// A message menu item was picked: record it where Teams does
        /// (Teams' own action id, such as "share-to-outlook"), so both
        /// order the menus' secondary items alike.
        #[qinvokable]
        fn record_message_action(self: Pin<&mut ChatBackend>, action_id: &QString);
        /// Open a channel post's thread in a window of its own (Teams' Open
        /// conversation in new window): its messages load into
        /// thread_windows_json and stay live until it closes.
        #[qinvokable]
        fn open_thread_window(self: Pin<&mut ChatBackend>, channel_id: &QString, root_id: &QString);
        #[qinvokable]
        fn close_thread_window(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
        );
        /// A whole channel in a window of its own (Teams' channel Open in
        /// new window): its posts load into thread_windows_json under the
        /// channel's id and stay live until it closes.
        #[qinvokable]
        fn open_channel_window(self: Pin<&mut ChatBackend>, channel_id: &QString);
        #[qinvokable]
        fn close_channel_window(self: Pin<&mut ChatBackend>, channel_id: &QString);
        /// A chat in a window of its own (its menu's Open in new window):
        /// its messages load into thread_windows_json under "win:<chat>"
        /// and stay live until it closes.
        #[qinvokable]
        fn open_chat_window(self: Pin<&mut ChatBackend>, chat_id: &QString);
        #[qinvokable]
        fn close_chat_window(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// A message from a chat window (its compose's rich text, media and
        /// quote), to that chat.
        #[qinvokable]
        fn send_chat_window_message(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        ) -> QString;
        /// Files from a chat window, to that chat.
        #[qinvokable]
        fn send_chat_window_files(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            paths: &QString,
            text: &QString,
        ) -> QString;
        /// As send_chat_window_files, with the window's box's formatted
        /// text (its HTML), its pictures (uploaded first) and its quote.
        #[qinvokable]
        fn send_chat_window_files_html(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            paths: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        ) -> QString;
        /// A new post from a channel window (its compose's rich text,
        /// media and quote).
        #[qinvokable]
        fn send_channel_post(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        ) -> QString;
        /// A new post with a recorded video clip from a channel window
        /// (`clip_json`: the recorder's stored clip, {id, url, duration
        /// (ms), width, height}): the clip's card, then the compose's rich
        /// text, as the main window's post carries it.
        #[qinvokable]
        fn send_channel_clip_post(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        ) -> QString;
        /// Files sent as a reply in a thread window.
        #[qinvokable]
        fn send_thread_files(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            paths: &QString,
            text: &QString,
        );
        /// Files sent as a reply with the reply box's formatted text (a
        /// channel post's Reply in thread).
        #[qinvokable]
        fn send_thread_files_html(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            paths: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        ) -> QString;
        /// Reply in a thread window: the compose's rich text, media and
        /// quote, sent to "<channel>;messageid=<post>".
        #[qinvokable]
        fn send_thread_reply(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
            also_channel: bool,
        ) -> QString;
        /// A post's reply with a recorded video clip (the recorder's
        /// stored clip), in the post's thread.
        #[qinvokable]
        fn send_thread_clip(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
            also_channel: bool,
        ) -> QString;
        /// Start a group chat with these people (comma-separated object
        /// ids), optionally named, and send its first message.
        #[qinvokable]
        fn create_group_chat(
            self: Pin<&mut ChatBackend>,
            oids: &QString,
            topic: &QString,
            first_message: &QString,
        );
        /// Load the page of messages before the oldest shown.
        #[qinvokable]
        fn load_older_messages(self: Pin<&mut ChatBackend>);
        /// Ask for the open chat's messages again now (the pane's Retry).
        #[qinvokable]
        fn retry_messages(self: Pin<&mut ChatBackend>);
        /// Hide a chat from the list until something newer is said, or show
        /// it again (Teams' Hide / Unhide).
        #[qinvokable]
        fn set_chat_hidden(self: Pin<&mut ChatBackend>, chat_id: &QString, hidden: bool);
        /// Teams' Remove chat history: the chat leaves your list and its
        /// messages so far are gone for you only; an open one moves to the
        /// next chat.
        #[qinvokable]
        fn remove_chat_history(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// Leave a group chat (Teams' Leave).
        #[qinvokable]
        fn leave_chat(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// Count a group chat's members into chat_member_counts_json
        /// (Teams' Leave needs at least 3).
        #[qinvokable]
        fn chat_member_counts_load(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// Load the chat list's sections.
        #[qinvokable]
        fn folders_load(self: Pin<&mut ChatBackend>);
        /// Load the Viva Engage communities you belong to into
        /// communities_json (from Teams' chat sync, at most every ten
        /// minutes).
        #[qinvokable]
        fn communities_load(self: Pin<&mut ChatBackend>);
        /// Mark a community (its 19:…@EngageCommunity id) read, as Teams
        /// does when it's picked: read in the list at once, then on the
        /// server.
        #[qinvokable]
        fn community_mark_read(self: Pin<&mut ChatBackend>, id: &QString);
        /// A community's ··· menu (Teams desktop 26304): "link" copies its
        /// link, as Teams' Copy link; "hide" (Teams' unfollow) and "leave"
        /// take it out of the list once the service has done it.
        #[qinvokable]
        fn community_action(self: Pin<&mut ChatBackend>, action: &QString, id: &QString);
        /// Change the chat list's sections as Teams does: `action` is
        /// "expand"/"collapse" (folder id), "expandAll"/"collapseAll",
        /// "create" (name, optional item and from), "rename" (folder id,
        /// name), "delete" (folder id), "move" (item, to, optional from and
        /// index), "add" (item, to, optional from: at the end) or "remove"
        /// (item, from) or "reorder" (folder id, order:
        /// the section's conversation ids in their new order), "update"
        /// (folder id, any of sort, view, hierarchical) or "slice" (Quick
        /// views' folder id, item: the slice, gesture). `args` is a JSON
        /// object.
        #[qinvokable]
        fn folder_action(self: Pin<&mut ChatBackend>, action: &QString, args: &QString);
        /// Load the chat list again (its error's Retry).
        #[qinvokable]
        fn retry_chats(self: Pin<&mut ChatBackend>);
        /// Put the teams in this order (a JSON array of team thread ids), as
        /// Teams' drag and drop and Start reordering save it.
        #[qinvokable]
        fn reorder_teams(self: Pin<&mut ChatBackend>, thread_ids: &QString, moved: &QString);
        /// Share an app (Teams' Share form): `targets_json` as the Forward
        /// dialog's picks.
        #[qinvokable]
        fn share_app(
            self: Pin<&mut ChatBackend>,
            app_id: &QString,
            targets_json: &QString,
            note: &QString,
            card: bool,
        );
        /// The conversation the last share went to (the "shared" dialog's
        /// View opens it).
        #[qinvokable]
        fn shared_conversation(self: &ChatBackend) -> QString;
        /// A channel tab's menu: "rename" (to `arg`), "left", "right" or
        /// "remove" tab `tab_id`, or "converse" (Start conversation in its
        /// Conversation pane; the outcome carries the new root post); the
        /// outcome goes to channelTabResult and the tabs reload.
        /// A channel's menu (More channel options, or its row in the list):
        /// "notify" (arg all|mentions|mute), "customize" (arg JSON {mode,
        /// tag, channel_team, dsk, follow_all, newest}), "notify-load",
        /// "hide", "show", "edit" (arg JSON {displayName?, description?,
        /// chatModalityType?}), "email" (get or create), "email-senders"
        /// (arg JSON {allowed, domains}), "email-remove", "copy-link" (arg
        /// the channel's name), "posts-at-top" / "posts-at-bottom". The
        /// outcome goes to channelActionResult; the team list reloads.
        #[qinvokable]
        fn channel_action(
            self: Pin<&mut ChatBackend>,
            op: &QString,
            team_id: &QString,
            channel_id: &QString,
            arg: &QString,
        );
        /// Mark all as read (chat pane > More list options, Shift+Esc) for
        /// Teams' app type: "unified", "chat", "channel", "split_channel"
        /// or "engage_community".
        #[qinvokable]
        fn mark_all_read(self: Pin<&mut ChatBackend>, app_type: &QString);
        /// Retry a post (or its edit) in the channels it didn't reach: by
        /// its cross-post's id (missed_channels_json).
        #[qinvokable]
        fn retry_missed_channels(self: Pin<&mut ChatBackend>, id: &QString);
        /// Cancel instead: the post no longer says it.
        #[qinvokable]
        fn dismiss_missed_channels(self: Pin<&mut ChatBackend>, id: &QString);
        /// Load the team list again (after creating or joining a team).
        #[qinvokable]
        fn reload_teams(self: Pin<&mut ChatBackend>);
        /// A banner's quick reply: send `text` to `chat_id`.
        #[qinvokable]
        fn banner_reply(self: Pin<&mut ChatBackend>, chat_id: &QString, text: &QString);
        /// A banner's quick reaction: react with `key` to the message.
        #[qinvokable]
        fn banner_react(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            message_id: &QString,
            key: &QString,
        );
        /// A link's preview from Teams' URL preview service, for compose:
        /// url_preview_fetched(url, json) ("" when there is none).
        #[qinvokable]
        fn fetch_url_preview(self: Pin<&mut ChatBackend>, url: &QString);
        /// The next message's link preview (compose's, shown or removed),
        /// "fetch" to get it as the message goes, or "".
        #[qinvokable]
        fn set_next_url_preview(self: Pin<&mut ChatBackend>, json: &QString);
        /// Remove the preview from your sent message (Teams' X).
        #[qinvokable]
        fn remove_url_preview(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// A link's preview for compose as Teams makes it: the card of the
        /// app that unfurls the link (app_link_card_fetched), else Teams'
        /// URL preview (url_preview_fetched). `chat_id` is the
        /// conversation the app is asked from; its card comes back with it,
        /// for that conversation's box alone (TASK-1068).
        #[qinvokable]
        fn fetch_link_preview(self: Pin<&mut ChatBackend>, url: &QString, chat_id: &QString);
        /// An app link card's permission card: "install" (Show Preview:
        /// install the app for you, then ask it; arg = the app id) or
        /// "requery" (after signing in; arg = the sign-in result). The card
        /// comes back as app_link_card_fetched.
        #[qinvokable]
        fn app_link_action(
            self: Pin<&mut ChatBackend>,
            op: &QString,
            url: &QString,
            chat_id: &QString,
            arg: &QString,
        );
        /// The next message's app link card (compose's, maybe collapsed),
        /// or "".
        #[qinvokable]
        fn set_next_app_card(self: Pin<&mut ChatBackend>, json: &QString);
        /// The next message's compose Loop component ({component_url,
        /// card_client_id}), or "".
        #[qinvokable]
        fn set_next_loop(self: Pin<&mut ChatBackend>, json: &QString);
        /// Send files (newline-separated paths or file:// URLs) to the open
        /// chat, with optional text, the way Teams does.
        #[qinvokable]
        fn send_files(self: Pin<&mut ChatBackend>, paths: &QString, text: &QString);
        /// As send_files, with the compose box's formatted text (its HTML),
        /// its pictures (uploaded first), and the next message's quote and
        /// delivery option.
        #[qinvokable]
        fn send_files_html(
            self: Pin<&mut ChatBackend>,
            paths: &QString,
            editor_html: &QString,
            media_json: &QString,
        );
        /// Set a group chat's picture (Teams' Change profile picture):
        /// `source` "preset:{name}" (one of Teams' presets),
        /// "emoji:{id}" (a Teams emoticon), "file:{path}" (a picture from
        /// this device, up to 4 MB) or "default" (back to the members'
        /// merged picture). The outcome comes as group_picture_saved.
        #[qinvokable]
        fn set_group_picture(self: Pin<&mut ChatBackend>, chat_id: &QString, source: &QString);
        /// Whether a group chat has a picture of its own (set with Change
        /// profile picture), as its thread last said.
        #[qinvokable]
        fn has_group_picture(self: &ChatBackend, chat_id: &QString) -> bool;
        /// Whether a chat that no row of the chat list tells of (yet) is a
        /// group's or a meeting's. `chatStore.isGroup` asks the row first.
        #[qinvokable]
        fn is_group_thread(self: &ChatBackend, chat_id: &QString) -> bool;
        /// Whether a 1:1 bot's chat takes messages: answers with
        /// bot_messaging_known (a notification-only bot's doesn't).
        #[qinvokable]
        fn load_bot_messaging(self: Pin<&mut ChatBackend>, chat_id: &QString, bot: &QString);
        /// A bot chat's answer to load_bot_messaging.
        #[qsignal]
        fn bot_messaging_known(
            self: Pin<&mut ChatBackend>,
            chat_id: QString,
            notification_only: bool,
        );
        /// A group picture saved ("" error) or not.
        #[qsignal]
        fn group_picture_saved(self: Pin<&mut ChatBackend>, chat_id: QString, error: QString);
        /// Start uploading a file attached in a compose box (Teams uploads
        /// as it attaches, its card showing the progress: TASK-0618);
        /// sending takes the finished upload.
        #[qinvokable]
        fn start_attach_upload(self: Pin<&mut ChatBackend>, chat_id: &QString, path: &QString);
        /// A compose box's attached file removed: its upload stops, or the
        /// uploaded file goes to the recycle bin (Teams' Remove
        /// attachment).
        #[qinvokable]
        fn cancel_attach_upload(self: Pin<&mut ChatBackend>, chat_id: &QString, path: &QString);
        /// Send a formatted message (the compose editor's rich text).
        #[qinvokable]
        fn send_rich(self: Pin<&mut ChatBackend>, editor_html: &QString);
        /// As send_rich, with the fun picker's emoticons, GIFs and stickers
        /// in the compose box (`media_json`: [{src, kind, id, title,
        /// unicode, url, width, height}]) sent in Teams' form.
        #[qinvokable]
        fn send_rich_media(
            self: Pin<&mut ChatBackend>,
            editor_html: &QString,
            media_json: &QString,
        );
        /// A chat or channel was opened (select_chat), the same one again
        /// included: whatever stood in the conversation's place gives way
        /// (a community's page).
        #[qsignal]
        fn chat_opened(self: Pin<&mut ChatBackend>, id: QString);
        /// Deleting this message failed (Teams' "Delete failed", 436560;
        /// TASK-0616).
        #[qsignal]
        fn delete_failed(self: Pin<&mut ChatBackend>, message_id: QString);
        /// Who reacted with `key` to a message (`load_reaction_users`): a
        /// JSON list of {mri, name, key, me}, in the service's order.
        #[qsignal]
        fn reaction_users_loaded(
            self: Pin<&mut ChatBackend>,
            message_id: QString,
            key: QString,
            users_json: QString,
        );
        /// Who reacted with `key` couldn't be listed in full (the first
        /// page failed, or a later one did after `reaction_users_loaded`
        /// gave the people before it): the list says so rather than look
        /// as if fewer people reacted.
        #[qsignal]
        fn reaction_users_incomplete(
            self: Pin<&mut ChatBackend>,
            message_id: QString,
            key: QString,
        );
        /// A chat's draft changed from another device (Teams' roamed
        /// drafts): its compose box loads it again if untouched.
        #[qsignal]
        fn draft_arrived(self: Pin<&mut ChatBackend>, chat_id: QString);
        /// Another account's load or sign-in (Codex on #976): every window
        /// holding a conversation of the account before closes, its box
        /// with it, while the drafts are sealed.
        #[qsignal]
        fn account_gone(self: Pin<&mut ChatBackend>);
        /// A refused sign-in, first (Codex on #976): a chat's box saves
        /// what it holds whole now, its draft and its options, as leaving
        /// its chat does, before the boxes kept beside a draft (draftsDue),
        /// so nothing replaces those after them.
        #[qsignal]
        fn boxes_save_due(self: Pin<&mut ChatBackend>);
        /// A refused sign-in, before its seal (Codex on #976): every box
        /// that keeps its text beside a draft (a post's reply box, a
        /// channel's window's new post) keeps it now, after boxesSaveDue,
        /// as it is still the same account's.
        #[qsignal]
        fn drafts_due(self: Pin<&mut ChatBackend>);
        /// What rename_chat ("name", its new name in `value`),
        /// add_chat_members or remove_chat_member ("people") did in
        /// `chat_id`, or `error`: a chat's own window, which nothing else
        /// tells, follows it.
        #[qsignal]
        fn chat_changed_here(
            self: Pin<&mut ChatBackend>,
            chat_id: QString,
            change: QString,
            value: QString,
            error: QString,
        );
        /// A chat's suggested replies arrived (JSON SuggestionSet or "null").
        #[qsignal]
        fn smart_replies_ready(self: Pin<&mut ChatBackend>, chat_id: QString, json: QString);
        /// A video_clip_load finished: {id, quality, path (file URL),
        /// qualities: [{id, height}], error}.
        #[qsignal]
        fn video_clip_ready(self: Pin<&mut ChatBackend>, id: QString, json: QString);
        /// Teams' Editor: a compose box's critiques (JSON [{id, start,
        /// length, category, word, suggestions}]).
        #[qsignal]
        fn editor_critiques(self: Pin<&mut ChatBackend>, doc: QString, critiques_json: QString);
        /// A Write with Copilot answer: the HTML so far (or whole, once
        /// `done`), its text, or an error.
        #[qsignal]
        fn compose_copilot_update(
            self: Pin<&mut ChatBackend>,
            request: QString,
            html: QString,
            text: QString,
            done: bool,
            error: QString,
        );
        /// A video_clip_upload finished: the recording's path and {id,
        /// url, error}.
        #[qsignal]
        fn video_clip_uploaded(self: Pin<&mut ChatBackend>, path: QString, json: QString);
        /// leave_chat left `chat_id` (what waited to go there goes with it:
        /// FirstMessageClip).
        #[qsignal]
        fn chat_left(self: Pin<&mut ChatBackend>, chat_id: QString);
        /// remove_chat_history deleted `chat_id` for you (what a compose box
        /// kept for it goes with it: KeptBoxes).
        #[qsignal]
        fn chat_removed(self: Pin<&mut ChatBackend>, chat_id: QString);
        /// create_group_chat made the chat and opened it.
        #[qsignal]
        fn group_chat_created(self: Pin<&mut ChatBackend>, id: QString);
        /// What a start_external_chat or create_group_chat request got, named
        /// by what was asked (`asked`: the person's mri, or the oids as
        /// given), so what waits for that chat (a call, a first message) is
        /// bound to it, never to whichever chat opens next (TASK-0946):
        /// `outcome` "made" (with the chat's `id`, open by then), "refused"
        /// (after new_chat_refused) or "failed". Every request gets one.
        #[qsignal]
        fn new_chat_answered(
            self: Pin<&mut ChatBackend>,
            asked: QString,
            id: QString,
            outcome: QString,
        );
        /// Teams free's groups service refused a new chat (a personal
        /// account's start_external_chat or create_group_chat): its first
        /// message shows as "Failed to send." in the new chat form.
        #[qsignal]
        fn new_chat_refused(self: Pin<&mut ChatBackend>);
        /// create_meeting_private_chat made the group chat for a meeting
        /// chat tab (`oids` as asked; `chat_id` empty when it failed).
        #[qsignal]
        fn meeting_private_chat_created(
            self: Pin<&mut ChatBackend>,
            oids: QString,
            chat_id: QString,
        );
        /// answer_chat_request finished (`ok` false: it failed, the status
        /// bar says why).
        #[qsignal]
        fn chat_request_answered(
            self: Pin<&mut ChatBackend>,
            chat_id: QString,
            action: QString,
            ok: bool,
        );
        /// A card_invoke finished: its op, the outcome (JSON) and an error.
        #[qsignal]
        fn card_invoke_done(
            self: Pin<&mut ChatBackend>,
            op: QString,
            result: QString,
            error: QString,
        );
        /// A suggested_invoke finished (its message; an error or "").
        #[qsignal]
        fn suggested_invoke_done(self: Pin<&mut ChatBackend>, message_id: QString, error: QString);
        /// A chat message in the call's chat from someone else (Teams'
        /// chat bubble): their MRI, name and the message's text.
        #[qsignal]
        fn chat_bubble(self: Pin<&mut ChatBackend>, mri: QString, name: QString, text: QString);
        #[qsignal]
        fn url_preview_fetched(self: Pin<&mut ChatBackend>, url: QString, json: QString);
        #[qsignal]
        fn app_link_card_fetched(
            self: Pin<&mut ChatBackend>,
            url: QString,
            chat_id: QString,
            json: QString,
        );

    }

    impl cxx_qt::Threading for ChatBackend {}
    impl cxx_qt::Constructor<()> for ChatBackend {}
}

use super::*;

domain::domain_slot!(CHAT, qobject::ChatBackend);

/// Suggested-reply sets pushed so far, by chat (TASK-0879): a read's
/// answer counts only if none came for its chat while it was on its way
/// (Codex on #740; another chat's push doesn't outdate it).
static SMART_REPLIES_PUSHED: std::sync::Mutex<Option<HashMap<String, u64>>> =
    std::sync::Mutex::new(None);

/// How many suggested-reply sets have been pushed for `chat`.
pub(super) fn smart_replies_pushed(chat: &str) -> u64 {
    SMART_REPLIES_PUSHED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|m| m.get(chat).copied())
        .unwrap_or(0)
}

/// A suggested-reply set was pushed for `chat`.
pub(super) fn note_smart_replies_pushed(chat: &str) {
    *SMART_REPLIES_PUSHED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .entry(chat.to_string())
        .or_insert(0) += 1;
}

/// Whether a read asked when `asked` sets had been pushed still stands now
/// that `now` have.
pub(super) fn read_answer_still_current(asked: u64, now: u64) -> bool {
    asked == now
}

/// Whether a chat's pushed suggested replies are shown anywhere: the open
/// chat, or a chat in a window of its own (its Conversation takes them by
/// chat id; Codex on #740).
pub(super) fn pushed_replies_shown(
    current: &str,
    windows: &HashMap<String, u32>,
    chat: &str,
) -> bool {
    current == chat || windows.get(&format!("win:{chat}")).is_some_and(|n| *n > 0)
}

/// Whether selecting `chat` starts its messages' load: not while a load of
/// that chat is on its way (`opening`), which serves the second select too
/// (TASK-0916).
pub(super) fn select_loads(chat: &str, opening: Option<&str>) -> bool {
    !chat.is_empty() && opening != Some(chat)
}

/// Your teams' tag cards for the To: line, kept 10 minutes (Teams keeps
/// them in its people-targeting cache).
static TAG_CARDS: std::sync::Mutex<Option<(std::time::Instant, Vec<serde_json::Value>)>> =
    std::sync::Mutex::new(None);

async fn my_tag_cards_cached(client: &TeamsClient) -> Vec<serde_json::Value> {
    if let Ok(g) = TAG_CARDS.lock()
        && let Some((at, cards)) = g.as_ref()
        && at.elapsed() < std::time::Duration::from_secs(600)
    {
        return cards.clone();
    }
    match api::teams::my_tag_cards(client).await {
        Ok(cards) => {
            if let Ok(mut g) = TAG_CARDS.lock() {
                *g = Some((std::time::Instant::now(), cards.clone()));
            }
            cards
        }
        Err(e) => {
            tracing::debug!("tag cards: {}", short_error(&e));
            Vec::new()
        }
    }
}
pub(crate) fn chats_json() -> QString {
    CHAT.with(|o| o.chats_json().clone()).unwrap_or_default()
}
/// Your meeting-chat notification settings changed (TASK-0924): the
/// meeting chats muted by them follow, with no list read (publish_chats
/// mutes them again as the settings now are; also any list read in flight
/// meanwhile, as it's published).
pub(crate) fn meeting_chat_settings_changed() {
    CHAT.queue(|mut o| {
        let changed =
            remute_by_settings(&mut o.as_mut().rust_mut().chats, api::meeting_chat_muted_in);
        if changed {
            o.as_mut().publish_chats();
        }
    });
}
pub(crate) fn set_chats_json(v: QString) {
    CHAT.with(|o| {
        o.show_chats(&v.to_string());
    });
}
/// The list's load failed with nothing to show (Teams' load error and
/// Retry), or loaded again.
pub(crate) fn set_chats_failed(v: bool) {
    CHAT.with(|o| o.set_chats_failed(v));
}
pub(crate) fn set_messages_json(v: QString) {
    CHAT.with(|o| o.show_messages(&v.to_string()));
}

/// A chat action's answer as the meetings it touches allow (TASK-0642, the
/// audit): rows from many chats (Saved, Followed, Mentions) each by its
/// own chat, an answer about one meeting's chat (its report details) by
/// that chat.
fn channel_answer_shown(channel: &str, answer: &str) -> String {
    let rows = identity_mask::scrub_rows_by_chat(answer, "thread_id");
    if channel.starts_with("19:") {
        identity_mask::scrub_chat_json(channel, &rows)
    } else {
        rows
    }
}

/// The meeting's masking changed (TASK-0642): the views of the open chat
/// that name people are published again through it.
pub(crate) fn remask_chat_views() {
    CHAT.with(|mut o| {
        let raw = o.rust().messages_raw.clone();
        o.as_mut().show_messages(&raw);
        let members = o.rust().members_raw.clone();
        o.as_mut().show_chat_members(&members);
        // (From the feed as fetched: someone promoted sees it unmasked.)
        let activity = o.rust().activity_raw.clone();
        o.as_mut().show_activity(&activity);
        // (From the chats as fetched: someone promoted sees them unmasked.)
        o.as_mut().publish_chats();
        // Results already loaded (Find in chat, the search page): masked
        // now too, not only when they're loaded again (Codex).
        // (From the results as fetched: someone promoted sees them unmasked.)
        let find = o.rust().find_raw.clone();
        o.as_mut().show_find(&find);
        let search = o.rust().search_raw.clone();
        o.as_mut().show_search_page(&search);
        // The open chat's pinned-message banner (Codex).
        let chat = o.current_chat_id().to_string();
        let pinned = QString::from(pinned_banner_json(&chat).as_str());
        if *o.pinned_json() != pinned {
            o.as_mut().set_pinned_json(pinned); // identity_mask: pinned_banner_json masks it
        }
        // The last chat action's answer (Saved, Followed, Mentions: rows
        // from many chats; the audit).
        let (channel, answer) = o.rust().channel_result_raw.clone();
        let shown = QString::from(channel_answer_shown(&channel, &answer).as_str());
        if *o.channel_action_result() != shown {
            o.as_mut().set_channel_action_result(shown); // identity_mask: masked above
        }
        // Chat ▸ Reminders: each as its chat's meeting allows (the audit).
        let reminders = o.rust().reminders_raw.clone();
        let shown =
            QString::from(identity_mask::scrub_rows_by_chat(&reminders, "thread_id").as_str());
        if *o.reminders_json() != shown {
            o.as_mut().set_reminders_json(shown); // identity_mask: masked above
        }
        // The Read by list already loaded, from it as fetched (Codex).
        let (readers_chat, readers) = o.rust().readers_raw.clone();
        if !readers.is_empty() {
            o.as_mut().show_readers(&readers_chat, &readers);
        }
        o.as_mut().refresh_typing();
        o.as_mut().refresh_thread_windows();
        // What QML keeps from earlier answers (who reacted, Read by, a
        // pending quote) is let go or rebuilt (maskingGeneration): last, so
        // its handlers see every view, the windows' too, already masked
        // (Codex).
        o.as_mut().rust_mut().card_shown.clear();
        o.as_mut().rust_mut().card_shown_seq.clear();
        let generation = o.masking_generation().wrapping_add(1);
        o.as_mut().set_masking_generation(generation);
    });
}
pub(crate) fn current_chat_id() -> QString {
    CHAT.with(|o| o.current_chat_id().clone())
        .unwrap_or_default()
}
pub(crate) fn set_current_chat_id(v: QString) {
    CHAT.with(|o| o.set_current_chat_id(v));
}
/// Sign-out: the drafts kept in memory go, none written until the next
/// sign-in (`seal_drafts`).
pub(crate) fn seal_signed_out_drafts() {
    CHAT.with(|mut o| {
        seal_drafts(&mut o.as_mut().rust_mut().drafts);
        // (And the files of messages that didn't go: TASK-1014.)
        o.as_mut().rust_mut().returned_files.clear();
    });
}
/// A refused sign-in that needs the sign-in page: the drafts in memory go
/// and none are written until the next sign-in tells whose (`seal_drafts`).
/// The account's files, and its messages' returned files, stay for it.
pub(crate) fn seal_drafts_for_sign_in() {
    CHAT.with(|mut o| seal_drafts(&mut o.as_mut().rust_mut().drafts));
}
/// Whether a roamed-draft request may go, or a drafts list be taken in,
/// with this sign-in (TASK-1153): only the draft's own account's, and not
/// while the drafts are sealed. A sign-in that can't be told
/// (`same_account` says None) sends and takes nothing either; the draft
/// stays as it is here.
pub(crate) fn draft_roams_as(
    me: Option<&teams_cli::identity::AccountIdentity>,
    writer: &str,
    sealed: bool,
) -> bool {
    !sealed && me.and_then(|me| me.same_account(writer)) == Some(true)
}
const DRAFTS_LEFT_ALONE: &str =
    "not the drafts' own account's sign-in, or not told yet: left alone";
/// Whether a drafts list read for the account `reader` may be used now, its
/// drafts and its scheduled messages: only while that account is the one
/// signed in, by the sign-in stored now (TASK-1327), and not while `sealed`
/// (given for what is kept here; rows only shown need the account alone).
/// Asked on the Qt thread, right before each use: another one may have
/// signed in during any wait.
fn drafts_list_still_ours(reader: &str, sealed: bool) -> bool {
    let stored = teams_cli::config::Config::shared().ok();
    let signed = stored.as_ref().and_then(|c| c.identity());
    let ours = draft_roams_as(signed, reader, sealed);
    if !ours {
        tracing::warn!("drafts list: {DRAFTS_LEFT_ALONE}");
    }
    ours
}
/// Signed in: drafts written again (`unseal_drafts`), and this account's
/// shown.
pub(crate) fn unseal_drafts_signed_in() {
    CHAT.with(|mut o| {
        if unseal_drafts(&mut o.as_mut().rust_mut().drafts) {
            o.as_mut().publish_drafts();
        }
    });
}
pub(crate) fn current_chat_name() -> QString {
    CHAT.with(|o| o.current_chat_name().clone())
        .unwrap_or_default()
}
pub(crate) fn set_current_chat_name(v: QString) {
    CHAT.with(|o| o.set_current_chat_name(v));
}
pub(crate) fn set_compose_copilot_json(v: QString) {
    CHAT.with(|o| o.set_compose_copilot_json(v));
}
pub(crate) fn set_channel_posts_at_top(v: bool) {
    CHAT.with(|o| o.set_channel_posts_at_top(v));
}
pub(crate) fn set_messages_cached(v: bool) {
    CHAT.with(|o| o.set_messages_cached(v));
}
pub(crate) fn set_report_result(v: QString) {
    CHAT.with(|o| o.set_report_result(v));
}
pub(crate) fn teams_json() -> QString {
    CHAT.with(|o| o.teams_json().clone()).unwrap_or_default()
}
pub(crate) fn editor_critiques(doc: QString, critiques_json: QString) {
    CHAT.with(|o| o.editor_critiques(doc, critiques_json));
}
pub(crate) fn compose_copilot_update(
    request: QString,
    html: QString,
    text: QString,
    done: bool,
    error: QString,
) {
    CHAT.with(|o| o.compose_copilot_update(request, html, text, done, error));
}

/// A chat's name in the chat list, if it's there (for the call code).
pub(crate) fn chat_name(id: &str) -> Option<String> {
    CHAT.with(|c| chat_logic::call_chat_name(&c.rust().chats, id))
        .flatten()
}

/// How many "changed the group profile picture" rows each chat's timeline
/// had when it last loaded; true when a chat seen before has another. Its
/// thread as read before then names the picture it had: it's read again.
fn picture_updates_changed(chat: &str, count: usize) -> bool {
    static SEEN: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, usize>>> =
        std::sync::OnceLock::new();
    let mut seen = SEEN.get_or_init(Default::default).lock().unwrap();
    let before = seen.insert(chat.to_string(), count);
    let changed = before.is_some_and(|b| b != count);
    if changed {
        api::forget_members(chat);
    }
    changed
}

/// A compose box's attached file uploading (or uploaded) before sending.
#[derive(Default)]
struct AttachUpload {
    /// Which upload this entry is (a file removed and attached again is a
    /// new one; the first one's task, still running, mustn't touch it).
    id: u64,
    /// The card's bar, in whole percent steps.
    progress: f64,
    /// Bytes the uploader has finished, exactly, of `total` (Remove's
    /// check whether the last request can have started).
    done: u64,
    total: u64,
    record: Option<serde_json::Value>,
    error: String,
    task: Option<tokio::task::AbortHandle>,
}

type AttachKey = (String, String);

/// Note an upload's progress (`done` of `total` bytes): the exact count
/// always, the card's bar only in whole percent steps. Whether the bar
/// moved (the card is published again).
fn note_attach_progress(u: &mut AttachUpload, done: u64, total: u64) -> bool {
    u.done = done;
    u.total = total;
    let p = if total == 0 {
        1.0
    } else {
        done as f64 / total as f64
    };
    if (p - u.progress).abs() >= 0.01 || p >= 1.0 {
        u.progress = p;
        true
    } else {
        false
    }
}

fn next_attach_upload_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

fn attach_uploads() -> &'static std::sync::Mutex<std::collections::HashMap<AttachKey, AttachUpload>>
{
    static STORE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<AttachKey, AttachUpload>>,
    > = std::sync::OnceLock::new();
    STORE.get_or_init(Default::default)
}

/// A compose box's file as the store keys it: a local path.
fn local_attach_path(p: &str) -> String {
    crate::link_gate::file_url_to_path(p)
        .to_string_lossy()
        .into_owned()
}

/// The finished upload of a file attached in `chat`, taken for its
/// message (none: still uploading, failed, or never started).
fn take_attach_record(
    conversation: &str,
    chat: &str,
    path: &std::path::Path,
) -> Option<serde_json::Value> {
    let path = path.to_string_lossy().into_owned();
    let mut store = attach_uploads().lock().unwrap();
    // (A channel thread's box keys its uploads by the thread's conversation,
    // "{channel};messageid={root}"; others by the chat.)
    let key = [conversation, chat]
        .into_iter()
        .map(|c| (c.to_string(), path.clone()))
        .find(|k| store.contains_key(k))?;
    // A finished upload goes with the message; a failed one is dropped
    // (the file is uploaded as it's sent), so it can be attached again.
    let done = store
        .get(&key)
        .is_some_and(|u| u.record.is_some() || !u.error.is_empty());
    if !done {
        return None;
    }
    let record = store.remove(&key).and_then(|u| u.record);
    drop(store);
    publish_attach_uploads();
    record
}

/// The uploads as JSON for QML, set on the Qt thread.
fn publish_attach_uploads() {
    let json = {
        let store = attach_uploads().lock().unwrap();
        let map: serde_json::Map<String, serde_json::Value> = store
            .iter()
            .map(|((chat, path), u)| {
                (
                    format!("{chat}\n{path}"),
                    json!({ "progress": u.progress, "done": u.record.is_some(), "error": u.error }),
                )
            })
            .collect();
        serde_json::Value::Object(map).to_string()
    };
    CHAT.queue(move |o| o.set_attach_uploads_json(QString::from(json.as_str())));
}

// Plain accessors for code outside the domain (Qt thread).
pub(crate) fn activity_json() -> QString {
    CHAT.with(|o| o.activity_json().clone()).unwrap_or_default()
}

#[derive(Default)]
pub struct ChatRust {
    find_json: QString,
    attach_uploads_json: QString,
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
    /// The feed and badge shown are the last run's, kept until this
    /// session's first read (TASK-0909).
    activity_kept: bool,
    activity_more: bool,
    /// The older feed page's token (the chat service's syncState), and
    /// whether it is being read.
    pub(super) activity_older: Option<String>,
    pub(super) activity_paging: bool,
    /// An older page was read (a reload keeps what it brought).
    pub(super) activity_paged: bool,
    /// Activity items already seen (no banner for them again), once the
    /// first read set them: api::activity::banner_key, so a second reply
    /// or reaction folded into an item banners as Teams' does. Reads only:
    /// the kept feed shown at start isn't in it (TASK-0909).
    activity_seen: super::kept_start::FeedSeen,
    reminders_set_at: HashMap<String, i64>,
    chats_json: QString,
    messages_json: QString,
    /// The open chat's messages as the backend made them; messages_json is
    /// them as the chat's meeting allows (show_messages).
    pub(super) messages_raw: String,
    /// The open chat's members as fetched (show_chat_members).
    pub(super) members_raw: String,
    /// Find in chat's and the search page's results as fetched: what they
    /// are published again from when the masking changes, either way.
    pub(super) find_raw: String,
    pub(super) search_raw: String,
    /// The activity feed as fetched (show_activity): what it is edited
    /// from and published again from when the masking changes, either way
    /// (Codex).
    pub(super) activity_raw: String,
    /// Read by as fetched, with the chat it is for (show_readers).
    pub(super) readers_raw: (String, String),
    /// The last chat action's answer as made, with its chat (Saved,
    /// Followed, Mentions...), and Chat ▸ Reminders as read: what they are
    /// published again from when the masking changes, either way (an
    /// already masked copy can't be unmasked; Codex).
    pub(super) channel_result_raw: (String, String),
    pub(super) reminders_raw: String,
    /// Cards bots sent back for a message (by its id) that the masking
    /// changed, as sent: their actions go as sent (card_from_store).
    pub(super) card_replies: HashMap<String, Vec<String>>,
    /// The card each view shows in place of a message's card, as sent: the
    /// bot's last card answer for it, by the view's invoke op (its tag and
    /// the card's key, `refresh:` taken out). A card not here shows as the
    /// message has it. Its inputs map back from this one version only
    /// (card_from_store; Codex). Let go when the masking changes, as QML
    /// lets its replaced cards go then.
    pub(super) card_shown: HashMap<String, String>,
    /// The request each kept version came from (its op's sequence number,
    /// BotCardActions' requestSeq): an older request's answer arriving
    /// after a newer one's doesn't replace it, as the view keeps the newer
    /// card (Codex).
    pub(super) card_shown_seq: HashMap<String, u64>,
    chat_read_to: QString,
    current_chat_id: QString,
    current_chat_name: QString,
    folders_json: QString,
    communities_json: QString,
    chat_member_counts_json: QString,
    team_tags_json: QString,
    pub(super) folders: teams_cli::api::folders::Folders,
    share_state: QString,
    /// Where the last share went (the "View" button opens it).
    pub(super) shared_to: String,
    scheduled_json: QString,
    window_scheduled_json: QString,
    missed_channels_json: QString,
    failed_actions_json: QString,
    scheduled_loads: chat_logic::ScheduledLoads,
    /// The chat whose scheduled messages scheduledJson shows (TASK-1178):
    /// kept while that chat's list is read again, emptied for another.
    scheduled_chat: String,
    /// The last read of the chat's (or the windows') scheduled messages
    /// failed: what they show may be out of date (TASK-1178).
    scheduled_stale: bool,
    window_scheduled_stale: bool,
    /// The sign-in session whose kept cancels were looked at (TASK-1178):
    /// once per session, so a cancel a renewal stopped while the account
    /// wasn't known yet is taken up by the new session's first list.
    cancels_resumed: Option<u64>,
    /// The next message from the compose goes at this time (Schedule
    /// message), epoch ms.
    pub(super) next_schedule_ms: Option<i64>,
    /// The next message isn't its chat's draft, which stays (TASK-1071).
    pub(super) next_keeps_draft: bool,
    compose_copilot_json: QString,
    thread_windows_json: QString,
    channel_action_result: QString,
    channel_posts_at_top: bool,
    /// The threads open in windows ("<channel>;messageid=<post>").
    pub(super) thread_windows: Vec<String>,
    /// How many views show each chat window's timeline (`win:<chat>`): a
    /// pop-out chat window, a meeting chat tab, the lobby pane; or a post's
    /// thread (`<channel>;messageid=<post>`) in several views. It stays
    /// loaded until the last one closes.
    pub(super) chat_window_refs: HashMap<String, u32>,
    messages_has_older: bool,
    messages_loading_older: bool,
    /// The open chat's messages are being read (its first page): the pane
    /// shows Teams' spinner while it has none to show.
    messages_loading: bool,
    messages_cached: bool,
    messages_error: QString,
    messages_retry_at: i64,
    /// Failed loads of the open chat in a row (the retry's backoff), and
    /// the automatic retry's number (a newer one, or a load, replaces it).
    pub(super) messages_failures: u32,
    pub(super) messages_retry_seq: u64,
    /// The chats' messages loads in progress, the open chat's among them:
    /// loads of one chat run one at a time, a burst of pushes folding into
    /// one more (TASK-0457).
    pub(super) messages_loads: super::messages_loads::Loads,
    /// The open chat's scheduled messages are asked for once its messages
    /// are in: off the open's critical path (TASK-0493).
    pub(super) scheduled_after_load: bool,
    people_presence_json: QString,
    typing_text: QString,
    message_readers_json: QString,
    message_action_usage_json: QString,
    pinned_json: QString,
    report_result: QString,
    typing_avatar: QString,
    typing_avatar_id: QString,
    typing_chats_json: QString,
    chats_failed: bool,
    folder_limit: QString,
    drafts_json: QString,
    quick_views_version: i32,
    masking_generation: i32,
    chat_members_json: QString,
    chat_meeting_json: QString,
    chat_notes_json: QString,
    fun_results_json: QString,
    custom_emoji_json: QString,
    custom_emoji_result: QString,
    custom_emoji_can_add: bool,
    custom_emoji_can_delete: bool,
    teams_json: QString,
    /// Bumped on every typing change so a stale clear timer does nothing.
    pub(super) typing_generation: u64,
    /// Who is typing in the open chat (key: MRI, else name), shown as
    /// whom, and until when (Teams keeps a typer 22 s after their last
    /// typing event).
    pub(super) typers: Vec<Typer>,
    /// Who is typing in any chat (chat id, typer key, until), for the
    /// chat list.
    pub(super) list_typers: Vec<(String, String, std::time::Instant)>,
    /// Bumped on every change of list_typers (a stale expiry does nothing).
    pub(super) list_typing_generation: u64,
    /// The message the next send quotes.
    pub(super) reply_quote: Option<api::messages::Quote>,
    pub(super) next_importance: String,
    /// The next message's link preview (compose's).
    pub(super) next_url_preview: Option<teams_cli::api::url_preview::UrlPreview>,
    /// Compose had none yet: fetch it as the message goes.
    pub(super) next_url_preview_on_send: bool,
    /// The next message's app link card (compose's).
    pub(super) next_app_card: Option<teams_cli::api::link_unfurl::AppCard>,
    /// The next message's compose Loop component.
    pub(super) next_loop: Option<teams_cli::api::outbox::LoopEmbed>,
    /// The media-store objects the next message carries (a recorded clip).
    pub(super) next_ams_refs: Vec<String>,
    /// The chat whose box took the message just handed back
    /// (take_returned, during compose_returned).
    pub(super) returned_taken: Option<(String, bool)>,
    /// Files of messages that didn't go, for chats no box showed then
    /// (keep_returned_files): each box arriving at its chat takes them
    /// (take_returned_files). Only while OST runs.
    pub(super) returned_files: HashMap<String, (u64, Vec<String>)>,
    /// The next message's pasted pictures' BlurHash (hash, AMS id).
    pub(super) next_blur_hash: Vec<(String, String)>,
    /// What the status line says of a picture that didn't go, until its
    /// chat's message has.
    pub(super) picture_told: Option<PictureTold>,
    /// The next channel post's subject, headline and banner colour.
    pub(super) next_post: Option<NextPost>,
    pub(super) last_typing_sent: Option<std::time::Instant>,
    /// Chats with messages pushed since the user last opened them.
    pub(super) unread: UnreadChats,
    /// Renames on their way, by chat: the name the service last confirmed
    /// (TASK-1013).
    pub(super) renames: HashMap<String, crate::failed_actions::Confirmed<String>>,
    /// The chat list as loaded, before unread flags are applied.
    pub(super) chats: Vec<serde_json::Value>,
    /// The newest message id in the open chat.
    pub(super) newest_message_id: Option<(String, String)>,
    /// The last message id we marked read, per chat.
    pub(super) marked_read: ReadMarks,
    /// Availability by MRI for the other members of 1:1 chats.
    pub(super) presence: std::collections::HashMap<String, String>,
    /// Others' status messages and out of office, by MRI: {text, html,
    /// pinned, ooo} (Teams' banner over the compose box of a 1:1).
    pub(super) peer_notes: std::collections::HashMap<String, serde_json::Value>,
    /// The people views asked presence for (load_presences), by recency:
    /// the minute poll keeps the latest WATCHED_PRESENCES of them current.
    pub(super) presence_watch: crate::presence_watch::PresenceWatch,
    /// Settings ▸ Privacy ▸ Manage priority access (lowercase MRIs): their
    /// messages break through Do not disturb, as Teams' toasts do.
    pub(super) priority_people: HashSet<String>,
    /// The people tagged Notify when available (lowercase MRIs): their
    /// presence is pushed, and Teams' "Now available" / "Now offline"
    /// banner follows a change.
    pub(super) followed_people: HashSet<String>,
    /// Channels' layouts from the chat service (the teams list leaves some
    /// out), by channel id.
    pub(super) channel_layouts: std::collections::HashMap<String, String>,
    /// Teams you deleted this session (thread ids). Teams takes a deleted
    /// team out of its list at once; the teams list still returns it for a
    /// while, so reloads leave these out.
    pub(super) deleted_teams: HashSet<String>,
    /// Unsent drafts by chat id.
    pub(super) drafts: Option<HashMap<String, Draft>>,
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

/// What a compose box set for the message it sends next (setReplyQuote,
/// setNextImportance, setNextSchedule, setNextUrlPreview, setNextAppCard,
/// setNextLoop, setNextPost, and the pasted pictures' references): taken
/// whole at the moment of Send, for the chat that Send is in, and carried
/// with that message only. A send with no compose box (a notification
/// banner's quick reply, a card's message back, a scheduled message's
/// edit) takes none of it. (0.6.1: a picture's upload, a quick reply or a
/// files message sent things set for one chat to another.)
#[derive(Default, Clone, Debug)]
pub(super) struct Compose {
    pub(super) schedule_ms: Option<i64>,
    pub(super) quote: Option<api::messages::Quote>,
    pub(super) importance: String,
    pub(super) url_preview: Option<teams_cli::api::url_preview::UrlPreview>,
    pub(super) url_preview_on_send: bool,
    pub(super) app_card: Option<teams_cli::api::link_unfurl::AppCard>,
    pub(super) loop_component: Option<teams_cli::api::outbox::LoopEmbed>,
    pub(super) post: Option<NextPost>,
    pub(super) ams_refs: Vec<String>,
    pub(super) blur_hash: Vec<(String, String)>,
    /// The device copies the message carries (a clip's recordings),
    /// deleted once it has gone (TASK-0995).
    pub(super) local_files: Vec<String>,
    /// It isn't its chat's draft (a New chat form's first message into a
    /// chat that has one): the draft stays once it goes (TASK-1071).
    pub(super) keeps_draft: bool,
}

/// A rich message as Send left it while its pictures upload: the chat it
/// was sent in and what its box set then (0.6.1: the upload's end read the
/// chat shown and the box again, so a click on another chat meanwhile sent
/// it there, and a scheduled one went at once).
#[derive(Clone, Debug)]
pub(super) struct RichSend {
    pub(super) chat: String,
    pub(super) html: String,
    pub(super) compose: Compose,
    /// The box's pictures as QML had them (back in its chat's draft if
    /// they can't upload).
    pub(super) box_media: Vec<serde_json::Value>,
    /// The sign-in session at Send: nothing of it goes out, or back into a
    /// draft, under another account.
    pub(super) session: u64,
    /// Its chat's draft at Send (when it was saved), if it had one: the
    /// draft its sending is done with, cleared once it goes unless written
    /// again since (0.6.1).
    pub(super) draft_at_send: Option<u64>,
    /// Sent from a chat's own window (its timeline "win:{chat}").
    pub(super) window: bool,
    /// Sent from that window's box with a draft of its own (TASK-1112; a
    /// call's chat pane sends as a window too, with the chat's draft).
    pub(super) own_window: bool,
}

/// A rich message that couldn't go, back to its chat (0.6.1): `draft` is
/// its box as at Send (draft_json's form, with its quote, delivery option
/// and schedule); `open` when that chat is the one shown.
#[derive(Debug)]
pub(super) struct RichBack {
    pub(super) chat: String,
    pub(super) open: bool,
    /// Sent from the box of the chat's own window: offered to that one
    /// first (TASK-1112).
    pub(super) own_window: bool,
    /// The sign-in session it was sent under: never back under another.
    pub(super) session: u64,
    /// Its recorded clip (the box's `{id, url, duration, width, height,
    /// path, thumb}`; null for none) and that clip's files here: when no
    /// box takes the clip back, its recording is moved to Downloads.
    pub(super) clip: serde_json::Value,
    pub(super) clip_files: Vec<String>,
    pub(super) draft: serde_json::Value,
    /// Its Loop component came back as its link in the text.
    pub(super) loop_as_link: bool,
}

impl ChatRust {
    /// Take every next-message field the compose boxes set: they go with
    /// the send that takes them, and with no other.
    pub(super) fn take_compose(&mut self) -> Compose {
        Compose {
            schedule_ms: self.next_schedule_ms.take(),
            quote: self.reply_quote.take(),
            importance: std::mem::take(&mut self.next_importance),
            url_preview: self.next_url_preview.take(),
            url_preview_on_send: std::mem::take(&mut self.next_url_preview_on_send),
            app_card: self.next_app_card.take(),
            loop_component: self.next_loop.take(),
            post: self.next_post.take(),
            ams_refs: std::mem::take(&mut self.next_ams_refs),
            blur_hash: std::mem::take(&mut self.next_blur_hash),
            local_files: Vec::new(),
            keeps_draft: std::mem::take(&mut self.next_keeps_draft),
        }
    }

    /// What a files message takes of what its box set: its quote and
    /// delivery option (its schedule and a post's fields: take_files_with).
    /// A Loop component, link preview and app card stay for the rich message QML sends after the files (a Loop
    /// component goes on its own: `sendRich("")`); picture references
    /// don't (a files message carries its pictures in its HTML).
    pub(super) fn take_files_compose(&mut self) -> (Option<api::messages::Quote>, String) {
        self.next_ams_refs.clear();
        self.next_blur_hash.clear();
        (
            self.reply_quote.take(),
            std::mem::take(&mut self.next_importance),
        )
    }

    /// The chat shown and what its box set, taken at Send for a rich
    /// message (`html`); None with no chat shown.
    pub(super) fn rich_send(
        &mut self,
        html: String,
        box_media: Vec<serde_json::Value>,
    ) -> Option<RichSend> {
        let chat = self.current_chat_id.to_string();
        if chat.is_empty() {
            return None;
        }
        let compose = self.take_compose();
        // (None when the draft isn't this message: it stays.)
        let draft_at_send = self
            .drafts
            .as_ref()
            .filter(|_| !compose.keeps_draft)
            .and_then(|all| all.get(&chat))
            .map(|d| d.time);
        Some(RichSend {
            chat,
            html,
            compose,
            box_media,
            session: teams_cli::auth::session(),
            draft_at_send,
            window: false,
            own_window: false,
        })
    }

    /// A chat window's message (`chat`, its box's `html`, pictures and
    /// quote) with what that box set just before (its delivery option,
    /// schedule, link preview, app card and Loop component), sent as a rich message
    /// is: its pasted pictures uploaded first. (Before, they went as empty
    /// pictures: the window built its HTML without uploading them.)
    pub(super) fn window_send(
        &mut self,
        chat: String,
        html: String,
        box_media: Vec<serde_json::Value>,
        quote: Option<api::messages::Quote>,
    ) -> RichSend {
        let compose = Compose {
            quote,
            importance: std::mem::take(&mut self.next_importance),
            url_preview: self.next_url_preview.take(),
            url_preview_on_send: std::mem::take(&mut self.next_url_preview_on_send),
            app_card: self.next_app_card.take(),
            loop_component: self.next_loop.take(),
            schedule_ms: self.next_schedule_ms.take(),
            ..Default::default()
        };
        RichSend {
            chat,
            html,
            compose,
            box_media,
            session: teams_cli::auth::session(),
            draft_at_send: None,
            window: true,
            own_window: false,
        }
    }

    /// Whether its chat's draft goes once a rich message is sent: only the
    /// draft it had at Send, as it was then. One written since (newer text
    /// typed there while the pictures uploaded, saved when you left the
    /// chat) stays (0.6.1: the finished send cleared it).
    pub(super) fn sent_draft_is_done(&self, send: &RichSend) -> bool {
        draft_still_at_send(
            send.draft_at_send,
            self.drafts
                .as_ref()
                .and_then(|all| all.get(&send.chat))
                .map(|d| d.time),
        )
    }

    /// A rich message whose pictures couldn't upload, back to the chat it
    /// was sent in (never the one shown now) with its pictures, quote,
    /// delivery option and schedule; its Send's session with it, for
    /// [`back_goes`] to say where it may go.
    pub(super) fn rich_back(&self, send: RichSend) -> RichBack {
        let open = self.current_chat_id.to_string() == send.chat;
        let c = send.compose;
        // Its Loop component can't go back in the box as a component (the
        // box makes a new one): its link, after the text on its own line,
        // so nothing of it is dropped (the link is the component's shared
        // link: whoever it was shared with can open it).
        let html = match &c.loop_component {
            Some(l) => with_link_after(&send.html, &l.component_url),
            None => send.html,
        };
        let mut back = RichBack {
            loop_as_link: c.loop_component.is_some(),
            // (RichText's export, as the box sent it: back through the
            // importer, its code blocks, quotes and inline code with it,
            // TASK-1020.)
            draft: json!({
                "text": api::strip_html(&html),
                "html": html,
                "richExport": true,
                "media": send.box_media,
                "quote": c.quote,
                "scheduleAt": c.schedule_ms.unwrap_or(0),
                "importance": c.importance,
                "post": c.post.as_ref().and_then(NextPost::to_json),
            }),
            chat: send.chat,
            open,
            own_window: send.own_window,
            session: send.session,
            clip: serde_json::Value::Null,
            clip_files: Vec::new(),
        };
        mark_app_card_lost(&mut back.draft, c.app_card.as_ref());
        back
    }

    /// A rich message whose pictures are uploaded (`media`), to the chat
    /// and with what its box set at Send, whatever is shown now; the
    /// references the upload set go with it. None when nothing is left to
    /// send.
    pub(super) fn finish_rich(
        &mut self,
        send: RichSend,
        media: &[api::messages::ComposeMedia],
    ) -> Option<(api::outbox::Outgoing, Option<i64>)> {
        let refs = std::mem::take(&mut self.next_ams_refs);
        let hashes = std::mem::take(&mut self.next_blur_hash);
        // Signed out or in again since Send: not under the other account.
        if send.session != teams_cli::auth::session() {
            tracing::info!("a rich message sent before the sign-in changed: not sent");
            return None;
        }
        let RichSend {
            chat,
            html,
            mut compose,
            window,
            ..
        } = send;
        if !refs.is_empty() {
            compose.ams_refs = refs;
            compose.blur_hash = hashes;
        }
        let (html, mentions) = api::messages::teams_html_with_media(&html, media);
        // A Loop component or an app's card goes even without text (as a
        // reply's: 0.6.4 sent nothing for a card alone, and its box
        // cleared).
        if html.trim().is_empty() && compose.loop_component.is_none() && compose.app_card.is_none()
        {
            return None;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let schedule = compose.schedule_ms.take();
        // (A chat window's message shows in that window's timeline.)
        let timeline = if window {
            format!("win:{chat}")
        } else {
            chat.clone()
        };
        Some((
            compose_outgoing(
                &self.teams_json,
                &timeline,
                chat.clone(),
                html,
                mentions,
                compose,
            ),
            schedule,
        ))
    }

    /// A notification banner's quick reply to `chat`: its text alone,
    /// nothing a compose box set (0.6.1: it took the open chat's quote,
    /// delivery option, schedule, Loop component and link preview).
    pub(super) fn banner_outgoing(&self, chat: &str, text: &str) -> Option<api::outbox::Outgoing> {
        if chat.is_empty() || text.trim().is_empty() {
            return None;
        }
        Some(new_outgoing(
            &self.teams_json,
            chat,
            chat.to_string(),
            api::outbox::plain_html(text),
            String::new(),
            None,
            String::new(),
        ))
    }

    /// A channel window's new post: its text, quote and the post fields its
    /// composer set (setNextPost, just before), and no link preview or app
    /// card (0.6.1: it took the main window's).
    pub(super) fn channel_post_outgoing(
        &mut self,
        channel: &str,
        html: String,
        mentions: String,
        quote: Option<api::messages::Quote>,
    ) -> api::outbox::Outgoing {
        let mut o = new_outgoing(
            &self.teams_json,
            &format!("win:{channel}"),
            channel.to_string(),
            html,
            mentions,
            quote,
            String::new(),
        );
        if let Some(p) = self.next_post.take() {
            apply_post(&mut o, p, &self.teams_json);
        }
        o
    }
}

impl ChatRust {
    /// Whether `chat_id` is the chat open in the main window. A chat's own
    /// window acts on its chat, which mostly isn't.
    pub(super) fn is_open(&self, chat_id: &str) -> bool {
        !chat_id.is_empty() && self.current_chat_id.to_string() == chat_id
    }

    /// The conversation a message action applies to: where that message
    /// is shown, the open chat, a chat window's chat or a thread window's
    /// channel.
    pub(super) fn chat_of(&self, message_id: &str) -> String {
        let current = self.current_chat_id.to_string();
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
        self.thread_windows
            .iter()
            .find(|t| has(t))
            .map(|t| window_channel(t).to_string())
            .unwrap_or(current)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
impl ChatRust {
    /// A chat backend's state showing `chat` (tests of what a send takes).
    #[allow(clippy::field_reassign_with_default)]
    pub(super) fn showing_for_tests(chat: &str) -> Self {
        // (ChatRust has a Drop: no struct update from a default.)
        let mut c = Self::default();
        c.current_chat_id = QString::from(chat);
        c
    }

    /// Another chat clicked: shown, and what the box set dropped, as
    /// select_chat does.
    pub(super) fn select_for_tests(&mut self, chat: &str) {
        self.current_chat_id = QString::from(chat);
        drop(self.take_compose());
    }

    /// The teams list as the service gave it (teams_json).
    pub(super) fn teams_for_tests(&mut self, teams: &serde_json::Value) {
        self.teams_json = QString::from(teams.to_string().as_str());
    }
}

/// What a held first message's box had set (TASK-0953), from its
/// `options` ({quote, importance, scheduleAt}, as the box gives them to
/// setReplyQuote, setNextImportance and setNextSchedule): its quote,
/// delivery option and schedule, as its box's Send would take them.
pub(super) fn options_compose(options: &serde_json::Value) -> Compose {
    Compose {
        quote: serde_json::from_value(options["quote"].clone()).ok(),
        importance: chat_logic::delivery_option(options["importance"].as_str().unwrap_or_default()),
        schedule_ms: options["scheduleAt"]
            .as_f64()
            .map(|ms| ms.round() as i64)
            .filter(|ms| *ms > 0),
        ..Compose::default()
    }
}

/// A message to send to `conversation`: its arrival placed after the
/// newest message of `timeline` (the conversation shown), sent or still
/// being sent. Nothing of a compose box goes with it unless the caller
/// puts it there ([`compose_outgoing`]). `teams` (the backend's
/// teams_json) says whether a legacy `@thread.skype` conversation is a
/// channel: the outbox can't tell by its id alone.
pub(super) fn new_outgoing(
    teams: &QString,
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
    let in_channel = {
        let thread = conversation
            .split_once(";messageid=")
            .map_or(conversation.as_str(), |(c, _)| c);
        chat_logic::is_channel_conversation(thread, || teams_value(teams))
    };
    // (A held message sent from its box goes under its own id, so it's
    // never held again once the outbox has it: TASK-1083.)
    let client_message_id = crate::held::take_client_message_id(&chat_id)
        .or_else(|| crate::held::take_client_message_id(&conversation))
        .unwrap_or_else(api::outbox::new_client_message_id);
    api::outbox::Outgoing {
        conversation_id: conversation,
        client_message_id,
        content,
        display_name: core_user_name(),
        sender_mri: my_mri().unwrap_or_default(),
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
        url_preview: None,
        url_preview_on_send: false,
        app_card: None,
        bot_message_back: false,
        loop_component: None,
        reply_permission: String::new(),
        cross_post_channels: Vec::new(),
        in_channel,
        files: Vec::new(),
        local_files: Vec::new(),
    }
}

/// The teams list (teams_json) as JSON.
fn teams_value(teams: &QString) -> serde_json::Value {
    serde_json::from_str(&teams.to_string()).unwrap_or_default()
}

/// The team moves being saved ([`chat_logic::TeamMoves`]).
fn team_moves() -> std::sync::MutexGuard<'static, chat_logic::TeamMoves> {
    static MOVES: OnceLock<std::sync::Mutex<chat_logic::TeamMoves>> = OnceLock::new();
    MOVES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// [`new_outgoing`] with what its compose box set (`compose`, taken at
/// Send): its quote, delivery option, link preview, app card, Loop
/// component, pasted pictures and post fields. (Its schedule is the
/// caller's.)
pub(super) fn compose_outgoing(
    teams: &QString,
    timeline: &str,
    conversation: String,
    content: String,
    mentions: String,
    compose: Compose,
) -> api::outbox::Outgoing {
    let mut o = new_outgoing(
        teams,
        timeline,
        conversation,
        content,
        mentions,
        compose.quote,
        compose.importance,
    );
    o.url_preview_on_send = compose.url_preview_on_send && compose.app_card.is_none();
    o.url_preview = compose.url_preview;
    o.app_card = compose
        .app_card
        .map(|c| (c, api::link_unfurl::new_card_client_id()));
    o.loop_component = compose.loop_component;
    o.ams_references = compose.ams_refs;
    o.blur_hash = compose.blur_hash;
    o.local_files = compose.local_files;
    if let Some(p) = compose.post {
        apply_post(&mut o, p, teams);
    }
    o
}

/// The message a box's check asks for (send_refusal's `kind`): an edit box
/// asks as "edit:<its message's id>" (ComposeBox.replyPlan), else None.
pub(super) fn edit_check_of(kind: &str) -> Option<&str> {
    kind.strip_prefix("edit:")
}

/// Why a box's message (`body`: its HTML, or with `plain` its text; its
/// pictures `media`; its quote as the box holds it, `quote_json`) can't go
/// as it stands: a picture its HTML shows that wouldn't go with it
/// ([`api::messages::lost_pictures`]), or a quote that can't be read (it
/// went without it). None when it can. Every send asks (`send_refusal`
/// before the box lets go; each send again, as the box had it at Send)
/// and keeps the message whole when refused (0.6.5's live check,
/// 2026-12-24: such a message went without them, unsaid). (Plain text has
/// no pictures: an `<img` there is typed text.)
pub(super) fn compose_loss(
    body: &str,
    plain: bool,
    media: &[api::messages::ComposeMedia],
    quote_json: &str,
) -> Option<String> {
    if !plain && api::messages::lost_pictures(body, media) > 0 {
        return Some(picture_lost_text());
    }
    if !quote_json.trim().is_empty()
        && serde_json::from_str::<api::messages::Quote>(quote_json).is_err()
    {
        return Some(tr(
            "The quoted message can't be sent with this one. Remove the quote and quote it again.",
        ));
    }
    None
}

/// Why an edit isn't saved: its box's HTML shows a picture that no item of
/// its pictures names, which the message would lose unsaid. Send's own
/// check and words ([`compose_loss`]); None when it can be saved. (Its
/// quote is rebuilt from the stored message, never read from the box.)
pub(super) fn edit_picture_lost(
    html: &str,
    media: &[api::messages::ComposeMedia],
) -> Option<String> {
    compose_loss(html, false, media, "")
}

/// What the box of an edit that is refused held, for its message's edit
/// draft: as edit_message_with keeps one the service refused.
pub(super) fn refused_edit_back(
    html: String,
    quote: &Option<api::messages::Quote>,
    media: String,
    extras: &str,
) -> crate::edit_drafts::EditBack {
    let x: serde_json::Value = serde_json::from_str(extras).unwrap_or_default();
    crate::edit_drafts::EditBack {
        html,
        quote: crate::edit_drafts::kept_quote(quote),
        media,
        importance: x["importance"].as_str().unwrap_or_default().to_string(),
        extras: extras.to_string(),
        session: teams_cli::auth::session(),
        ..Default::default()
    }
}

/// Whether a chat's draft is done once a message sent from it goes after
/// its pictures uploaded: only the draft it had at Send (`at_send`, its
/// time), never one written since (`now`) (0.6.1; a clip's message too,
/// Codex on #939).
pub(super) fn draft_still_at_send(at_send: Option<u64>, now: Option<u64>) -> bool {
    at_send.is_some() && now == at_send
}

/// Pasted pictures' references (amsreferences) and their BlurHashes, each
/// with its picture's id, as set for the next message.
pub(super) type StagedRefs = (Vec<String>, Vec<(String, String)>);

/// The pasted pictures' references and BlurHashes (`hashes`) to set for
/// the message their upload was for, uploaded under the sign-in `sent`:
/// None when there are none, or when the sign-in is another now (`now`):
/// that message isn't sent, and the next mustn't carry them.
pub(super) fn staged_picture_refs(
    media: &[api::messages::ComposeMedia],
    hashes: Vec<(String, String)>,
    sent: u64,
    now: u64,
) -> Option<StagedRefs> {
    let pasted: Vec<String> = media
        .iter()
        .filter(|m| m.kind == "pasted")
        .map(|m| m.id.clone())
        .collect();
    (!pasted.is_empty() && sent == now).then_some((pasted, hashes))
}

/// Why a picture still to upload in `media` (pasted, or a captioned
/// sticker drawn) can't be: its file is gone or isn't a file (0.6.5's live
/// check: the file was gone and the message went without it). None when
/// every one can be read.
pub(super) fn unreadable_picture(media: &[api::messages::ComposeMedia]) -> Option<String> {
    media
        .iter()
        .filter(|m| (m.kind == "image" || m.kind == "pasted") && m.id.is_empty())
        .find_map(|m| {
            let path = crate::link_gate::file_url_to_path_string(&m.path);
            match std::fs::metadata(&path) {
                Ok(md) if md.is_file() => None,
                // (Never the file error's own words: TASK-1023.)
                _ => Some(picture_lost_text()),
            }
        })
}

/// What the status line says of a picture that didn't upload (`e`, where
/// the upload was at `stage`): one sentence, never the error's own text or
/// an address (TASK-1023). The service or the connection failed: which, in
/// the words every refused action uses (short_error). Its file can't be
/// read: Send's words for a picture that can't go. Anything else has no
/// words for a person, and it says only that the picture didn't go; the
/// log has the stage and code. (Teams has no string for these: tr.)
pub(super) fn picture_not_sent_text(stage: &str, e: &anyhow::Error) -> String {
    let known = e.chain().any(|c| {
        c.downcast_ref::<api::client::HttpError>().is_some()
            || c.downcast_ref::<reqwest::Error>().is_some()
    });
    if known {
        let told = tr("Couldn't send the picture: %1").replace("%1", &short_error(e));
        return format!("{}.", told.trim_end().trim_end_matches('.'));
    }
    if stage == "read" {
        return picture_lost_text();
    }
    tr("Couldn't send the picture.")
}

/// What the status line said of a picture that didn't go, and of which
/// chat's (or channel's) message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PictureTold {
    pub(super) chat: String,
    pub(super) text: String,
}

/// Whether a message gone to `conversation` ends what was `told`: its
/// chat's (a reply's, its channel's), and the status line (`shown`) still
/// says it. Never another chat's, nor a status shown since.
pub(super) fn picture_told_ends(told: &PictureTold, conversation: &str, shown: &str) -> bool {
    told.chat == reply_channel(conversation) && told.text == shown
}

/// What the status line and a refused Send say of a picture that wouldn't
/// go ([`compose_loss`]).
pub(super) fn picture_lost_text() -> String {
    tr("A picture in this message can't be sent. Remove it and add it again.")
}

/// Why Teams' Send refuses a message whose sent content is `len` bytes
/// (maxMessageContentSize), scheduled for `schedule` (ms), at `now`:
/// Teams' words for it, or None when it goes. Every send path asks this,
/// and so does `send_refusal` before a box lets go (0.6.2).
pub(super) fn refusal(len: usize, schedule: Option<i64>, now: i64) -> Option<String> {
    if len > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
        // Teams' words for each.
        return Some(if schedule.is_some() {
            tr("Failed to schedule. Message too large.")
        } else {
            teams_cli::i18n::tr_id("Message is too large to send.", "messaging:k9etc63g")
        });
    }
    if schedule.is_some_and(|ms| ms <= now) {
        return Some(tr("This message was scheduled for a time in the past."));
    }
    None
}

/// Where a window's send goes (`to`, its box's draft key): the chat, and
/// whether it is from the box of the chat's own window, which keeps a draft
/// of its own (TASK-1112).
fn window_box(to: &QString) -> (String, bool) {
    let to = to.to_string();
    (
        draft_boxes::draft_chat(&to).to_string(),
        draft_boxes::is_window_key(&to),
    )
}

/// Why a chat's own window can't send to `chat`, or None: a channel, a
/// post's thread or no conversation at all. The window's sends give it back,
/// so its box keeps the text and the files (before, they returned without a
/// word, the box took that as sent, and all of it was gone).
pub(super) fn window_send_refusal(chat: &str) -> Option<String> {
    (!is_chat_id(chat)).then(|| {
        tr("This wasn't sent: a chat's window can't write to this conversation. Open it in the main window.")
    })
}

/// Why a message with a recorded clip that can't be read isn't sent.
fn clip_send_refusal() -> String {
    tr("This wasn't sent: its video clip can't be read. Remove it and record it again.")
}

/// The longest a picture's media store link and id run (they are known
/// only once it is uploaded): what `sent_len` counts for one not up yet,
/// so a message it allows still fits once the real ones are in.
const PICTURE_LINK_ROOM: usize = 160;

/// What `kind`'s send path measures against maxMessageContentSize for
/// `body` with `media` (and, for "rich", the quote set for it): "message"
/// the text as Teams' plain HTML; "rich" the quote and the editor HTML in
/// Teams' form; the rest ("reply", "post", "window", a clip's message) the
/// editor HTML in Teams' form, after a recorded `clip`'s card (its card id
/// is always 32 digits, so its length is the card that goes). Pictures not
/// uploaded yet count with the longest link they can get.
pub(super) fn sent_len(
    kind: &str,
    body: &str,
    media: &[api::messages::ComposeMedia],
    quote: Option<&api::messages::Quote>,
    clip: Option<&serde_json::Value>,
) -> usize {
    if kind == "message" {
        return api::outbox::plain_html(body).len();
    }
    let pending = |m: &api::messages::ComposeMedia| {
        (m.kind == "image" || m.kind == "pasted") && m.id.is_empty()
    };
    let longest: Vec<api::messages::ComposeMedia> = media
        .iter()
        .map(|m| {
            let mut m = m.clone();
            if pending(&m) {
                m.id = "x".repeat(PICTURE_LINK_ROOM);
                m.url = "x".repeat(PICTURE_LINK_ROOM);
                m.file_size = u64::MAX;
            }
            m
        })
        .collect();
    let (html, _) = api::messages::teams_html_with_media(body, &longest);
    let card = clip
        .and_then(clip_message_html)
        .map_or(0, |(card, _)| card.len());
    match (kind, quote) {
        ("rich" | "window", Some(q)) => api::messages::quote_html(q).len() + html.len(),
        _ => card + html.len(),
    }
}

/// Put the post composer's fields on a new channel post (not on a chat's
/// message or a reply): a channel's, a listed legacy one's too (`teams`,
/// as [`new_outgoing`] marked it), and only channels among its others.
pub(super) fn apply_post(o: &mut api::outbox::Outgoing, p: NextPost, teams: &QString) {
    if !o.in_channel || o.conversation_id.contains(";messageid=") {
        return;
    }
    o.subject = p.subject.trim().chars().take(250).collect();
    o.threads_layout = p.threads;
    if !p.threads {
        o.reply_permission = p.reply_permission;
        if !p.cross_post.is_empty() {
            o.cross_post_channels = chat_logic::cross_post_targets(
                p.cross_post,
                &o.conversation_id,
                &teams_value(teams),
            );
        }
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

/// A clip that couldn't be scheduled and that no box took back: its
/// recording (and picture) moved to Downloads, into a folder of their own,
/// or set aside beside the account's folder when that can't be; the
/// person told where, never left for the start clean-up.
fn keep_unsent_clip(files: &[String]) {
    let files: Vec<std::path::PathBuf> = files
        .iter()
        .map(|f| std::path::PathBuf::from(f.strip_prefix("file://").unwrap_or(f)))
        .collect();
    let kept = crate::account_files::keep_unsent(
        &files,
        teams_cli::private_fs::account_root().as_deref(),
        super::download_dir().as_deref(),
    );
    if let Some(at) = kept.kept_in.or(kept.downloads) {
        core_folder_toast(
            &tr("The video clip couldn't be scheduled. Its recording is in %1.")
                .replace("%1", &at.display().to_string()),
            "error",
        );
    }
}

/// Whether a box's pictures include any to upload first (pasted pictures
/// and captioned stickers with no media-store id yet).
pub(super) fn pictures_to_upload(media: &[api::messages::ComposeMedia]) -> bool {
    media
        .iter()
        .any(|m| (m.kind == "image" || m.kind == "pasted") && m.id.is_empty())
}

/// A clip message's media-store references: its recording (`id`), then
/// its uploaded pasted pictures.
pub(super) fn clip_ams_refs(id: String, media: &[api::messages::ComposeMedia]) -> Vec<String> {
    std::iter::once(id)
        .chain(
            media
                .iter()
                .filter(|m| m.kind == "pasted" && !m.id.is_empty())
                .map(|m| m.id.clone()),
        )
        .collect()
}

/// A clip message that couldn't go (its pictures didn't upload, or it was
/// refused once they had), back to `chat`'s box or kept draft as its box
/// had it: its text, pictures (`media_json`), clip and what its box set; a
/// Loop component as its link after the text, as rich_back.
pub(super) fn clip_back(
    chat: &str,
    clip: &serde_json::Value,
    html: &str,
    media_json: &str,
    compose: &Compose,
) -> RichBack {
    let html = match &compose.loop_component {
        Some(l) => with_link_after(html, &l.component_url),
        None => html.to_string(),
    };
    let mut back = RichBack {
        chat: chat.to_string(),
        open: false,
        own_window: false,
        session: teams_cli::auth::session(),
        clip: clip.clone(),
        clip_files: clip_local_files(clip),
        loop_as_link: compose.loop_component.is_some(),
        draft: back_draft(
            &html,
            serde_json::from_str(media_json).unwrap_or_else(|_| json!([])),
            json!(compose.quote),
            compose.schedule_ms.unwrap_or(0),
            &compose.importance,
            compose.post.as_ref().and_then(NextPost::to_json),
        ),
    };
    mark_app_card_lost(&mut back.draft, compose.app_card.as_ref());
    back
}

/// A clip's message as it goes: the clip's card, then the box's text
/// (`editor_html`, RichText's export as without a clip, TASK-1020) with
/// its pictures (`media`) in their places; its mentions, and the clip's
/// id. None when `clip` isn't one that can be sent.
pub(super) fn clip_send_html(
    clip: &serde_json::Value,
    editor_html: &str,
    media: &[api::messages::ComposeMedia],
) -> Option<(String, Vec<api::messages::OutMention>, String)> {
    let (clip_html, id) = clip_message_html(clip)?;
    let (text, mentions) = api::messages::teams_html_with_media(editor_html, media);
    Some((clip_html + &text, mentions, id))
}

/// A scheduled message Teams didn't take, as its box gets it back
/// (draft_json's form): `html` the box's RichText export or as sent, read
/// back by the importer so its code blocks, quotes and inline code stay
/// (TASK-1020), its pictures (`media`, the box's), quote, time and
/// delivery option, and a channel post's composer fields (`post`,
/// TASK-1024).
pub(super) fn back_draft(
    html: &str,
    media: serde_json::Value,
    quote: serde_json::Value,
    schedule_ms: i64,
    importance: &str,
    post: Option<serde_json::Value>,
) -> serde_json::Value {
    json!({
        "text": api::strip_html(html),
        "html": html,
        "richExport": true,
        "media": media,
        "quote": quote,
        "scheduleAt": schedule_ms,
        "importance": importance,
        "post": post,
    })
}

/// A channel reply that couldn't go (its pictures didn't upload, it was
/// refused once they had, or its schedule wasn't taken), as it goes back to
/// its thread's box or its post's draft (`chat`: the thread's key): its
/// HTML (the box's RichText export, TASK-1020), pictures (`media`), quote,
/// delivery option, time and clip with its files, a Loop component as its
/// link after the text (as rich_back), under the sign-in it was sent in.
/// (A reply is no post: no post fields. Its app card doesn't go back: the
/// box makes it again from its link, as a rich message's.)
pub(super) fn reply_back(reply: &ThreadReply, media: &[api::messages::ComposeMedia]) -> RichBack {
    let html = match &reply.loop_component {
        Some(l) => with_link_after(&reply.html, &l.component_url),
        None => reply.html.clone(),
    };
    let quote: Option<api::messages::Quote> = serde_json::from_str(&reply.quote).ok();
    let mut back = RichBack {
        chat: format!("{};messageid={}", reply.channel, reply.root),
        open: false,
        own_window: false,
        session: reply.session,
        clip: reply.clip_json.clone(),
        clip_files: if reply.clip_json.is_null() {
            Vec::new()
        } else {
            reply.clip_files.clone()
        },
        loop_as_link: reply.loop_component.is_some(),
        draft: back_draft(
            &html,
            json!(media),
            json!(quote),
            reply.schedule_ms.unwrap_or(0),
            &reply.importance,
            None,
        ),
    };
    mark_app_card_lost(&mut back.draft, reply.app_card.as_ref());
    back
}

/// Whether a rich message that couldn't go is offered to the boxes before
/// its chat's kept draft: when its chat is the one the main window shows
/// (`open`), or it was sent from a chat's own window (`window`), whose box
/// takes it while the main window shows another chat.
pub(super) fn offered_to_boxes(open: bool, window: bool) -> bool {
    open || window
}

/// Whether the sign-in changed since a message's Send (`session`, the one
/// then): it isn't sent, nor given back, under the other account, and its
/// uploaded pictures' files go.
pub(super) fn session_changed(session: u64, media: &[api::messages::ComposeMedia]) -> bool {
    if session == teams_cli::auth::session() {
        return false;
    }
    tracing::info!("a message sent before the sign-in changed: not sent");
    remove_picture_files(media);
    true
}

/// Whether `o` carries a banner picture still to upload (an announcement's
/// own picture, not yet in AMS).
pub(super) fn needs_banner_upload(o: &api::outbox::Outgoing) -> bool {
    o.banner_image.as_ref().is_some_and(|i| i.id.is_empty())
}

/// An announcement's banner picture up to AMS, readable in its channel, as
/// Teams uploads it before posting: its `src` and `id` set on `o`. Nothing
/// is posted here: a failure leaves `o` unsent, to go back to its box
/// (TASK-1024).
pub(super) async fn upload_banner(
    client: &TeamsClient,
    o: &mut api::outbox::Outgoing,
) -> anyhow::Result<()> {
    let conversation = o.conversation_id.clone();
    let Some(img) = o.banner_image.as_mut().filter(|i| i.id.is_empty()) else {
        return Ok(());
    };
    let base = client.ams_url().context("No media store address")?;
    let bytes = std::fs::read(&img.path).context("Reading the banner picture")?;
    let id = client
        .ams_upload_image(&conversation, bytes, "image.png")
        .await?;
    img.src = format!("{base}/v1/objects/{id}/views/imgpsh_fullsize");
    img.id = id;
    // (Its file here goes once the post has: TASK-0996.)
    let file = img.path.clone();
    o.local_files.push(file);
    Ok(())
}

/// Schedule `o` for `at_ms` (Teams' scheduled drafts), its announcement's
/// banner picture uploaded first, as a post sent at once uploads it: the
/// draft then references the picture, which before went missing, the post
/// arriving with a colour banner and nobody told. Nothing is scheduled when
/// that upload fails (TASK-1025). The draft's id.
pub(super) async fn schedule_with_banner(
    client: &TeamsClient,
    o: &mut api::outbox::Outgoing,
    at_ms: i64,
) -> anyhow::Result<String> {
    upload_banner(client, o).await?;
    schedule_as(client, o, at_ms).await
}

/// `api::scheduled::schedule` as `client`'s account: each try goes with the
/// sign-in as it is then (its tokens renewed if they lapsed in a long
/// wait), and only if it is still that account's, as a cancel's does
/// ([`cancel_client`]).
pub(super) async fn schedule_as(
    client: &TeamsClient,
    o: &api::outbox::Outgoing,
    at_ms: i64,
) -> anyhow::Result<String> {
    let me = client.self_mri().unwrap_or_default();
    let account = me.as_str();
    let renew = move || cancel_client(account);
    api::scheduled::schedule(client, renew, o, at_ms).await
}

/// A returned message's or a box's channel post fields (`v["post"]`, the
/// box's postFields form), when it has them (TASK-1024).
pub(super) fn post_of(v: &serde_json::Value) -> Option<serde_json::Value> {
    Some(v["post"].clone()).filter(|p| p.is_object())
}

/// A rich message that couldn't go (`back`, [`RichBack`]'s draft) as its
/// chat's kept draft, over `kept` (the draft kept for that chat now): the
/// message as at Send, with its quote, delivery option and schedule, and
/// the text of a draft typed since after it (0.6.1).
pub(super) fn returned_draft(back: serde_json::Value, kept: Draft) -> Draft {
    let field = |k: &str| back[k].as_str().unwrap_or_default().to_string();
    let mut text = field("text");
    let mut html = field("html");
    let pictures = back["media"].as_array().is_some_and(|m| !m.is_empty());
    if text.trim().is_empty() && (!html.trim().is_empty() || pictures) {
        // (Its pictures alone: the Drafts list shows one. Not for a post's
        // fields or options alone: with nothing for the importer, the box
        // would take it as its text.)
        text = "\u{1F5BC}".into();
    }
    // The draft kept since, whole (its formatting and pictures), after it:
    // nothing newer is lost.
    let mut media = back["media"].as_array().cloned().unwrap_or_default();
    let (kept_html, kept_media) = if !kept.edit_html.is_empty() {
        (kept.edit_html.clone(), kept.edit_media.clone())
    } else if !kept.html.is_empty() {
        (kept.html.clone(), kept.media.clone())
    } else if !kept.text.trim().is_empty() {
        (api::outbox::plain_html(&kept.text), Vec::new())
    } else {
        (String::new(), Vec::new())
    };
    if !kept_html.is_empty() {
        let since = body_of(&kept_html);
        match html.rfind("</body>") {
            Some(i) => html.insert_str(i, since),
            None => html.push_str(since),
        }
        media.extend(kept_media);
        let kept_text = kept.text.trim();
        if text.trim().is_empty() {
            // (A post's fields alone came back: the text typed since is its
            // text, with no empty line before it.)
            text = kept_text.to_string();
        } else if !kept_text.is_empty() {
            text = format!("{text}\n{kept_text}");
        }
    }
    let quote = serde_json::from_value(back["quote"].clone()).ok();
    let schedule_ms = back["scheduleAt"].as_i64().unwrap_or(0);
    let importance = field("importance");
    let post = post_of(&back).or(kept.post);
    Draft {
        text,
        html,
        media,
        time: teams_cli::clock::now_ms().max(0) as u64,
        roam: kept.roam,
        conflict: kept.conflict,
        // (A message with files is RichText's export, read back by the
        // importer: `richExport`, TASK-1014.)
        qt_html: !back["richExport"].as_bool().unwrap_or(false),
        quote: quote.or(kept.quote),
        schedule_ms: if schedule_ms > 0 {
            schedule_ms
        } else {
            kept.schedule_ms
        },
        importance: if importance.is_empty() {
            kept.importance
        } else {
            importance
        },
        post,
        ..Default::default()
    }
}

/// A refused sign-in (draftsDue, Codex on #976): what a box holds (`back`:
/// {text, html (RichText's export), media, quote, importance, scheduleAt,
/// post, owns, took}) kept under its key beside `kept`, the draft kept
/// there now, so nothing typed is lost: two boxes with the same key (a
/// post's reply box under it and its thread's window), or a channel's
/// window's new post and the channel's own draft.
/// - The box's own draft (`owns`: it took it or an earlier refusal kept it
///   as its own, and the draft is still the text it had, `took`): replaced
///   as a whole, its options with it.
/// - Else never replaced. When the draft holds all of the box (its text
///   whole or as the first or last part, each picture, its formatting, its
///   post fields) and no option set otherwise, it stays as it is, an
///   option it lacks taken from the box. Else the box's first and the kept
///   one whole after it, the pictures of both (as a message that couldn't
///   go, [`returned_draft`]); the box's quote, delivery option, schedule and
///   post fields over the kept ones, the kept ones where it has none.
/// - A draft holds one post's fields: with two posts' fields the kept ones
///   stay and the box's title goes into its text; its theme, picture, reply
///   permission and cross-post don't.
///
/// None when the box holds nothing to keep (no text, no picture, no post
/// field). With whether the draft isn't the box's own.
pub(super) fn box_beside_kept(
    mut back: serde_json::Value,
    kept: Option<Draft>,
) -> Option<(Draft, bool)> {
    let text = back["text"].as_str().unwrap_or_default().trim().to_string();
    let pictures = back["media"].as_array().is_some_and(|m| !m.is_empty());
    let box_post = post_of(&back).filter(|p| post_set(Some(p)));
    if text.is_empty() && !pictures && box_post.is_none() {
        return None;
    }
    let mut kept = kept.unwrap_or_default();
    let kept_text = kept.text.trim().to_string();
    let took = back["took"].as_str().unwrap_or_default().trim().to_string();
    let none_kept = kept_text.is_empty()
        && kept.html.is_empty()
        && kept.media.is_empty()
        && kept.edit_html.is_empty()
        && !post_set(kept.post.as_ref());
    // The box's own draft: it says so (it took it, or an earlier refusal
    // kept it as its own), and the draft is still what it had (another box
    // kept beside it since: not its own any more). Equal text alone isn't
    // ownership (Codex on #976).
    let owns = back["owns"].as_bool().unwrap_or(false)
        && (none_kept || (!took.is_empty() && kept_text == took));
    back["richExport"] = true.into();
    if owns {
        // Replaced as a whole: the box is right about its options too, a
        // quote or time it took and then removed stays removed (only its
        // roaming place stays).
        kept.text.clear();
        kept.html.clear();
        kept.media.clear();
        kept.edit_html.clear();
        kept.edit_media.clear();
        kept.quote = None;
        kept.importance.clear();
        kept.schedule_ms = 0;
        kept.post = None;
        return Some((returned_draft(back, kept), false));
    }
    if none_kept {
        // (Options kept with no text stay where the box set none.)
        return Some((returned_draft(back, kept), false));
    }
    // (One post's fields per draft: where the kept one has others, they
    // stay, and the box's title goes before its text.)
    let box_post = match box_post {
        Some(p) if post_set(kept.post.as_ref()) && kept.post.as_ref() != Some(&p) => {
            title_into_text(&mut back, &p);
            back["post"] = serde_json::Value::Null;
            None
        }
        p => p,
    };
    let text = back["text"].as_str().unwrap_or_default().trim().to_string();
    // Not its own: never replaced. Left as it is only when the draft holds
    // all of the box already (kept beside another's at an earlier refusal,
    // or the same composition); else both, whole. Twice rather than lost.
    let quote = serde_json::from_value::<api::messages::Quote>(back["quote"].clone()).ok();
    let importance = back["importance"].as_str().unwrap_or_default().to_string();
    let schedule_ms = back["scheduleAt"].as_i64().unwrap_or(0);
    // (An option set otherwise in each: both, the box's over it.)
    let options_differ = quote
        .as_ref()
        .is_some_and(|q| kept.quote.as_ref().is_some_and(|k| k != q))
        || (!importance.is_empty() && !kept.importance.is_empty() && kept.importance != importance)
        || (schedule_ms > 0 && kept.schedule_ms > 0 && kept.schedule_ms != schedule_ms);
    if !options_differ && kept_holds_box(&back, &kept, &text, box_post.as_ref()) {
        // (An option the kept draft lacks: the box's.)
        if kept.quote.is_none() {
            kept.quote = quote;
        }
        if kept.importance.is_empty() {
            kept.importance = importance;
        }
        if kept.schedule_ms <= 0 {
            kept.schedule_ms = schedule_ms;
        }
        return Some((kept, true));
    }
    Some((returned_draft(back, kept), true))
}

/// A post's title (its subject and title) as the first line of the box's
/// text and HTML.
fn title_into_text(back: &mut serde_json::Value, post: &serde_json::Value) {
    let title = ["subject", "title"]
        .iter()
        .map(|k| post[k].as_str().unwrap_or_default().trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if title.is_empty() {
        return;
    }
    let text = back["text"].as_str().unwrap_or_default().trim().to_string();
    back["text"] = format!("{title}\n{text}").trim_end().into();
    let html = back["html"].as_str().unwrap_or_default().to_string();
    let head = api::outbox::plain_html(&title);
    let html = match html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
    {
        Some(at) => format!("{}{head}{}", &html[..at], &html[at..]),
        None => format!("{head}{html}"),
    };
    back["html"] = html.into();
}

/// Whether the kept draft holds everything of the box: its text (whole,
/// or as the first or last part from an earlier refusal), each of its
/// pictures, its formatting (its body's HTML in the draft's) and its post
/// fields.
fn kept_holds_box(
    back: &serde_json::Value,
    kept: &Draft,
    text: &str,
    box_post: Option<&serde_json::Value>,
) -> bool {
    let kept_text = kept.text.trim();
    let text_in = text.is_empty()
        || kept_text == text
        || kept_text.starts_with(&format!("{text}\n"))
        || kept_text.ends_with(&format!("\n{text}"));
    let key = |m: &serde_json::Value| {
        let f = |k: &str| m[k].as_str().unwrap_or_default().to_string();
        let at = ["path", "url", "id", "src"]
            .iter()
            .map(|k| f(k))
            .find(|v| !v.is_empty())
            .unwrap_or_default();
        format!("{}|{at}", f("kind"))
    };
    let kept_media: Vec<String> = kept.media.iter().chain(&kept.edit_media).map(key).collect();
    let media_in = back["media"]
        .as_array()
        .is_none_or(|m| m.iter().all(|m| kept_media.contains(&key(m))));
    let body = body_of(back["html"].as_str().unwrap_or_default()).trim();
    let kept_html = if kept.edit_html.is_empty() {
        &kept.html
    } else {
        &kept.edit_html
    };
    let format_in = body.is_empty() || body_of(kept_html).contains(body);
    let post_in = box_post.is_none_or(|p| kept.post.as_ref() == Some(p));
    text_in && media_in && format_in && post_in
}

/// The box's draft as saved over `old`: its roaming place and any other
/// device's draft stay, the box's own form replaces one taken from another
/// device, and a message that came back keeps its quote, delivery option
/// and schedule through the box's saves (0.6.1).
pub(super) fn saved_draft(
    old: Draft,
    text: String,
    html: String,
    media: Vec<serde_json::Value>,
    now: u64,
) -> Draft {
    Draft {
        text,
        html,
        media,
        time: now,
        roam: old.roam,
        conflict: old.conflict,
        quote: old.quote,
        schedule_ms: old.schedule_ms,
        importance: old.importance,
        post: old.post,
        ..Default::default()
    }
}

/// The files of the pictures we drew or pasted that are uploaded (their
/// message carries the uploaded copy), as paths.
pub(super) fn uploaded_picture_files(media: &[api::messages::ComposeMedia]) -> Vec<String> {
    media
        .iter()
        .filter(|m| {
            (m.kind == "image" || m.kind == "pasted") && !m.id.is_empty() && !m.path.is_empty()
        })
        .map(|m| crate::link_gate::file_url_to_path_string(&m.path))
        .collect()
}

/// The uploaded pictures' files (`media`) deleted, each only when it is a
/// file right in this profile's own folder for them (`pasted`): a picture
/// named from anywhere else is the person's own file, never ours to delete
/// (0.6.5's live check, 2026-12-24: a picture file outside it went with its
/// first message, and the next message's picture was lost).
/// One a draft, a held message or a message in the outbox still names
/// stays.
pub(super) fn remove_picture_files(media: &[api::messages::ComposeMedia]) {
    for f in uploaded_picture_files(media) {
        let f = std::path::Path::new(&f);
        if !state_names(&[DRAFTS_STEM, OUTBOX_STEM, HELD_STEM], f) {
            let _ = teams_cli::private_fs::remove_account_file(f);
        }
    }
}

/// Where a message that didn't go was put ([`ChatBackend::give_back_to`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Returned {
    /// Signed out or in again since: nowhere.
    Nowhere,
    /// Into the box showing its chat.
    Box,
    /// Its chat's kept draft, and its files kept for that chat's box.
    Kept,
    /// Its chat's draft in the drafts file, the drafts sealed (a refused
    /// sign-in's restart waiting): the next start shows it (Codex on
    /// #1074). Its files kept for that chat's box while this process runs.
    File,
}

/// Where a message that didn't go is given back (Codex on #1074).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BackGoes {
    /// Here: a box, or the drafts in memory (and their file).
    Here,
    /// Into the drafts file only ([`Returned::File`]).
    File,
    Nowhere,
}

/// [`BackGoes`] for a message, the drafts `sealed` or not, `same_session`
/// when nothing signed in or out since its Send, `theirs` asked (reading
/// the state's recorded account) only when one did or they are sealed:
/// whether what is kept here is the account the window was loaded for,
/// the message's. As always with nothing changed; else only its own
/// account's: a sealed one's file (a refusal's restart waits; another
/// account's sign-in or a sign-out took the state with them), or here
/// once the same account signed in again.
pub(super) fn back_goes(
    sealed: bool,
    same_session: bool,
    theirs: impl FnOnce() -> bool,
) -> BackGoes {
    if !sealed && same_session {
        return BackGoes::Here;
    }
    match (theirs(), sealed) {
        (false, _) => BackGoes::Nowhere,
        (true, true) => BackGoes::File,
        (true, false) => BackGoes::Here,
    }
}

impl Returned {
    /// As `held_files_back` says it (HeldMessages.qml, TASK-1083). In the
    /// drafts file only: held as before, its files too, which that draft
    /// has only while this process runs (the drafts are sealed then, and
    /// with them the held file: it isn't written until the restart).
    pub(super) fn place(self) -> &'static str {
        match self {
            Self::File | Self::Nowhere => "",
            Self::Box => "box",
            Self::Kept => "draft",
        }
    }
}

/// Whether a draft key is a channel post's reply ("{channel};messageid=
/// {post}"): a reply box in the channel (or its thread window) sends it,
/// and only a thread view showing that post takes a returned one.
pub(super) fn is_reply_key(chat: &str) -> bool {
    chat.contains(";messageid=")
}

/// The channel of a reply's draft key (any other key as it is).
pub(super) fn reply_channel(chat: &str) -> &str {
    chat.split_once(";messageid=").map_or(chat, |(c, _)| c)
}

/// A file's size and modification time (ns since 1970), as uploaded:
/// a file changed since (or gone) is uploaded again, not sent as the
/// record of what it was. (The time goes to the box as a string: in
/// JavaScript a number above 2^53 isn't kept exactly.)
pub(super) fn file_stamp(path: &std::path::Path) -> Option<(u64, u64)> {
    stamp_of(std::fs::metadata(path))
}

/// [`file_stamp`] of a file whose size and time were read already.
fn stamp_of(read: std::io::Result<std::fs::Metadata>) -> Option<(u64, u64)> {
    let m = read.ok()?;
    let at = m
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some((m.len(), u64::try_from(at).ok()?))
}

/// An `uploaded:` line's record, if its file is still as it was uploaded
/// (same size and modification time); else None, and it's uploaded again.
pub(super) fn current_upload(v: &serde_json::Value) -> Option<serde_json::Value> {
    let record = Some(v["record"].clone()).filter(serde_json::Value::is_object)?;
    let path = v["path"].as_str().filter(|p| !p.is_empty())?;
    let (size, at) = file_stamp(std::path::Path::new(path))?;
    (v["size"].as_u64() == Some(size) && v["mtime"].as_str() == Some(at.to_string().as_str()))
        .then_some(record)
}

/// The names of a message's files (its box's lines), for "attach … again".
pub(super) fn file_line_names(lines: &[String]) -> Vec<String> {
    let base = |p: &str| {
        let p = crate::link_gate::file_url_to_path_string(p);
        std::path::Path::new(&p)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string()
    };
    lines
        .iter()
        .filter_map(|l| {
            let json = |pre: &str| -> serde_json::Value {
                serde_json::from_str(&l[pre.len()..]).unwrap_or_default()
            };
            let name = if l.starts_with("cloud:") {
                json("cloud:")["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            } else if l.starts_with("reshare:") {
                base(json("reshare:")["path"].as_str().unwrap_or_default())
            } else if l.starts_with(UPLOADED_LINE) {
                base(json(UPLOADED_LINE)["path"].as_str().unwrap_or_default())
            } else {
                base(l)
            };
            Some(name).filter(|n| !n.is_empty())
        })
        .collect()
}

/// A box's file line for a file uploaded for a try that didn't go:
/// `uploaded:{"path": …, "record": …}` (its `properties.files` record as
/// made then), sent as it is on the next Send, not uploaded again.
pub(super) const UPLOADED_LINE: &str = "uploaded:";

/// Whether a box's file line is a path on this device still to upload.
pub(super) fn is_local_line(line: &str) -> bool {
    !["cloud:", "reshare:", UPLOADED_LINE]
        .iter()
        .any(|p| line.starts_with(p))
}

/// A files message's plain text as the box's HTML would be ("" for
/// none), for its quote to go before it.
pub(super) fn plain_files_html(text: &str) -> String {
    if text.trim().is_empty() {
        String::new()
    } else {
        api::outbox::plain_html(text)
    }
}

/// A chat's message with files whose pictures couldn't upload, as it goes
/// back to its box: its HTML, pictures, quote and delivery option
/// (files_back_draft) and its files (`paths`, one a line), none of them
/// sent.
pub(super) fn pictures_failed_files_draft(
    paths: &str,
    text: &FilesText,
    importance: &str,
) -> serde_json::Value {
    let mut draft = files_back_draft("", Some(text), importance);
    draft["files"] = json!(crate::link_gate::file_lines(paths).collect::<Vec<_>>());
    draft
}

/// A message with files as its box had it at Send (draft_json's form, as
/// [`RichBack`]'s): its text or formatted text with its pictures, quote
/// and delivery option (its time and post fields: [`FilesWith::onto`]).
pub(super) fn files_back_draft(
    text: &str,
    rich: Option<&FilesText>,
    importance: &str,
) -> serde_json::Value {
    let (text, html, media, quote) = match rich {
        Some(t) => (
            api::strip_html(&t.html),
            t.html.clone(),
            serde_json::to_value(&t.media).unwrap_or_default(),
            serde_json::to_value(&t.quote).unwrap_or_default(),
        ),
        None => (
            text.to_string(),
            if text.trim().is_empty() {
                String::new()
            } else {
                api::outbox::plain_html(text)
            },
            json!([]),
            serde_json::Value::Null,
        ),
    };
    // (Its HTML is RichText's export, read back by the box's importer:
    // code blocks, quotes and inline code come back as they were. Not as
    // Qt's own HTML, which keeps none of them.)
    json!({
        "text": text,
        "html": html,
        "richExport": true,
        "media": media,
        "quote": quote,
        "scheduleAt": 0,
        "importance": importance,
    })
}

/// Whether a message handed back (`draft`, [`RichBack`]'s) has anything
/// for a draft: text, pictures or what its box set. (Files alone don't
/// make one: they're kept for the chat's box.)
pub(super) fn returns_text(draft: &serde_json::Value) -> bool {
    let has = |k: &str| draft[k].as_str().is_some_and(|t| !t.trim().is_empty());
    has("text")
        || has("importance")
        || draft["media"].as_array().is_some_and(|m| !m.is_empty())
        || !draft["quote"].is_null()
        || draft["scheduleAt"].as_i64().unwrap_or(0) > 0
        // (A post's fields alone, a clip's announcement with no text:
        // TASK-1024, Codex on #901.)
        || post_set(post_of(draft).as_ref())
}

/// The box's file `lines` for a message that didn't go, given the
/// `records` made before it stopped (one for each of the first lines): a
/// file from this device that was uploaded comes back with its record, so
/// the next Send doesn't upload it again (another copy in OneDrive). Cloud
/// and reshared files are only shared or read again.
pub(super) fn returned_file_lines(
    lines: &[String],
    records: &[serde_json::Value],
    stamps: &[Option<(u64, u64)>],
) -> Vec<String> {
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            // (Uploaded for an earlier try: with its link, if this one
            // shared it.)
            if let (Some(j), Some(r)) = (
                l.strip_prefix(UPLOADED_LINE),
                records.get(i).filter(|r| r.is_object()),
            ) && let Ok(mut v) = serde_json::from_str::<serde_json::Value>(j)
                && v.is_object()
            {
                v["record"] = r.clone();
                return format!("{UPLOADED_LINE}{v}");
            }
            let local = is_local_line(l);
            // (With the file's size and time as uploaded: changed since,
            // it's uploaded again. Unread then, it isn't kept.)
            match (records.get(i), stamps.get(i).copied().flatten()) {
                (Some(r), Some((size, at))) if local => format!(
                    "{UPLOADED_LINE}{}",
                    json!({
                        "path": crate::link_gate::file_url_to_path_string(l),
                        "record": r,
                        "size": size,
                        "mtime": at.to_string(),
                    })
                ),
                _ => l.clone(),
            }
        })
        .collect()
}

/// Whether a message with files that failed (`e`) may have reached Teams
/// all the same: its post went out (`posted`) and its answer was lost (a
/// timeout, a dropped connection) or was a server error. A throttle (429)
/// or another refusal, no network (nothing connected), or a failure before
/// the post (an upload, the sign-in) means it didn't.
pub(super) fn files_may_have_gone(e: &anyhow::Error, posted: bool) -> bool {
    if !posted || api::client::is_throttled(e) {
        return false;
    }
    if let Some(h) = e
        .chain()
        .find_map(|c| c.downcast_ref::<api::client::HttpError>())
    {
        return h.status >= 500;
    }
    e.chain()
        .find_map(|c| c.downcast_ref::<reqwest::Error>())
        .is_some_and(|r| !r.is_connect() && !r.is_builder())
}

/// What the status bar says when a message with files didn't go: where
/// it went (`to`), whether it was a post's reply (`reply`: its reply box
/// doesn't take it back; its files, `names`, are to be attached again,
/// and its text is in Drafts if `in_drafts`: its draft opens with its
/// post), and whether it may have gone anyway. When it surely didn't, its
/// first sentence says why (`e`), in the words every refused action uses
/// (failed_actions::told with short_error: no server text, no names); none
/// known, it says only that it didn't go.
pub(super) fn files_not_sent_text(
    to: Returned,
    reply: bool,
    in_drafts: bool,
    names: &[String],
    maybe_sent: bool,
    e: Option<&anyhow::Error>,
) -> String {
    let why = e
        .filter(|_| !maybe_sent)
        .filter(|e| !short_error(e).trim().is_empty());
    let first = match why {
        _ if maybe_sent => tr("Couldn't confirm that the message with files was sent."),
        Some(e) => {
            // (What failed is said already: only why it did.)
            let cause = |e: &anyhow::Error| {
                let all = short_error(e);
                let why = all.strip_prefix(&format!("{}: ", api::files::NotShared));
                why.unwrap_or(&all).to_string()
            };
            // (Its files are up, but nobody could have opened them. Both texts
            // stand in the call: tools/lint/text_ids.py reads them there.)
            let told = crate::failed_actions::told(
                if e.is::<api::files::NotShared>() {
                    "The message wasn't sent, because its files couldn't be shared with the chat"
                } else {
                    "Couldn't send the message with files"
                },
                e,
                &cause,
            );
            format!("{}.", told.trim_end().trim_end_matches('.'))
        }
        None => tr("Couldn't send the message with files."),
    };
    let mut out = vec![first];
    match (to, reply) {
        (Returned::Box, _) => out.push(tr("It's back in its box.")),
        (Returned::Kept, false) => out.push(tr("It's back in its box when you open the chat.")),
        (Returned::Kept, true) | (Returned::File | Returned::Nowhere, _) => {
            if matches!(to, Returned::Kept | Returned::File) && in_drafts {
                out.push(tr("Its text is in Drafts."));
            }
            if !names.is_empty() {
                out.push(tr("Attach %1 again.").replace("%1", &named_files(names)));
            }
        }
    }
    if maybe_sent {
        out.push(tr("Check the chat before you send it again."));
    }
    out.join(" ")
}

/// "Team > Channel" for a channel id, from `teams` (the teams list).
pub(super) fn channel_label_in(teams: &serde_json::Value, id: &str) -> String {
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

/// A Drafts row's name and the other person's MRI: its chat's, from
/// `chats`; a channel post's reply ("{channel};messageid={post}") is named
/// by its channel ("Team > Channel", from `teams`), as Teams' Drafts.
pub(super) fn draft_row_name(
    id: &str,
    chats: &[serde_json::Value],
    teams: &serde_json::Value,
) -> (String, String) {
    let chat = chats.iter().find(|c| c["id"].as_str() == Some(id));
    let field = |k: &str| {
        chat.and_then(|c| c[k].as_str())
            .unwrap_or_default()
            .to_string()
    };
    if chat.is_none() && is_reply_key(id) {
        return (channel_label_in(teams, reply_channel(id)), String::new());
    }
    (field("name"), field("peerMri"))
}

/// Files named in a status line: all of them up to three, else the first
/// three "and N more" (the status bar stays readable).
pub(super) fn named_files(names: &[String]) -> String {
    const SHOWN: usize = 3;
    if names.len() <= SHOWN {
        return names.join(", ");
    }
    // (The count first: a name with "%2" in it stays as it is.)
    tr("%1 and %2 more")
        .replace("%2", &(names.len() - SHOWN).to_string())
        .replace("%1", &names[..SHOWN].join(", "))
}

/// A box taking a returned message for `chat` (take_returned): only the
/// first box offered it takes it (the marker was none), and says whether it
/// took its clip too.
pub(super) fn take_marker(marker: &mut Option<(String, bool)>, chat: &str, clip: bool) -> bool {
    if marker.is_some() {
        return false;
    }
    *marker = Some((chat.to_string(), clip));
    true
}

/// A returned message about to be offered: no box has taken it yet.
pub(super) fn offer_starts(marker: &mut Option<(String, bool)>) {
    *marker = None;
}

/// The offer of a returned message for `chat` over: whether a box took it,
/// and its clip. The marker is cleared, so the next message is offered
/// afresh.
pub(super) fn offer_ends(marker: &mut Option<(String, bool)>, chat: &str) -> (bool, bool) {
    match marker.take() {
        Some((c, clip)) if c == chat => (true, clip),
        _ => (false, false),
    }
}

/// Files of messages that didn't go, kept for their chat (`chat`: a draft
/// key) when no box showing it took them, under the sign-in they were
/// sent with: added after those kept already (none twice).
pub(super) fn keep_returned_files(
    kept: &mut HashMap<String, (u64, Vec<String>)>,
    chat: &str,
    session: u64,
    lines: Vec<String>,
) {
    if lines.is_empty() {
        return;
    }
    let entry = kept
        .entry(chat.to_string())
        .or_insert_with(|| (session, Vec::new()));
    if entry.0 != session {
        *entry = (session, Vec::new());
    }
    for l in lines {
        if !entry.1.contains(&l) {
            entry.1.push(l);
        }
    }
}

/// `chat`'s kept files (a JSON list of box lines), taken out; nothing kept
/// under another sign-in.
pub(super) fn take_returned_files_of(
    kept: &mut HashMap<String, (u64, Vec<String>)>,
    chat: &str,
    session: u64,
) -> Vec<String> {
    match kept.remove(chat) {
        Some((s, lines)) if s == session => lines,
        _ => Vec::new(),
    }
}

/// A clip's files on this device (`clip`: {path, thumb, ...} as its box
/// has it), as paths.
pub(super) fn clip_local_files(clip: &serde_json::Value) -> Vec<String> {
    ["path", "thumb"]
        .iter()
        .filter_map(|k| clip[*k].as_str().filter(|p| !p.is_empty()))
        .map(crate::link_gate::file_url_to_path_string)
        .collect()
}

/// A returned message's kept draft takes the box's quote, delivery option
/// and schedule as they are now (`box_options`: {quote, importance,
/// scheduleAt}), so one the user cleared stays cleared (0.6.1). A draft
/// that carries none (any other draft) takes none. Whether it changed.
pub(super) fn draft_options_from_box(d: &mut Draft, box_options: &serde_json::Value) -> bool {
    if d.quote.is_none() && d.schedule_ms == 0 && d.importance.is_empty() && d.post.is_none() {
        return false;
    }
    keep_options_in_draft(d, box_options)
}

/// A message back in (or kept in) its box: its quote, delivery option and
/// schedule (`options`: {quote, importance, scheduleAt}) into its chat's
/// draft `d`, whatever it carried before. The box's own saves then keep
/// them (saved_draft, draft_options_from_box), so switching chats or a
/// restart doesn't lose them: a lost schedule would send it at once
/// (TASK-0978). Whether it changed.
pub(super) fn keep_options_in_draft(d: &mut Draft, options: &serde_json::Value) -> bool {
    let quote = serde_json::from_value(options["quote"].clone()).ok();
    let schedule_ms = options["scheduleAt"].as_f64().map_or(0, |v| v as i64);
    let importance = options["importance"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let post = post_of(options);
    let changed = d.quote != quote
        || d.schedule_ms != schedule_ms
        || d.importance != importance
        || d.post != post;
    d.quote = quote;
    d.schedule_ms = schedule_ms;
    d.importance = importance;
    d.post = post;
    changed
}

impl ChatRust {
    /// The open chat's waiting retry, if any, goes no more
    /// ([`messages_retry_due`]): another chat opened, a load worked, the
    /// pane's Retry asked now (0.6.4's clear_messages_retry, TASK-1029).
    pub(super) fn drop_messages_retry(&mut self) {
        self.messages_retry_seq += 1;
    }
}

/// Whether a retry asked for `chat` (its number `seq`, asked under the
/// sign-in `asked`) still goes: the same chat open, no newer retry or other
/// chat since, and the same sign-in (`now`; none after a sign-out).
pub(super) fn messages_retry_due(
    chat_rust: &ChatRust,
    chat: &str,
    seq: u64,
    asked: u64,
    now: u64,
) -> bool {
    chat_rust.messages_retry_seq == seq
        && asked == now
        && !chat.is_empty()
        && chat_rust.current_chat_id.to_string() == chat
}

/// Whether a channel post's composer fields (postFields' form) hold any of
/// the writer's: a subject, headline, announcement banner (its colour or
/// picture), reply setting or other channels. An untouched composer's
/// don't.
pub(super) fn post_set(p: Option<&serde_json::Value>) -> bool {
    let Some(p) = p else {
        return false;
    };
    let set = |k: &str| !p[k].as_str().unwrap_or_default().trim().is_empty();
    set("subject")
        || set("title")
        || set("theme")
        || set("image")
        || set("replyPermission")
        || p["crossPost"].as_array().is_some_and(|a| !a.is_empty())
}

/// A draft of a channel post's composer fields alone, no text yet: kept on
/// this device for its channel's box, not in Drafts nor roamed (what Teams
/// does with one isn't measured).
pub(super) fn post_fields_only(d: &Draft) -> bool {
    d.text.trim().is_empty()
        && d.html.is_empty()
        && d.media.is_empty()
        && d.edit_html.is_empty()
        && d.edit_media.is_empty()
        && d.conflict.is_none()
}

/// A draft with nothing left to come back to: no text, send option or
/// post field set.
fn bare_draft(d: &Draft) -> bool {
    post_fields_only(d)
        && d.quote.is_none()
        && d.schedule_ms == 0
        && d.importance.is_empty()
        && !post_set(d.post.as_ref())
}

/// The box's send options (`options`: {quote, importance, scheduleAt,
/// post}) into `chat`'s draft as it is kept or left (keepOptions). With no
/// draft (an empty box keeps none), a channel post with one of its fields
/// set is kept as a draft of its own; an untouched post composer makes
/// none. A draft left with nothing in it goes (TASK-1024). Whether they
/// were kept, and whether the drafts changed.
pub(super) fn options_into_drafts(
    drafts: &mut HashMap<String, Draft>,
    chat: &str,
    options: &serde_json::Value,
    now: u64,
) -> (bool, bool) {
    match drafts.get_mut(chat) {
        Some(d) => {
            let changed = keep_options_in_draft(d, options);
            if bare_draft(d) {
                drafts.remove(chat);
                return (true, true);
            }
            (true, changed)
        }
        None if post_set(post_of(options).as_ref()) => {
            let mut d = Draft {
                time: now,
                ..Default::default()
            };
            keep_options_in_draft(&mut d, options);
            drafts.insert(chat.to_string(), d);
            (true, true)
        }
        None => (false, false),
    }
}

/// The box's options as it saves (`box_options`, draft_options_from_box)
/// into `chat`'s draft; one left with nothing in it goes (a post's fields
/// cleared or its composer closed, TASK-1024). Whether the drafts changed.
pub(super) fn box_options_into_drafts(
    drafts: &mut HashMap<String, Draft>,
    chat: &str,
    box_options: &serde_json::Value,
) -> bool {
    let Some(d) = drafts.get_mut(chat) else {
        return false;
    };
    let changed = draft_options_from_box(d, box_options);
    if changed && bare_draft(d) {
        drafts.remove(chat);
    }
    changed
}

/// A message whose pictures couldn't upload, back in its open chat's box
/// (`back`: rich_back's draft): its quote, delivery option and schedule
/// kept in `chat`'s draft as the closed chat's path keeps them, or a draft
/// of the message itself when the chat has none (its box emptied at Send,
/// and that save removed it). Nothing when it set none (TASK-0978). Whether
/// the drafts changed.
pub(super) fn returned_options_kept(
    drafts: &mut HashMap<String, Draft>,
    chat: &str,
    back: &serde_json::Value,
) -> bool {
    let set = !back["quote"].is_null()
        || back["scheduleAt"].as_f64().unwrap_or(0.0) > 0.0
        || !back["importance"].as_str().unwrap_or_default().is_empty()
        || post_of(back).is_some();
    if !set {
        return false;
    }
    match drafts.get_mut(chat) {
        Some(d) => keep_options_in_draft(d, back),
        None => {
            drafts.insert(
                chat.to_string(),
                returned_draft(back.clone(), Draft::default()),
            );
            true
        }
    }
}

/// A message given back with a card picked from an app (one with no link:
/// the box makes a link's card again from its text, never this one) has
/// that said in its draft (`appCardLost`): give_back_to and rich_failed tell
/// the writer to pick it again.
pub(super) fn mark_app_card_lost(
    draft: &mut serde_json::Value,
    card: Option<&teams_cli::api::link_unfurl::AppCard>,
) {
    if card.is_some_and(|c| c.url.is_empty()) {
        draft["appCardLost"] = json!(true);
    }
}

/// A card picked from an app can't come back with its message
/// (mark_app_card_lost): said, never dropped without a word.
pub(super) fn say_app_card_lost(draft: &serde_json::Value) {
    if draft["appCardLost"] == true {
        // (A toast, long enough to read: the status keeps why the message
        // didn't go.)
        core_folder_toast(
            &tr("The app's card didn't come back with your message. Add it from the app again."),
            "error",
        );
    }
}

/// The inside of an HTML document's `<body>`, or the HTML as it is.
/// `html` (a compose box's document or a fragment) with `url` as a link
/// after it, in a paragraph of its own.
pub(super) fn with_link_after(html: &str, url: &str) -> String {
    let esc = |t: &str| {
        t.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let link = format!("<p><a href=\"{0}\">{0}</a></p>", esc(url));
    match html.rfind("</body>") {
        Some(end) => format!("{}{link}{}", &html[..end], &html[end..]),
        None => format!("{html}{link}"),
    }
}

fn body_of(html: &str) -> &str {
    let Some(open) = html.find("<body") else {
        return html;
    };
    let Some(start) = html[open..].find('>').map(|i| open + i + 1) else {
        return html;
    };
    let end = html[start..]
        .rfind("</body>")
        .map_or(html.len(), |i| start + i);
    &html[start..end]
}

/// A push's batch for the open chat, ready to apply (TASK-0849).
pub(super) struct PushBatch {
    /// The messages as a page shows them (None: one a page doesn't show as
    /// it came; the page is read again).
    pub(super) views: Option<Vec<api::messages::MessageView>>,
    pub(super) versions: Vec<Option<u64>>,
    /// The Seen rule the receipts moved (None: no receipt).
    pub(super) seen: Option<Option<api::messages::SeenRule>>,
    pub(super) new_messages: bool,
}

/// What a push says of the open chat, made ready without its roster: a
/// slow or throttled roster read never holds its messages back (TASK-0916).
/// Read receipts move the Seen rule from the chat's horizons as last read
/// (read now when they weren't).
pub(super) async fn prepare_push(
    chat_id: &str,
    messages: Vec<serde_json::Value>,
    receipts: &[teams_cli::event_hub::Receipt],
) -> PushBatch {
    let versions: Vec<Option<u64>> = messages.iter().map(message_version).collect();
    let new_messages = !messages.is_empty();
    let views = if messages.is_empty() {
        Some(Vec::new())
    } else {
        pushed_views(chat_id, messages).await
    };
    let mut seen = None;
    for r in receipts {
        seen = api::messages::seen_after_receipt(chat_id, &r.user, &r.horizon, r.visibility_time);
        if seen.is_none() {
            break;
        }
    }
    if !receipts.is_empty() && seen.is_none() {
        note_unapplied(&["read receipt before the horizons were read".to_string()]);
        if let Ok(client) = TeamsClient::new().await {
            seen = retry_throttled(|| api::messages::peer_read_horizon(&client, chat_id))
                .await
                .ok();
        }
    }
    PushBatch {
        views,
        versions,
        seen,
        new_messages,
    }
}

/// The chat's roster read again after a pushed AddMember or DeleteMember,
/// and its kept horizons' members set to it: true when there is a Seen
/// rule to apply ([`api::messages::kept_seen_rule`]), false when the
/// horizons aren't kept (TASK-0916). A roster that couldn't be read takes
/// the Seen back, always true: no Seen then, never the old roster's, also
/// none a read on its way would have shown (Codex on #980).
pub(super) async fn roster_after_push(chat_id: &str) -> bool {
    let members = match TeamsClient::new().await {
        Ok(client) => retry_throttled(|| api::thread_member_ids(&client, chat_id))
            .await
            .ok(),
        Err(_) => None,
    };
    match members {
        Some(members) => api::messages::seen_after_roster(chat_id, members).is_some(),
        None => {
            // (Applied to the open chat even when no horizons were kept: a
            // Seen it shows from a read on its way goes too.)
            super::forget_seen(chat_id);
            true
        }
    }
}

/// What a push does for the open chat (`e`, its events as
/// `ChatPush::chat_events` classifies them; TASK-0849, TASK-0916).
#[derive(Debug, Default, PartialEq)]
pub(super) struct OpenPush {
    /// Read in full (a pin, a thread update, history removed).
    pub(super) full: bool,
    /// Applied in place from the push.
    pub(super) applied: bool,
    /// Its newest page read again (something the push can't apply).
    pub(super) page_again: bool,
    /// Someone added or removed: the Seen rule follows the new roster
    /// ([`seen_from_new_roster`]) whichever way the messages go, the
    /// roster read again (a full read reads it itself).
    pub(super) roster: bool,
}

pub(super) fn open_push(e: &teams_cli::event_hub::ChatEvents) -> OpenPush {
    let full = e.full;
    let applied = !full && e.unapplied.is_empty();
    OpenPush {
        full,
        applied,
        page_again: !full && !applied,
        roster: !full && e.roster_changed,
    }
}

/// After an AddMember or a DeleteMember pushed into the open chat: its
/// roster read again, then the Seen rule taken from the kept horizons and
/// that roster (TASK-0916). Applied after the push's messages, which don't
/// wait for the roster; only while the chat is still the open one, and from
/// the kept horizons as they stand when it's applied, so a receipt pushed
/// meanwhile isn't undone; nothing when an open since didn't read them.
async fn seen_from_new_roster(qt: cxx_qt::CxxQtThread<qobject::ChatBackend>, chat_id: String) {
    if !roster_after_push(&chat_id).await {
        return;
    }
    let _ = qt.queue(move |this| this.show_kept_seen(&chat_id));
}

/// The chat's Seen as the messaging policy just read (TASK-1177), or your
/// own switch just saved (TASK-1263), has it:
/// what was kept before is let go (a load on its way shows the kept
/// timeline after its own), then its read horizons are read if receipts are
/// on and the chat qualifies; nothing is asked otherwise.
pub(super) async fn seen_after_policy(client: &TeamsClient, chat_id: &str) {
    super::forget_seen(chat_id);
    let read = retry_throttled(|| api::messages::peer_read_horizon(client, chat_id)).await;
    if let Err(e) = read {
        tracing::debug!("read horizons unavailable: {}", short_error(&e));
    }
}

/// The kept timeline of the open chat with the Seen its kept horizons give
/// now, and none (also none shown already) when none are kept. Whether that
/// changed it.
pub(super) fn apply_kept_seen(chat_id: &str) -> bool {
    let rule = api::messages::kept_seen_rule(chat_id).unwrap_or(None);
    if let Some(x) = open_extras().lock().unwrap().get_mut(chat_id) {
        x.seen = rule;
    }
    let taken_back = rule.is_none() && super::take_back_seen(chat_id);
    match apply_pushed_to_open(chat_id, &[], Some(rule), std::time::Instant::now()) {
        Some((changed, _)) => changed || taken_back,
        // (This visit's load is still on its way: the last visit's copy is
        // shown, without its "Last read" line, as select_chat shows it.)
        None => {
            if let Some(t) = server_timelines().lock().unwrap().get_mut(chat_id) {
                t.iter_mut().for_each(|m| m.first_unread = false);
            }
            taken_back
        }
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
                // Nothing typed: the People row is the reply's People group
                // (Teams' top-N people when it has none).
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
        let mut local: Vec<api::search::LocalChat> = self
            .rust()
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
            .collect();
        // And your teams' channels (Teams searches its teams store too).
        let teams: serde_json::Value =
            serde_json::from_str(&self.teams_json().to_string()).unwrap_or_default();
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
                let me = client.as_ref().and_then(|c| c.object_id()).unwrap_or_default();
                // Your teams' tags (Teams' teamTagResults), fetched once in a
                // while: a failure only leaves them out.
                let tags = match &client {
                    Some(c) if !q.is_empty() => my_tag_cards_cached(c).await,
                    _ => Vec::new(),
                };
                let items: Vec<serde_json::Value> = if q.is_empty() {
                    api::search::zero_state_people(&me, &my_mail, &my_name).await?
                        .into_iter()
                        .map(|mut p| { p["id"] = p["oid"].clone(); p["kind"] = "person".into(); p })
                        .collect()
                } else {
                    api::search::new_chat_suggestions_with(&q, &me, &local, &tags).await?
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
                                        "kind": kind, "chat": matches!(kind.as_str(), "chat" | "channel" | "team"), "group": p["group"],
                                        "team": p["team"], "count": p["count"] })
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
            serde_json::from_str(&self.rust().find_raw).unwrap_or_default();
        if from == 0 || shown["key"] != key.as_str() {
            shown = json!({ "key": key, "hits": [], "terms": [], "total": 0, "more": false });
        }
        shown["loading"] = true.into();
        shown["error"] = "".into();
        self.as_mut().rust_mut().find_key = key.clone();
        self.as_mut().show_find(&shown.to_string());
        if thread.is_empty()
            || (keywords.is_empty()
                && filters.from_mail.is_empty()
                && filters.start.is_empty()
                && !filters.attachment
                && !filters.mentions)
        {
            shown["loading"] = false.into();
            self.as_mut().show_find(&shown.to_string());
            return;
        }
        // (A listed legacy channel's Files search names its folder too.)
        let in_channel = self.is_channel_conversation(&thread);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let tenant = client.tenant_id().unwrap_or_default();
                let mut filters = filters;
                // A channel's Files search names its folder.
                if filters.files && in_channel && filters.channel_path.is_empty() {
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
                this.as_mut().show_find(&shown.to_string());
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
            serde_json::from_str(&self.rust().search_raw).unwrap_or_default();
        if from == 0 || shown["key"] != key.as_str() {
            shown = json!({ "key": key, "tab": tab, "page": null });
        }
        shown["loading"] = true.into();
        shown["error"] = "".into();
        self.as_mut().rust_mut().search_page_key = key.clone();
        self.as_mut().show_search_page(&shown.to_string());
        // Nothing typed but the search box's filters (Press Enter to view
        // all files after a from: or filetype: pill): the filters alone.
        let filtered = !filters.person_mail.is_empty()
            || !filters.in_thread.is_empty()
            || !filters.file_type.is_empty()
            || filters.mentions
            || filters.attachment;
        if keywords.is_empty() && !filtered {
            shown["loading"] = false.into();
            self.as_mut().show_search_page(&shown.to_string());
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
                this.as_mut().show_search_page(&shown.to_string());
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
                    serde_json::from_str(&this.rust().search_raw).unwrap_or_default();
                if !fill_search_rows(&mut shown, &json!(page)) {
                    return;
                }
                this.as_mut().show_search_page(&shown.to_string());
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

    /// Run a contacts change, then reload; `refused` names it if it fails.
    pub(super) fn contacts_change<F, Fut>(
        mut self: Pin<&mut Self>,
        notice: &str,
        refused: crate::failed_actions::Refused<'static>,
        f: F,
    ) where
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
                    core_status(QString::from(refused.line(&e, &short_error).as_str()));
                }
            });
        });
    }

    pub fn contacts_add(self: Pin<&mut Self>, contact_json: &QString) {
        let text = contact_json.to_string();
        let refused = crate::failed_actions::Refused::Contact("add", true);
        self.contacts_change("Contact saved.", refused, move |c| async move {
            let new: api::contacts::NewContact = serde_json::from_str(&text)?;
            api::contacts::create(&c, &new).await.map(|_| ())
        });
    }

    pub fn contacts_favorite(self: Pin<&mut Self>, contact_json: &QString, on: bool) {
        let v: serde_json::Value =
            serde_json::from_str(&contact_json.to_string()).unwrap_or_default();
        let f = move |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let (id, mri, email) = (f("id"), f("mri"), f("email"));
        let refused = crate::failed_actions::Refused::Contact("favorite", on);
        self.contacts_change("", refused, move |c| async move {
            api::contacts::set_favorite(&c, &id, &mri, &email, on).await
        });
    }

    pub fn contacts_delete(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let refused = crate::failed_actions::Refused::Contact("delete", true);
        self.contacts_change("Contact deleted.", refused, move |c| async move {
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
        // (The op's name lives as long as the app: a handful of literals.)
        let named: &'static str = match op.as_str() {
            "add" => "add",
            "edit" => "edit",
            "favorite" => "favorite",
            "speedDial" => "speedDial",
            "tflBlock" => "tflBlock",
            "tflDelete" => "tflDelete",
            "tflForget" => "tflForget",
            "tflAdd" => "tflAdd",
            "category" => "category",
            _ => "",
        };
        let refused = crate::failed_actions::Refused::Contact(named, on);
        self.contacts_change(notice, refused, move |c| async move {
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
                    core_toast(
                        &teams_cli::i18n::tr_id("Link copied to clipboard", "contacts:k8gh7vtlb"),
                        "success",
                    );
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
        let conv = window_channel(&self.chat_of(&id)).to_string();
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
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = due));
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
                    CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = before));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be set."),
                            &teams_cli::i18n::tr_id("Try again later.", "messaging:kdwbrz6gr"),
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
        let conv = window_channel(&self.chat_of(&id)).to_string();
        let chain = reply_chain.to_string();
        let before = self.shown_reminder(&id);
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = 0));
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
                    CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = before));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be removed."),
                            &teams_cli::i18n::tr_id("Try again later.", "messaging:k3b97m367"),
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

    /// Read the Activity feed for pushes once their burst is in: a second
    /// after the first (TASK-0893: a fresh start's feed pushes read it three
    /// more times within three seconds of its own read). One read waits at
    /// a time; pushes meanwhile are read by it.
    pub(super) fn load_activity_soon(self: Pin<&mut Self>) {
        static PENDING: AtomicBool = AtomicBool::new(false);
        if PENDING.swap(true, Ordering::SeqCst) {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(ACTIVITY_PUSH_WAIT).await;
            let _ = qt.queue(|this| {
                PENDING.store(false, Ordering::SeqCst);
                this.load_activity();
            });
        });
    }

    pub fn load_activity(self: Pin<&mut Self>) {
        // (One read of the feed at a time: the notifications that come
        // while one waits or runs are read once more after it. Codex on
        // #694: during a long throttle every feed push queued a read of its
        // own, and the gate opening let them all go at once.)
        static ACTIVITY_READ: OneAtATime = OneAtATime::new();
        if !ACTIVITY_READ.start() {
            return;
        }
        // (The sign-in this read is for: its page is kept for that one
        // only, and shown only while it lasts, TASK-0909.)
        let session = super::kept_start::session();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // (Not while the service has asked OST to wait; issue #671.)
                client.wait_for_chat_gate().await;
                let (items, older) =
                    api::activity::feed_page(&client, ACTIVITY_LIMIT, None).await?;
                // Teams' answer to an @mention of you in a meeting chat
                // (TASK-0894): a hidden declined meeting's chat listed again.
                api::meeting_wake::mentioned(
                    client.session(),
                    items
                        .iter()
                        .filter(|i| i.kind == "mention")
                        .map(|i| (i.id.clone(), i.thread_id.clone())),
                );
                api::meeting_wake::wake_mentions(&client).await;
                // The badge counts what arrived since Activity was last
                // opened (the feed's read position), as in Teams; each
                // item's own bold state is separate.
                // (a personal account's feed is a thread of its own,
                // known once the feed is read)
                // (None: the position couldn't be read, TASK-0909.)
                let seen = match api::activity::feed_conversation(&client) {
                    Some(feed) => match api::messages::my_read_horizon(&client, &feed).await {
                        Ok(h) => Some(h.unwrap_or(0)),
                        Err(e) => {
                            tracing::warn!("activity read position: {}", short_error(&e));
                            None
                        }
                    },
                    None => Some(0),
                };
                anyhow::Ok((items, seen, older))
            }
            .await;
            let again = ACTIVITY_READ.finish();
            match result {
                Ok((items, seen, older)) => {
                    let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
                    let _ = qt.queue(move |mut this| {
                        if !super::kept_start::lands(session) {
                            return;
                        }
                        // (A read begun before Activity was opened counts
                        // from where it was opened to, TASK-0909.)
                        let seen = super::kept_start::seen_for(session, seen);
                        // (An unknown read position leaves the badge as it
                        // was, not every item counted as new.)
                        let unread = super::kept_start::badge_after_read(
                            &ids,
                            seen,
                            this.rust().activity_unread,
                        );
                        // Older pages already read stay under the newest
                        // (Teams' feed only grows at the top), with their
                        // token.
                        let paged = this.rust().activity_paged;
                        let mut list: Vec<serde_json::Value> = items
                            .iter()
                            .filter_map(|i| serde_json::to_value(i).ok())
                            .collect();
                        let mut older = older;
                        if paged {
                            let oldest = items.last().map(|i| i.time.clone()).unwrap_or_default();
                            let have: HashSet<String> =
                                items.iter().map(|i| i.id.clone()).collect();
                            let before: Vec<serde_json::Value> =
                                serde_json::from_str(&this.rust().activity_raw).unwrap_or_default();
                            // (The new first page reaches the items already
                            // held: keep those and their older pages. If it
                            // doesn't, a gap lies between, which only the
                            // new page's own continuation can fill: start
                            // paging over from it.)
                            let joins = before
                                .iter()
                                .any(|i| i["id"].as_str().is_some_and(|id| have.contains(id)));
                            if joins {
                                list.extend(before.into_iter().filter(|i| {
                                    i["id"].as_str().is_some_and(|id| !have.contains(id))
                                        && i["time"].as_str().unwrap_or_default() < oldest.as_str()
                                }));
                                older = this.rust().activity_older.clone();
                            } else {
                                this.as_mut().rust_mut().activity_paged = false;
                            }
                        }
                        // (The page as read is kept for the next start,
                        // with a known read position only, as the view
                        // shows it: never a name the meeting hides.)
                        let page = serde_json::to_string(&list[..items.len().min(list.len())])
                            .unwrap_or_else(|_| "[]".into());
                        let page = super::kept_start::as_the_views_show(&page, "thread_id", None);
                        super::kept_start::keep_feed(session, &page, seen);
                        let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
                        // Count first, so anything reacting to the feed sees it.
                        this.as_mut().set_activity_unread(unread);
                        this.as_mut().set_activity_kept(false);
                        this.as_mut().show_activity(&json);
                        this.as_mut().set_activity_more(older.is_some());
                        this.as_mut().rust_mut().activity_older = older;
                        this.as_mut().banner_new_activity(&items);
                    });
                }
                Err(e) => tracing::warn!("activity failed: {}", short_error(&e)),
            }
            // (Notifications that came while it ran: read once their burst
            // is in, as a push's read is; the cold start read the feed again
            // at once for one, TASK-0893.)
            if again {
                let _ = qt.queue(|this| this.load_activity_soon());
            }
        });
    }

    /// Teams' banner for each new Activity item whose type's setting is
    /// "Show in Activity and banner" (api::activity::banner_wanted): the
    /// headline over where it happened and the preview; clicking opens the
    /// item in Activity. The first read only notes what's there.
    pub(super) fn banner_new_activity(
        mut self: Pin<&mut Self>,
        items: &[api::activity::ActivityItem],
    ) {
        // (Only what reads bring: the kept feed shown at start isn't read,
        // so it announces nothing, and changes nothing after; TASK-0909.)
        let keys: Vec<String> = items.iter().map(api::activity::banner_key).collect();
        let announce: HashSet<String> = self
            .as_mut()
            .rust_mut()
            .activity_seen
            .read(&keys)
            .into_iter()
            .collect();
        let fresh: Vec<&api::activity::ActivityItem> = items
            .iter()
            .filter(|i| announce.contains(&api::activity::banner_key(i)))
            .collect();
        if fresh.is_empty() {
            return;
        }
        let all: serde_json::Value =
            serde_json::from_str(&settings::settings_json()).unwrap_or_default();
        let toast = &all["props"]["userPersonalSettings"]["toastSettings"];
        let apps = &all["props"]["userGraphSettings"];
        let now = teams_cli::clock::now_ms();
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        if in_call && (calling::call_notifications_muted() || !prefs.during_calls) {
            return;
        }
        let availability = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        // Priority access, per item as for chat messages (Teams'
        // isFromPriorityContact: a mention or a reaction from one of them):
        // urgent to the toast rule, the desktop's Do not disturb and, with
        // "Always allow urgent and priority contact notifications", Mute all.
        let priority_people = self.rust().priority_people.clone();
        let gate = |it: &api::activity::ActivityItem| -> Option<Toast> {
            let priority = from_priority_contact(
                false,
                matches!(
                    it.kind.as_str(),
                    "mention" | "tagMention" | "mentionInChat" | "reaction"
                ),
                &it.actor_mri,
                &priority_people,
            );
            if prefs.mute_all && !(priority && prefs.allow_urgent_when_muted) {
                return None;
            }
            let decision = toast_decision(&availability, presenting, priority);
            (decision != Toast::Drop && !desktop_dnd_holds(priority)).then_some(decision)
        };
        let busy = matches!(
            teams_cli::api::presence::Kind::of(&availability),
            teams_cli::api::presence::Kind::Busy | teams_cli::api::presence::Kind::Dnd
        ) || in_call;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy);
        // Oldest first, so the newest ends on top.
        let open_chat = core_window_active()
            .then(|| self.rust().current_chat_id.to_string())
            .filter(|c| !c.is_empty());
        for it in fresh.into_iter().rev() {
            if !api::activity::banner_wanted(it, toast, apps, now) {
                continue;
            }
            let Some(decision) = gate(it) else {
                continue;
            };
            // (Not for the conversation you're looking at, as chat banners.)
            if open_chat.as_deref() == Some(it.thread_id.as_str()) {
                continue;
            }
            tracing::info!(kind = %it.activity_type, sub = %it.activity_subtype, "activity banner");
            // Who did it and what it says, as the chat's meeting allows
            // (TASK-0642).
            let (actor_mri, actor_name, title_shown) = identity_mask::person_in_chat(
                &it.thread_id,
                &it.actor_mri,
                &it.actor_name,
                &it.title,
            );
            let preview_shown = identity_mask::person_in_chat(
                &it.thread_id,
                &it.actor_mri,
                &it.actor_name,
                &it.preview,
            )
            .2;
            // (Teams' toast's place, not the feed row's: TASK-0725.)
            let place = api::activity::toast_place(it, &actor_name);
            let preview = if prefs.previews {
                preview_shown
                    .chars()
                    .take(NOTIFICATION_BODY_CHARS)
                    .collect()
            } else {
                tr("Message preview hidden")
            };
            let (title, subtitle, text) = if decision == Toast::Redacted {
                (
                    tr("You have a new notification"),
                    String::new(),
                    String::new(),
                )
            } else {
                // (Teams' toast's headline where it differs from the
                // feed's: TASK-0725.)
                (
                    api::activity::toast_title(it, &actor_name, &title_shown),
                    place,
                    preview,
                )
            };
            if banners_available() {
                let banner = serde_json::json!({
                    "id": format!("activity:{}", it.id),
                    "kind": "standard",
                    "title": title, "subtitle": subtitle, "text": text,
                    "view": format!("activity:{}", it.id),
                    "senderMri": actor_mri, "senderName": actor_name,
                    // A reaction's emoticon (Teams' badge on the picture);
                    // none on a redacted banner.
                    "reaction": if decision == Toast::Redacted || it.kind != "reaction" { "" } else { it.reaction.as_str() },
                    // Teams' badge on the picture ("team": an @team mention).
                    "badge": if decision == Toast::Redacted { "" } else { api::activity::toast_badge(it) },
                    "seconds": prefs.seconds,
                    "silent": silent,
                    "sound": prefs.sound_file,
                });
                // identity_mask: actor and preview masked above (person_in_chat)
                with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            } else {
                // No banner window: the desktop's notification, whose
                // click opens the item in Activity.
                // (Its place first and the sound and time as Settings
                // say, as a chat message's.)
                let qt = self.qt_thread();
                let id = it.id.clone();
                // (An app's place can hold Teams' date markup, which the
                // banner words as the feed does: here in the short date
                // and time formats, never as markup.)
                let subtitle = api::activity::place_words(
                    &subtitle,
                    &teams_cli::clock::local_zone(),
                    &api::regional::current_formats(),
                );
                let body = if subtitle.is_empty() {
                    text
                } else {
                    format!("{subtitle}\n{text}")
                };
                let mut toast =
                    crate::notify_bus::Toast::new(title, body).action("default", &tr("Open"));
                toast.suppress_sound = Some(silent);
                toast.timeout_ms = i32::try_from(prefs.seconds * 1000).unwrap_or(-1);
                crate::notify_bus::spawn_show(
                    toast,
                    Some(Box::new(move |action| {
                        if action == "default" {
                            let _ = qt.queue(move |mut this| {
                                with_core(|b| b.activate_requested());
                                this.as_mut()
                                    .activity_item_requested(QString::from(id.as_str()));
                            });
                        }
                    })),
                );
            }
        }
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
            // (The desktop's Do not disturb holds them too, when you asked.)
            if prefs.reminder_banners && !prefs.mute_all && !desktop_dnd_holds(false) {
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
                // The reminded message's sender as its chat's meeting
                // allows (TASK-0642, the audit).
                let (sender_mri, sender, text) = identity_mask::person_in_chat(
                    &one.item.thread_id,
                    &one.item.sender_mri,
                    &one.item.sender,
                    &text,
                );
                let banner = serde_json::json!({
                    "id": format!("reminder:{}", one.stream_id),
                    "kind": "standard",
                    "title": &title, "subtitle": "", "text": &text,
                    "view": "reminders",
                    "senderMri": if fresh.len() > 1 { "" } else { sender_mri.as_str() },
                    "senderName": if fresh.len() > 1 { "" } else { sender.as_str() },
                    "badge": "reminder",
                    "seconds": prefs.seconds,
                    "silent": !prefs.sound,
                    "sound": prefs.sound_file,
                });
                if banners_available() {
                    // identity_mask: the sender and text masked above (person_in_chat)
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
        super::kept_start::keep_reminders_due(due.len());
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
        CHAT.with(|b| b.refresh_lies());
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        // Each as its chat's meeting allows (TASK-0642, the audit), kept as
        // read for a masking change.
        let shown = QString::from(identity_mask::scrub_rows_by_chat(&json, "thread_id").as_str());
        self.as_mut().rust_mut().reminders_raw = json;
        self.as_mut().set_reminders_json(shown); // identity_mask: masked above
    }

    /// Flip a Reminders row's saved mark (remindersJson) by its message.
    pub(super) fn mark_reminder_saved(
        mut self: Pin<&mut Self>,
        thread: &str,
        id: &str,
        save: bool,
    ) {
        // (Marked in the list as read, then shown through the masking.)
        let mut v: serde_json::Value =
            serde_json::from_str(&self.rust().reminders_raw).unwrap_or_default();
        let mut changed = false;
        for r in v.as_array_mut().into_iter().flatten() {
            if r["thread_id"].as_str() == Some(thread) && r["message_id"].as_str() == Some(id) {
                r["saved"] = serde_json::Value::Bool(save);
                changed = true;
            }
        }
        if changed {
            let raw = v.to_string();
            let shown =
                QString::from(identity_mask::scrub_rows_by_chat(&raw, "thread_id").as_str());
            self.as_mut().rust_mut().reminders_raw = raw;
            self.as_mut().set_reminders_json(shown); // identity_mask: masked above
        }
    }

    pub fn set_saved_at(
        mut self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
        save: bool,
    ) {
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&thread_id.to_string());
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        // A chat's message is its own reply chain.
        let chain = if chain == id { String::new() } else { chain };
        self.as_mut().mark_reminder_saved(&conv, &id, save);
        CHAT.with(|b| b.update_shown(&id, |m| m.saved = save));
        self.as_mut()
            .rust_mut()
            .reminders_saving
            .insert(id.clone(), save);
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Save, &conv, &id);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (conv, chain, id) = (&conv, &chain, &id);
                async move { api::msgactions::set_saved(&client, conv, chain, id, save).await }
            })
            .await;
            let done = id.clone();
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().reminders_saving.remove(&done);
            });
            if let Err(e) = result {
                tracing::warn!("save failed: {}", short_error(&e));
                let _ = qt.queue(move |mut this| {
                    this.as_mut().mark_reminder_saved(&conv, &id, !save);
                    CHAT.with(|b| b.update_shown(&id, |m| m.saved = !save));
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
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&thread_id.to_string());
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
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = due));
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
                            &teams_cli::i18n::tr_id("Try again later.", "messaging:kdwbrz6gr"),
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
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&thread_id.to_string());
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
                CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = 0));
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
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&thread_id.to_string());
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = 0));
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
                                &teams_cli::i18n::tr_id("Try again later.", "messaging:k3b97m367"),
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
        let json = self.rust().activity_raw.clone();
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
        // (Kept so: closing now doesn't bring the badge back at the next
        // start, TASK-0909.)
        if let Ok(seen) = newest.parse::<u64>() {
            super::kept_start::set_seen(seen);
        }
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
        let json = self.rust().activity_raw.clone();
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
        super::kept_start::set_item_unread(&id, false);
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
        self.as_mut().show_activity(&text);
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
                        CHAT.with(|mut b| {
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

    pub fn load_older_activity(mut self: Pin<&mut Self>) {
        let Some(token) = self.rust().activity_older.clone() else {
            return;
        };
        if self.rust().activity_paging {
            return;
        }
        self.as_mut().rust_mut().activity_paging = true;
        // (Not shown once its sign-in has ended, TASK-0909.)
        let session = super::kept_start::session();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::feed_page(&client, ACTIVITY_LIMIT, Some(&token)).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().activity_paging = false;
                if !super::kept_start::lands(session) {
                    return;
                }
                match result {
                    Ok((page, older)) => {
                        this.as_mut().rust_mut().activity_paged = true;
                        let mut items: Vec<serde_json::Value> =
                            serde_json::from_str(&this.rust().activity_raw).unwrap_or_default();
                        let have: HashSet<String> = items
                            .iter()
                            .filter_map(|i| i["id"].as_str().map(str::to_string))
                            .collect();
                        items.extend(
                            page.iter()
                                .filter(|i| !have.contains(&i.id))
                                .filter_map(|i| serde_json::to_value(i).ok()),
                        );
                        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        this.as_mut().show_activity(&text);
                        this.as_mut().set_activity_more(older.is_some());
                        this.as_mut().rust_mut().activity_older = older;
                    }
                    Err(e) => tracing::warn!("older activity failed: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn set_activity_item_unread(mut self: Pin<&mut Self>, id: &QString, unread: bool) {
        let id = id.to_string();
        if !unread {
            self.mark_activity_item_read(&QString::from(id.as_str()));
            return;
        }
        let json = self.rust().activity_raw.clone();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        let Some(item) = items
            .iter_mut()
            .find(|i| i["id"].as_str() == Some(id.as_str()))
        else {
            return;
        };
        item["unread"] = json!(true);
        super::kept_start::set_item_unread(&id, true);
        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut().show_activity(&text);
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::set_item_read(&client, &id, false).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("activity item unread failed: {}", short_error(&e));
            }
        });
    }

    pub fn remove_activity_item(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let json = self.rust().activity_raw.clone();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        let before = items.len();
        items.retain(|i| i["id"].as_str() != Some(id.as_str()));
        if items.len() == before {
            return;
        }
        super::kept_start::remove_item(&id);
        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut().show_activity(&text);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::remove_item(&client, &id).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("activity item remove failed: {}", short_error(&e));
                // (Shown again as it is.)
                let _ = qt.queue(|this| this.load_activity());
            }
        });
    }

    /// Hand the chat list, with unread flags, to QML.
    pub(super) fn publish_chats(mut self: Pin<&mut Self>) {
        // The rows your meeting-chat settings mute, as the settings now
        // are: a list read in flight when they changed made its rows by
        // the old ones (TASK-0924; Codex on #822).
        remute_by_settings(
            &mut self.as_mut().rust_mut().chats,
            api::meeting_chat_muted_in,
        );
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
        // The list's first chats' pictures, asked for ahead of their rows
        // the first time it comes (TASK-0853).
        static PICTURES_ASKED: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        if !list.is_empty() && !PICTURES_ASKED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            super::prefetch_photos(list.iter().take(40).filter_map(chat_picture_id).collect());
        }
        let text = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
        let shown = self.as_mut().show_chats(&text);
        // (Kept for the next start, as the view shows it: written at most
        // every 30 s.)
        if core_signed_in() && !list.is_empty() {
            super::kept_start::keep_chats(&super::kept_start::kept_as_shown(shown, "id"));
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
        // (The recorder's files, owner-only like their folder: TASK-0995.)
        for f in [&path, &thumb] {
            if !f.is_empty() {
                let f = crate::link_gate::file_url_to_path(f);
                if f.parent() == recordings_dir().as_deref() {
                    teams_cli::private_fs::make_private(&f);
                }
            }
        }
        let qt = self.qt_thread();
        // (A refused sign-in's restart waits for it, TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Upload);
        runtime().spawn(async move {
            let _held = held;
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

    pub fn send_with_clip(
        mut self: Pin<&mut Self>,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
    ) -> bool {
        let chat = self.rust().current_chat_id.to_string();
        // (What the box set, for this chat.)
        let compose = self.as_mut().rust_mut().take_compose();
        // (A refusal is shown by send_composed.)
        let done = !compose.keeps_draft;
        self.send_clip(chat, clip_json, editor_html, media_json, compose, done)
    }

    pub fn send_with_clip_to(
        self: Pin<&mut Self>,
        chat: &QString,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        options_json: &QString,
    ) -> bool {
        let options: serde_json::Value =
            serde_json::from_str(&options_json.to_string()).unwrap_or_default();
        // (Its own box's settings as you left it; its draft is the caller's.)
        let mut compose = options_compose(&options);
        // Its quote rebuilt from the stored message by its id, never as the
        // box's (masked) view had it (TASK-0642, quote_from_view).
        compose.quote = (!options["quote"].is_null())
            .then(|| {
                self.quote_from_view(
                    &chat.to_string(),
                    &QString::from(options["quote"].to_string().as_str()),
                )
            })
            .flatten();
        self.send_clip(
            chat.to_string(),
            clip_json,
            editor_html,
            media_json,
            compose,
            false,
        )
    }

    /// A clip message into `chat` with what its box set (`compose`);
    /// `clears_draft` when the chat's draft is done once it goes.
    fn send_clip(
        mut self: Pin<&mut Self>,
        chat_id: String,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        mut compose: Compose,
        clears_draft: bool,
    ) -> bool {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let media = crate::compose_pictures::read(&media_json.to_string());
        // Its pasted pictures and captioned stickers go to the media store
        // first, as a rich message's (0.6.4 sent them as empty pictures):
        // then the clip message goes with them; if they can't, or it's
        // refused once they're up, it's back in its chat's box with its
        // clip.
        // (A picture the box shows that wouldn't go: back with its clip,
        // as one that can't upload, upload_compose_pictures_or.)
        let checked = editor_html.to_string();
        if pictures_to_upload(&media) || api::messages::lost_pictures(&checked, &media) > 0 {
            if chat_id.is_empty() || clip_message_html(&clip).is_none() {
                return false;
            }
            let html = editor_html.to_string();
            let back = clip_back(&chat_id, &clip, &html, &media_json.to_string(), &compose);
            // (Its chat's draft as at Send: only that one goes once it's
            // sent, never one written while the pictures upload; Codex on
            // #939, as the rich path's draft_at_send.)
            let draft_at_send = self.as_mut().drafts_mut().get(&chat_id).map(|d| d.time);
            let waiting = (
                chat_id.clone(),
                clip_json.to_string(),
                html,
                compose,
                clears_draft,
                teams_cli::auth::session(),
                draft_at_send,
            );
            let held = crate::held::preset_for(&chat_id);
            let held_back = held.clone();
            return self.as_mut().upload_compose_pictures_or(
                chat_id,
                media,
                &checked,
                move |mut this, media| {
                    let (chat, clip_json, html, mut compose, clears, session, draft_at_send) =
                        waiting;
                    let now = this.as_mut().drafts_mut().get(&chat).map(|d| d.time);
                    let clears = clears && draft_still_at_send(draft_at_send, now);
                    // (Signed in again meanwhile: nothing of it goes, or back
                    // into a box, under the other account; on purpose, its
                    // recording isn't moved to Downloads either. The sign-out
                    // removed the profile's account folders, its recordings
                    // with them (account_files::remove_at_sign_out); one left
                    // all the same is named by no box, and the start's sweep
                    // of those takes it.)
                    if session_changed(session, &media) {
                        return;
                    }
                    // (Teams' BlurHash for the pasted pictures; their
                    // references are the message's own: send_clip.)
                    compose.blur_hash =
                        std::mem::take(&mut this.as_mut().rust_mut().next_blur_hash);
                    this.as_mut().rust_mut().next_ams_refs.clear();
                    let media_json = serde_json::to_string(&media).unwrap_or_default();
                    let clip: serde_json::Value =
                        serde_json::from_str(&clip_json).unwrap_or_default();
                    let back = clip_back(&chat, &clip, &html, &media_json, &compose);
                    if !this.as_mut().send_clip(
                        chat,
                        &QString::from(clip_json.as_str()),
                        &QString::from(html.as_str()),
                        &QString::from(media_json.as_str()),
                        compose,
                        clears,
                    ) {
                        let _ = this.as_mut().give_back_to(back);
                    }
                    this.held_let_go(held, session);
                },
                move |mut this| {
                    let session = back.session;
                    let _ = this.as_mut().give_back_to(back);
                    this.held_let_go(held_back, session);
                },
            );
        }
        let Some((html, mentions, id)) = clip_send_html(&clip, &editor_html.to_string(), &media)
        else {
            return false;
        };
        if chat_id.is_empty() {
            return false;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        // (The clip's recording, and its pasted pictures, as Teams lists a
        // message's pictures.)
        compose.ams_refs = clip_ams_refs(id, &media);
        // (Its file here, deleted once the message has gone: TASK-0995; its
        // uploaded pictures' files too: TASK-0996.)
        compose.local_files = clip_local_files(&clip);
        compose.local_files.extend(uploaded_picture_files(&media));
        let box_state = (
            editor_html.to_string(),
            serde_json::from_str(&media_json.to_string()).unwrap_or_else(|_| json!([])),
            clip.clone(),
        );
        self.send_composed(
            chat_id.clone(),
            chat_id,
            html,
            mentions,
            compose,
            clears_draft,
            Some(box_state),
        )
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

    pub fn image_download(self: Pin<&mut Self>, local_path: &QString, name: &QString) {
        // Only OST's own picture cache (as the file system resolves the
        // path: no `..` or link out of it).
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
            .map(|b| b.join("ost"));
        // Messages' pictures, or the fetched ones (the Shared tab's media).
        let Some(path) = file_inside(
            &local_path.to_string(),
            cache.as_ref().map(|c| c.join("images")),
        )
        .or_else(|| {
            file_inside(
                &local_path.to_string(),
                cache.map(|c| c.join("card-images")),
            )
        }) else {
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
            .and_then(|bytes| {
                crate::account_restart::download_now(|| {
                    api::files::save_unique(&dir, &file_name, &bytes)
                })
            });
        let msg = match result {
            Ok(_) => file_downloaded(false),
            Err(e) => short_error(&e),
        };
        core_status(QString::from(msg.as_str()));
    }

    /// Suggested replies a pushed conversation update carried (TASK-0879):
    /// a shown chat's (the open one, or one in its own window) shown from
    /// it, as Teams does, with no read.
    pub(super) fn on_pushed_suggested_replies(self: Pin<&mut Self>, chat_id: String, set: String) {
        api::smart_replies::note_pushed(&my_mri().unwrap_or_default(), &chat_id, &set);
        if !pushed_replies_shown(
            &self.rust().current_chat_id.to_string(),
            &self.rust().chat_window_refs,
            &chat_id,
        ) {
            return;
        }
        // (A read of them on its way began before this set: its answer is
        // older, and doesn't replace it; Codex on #740.)
        note_smart_replies_pushed(&chat_id);
        let json = serde_json::to_string(&api::smart_replies::parse(&set))
            .unwrap_or_else(|_| "null".into());
        // (A pushed suggestion can name someone the chat's meeting hides,
        // as a read one can: TASK-0642's sweep.)
        let json = identity_mask::scrub_chat_json(&chat_id, &json);
        let (chat, set) = (
            QString::from(chat_id.as_str()),
            QString::from(json.as_str()),
        );
        // identity_mask: masked above
        self.smart_replies_ready(chat, set);
    }

    /// Read the open chat's suggested replies (on opening it, TASK-0879);
    /// a set pushed while the read is on its way wins over its answer. A
    /// chat that is loading gets them with that (load_scheduled): from its
    /// own read of the conversation, or as kept (TASK-1099).
    pub fn load_smart_replies(self: Pin<&mut Self>, chat_id: &QString) {
        let chat = chat_id.to_string();
        if chat.is_empty() {
            return;
        }
        if self.rust().messages_loads.opening() == Some(chat.as_str()) {
            super::open_kept::want_replies(&chat);
            return;
        }
        let qt = self.qt_thread();
        let pushed = smart_replies_pushed(&chat);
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
                if !read_answer_still_current(pushed, smart_replies_pushed(&chat)) {
                    return;
                }
                // (A suggestion can name someone the chat's meeting hides:
                // as it allows; the manual sweep, TASK-0642.)
                let json = identity_mask::scrub_chat_json(&chat, &json);
                let (chat_id, set) = (QString::from(chat.as_str()), QString::from(json.as_str()));
                // identity_mask: masked above
                this.as_mut().smart_replies_ready(chat_id, set);
            });
        });
    }

    pub fn item_as_sent(
        self: Pin<&mut Self>,
        target_json: &QString,
        shown_key: &QString,
        item_json: &QString,
    ) -> QString {
        let target: api::bot_invoke::Target =
            serde_json::from_str(&target_json.to_string()).unwrap_or_default();
        let item: serde_json::Value =
            serde_json::from_str(&item_json.to_string()).unwrap_or_default();
        let shown = card_shown_key(&shown_key.to_string());
        let shown = (!shown.is_empty()).then_some(shown.as_str());
        let (item, _) = self.card_from_store(&target, shown, item, json!({}));
        QString::from(item.to_string().as_str())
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
        let raw: serde_json::Value =
            serde_json::from_str(&target_json.to_string()).unwrap_or_default();
        let target: api::bot_invoke::Target =
            serde_json::from_value(raw.clone()).unwrap_or_default();
        let action: serde_json::Value =
            serde_json::from_str(&action_json.to_string()).unwrap_or_default();
        let inputs: serde_json::Value =
            serde_json::from_str(&inputs_json.to_string()).unwrap_or(json!({}));
        // As the bot sent it, not as the masked view shows it (Codex): from
        // the card version this view shows.
        let shown_key = card_shown_key(&op);
        let request_seq = card_request_seq(&op);
        // (An answer to a request made before the masking changes isn't
        // kept: the view lets it go then; Codex.)
        let generation = *self.masking_generation();
        let (action, inputs) = self.card_from_store(&target, Some(&shown_key), action, inputs);
        // A messageBack (a plain Action.Submit, msteams messageBack, or a
        // hero card's button): its displayText goes to the chat first, as
        // Teams' BotMessageBack (a Text message not fanned out to bots).
        // (Not for an app the organization's policy blocks: the invoke
        // below is refused too.)
        let blocked = !target.app_id.is_empty()
            && !teams_cli::policy::current().app_allowed(&target.app_id, false);
        let message_back = api::bot_invoke::message_back(&action, &inputs).filter(|_| !blocked);
        if let Some(text) = message_back.as_ref().and_then(|m| m.display_text.clone()) {
            // A post's card: a reply in the post's thread (reply_root, its
            // post), as an imBack's.
            let chat = chat_logic::display_message_conversation(
                &target.thread_id,
                raw["reply_root"].as_str().unwrap_or_default(),
                self.is_channel_conversation(&target.thread_id),
            );
            let mut o = new_outgoing(
                &self.rust().teams_json,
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
        let (chat, message_id) = (target.thread_id.clone(), target.server_message_id.clone());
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
                // A card answer takes the card's place in the view that
                // asked: the version its inputs come back from (Codex).
                // (Only the answer the view keeps: not one to a request made
                // before the masking changed, nor an older request's that
                // comes after a newer one's, as BotCardActions drops them.)
                let kept_seq = this.rust().card_shown_seq.get(&shown_key).copied();
                if serde_json::from_str::<serde_json::Value>(&value)
                    .is_ok_and(|v| v["kind"] == "card")
                    && *this.masking_generation() == generation
                    && newer_card_request(request_seq, kept_seq)
                {
                    if let Some(seq) = request_seq {
                        this.as_mut()
                            .rust_mut()
                            .card_shown_seq
                            .insert(shown_key.clone(), seq);
                    }
                    this.as_mut()
                        .rust_mut()
                        .card_shown
                        .insert(shown_key, value.clone());
                }
                // The bot's answer (a card it sends back) as the chat's
                // meeting allows; kept as sent, for its actions
                // (card_from_store; Codex).
                let shown = identity_mask::scrub_chat_json(&chat, &value);
                if shown != value {
                    this.as_mut()
                        .rust_mut()
                        .card_replies
                        .entry(message_id)
                        .or_default()
                        .push(value);
                }
                // identity_mask: masked above
                this.as_mut().card_invoke_done(
                    QString::from(op.as_str()),
                    QString::from(shown.as_str()),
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
        // As the bot sent it, not as the masked view shows it (Codex): the
        // stored value is its JSON text, so the text is matched first.
        let (value, _) = self.card_from_store(&target, None, json!(value.to_string()), json!({}));
        // Teams' transport: the value's JSON when it is an object, else {}.
        let value = value
            .as_str()
            .and_then(|v| serde_json::from_str::<serde_json::Value>(v).ok())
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

    /// Presence answers, from the minute poll or pushed (Teams'
    /// presenceUpdateEvent): badges, notes, your own status, and Teams'
    /// banner when someone you follow becomes available or goes offline.
    pub(super) fn apply_presences(
        mut self: Pin<&mut Self>,
        list: Vec<teams_cli::api::presence::UserPresence>,
        pushed: bool,
    ) {
        let applied = std::time::Instant::now();
        let answers = list.len();
        let mut changed = false;
        let me = my_mri().unwrap_or_default();
        let people = self.rust().people_presence_json.to_string();
        if let Some(text) = refreshed_presences(
            &people,
            list.iter()
                .map(|p| (p.mri.as_str(), p.availability.as_str())),
        ) {
            self.as_mut()
                .set_people_presence_json(QString::from(text.as_str()));
        }
        for p in list {
            if p.mri.eq_ignore_ascii_case(&me) {
                // Your own status, its end, your status message and your
                // work location are the core's.
                with_core(|mut b| {
                    let mine = my_presence_json(&p);
                    if b.rust().my_presence_json.to_string() != mine {
                        tracing::info!(
                            availability = %p.availability,
                            activity = %p.activity,
                            pushed,
                            "your presence"
                        );
                        b.as_mut()
                            .set_my_presence_json(QString::from(mine.as_str()));
                    }
                    let note = json!({ "text": p.note_text, "html": p.note_html, "pinned": p.note_pinned, "expiry": p.note_expiry }).to_string();
                    if b.rust().my_note_json.to_string() != note {
                        b.as_mut().set_my_note_json(QString::from(note.as_str()));
                    }
                    if b.rust().my_status_ends.to_string() != p.forced_until {
                        b.as_mut()
                            .set_my_status_ends(QString::from(p.forced_until.as_str()));
                    }
                    if b.rust().my_work_location.to_string() != p.work_location {
                        b.as_mut()
                            .set_my_work_location(QString::from(p.work_location.as_str()));
                    }
                    let detail = json!({ "building": p.work_location_building, "buildingId": p.work_location_building_id, "source": p.work_location_source }).to_string();
                    if b.rust().my_work_location_detail.to_string() != detail {
                        tracing::info!("work location {} {}", p.work_location, detail);
                        b.as_mut()
                            .set_my_work_location_detail(QString::from(detail.as_str()));
                    }
                });
            } else if self
                .rust()
                .followed_people
                .contains(&p.mri.to_ascii_lowercase())
            {
                let before = self.rust().presence.get(&p.mri).cloned();
                if follow_presence_alert(before.as_deref(), &p.availability, p.out_of_office) {
                    self.as_mut()
                        .notify_follow_presence(&p.mri, &p.availability);
                }
            }
            let note = json!({ "text": p.note_text, "html": p.note_html, "pinned": p.note_pinned, "ooo": p.out_of_office });
            if self.rust().peer_notes.get(&p.mri) != Some(&note) {
                self.as_mut()
                    .rust_mut()
                    .peer_notes
                    .insert(p.mri.clone(), note);
                changed = true;
            }
            if self.rust().presence.get(&p.mri) != Some(&p.availability) {
                self.as_mut()
                    .rust_mut()
                    .presence
                    .insert(p.mri, p.availability);
                changed = true;
            }
        }
        // (The chat list again only when someone's badge or note changed.)
        if changed {
            self.as_mut().publish_chats();
        }
        tracing::info!(
            answers,
            changed,
            pushed,
            ms = applied.elapsed().as_millis() as u64,
            "presence applied"
        );
    }

    /// Teams' follow-presence toast (pre-warm job
    /// follow-presence-event-subscription-job): their name, "Now available"
    /// or "Now offline", their picture; it opens your 1:1 chat. By the
    /// same banner and presence rules as messages (not urgent).
    fn notify_follow_presence(self: Pin<&mut Self>, mri: &str, availability: &str) {
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        // The message banners' rules (not urgent): Mute all, calls and
        // meetings, your presence, and the sound while busy.
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        if prefs.mute_all
            || (in_call && (calling::call_notifications_muted() || !prefs.during_calls))
        {
            return;
        }
        let mine = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        if toast_decision(&mine, presenting, false) != Toast::Show {
            return;
        }
        let busy = matches!(
            teams_cli::api::presence::Kind::of(&mine),
            teams_cli::api::presence::Kind::Busy | teams_cli::api::presence::Kind::Dnd
        ) || in_call;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy);
        let low = mri.to_ascii_lowercase();
        let chat = self.rust().chats.iter().find(|c| {
            c["peerMri"]
                .as_str()
                .is_some_and(|m| m.eq_ignore_ascii_case(&low))
                && c["id"]
                    .as_str()
                    .is_some_and(|id| id.ends_with("@unq.gbl.spaces"))
        });
        // (Teams shows it only with your 1:1 chat to open.)
        let Some(chat) = chat else {
            return;
        };
        let chat_id = chat["id"].as_str().unwrap_or_default().to_string();
        let name = chat["name"].as_str().unwrap_or_default().to_string();
        let text = if availability.eq_ignore_ascii_case("Offline") {
            tr("Now offline")
        } else {
            tr("Now available")
        };
        tracing::info!(
            available = !availability.eq_ignore_ascii_case("Offline"),
            "follow presence banner"
        );
        if banners_available() {
            let banner = json!({
                "id": format!("follow:{low}:{}", availability.to_ascii_lowercase()),
                "kind": "standard",
                "title": name, "subtitle": "", "text": text,
                "chatId": chat_id, "chatName": name,
                "senderMri": mri, "senderName": name,
                "quickReply": false,
                "seconds": prefs.seconds,
                "silent": silent,
                "sound": prefs.sound_file,
            });
            // identity_mask: a 1:1 chat's presence banner (no meeting masks it)
            with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            return;
        }
        let mut toast = crate::notify_bus::Toast::new(name.clone(), text);
        toast.category = Some("presence.online");
        toast.suppress_sound = Some(silent);
        let qt = self.qt_thread();
        crate::notify_bus::spawn_show(
            toast.action("default", &tr("Open")),
            Some(Box::new(move |action| {
                if action == "default" {
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(name.as_str()),
                        );
                        with_core(|b| b.activate_requested());
                    });
                }
            })),
        );
    }

    /// Read Settings ▸ Privacy ▸ Manage priority access and the people
    /// tagged Notify when available, and follow the tagged people's
    /// presence by push (with yours), as Teams' presence sync does at
    /// start.
    pub(super) fn load_presence_lists(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        let sign_in = teams_cli::auth::sign_in();
        runtime().spawn(async move {
            let Some((priority, tagged)) = presence_lists(sign_in).await else {
                return;
            };
            let _ = qt.queue(move |mut this| {
                // (Signed out while this waited: TASK-1264.)
                if sign_in != teams_cli::auth::sign_in() {
                    return;
                }
                if let Some(p) = priority {
                    this.as_mut().rust_mut().priority_people = p.into_iter().collect();
                }
                if let Some(t) = tagged {
                    this.as_mut().rust_mut().followed_people = t.into_iter().collect();
                }
            });
        });
    }

    /// Poll the presence of 1:1 chat partners every minute (Teams shows a
    /// badge on each avatar).
    pub(super) fn start_presence(mut self: Pin<&mut Self>) {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        self.as_mut().load_presence_lists();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            let mut polls: u64 = 0;
            loop {
                let (tx, rx) = tokio::sync::oneshot::channel::<(u64, Vec<String>)>();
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
                            .chain(my_mri())
                            .chain(this.rust().presence_watch.recent(WATCHED_PRESENCES)),
                    );
                    let _ = tx.send((teams_cli::auth::sign_in(), mris));
                });
                let (sign_in, mris) = rx.await.unwrap_or_default();
                presence_round(&http, sign_in, &mris, |list| {
                    let _ = qt.queue(move |mut this| {
                        // (Signed out while this waited: TASK-1264.)
                        if sign_in == teams_cli::auth::sign_in() {
                            this.as_mut().apply_presences(list, false);
                        }
                    });
                })
                .await;
                // (Sooner when Trouter says presence pushes may have been
                // lost while away: Teams reads presence again then.)
                tokio::select! {
                    _ = tokio::time::sleep(std::time::Duration::from_secs(60)) => {}
                    _ = presence_now().notified() => {}
                }
                // Priority access and Notify when available change on other
                // devices too: read them again every quarter hour.
                polls += 1;
                if polls.is_multiple_of(15) {
                    let _ = qt.queue(|this| this.load_presence_lists());
                }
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
        let mine = my_mri()
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&m.sender_mri))
            || (!m.sender_name.is_empty() && m.sender_name == core_user_name());
        if mine || m.bubble.is_empty() {
            return;
        }
        // As the meeting allows (TASK-0642); before the cut, which could
        // leave half a name.
        let (mri, name, text) =
            identity_mask::person_in_chat(&thread, &m.sender_mri, &m.sender_name, &m.bubble);
        let text = bubble_preview(&text); // identity_mask: masked above
        self.chat_bubble(
            // identity_mask: person_in_chat above
            QString::from(mri.as_str()),
            QString::from(name.as_str()),
            QString::from(text.as_str()),
        );
    }

    /// Show a desktop notification for someone else's message, unless its
    /// chat is open in the focused window. `session`: the session it came
    /// in, whose sign-in an urgent message's reminders stay with.
    pub(super) fn maybe_notify(
        self: Pin<&mut Self>,
        mut m: teams_cli::event_hub::PushedMessage,
        session: u64,
        qt: cxx_qt::CxxQtThread<qobject::ChatBackend>,
    ) {
        let own = core_user_name();
        let mine = (!m.sender_name.is_empty() && m.sender_name == own)
            || my_mri()
                .as_deref()
                .is_some_and(|me| me.eq_ignore_ascii_case(&m.sender_mri));
        // Priority access is decided by who really sent it (below), before
        // the masking (Codex).
        let raw_sender = m.sender_mri.clone();
        let mentioned = my_mri()
            .as_deref()
            .is_some_and(|me| m.mentions.iter().any(|x| x.eq_ignore_ascii_case(me)));
        // An @mention's banner is what the message says, also beside a
        // picture or a file (Teams' Mention toast is text; TASK-1140).
        settle_banner_words(&mut m, mentioned);
        // The banner and the desktop notification name the sender as the
        // chat's meeting allows (TASK-0642).
        (m.sender_mri, m.sender_name, m.text) = identity_mask::person_in_chat(
            &m.conversation_id,
            &m.sender_mri,
            &m.sender_name,
            &m.text,
        );
        let open =
            core_window_active() && m.conversation_id == self.rust().current_chat_id.to_string();
        // Teams sends an urgent message's notification again every 2
        // minutes for 20 minutes until it's read (its compose option:
        // "Recipients notified every 2 min for 20 min"; docs/spec
        // message-types.md). Each repeat comes back here, so it follows
        // the settings and Do not disturb as the first did (TASK-0811).
        if m.urgent && !mine {
            schedule_urgent_repeats(&m, session, qt.clone());
        }
        // Settings ▸ Notifications and activity, as Teams applies it.
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        // Muted for this call (More ▸ Settings ▸ Mute notifications), or
        // notifications off during calls and meetings.
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        // Priority access (Settings ▸ Privacy): a 1:1 message or an
        // @mention from one of them is urgent to the toast rule, so it
        // breaks through Do not disturb (redacted while presenting), and
        // through Mute all with "Always allow urgent and priority contact
        // notifications".
        let priority = from_priority_contact(
            m.conversation_id.ends_with("@unq.gbl.spaces"),
            mentioned,
            &raw_sender,
            &self.rust().priority_people,
        );
        let banners_on = (!prefs.mute_all
            || ((m.urgent || priority) && prefs.allow_urgent_when_muted))
            && !(in_call && (calling::call_notifications_muted() || !prefs.during_calls));
        // (A listed legacy channel's posts too.)
        let channel = self.is_channel_conversation(&m.conversation_id);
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
        let availability = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        let decision = toast_decision(&availability, presenting, m.urgent || priority);
        if decision == Toast::Drop || desktop_dnd_holds(m.urgent || priority) {
            return;
        }
        let chat_name = if channel {
            self.channel_label(&m.conversation_id)
        } else {
            listed_chat_name(&self.rust().chats, &Value::Null, &m.conversation_id)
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
        let preview = banner_preview(prefs.previews, m.label, &m.text);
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
        // Urgent and priority toasts follow "urgent and priority" sounds.
        let urgent_sound = (m.urgent || priority) && prefs.urgent_sounds;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy && !urgent_sound);
        let timeout = prefs.seconds * 1000;
        if prefs.flash {
            with_core(|b| b.flash_requested());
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
                // Teams' red @ on the picture of an @mention's toast
                // (TASK-0725).
                "badge": if mention && decision != Toast::Redacted { "mention" } else { "" },
                "quickReply": quick_reply,
                "seconds": prefs.seconds,
                "silent": silent,
                "sound": if urgent_sound { &prefs.urgent_sound_file } else { &prefs.sound_file },
            });
            // A group chat's banner names the sender as Teams does: "OST:
            // hello" (their short name, which needs their profile once).
            let group = !mention && !one_on_one && decision != Toast::Redacted;
            if group && !m.sender_mri.is_empty() {
                let (mri, display, preview) =
                    (m.sender_mri.clone(), sender.clone(), preview.clone());
                let (conv, raw_mri) = (m.conversation_id.clone(), raw_sender.clone());
                let qt = self.qt_thread();
                runtime().spawn(async move {
                    let short = sender_short_name(&mri, &display).await;
                    let _ = qt.queue(move |_| {
                        // As the chat's meeting allows when it shows, not
                        // when it came: the masking can begin while the
                        // profile is looked up (Codex).
                        let (mri_shown, name_shown, preview) =
                            identity_mask::person_in_chat(&conv, &raw_mri, &display, &preview);
                        let (_, short, _) =
                            identity_mask::person_in_chat(&conv, &raw_mri, &short, "");
                        let mut banner = banner;
                        banner["senderMri"] = serde_json::Value::String(mri_shown);
                        banner["senderName"] = serde_json::Value::String(name_shown);
                        banner["text"] = serde_json::Value::String(
                            tr("%1: %2").replace("%1", &short).replace("%2", &preview),
                        );
                        let shown = identity_mask::scrub_chat_json(&conv, &banner.to_string());
                        with_core(|b| {
                            // identity_mask: masked above, as it is now
                            b.banner_requested(QString::from(shown.as_str()))
                        });
                    });
                });
                return;
            }
            // identity_mask: masked at maybe_notify's start (person_in_chat)
            with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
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
                            with_core(|b| {
                                b.open_chat_window_requested(
                                    QString::from(chat_id.as_str()),
                                    QString::from(chat_name.as_str()),
                                )
                            });
                            return;
                        }
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(chat_name.as_str()),
                        );
                        with_core(|b| b.activate_requested());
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
        qt: cxx_qt::CxxQtThread<qobject::ChatBackend>,
    ) {
        static SHOWN: OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
            OnceLock::new();
        // A scheduled meeting's notification names only who started it (its
        // MRI): Teams' "{{meetingCaller}} started the meeting" needs the name.
        let mut start = start;
        if start.initiator_name.is_empty() && !start.initiator.is_empty() {
            let known: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&core_people_names_json()).unwrap_or_default();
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
        let mine = my_mri()
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&start.initiator));
        // Who started it, as the chat's meeting allows (TASK-0642).
        (start.initiator, start.initiator_name, _) = identity_mask::person_in_chat(
            &start.thread_id,
            &start.initiator,
            &start.initiator_name,
            "",
        );
        let in_it = !calling::call_state().is_empty()
            && calling::call_thread_id().to_string() == start.thread_id;
        // Settings ▸ Notifications ▸ Meet now start notifications (off by
        // default, as in Teams); a scheduled meeting: Meeting start
        // notifications (on by default). Mute all spares them (Teams' "Mute
        // all notifications except calls and meetings").
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        let banners_on = if start.scheduled {
            prefs.meeting_start
        } else {
            prefs.meet_now
        };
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
        let availability = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        // Your presence and the desktop's Do not disturb decide, as for
        // any toast that isn't urgent: Teams shows no meeting-started toast
        // under Do not disturb, only its in-app "Meeting Started" bar.
        let decision = toast_decision(&availability, presenting, false);
        if decision == Toast::Drop || desktop_dnd_holds(false) {
            return;
        }
        let chat_name = listed_chat_name(&self.rust().chats, &Value::Null, &start.thread_id)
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
            // identity_mask: the initiator masked above (person_in_chat)
            with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            return;
        }
        // Remembered for the keyboard (meeting_toast_action).
        *last_meeting_toast()
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(MeetingToast {
            at: std::time::Instant::now(),
            chat_id: chat_id.clone(),
            chat_name: chat_name.clone(),
            join_url: join_url.clone(),
            scheduled,
        });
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
                        with_core(|b| b.activate_requested());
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

    pub fn meeting_toast_action(mut self: Pin<&mut Self>, kind: &QString) -> bool {
        let Some(t) = last_meeting_toast()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .filter(|t| t.at.elapsed() < std::time::Duration::from_secs(20))
        else {
            return false;
        };
        self.as_mut().select_chat(
            &QString::from(t.chat_id.as_str()),
            &QString::from(t.chat_name.as_str()),
        );
        with_core(|b| b.activate_requested());
        if kind.to_string() == "join" {
            if t.scheduled && !t.join_url.is_empty() {
                CALL.with(|call| {
                    call.prejoin_requested(
                        QString::from(t.join_url.as_str()),
                        QString::from(t.chat_name.as_str()),
                    )
                });
            } else {
                CALL.with(|call| call.join_group_call());
            }
        }
        true
    }

    /// "Team > Channel" for a channel id, from the teams list.
    pub(super) fn channel_label(&self, id: &str) -> String {
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        channel_label_in(&teams, id)
    }

    pub(super) fn on_typing(mut self: Pin<&mut Self>, t: teams_cli::event_hub::Typing) {
        tracing::info!(
            stopped = t.stopped,
            named = !t.sender_name.is_empty(),
            "typing event"
        );
        let chat = self.rust().current_chat_id.to_string();
        let mine = my_mri()
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&t.sender_mri))
            || (t.sender_mri.is_empty() && t.sender_name == core_user_name());
        // The chat list shows typing in any chat (not channels, not above
        // the roster limit: Teams' maxRosterSizeInGroupChatChatServiceLimit).
        if !mine
            && !self.is_channel_conversation(&t.conversation_id)
            && api::messages::roster_size(&t.conversation_id)
                .is_none_or(|n| n <= api::messages::MAX_ROSTER)
        {
            let key = if t.sender_mri.is_empty() {
                t.sender_name.clone()
            } else {
                t.sender_mri.to_ascii_lowercase()
            };
            let now = std::time::Instant::now();
            let conv = t.conversation_id.clone();
            let list = &mut self.as_mut().rust_mut().list_typers;
            list.retain(|(c, k, until)| !(c == &conv && k == &key) && *until > now);
            if !t.stopped {
                list.push((
                    conv,
                    key,
                    now + std::time::Duration::from_secs(TYPING_TTL_SECS),
                ));
            }
            self.as_mut().refresh_list_typing();
        }
        // Teams shows no typing indicator in channels, nor in chats above
        // its roster limit.
        if t.conversation_id != chat
            || mine
            || self.is_channel_conversation(&chat)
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

    /// The chats someone types in, for the list; expired typers drop off
    /// on their own (checked again when the next one would expire).
    pub(super) fn refresh_list_typing(mut self: Pin<&mut Self>) {
        let now = std::time::Instant::now();
        self.as_mut()
            .rust_mut()
            .list_typers
            .retain(|(_, _, until)| *until > now);
        let mut chats: Vec<String> = self
            .rust()
            .list_typers
            .iter()
            .map(|(c, _, _)| c.clone())
            .collect();
        chats.sort();
        chats.dedup();
        let text = serde_json::to_string(&chats).unwrap_or_default();
        if self.rust().typing_chats_json.to_string() != text {
            self.as_mut()
                .set_typing_chats_json(QString::from(text.as_str()));
        }
        let generation = self.rust().list_typing_generation + 1;
        self.as_mut().rust_mut().list_typing_generation = generation;
        let Some(next) = self.rust().list_typers.iter().map(|(_, _, u)| *u).min() else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(
                next.saturating_duration_since(std::time::Instant::now())
                    + std::time::Duration::from_millis(50),
            )
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().list_typing_generation == generation {
                    this.as_mut().refresh_list_typing();
                }
            });
        });
    }

    /// A message from someone typing ends their typing (Teams: any other
    /// message from that user removes them); the others stay.
    pub(super) fn typer_posted(mut self: Pin<&mut Self>, m: &teams_cli::event_hub::PushedMessage) {
        // (In the list too.)
        let mri = m.sender_mri.to_ascii_lowercase();
        let before = self.rust().list_typers.len();
        let conv = m.conversation_id.clone();
        self.as_mut()
            .rust_mut()
            .list_typers
            .retain(|(c, k, _)| !(c == &conv && (k == &mri || k == &m.sender_name)));
        if self.rust().list_typers.len() != before {
            self.as_mut().refresh_list_typing();
        }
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

    /// The open chat's messages (`json`, as the backend made them) shown:
    /// the only way to messages_json, through the meeting's masking when
    /// the chat is a meeting's that hides attendees' names (TASK-0642).
    pub(super) fn show_messages(mut self: Pin<&mut Self>, json: &str) {
        let chat = self.rust().current_chat_id.to_string();
        self.as_mut().rust_mut().messages_raw = json.to_string();
        let shown = QString::from(identity_mask::scrub_chat_json(&chat, json).as_str());
        if self.rust().messages_json != shown {
            self.as_mut().set_messages_json(shown); // identity_mask: the chokepoint
        }
    }

    /// Find in a chat's results (`json`) shown, each hit as its chat's
    /// meeting allows (TASK-0642).
    pub(super) fn show_find(mut self: Pin<&mut Self>, json: &str) {
        self.as_mut().rust_mut().find_raw = json.to_string();
        let shown = identity_mask::scrub_hits(json);
        self.set_find_json(QString::from(shown.as_str())); // identity_mask: the chokepoint
    }

    /// The search page's results (`json`) shown, each hit as its chat's
    /// meeting allows (TASK-0642).
    pub(super) fn show_search_page(mut self: Pin<&mut Self>, json: &str) {
        self.as_mut().rust_mut().search_raw = json.to_string();
        let shown = identity_mask::scrub_hits(json);
        self.set_search_page_json(QString::from(shown.as_str())); // identity_mask: the chokepoint
    }

    /// The chat list (`json`) shown, a meeting's chat in it as that meeting
    /// allows: its last sender and preview (TASK-0642). What it published,
    /// which is what the next start keeps.
    pub(super) fn show_chats(self: Pin<&mut Self>, json: &str) -> String {
        let shown = identity_mask::scrub_by_chat(json, "id", Some("sender"));
        self.set_chats_json(QString::from(shown.as_str())); // identity_mask: the chokepoint
        shown
    }

    /// Activity as an account signing out leaves it: no feed, no badge,
    /// nothing announced yet (the next account's first read announces
    /// nothing, as a start's).
    pub(super) fn forget_activity(mut self: Pin<&mut Self>) {
        self.as_mut().set_activity_unread(0);
        self.as_mut().set_activity_kept(false);
        self.as_mut().set_activity_more(false);
        {
            let mut r = self.as_mut().rust_mut();
            r.activity_older = None;
            r.activity_paged = false;
            r.activity_seen = super::kept_start::FeedSeen::default();
        }
        self.as_mut().show_activity("[]");
    }

    /// The Activity feed kept from the last run (`items`, read up to
    /// `seen`) shown at start with its badge, until a read or a push moves
    /// it on (TASK-0909). Shown only: no banner, sound, meeting wake or
    /// missed count comes from it (those come from reads).
    pub(super) fn show_kept_activity(mut self: Pin<&mut Self>, items: &str, seen: u64) {
        if super::kept_start::feed_shows(&self.rust().activity_raw)
            || self.rust().activity_seen.has_read()
        {
            return;
        }
        let ids: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(items)
            .unwrap_or_default()
            .iter()
            .filter_map(|i| i["id"].as_str().map(str::to_string))
            .collect();
        self.as_mut().set_activity_kept(true);
        self.as_mut()
            .set_activity_unread(super::kept_start::unread_of(&ids, seen));
        self.as_mut().show_activity(items);
    }

    /// The activity feed (`json`) shown, each item about a meeting's chat
    /// as that meeting allows (TASK-0642).
    pub(super) fn show_activity(mut self: Pin<&mut Self>, json: &str) {
        self.as_mut().rust_mut().activity_raw = json.to_string();
        let shown = identity_mask::scrub_by_chat(json, "thread_id", None);
        self.set_activity_json(QString::from(shown.as_str())); // identity_mask: the chokepoint
    }

    /// Read by (`json`, as fetched for chat `chat`) shown as that chat's
    /// meeting allows when it is shown, not when it was fetched (Codex;
    /// TASK-0642).
    /// (None while your read receipts are off, by the messaging policy,
    /// TASK-1177, or your own switch, TASK-1263: the menu has no Read by.)
    pub(super) fn show_readers(mut self: Pin<&mut Self>, chat: &str, json: &str) {
        let json = if api::receipts_policy::hides_seen() {
            ""
        } else {
            json
        };
        self.as_mut().rust_mut().readers_raw = (chat.to_string(), json.to_string());
        let shown = identity_mask::scrub_chat_json(chat, json);
        self.set_message_readers_json(QString::from(shown.as_str())); // identity_mask: the chokepoint
    }

    /// The open chat's members (`json`, as fetched) shown: in a meeting's
    /// chat that hides attendees' names, without the people it hides
    /// (TASK-0642), which the mention picker and the members' names read.
    pub(super) fn show_chat_members(mut self: Pin<&mut Self>, json: &str) {
        let chat = self.rust().current_chat_id.to_string();
        self.as_mut().rust_mut().members_raw = json.to_string();
        let shown = identity_mask::members_json(identity_mask::for_chat(&chat).as_ref(), json);
        self.as_mut()
            .set_chat_members_json(QString::from(shown.as_str())); // identity_mask: the chokepoint
    }

    /// Show who is typing, as Teams words it; when the last typer leaves,
    /// the line stays 3 s more. Expired typers drop off on their own.
    pub(super) fn refresh_typing(mut self: Pin<&mut Self>) {
        let now = std::time::Instant::now();
        self.as_mut().rust_mut().typers.retain(|x| x.until > now);
        // Typers as the chat's meeting allows (TASK-0642): masked people by
        // their shown name, with no avatar of theirs.
        let mask = identity_mask::for_chat(&self.rust().current_chat_id.to_string());
        let shown = |t: &Typer| -> (String, bool) {
            match mask.as_ref().and_then(|m| m.hide(&t.key)) {
                Some(h) => (h.name, h.identity_shown),
                None => (t.name.clone(), true),
            }
        };
        let names: Vec<String> = self.rust().typers.iter().map(|x| shown(x).0).collect();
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
        let text = super::typing_text(&names);
        if let Some(latest) = self.rust().typers.last().cloned() {
            let (name, identity) = shown(&latest);
            let id = identity
                .then(|| teams_cli::identity::work_object_id(&latest.key))
                .flatten()
                .unwrap_or_default();
            self.as_mut().set_typing_avatar_id(QString::from(id)); // identity_mask: shown()
            self.as_mut()
                .set_typing_avatar(QString::from(name.as_str())); // identity_mask: shown()
        }
        self.as_mut().set_typing_text(QString::from(text.as_str())); // identity_mask: shown()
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

    /// The answer to a start_external_chat or create_group_chat request for
    /// `asked`: its steps (new_chat_steps), each request answered once with
    /// new_chat_answered, a made chat opened (`name`) and listed around it.
    fn answer_new_chat(mut self: Pin<&mut Self>, asked: &str, answer: NewChatAnswer, name: &str) {
        let (id, outcome) = match &answer {
            NewChatAnswer::Made(id) => (id.as_str(), NEW_CHAT_MADE),
            NewChatAnswer::Refused => ("", NEW_CHAT_REFUSED),
            NewChatAnswer::Failed(_) => ("", NEW_CHAT_FAILED),
        };
        for step in new_chat_steps(&answer) {
            match step {
                NewChatStep::Select => self
                    .as_mut()
                    .select_chat(&QString::from(id), &QString::from(name)),
                NewChatStep::Created => self.as_mut().group_chat_created(QString::from(id)),
                NewChatStep::Answered => self.as_mut().new_chat_answered(
                    QString::from(asked),
                    QString::from(id),
                    QString::from(outcome),
                ),
                NewChatStep::Reload => self.as_mut().reload_chats(),
                NewChatStep::Refused => self.as_mut().new_chat_refused(),
                NewChatStep::Status => {
                    if let NewChatAnswer::Failed(e) = &answer
                        && !e.is_empty()
                    {
                        core_status(QString::from(e.as_str()));
                    }
                }
            }
        }
    }

    pub fn start_external_chat(mut self: Pin<&mut Self>, mri: &QString, name: &QString) {
        let (mri, name) = (mri.to_string(), name.to_string());
        let Some(me) = teams_cli::config::Config::of_window()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            self.as_mut()
                .answer_new_chat(&mri, NewChatAnswer::Failed(String::new()), "");
            return;
        };
        // (A personal account starts every chat this way, with work users
        // too.)
        let personal = core_personal_account();
        let allowed = teams_cli::identity::is_consumer_mri(&mri)
            || (personal && teams_cli::identity::is_person_mri(&mri));
        if !allowed {
            self.as_mut()
                .answer_new_chat(&mri, NewChatAnswer::Failed(String::new()), "");
            return;
        }
        with_core(|b| b.set_busy(true));
        let asked = mri.clone();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let answer = match TeamsClient::new().await {
                Ok(client) => made_external_chat(&client, &me, &mri).await,
                Err(e) => NewChatAnswer::of(Err(e)),
            };
            let _ = qt.queue(move |mut this| {
                with_core(|b| b.set_busy(false));
                if matches!(answer, NewChatAnswer::Made(_)) {
                    tracing::info!("chat with a Teams free user started");
                }
                this.as_mut().answer_new_chat(&asked, answer, &name);
            });
        });
    }

    pub fn open_chat_with(self: Pin<&mut Self>, oid: &QString, name: &QString) {
        // Not with a person the meeting masks for you: the chat would name
        // them (TASK-0642).
        if crate::backend::identity_mask::current().identity_hidden(&oid.to_string()) {
            return;
        }
        let Some(me) = teams_cli::config::Config::of_window()
            .ok()
            .and_then(|c| c.object_id())
        else {
            return;
        };
        let id = api::directory::one_on_one_chat_id(&me, &oid.to_string());
        self.select_chat(&QString::from(id.as_str()), name);
    }

    pub fn one_on_one_chat_id(&self, oid: &QString) -> QString {
        let Some(me) = teams_cli::config::Config::of_window()
            .ok()
            .and_then(|c| c.object_id())
        else {
            return QString::default();
        };
        QString::from(api::directory::one_on_one_chat_id(&me, &oid.to_string()).as_str())
    }

    pub fn create_meeting_private_chat(self: Pin<&mut Self>, oids: &QString) {
        let asked = oids.to_string();
        let Some(me) = teams_cli::config::Config::of_window()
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
        // Not with a person the meeting masks for you: the chat would name
        // them (TASK-0642).
        let mask = identity_mask::current();
        if members.iter().any(|m| mask.identity_hidden(m)) {
            return;
        }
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
        // Too large: refused before it goes, and given back as one that
        // didn't send (the card's unsent list, the Calls box), with why.
        let len = sent_len("message", &text, &[], None, None);
        if let Some(why) = refusal(len, None, teams_cli::clock::now_ms()) {
            core_status(QString::from(why.as_str()));
            CALL.with(|call| call.call_action_done(QString::from("quick"), false));
            let (target, text) = (QString::from(target.as_str()), QString::from(text.as_str()));
            self.quick_message_done(target, text, false);
            return;
        }
        let current = self.rust().current_chat_id.to_string();
        // (Named back with its answer.)
        let asked = (target.clone(), text.clone());
        let qt = self.qt_thread();
        // (A refusal's restart waits for it until its answer is shown, or
        // what was sent is back: SEND_HOLD_MAX into the wait at most,
        // TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = client
                    .self_mri()
                    .ok_or_else(|| anyhow::anyhow!("not signed in"))?;
                let chat = if target.starts_with("19:") || target.starts_with("48:") {
                    target.clone()
                } else if target.eq_ignore_ascii_case(&me) {
                    // Yourself (Teams' "(You)"): your notes chat.
                    "48:notes".to_string()
                } else {
                    api::ensure_one_on_one_chat(&client, &me, &target).await?
                };
                api::send_message_with_client(&client, &chat, &text).await?;
                anyhow::Ok(chat)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run.)
                let _held = held;
                let ok = match result {
                    Ok(chat) => {
                        // The open chat shows it (the compose box is untouched).
                        if chat == current && this.rust().current_chat_id.to_string() == chat {
                            this.as_mut().reload_messages();
                        }
                        true
                    }
                    Err(e) => {
                        tracing::warn!("quick message failed: {}", short_error(&e));
                        false
                    }
                };
                CALL.with(|call| call.call_action_done(QString::from("quick"), ok));
                this.as_mut().quick_message_done(
                    QString::from(asked.0.as_str()),
                    QString::from(asked.1.as_str()),
                    ok,
                );
            });
        });
    }

    pub fn edit_message(self: Pin<&mut Self>, message_id: &QString, text: &QString) {
        let (id, text) = (message_id.to_string(), text.to_string());
        if text.trim().is_empty() {
            return;
        }
        let at = id.clone();
        let (typed, content) = (text.clone(), api::messages::plain_content(&text));
        // (Kept as the box's HTML: the text, escaped, its lines as breaks.)
        let back = crate::edit_drafts::EditBack {
            html: text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('\n', "<br>"),
            ..Default::default()
        };
        self.message_action_kept(
            &at,
            crate::user_actions::Kind::Edit,
            Some(crate::user_actions::Edit {
                way: crate::user_actions::Way::Plain(&typed),
                back,
                content: &content,
                quote: None,
                mentions: None,
                extras: &Default::default(),
            }),
            move |client, chat| {
                let (id, text) = (id.clone(), text.clone());
                Box::pin(
                    async move { api::messages::edit_message(&client, &chat, &id, &text).await },
                )
            },
        );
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
        let kind = match change {
            HorizonChange::UnreadFrom(_) => crate::user_actions::Kind::MarkUnread,
            _ => crate::user_actions::Kind::MarkRead,
        };
        self.message_action(&at, kind, move |client, chat| {
            let id = id.clone();
            Box::pin(async move {
                api::msgactions::set_thread_horizon(&client, &chat, &id, change).await
            })
        });
    }

    pub fn set_thread_following(self: Pin<&mut Self>, root_id: &QString, follow: bool) {
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&self.rust().current_chat_id.to_string());
        let id = root_id.to_string();
        let at = id.clone();
        self.message_action(
            &at,
            crate::user_actions::Kind::Follow,
            move |client, chat| {
                let id = id.clone();
                Box::pin(async move {
                    api::msgactions::set_following(&client, &chat, &id, follow).await
                })
            },
        );
    }

    pub fn edit_message_rich(
        mut self: Pin<&mut Self>,
        message_id: &QString,
        editor_html: &QString,
        quote_json: &QString,
        media_json: &QString,
    ) {
        let id = message_id.to_string();
        // The emoticons, custom emoji and pictures in the box go out in
        // Teams' own form (the edit form gave them back; the picker adds).
        let media = crate::compose_pictures::read_for_edit(&media_json.to_string(), &id);
        if let Some(why) = edit_picture_lost(&editor_html.to_string(), &media) {
            self.as_mut()
                .refuse_edit(&id, why, editor_html, quote_json, media_json, "");
            return;
        }
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        if html.trim().is_empty() {
            return;
        }
        // (In the chat the edited message shows in: a pop-out's too; Codex.)
        let quote = self.quote_from_view(&self.chat_of(&message_id.to_string()), quote_json);
        let at = id.clone();
        let back = crate::edit_drafts::EditBack {
            html: editor_html.to_string(),
            // (Its quote as rebuilt from the stored message, never the
            // box's masked view; shown masked again by edit_draft_json.)
            quote: crate::edit_drafts::kept_quote(&quote),
            media: media_json.to_string(),
            ..Default::default()
        };
        let (sent, its_quote, people) = (html.clone(), quote.clone(), mentions.clone());
        self.message_action_kept(
            &at,
            crate::user_actions::Kind::Edit,
            Some(crate::user_actions::Edit {
                way: crate::user_actions::Way::Rich,
                back,
                content: &sent,
                quote: its_quote.as_ref(),
                mentions: Some(&people),
                extras: &Default::default(),
            }),
            move |client, chat| {
                let (id, html, quote, mentions) =
                    (id.clone(), html.clone(), quote.clone(), mentions.clone());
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
            },
        );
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
        let media = crate::compose_pictures::read_for_edit(&media_json.to_string(), &id);
        if let Some(why) = edit_picture_lost(&editor_html.to_string(), &media) {
            let extras = extras_json.to_string();
            self.as_mut()
                .refuse_edit(&id, why, editor_html, quote_json, media_json, &extras);
            return;
        }
        let (mut html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        // (In the chat the edited message shows in: a pop-out's too; Codex.)
        let quote = self.quote_from_view(&self.chat_of(&message_id.to_string()), quote_json);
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
            // (A legacy @thread.skype channel or team when the teams list
            // names it, as a new post's.)
            cross_channels: x.get("crossChannels").and_then(|v| v.as_array()).map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str())
                    .filter(|c| self.is_channel_conversation(c))
                    .map(str::to_string)
                    .collect()
            }),
            team_id: x
                .get("teamId")
                .and_then(|v| v.as_str())
                .filter(|t| self.is_channel_conversation(t))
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
        let files = x.get("files").and_then(|v| v.as_str());
        let lines: Vec<String> = crate::link_gate::file_lines(files.unwrap_or_default())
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
            with_core(|b| b.set_busy(true));
        }
        let busy = !lines.is_empty();
        let at = id.clone();
        // (A listed legacy channel's id doesn't say it's a channel.)
        let in_channel = self.is_channel_conversation(&self.chat_of(&id));
        let qt = self.qt_thread();
        let back = crate::edit_drafts::EditBack {
            html: editor_html.to_string(),
            // (Its quote as rebuilt from the stored message, never the
            // box's masked view; shown masked again by edit_draft_json.)
            quote: crate::edit_drafts::kept_quote(&quote),
            media: media_json.to_string(),
            importance: extras.importance.clone().unwrap_or_default(),
            extras: extras_json.to_string(),
            ..Default::default()
        };
        // (A file uploaded or shared by a try isn't again by the next.)
        let uploaded =
            std::sync::Arc::new(tokio::sync::Mutex::new(Vec::<serde_json::Value>::new()));
        let (sent, its_quote, people, changes) = (
            html.clone(),
            quote.clone(),
            mentions.clone(),
            // (Files still to upload count as added: what they'll be isn't
            // known yet.)
            api::messages::EditExtras {
                added_files: lines.iter().map(|l| json!(l)).collect(),
                ..extras.clone()
            },
        );
        self.message_action_kept(
            &at,
            crate::user_actions::Kind::Edit,
            Some(crate::user_actions::Edit {
                way: crate::user_actions::Way::With,
                back,
                content: &sent,
                quote: its_quote.as_ref(),
                mentions: Some(&people),
                extras: &changes,
            }),
            move |client, chat| {
                let (lines, id, html, quote, mentions) = (
                    lines.clone(),
                    id.clone(),
                    html.clone(),
                    quote.clone(),
                    mentions.clone(),
                );
                let (mut extras, qt, uploaded) = (extras.clone(), qt.clone(), uploaded.clone());
                Box::pin(async move {
                    // New files as a send makes them: uploaded to your chat
                    // files (a channel's folder for a channel), and once all
                    // are up shared with the chat, as a cloud file is.
                    let mut done = uploaded.lock().await;
                    let added = async {
                        for l in lines.iter().skip(done.len()) {
                            done.push(if l.starts_with("cloud:") {
                                serde_json::Value::Null
                            } else {
                                let p = crate::link_gate::file_url_to_path(l);
                                api::files::upload_for_chat(&client, &chat, &p).await?
                            });
                        }
                        api::files::share_with_chat(&client, &chat, &mut done).await?;
                        for (l, entry) in lines.iter().zip(done.iter_mut()) {
                            if let Some(j) = l.strip_prefix("cloud:").filter(|_| entry.is_null()) {
                                let f: api::cloud_attach::CloudFile = serde_json::from_str(j)?;
                                *entry = api::cloud_attach::send_record_in(
                                    &client, &chat, &f, in_channel,
                                )
                                .await?;
                            }
                        }
                        anyhow::Ok(())
                    }
                    .await;
                    if let Err(e) = added {
                        if busy {
                            let _ = qt.queue(|_| {
                                with_core(|b| b.set_busy(false));
                            });
                        }
                        return Err(e);
                    }
                    extras.added_files.extend(done.iter().cloned());
                    drop(done);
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
                        let _ = qt.queue(|_| {
                            with_core(|b| b.set_busy(false));
                        });
                    }
                    r
                })
            },
        );
    }

    pub fn delete_message(mut self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        deleted_here()
            .lock()
            .unwrap()
            .insert(id.clone(), std::time::Instant::now());
        let chat_id = self.chat_of(&id);
        if chat_id.is_empty() {
            return;
        }
        // As message_action (through a hold, TASK-1179), but a failure
        // marks the message as Teams does ("Delete failed" by it) and it
        // shows again as it was (nobody signed in too: a plain failure).
        let waiting = self.waiting_action(crate::user_actions::Kind::Delete, &chat_id, &id);
        self.as_mut().publish_failed_actions();
        let qt = self.qt_thread();
        // (It says it waits on the message, as an edit does.)
        let (tell, at_chat, at_id) = (qt.clone(), chat_id.clone(), id.clone());
        let waits = move || {
            let (chat, id) = (at_chat.clone(), at_id.clone());
            let _ = tell.queue(move |this| this.mark_retrying(&chat, &id, true));
        };
        runtime().spawn(async move {
            let result = crate::user_actions::run_telling(waiting, waits, |client| {
                let (chat_id, id) = (chat_id.clone(), id.clone());
                async move { api::messages::delete_message(&client, &chat_id, &id).await }
            })
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().mark_retrying(&chat_id, &id, false);
                this.delete_settled(chat_id, id, result);
            });
        });
    }

    /// A delete's answer: shown gone, or, failed, Teams' "Delete failed"
    /// by it and the message as it was.
    fn delete_settled(
        mut self: Pin<&mut Self>,
        chat_id: String,
        id: String,
        result: anyhow::Result<()>,
    ) {
        match result {
            Ok(()) => self.as_mut().reload_where(&chat_id),
            // (Another account's sign-in ended the wait: its view goes.)
            Err(e) if api::client::user_action::stopped(&e) => {
                deleted_here().lock().unwrap().remove(&id);
            }
            Err(e) => {
                tracing::warn!(error = %short_error(&e), "delete failed");
                deleted_here().lock().unwrap().remove(&id);
                self.as_mut().delete_failed(QString::from(id.as_str()));
                self.as_mut().reload_where(&chat_id);
            }
        }
    }

    /// What the page shows of the posts some channels didn't get.
    pub(super) fn show_missed_channels(self: Pin<&mut Self>) {
        let json = chat_logic::missed_channels(&api::cross_post::all());
        if self.rust().missed_channels_json.to_string() != json {
            // identity_mask: ids only
            self.set_missed_channels_json(QString::from(json.as_str()));
        }
    }

    pub fn retry_missed_channels(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let Some(missed) = api::cross_post::all().remove(&id) else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let tried = match TeamsClient::new().await {
                Ok(client) => api::cross_post::retry(&client, &id).await,
                Err(e) => Err(e),
            };
            if let Err(e) = tried {
                tracing::warn!(error = %short_error(&e), "the missed channels weren't reached");
            } else if missed.edit {
                let _ = qt.queue(move |mut this| this.as_mut().reload_where(&missed.channel));
            }
        });
    }

    pub fn dismiss_missed_channels(self: Pin<&mut Self>, id: &QString) {
        api::cross_post::dismiss(&id.to_string());
    }

    /// Undo a delete made in this session (Teams' Undo on the tombstone).
    pub fn undo_delete_message(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        deleted_here().lock().unwrap().remove(&id);
        let at = id.clone();
        self.message_action(
            &at,
            crate::user_actions::Kind::Undelete,
            move |client, chat| {
                let id = id.clone();
                Box::pin(async move { api::messages::undelete_message(&client, &chat, &id).await })
            },
        );
    }

    pub fn shown_quote(&self, chat_id: &QString, quote_json: &QString) -> QString {
        let key = chat_id.to_string();
        let chat = draft_boxes::draft_chat(&key);
        // identity_mask: shown_quote_json masks it as the chat is now
        QString::from(identity_mask::shown_quote_json(chat, &quote_json.to_string()).as_str())
    }

    pub fn edit_draft_json(&self, message_id: &QString) -> QString {
        let id = message_id.to_string();
        // (A scheduled message's, by its row id alone, with where it goes:
        // TASK-1001.)
        let chat = if crate::edit_drafts::is_scheduled(&id) {
            crate::edit_drafts::scheduled_chat(&id).unwrap_or_default()
        } else {
            self.chat_of(&id)
        };
        // identity_mask: its quote as the chat's meeting allows (shown_json)
        crate::edit_drafts::shown_json(&chat, &id)
            .map(|j| QString::from(j.as_str()))
            .unwrap_or_default()
    }

    pub fn drop_edit_draft(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        if crate::edit_drafts::is_scheduled(&id) {
            crate::edit_drafts::drop_scheduled(&id);
            return;
        }
        crate::edit_drafts::drop_draft(&self.chat_of(&id), &id);
    }

    /// A message whose edit or delete waits out the chat service's hold
    /// shows Teams' pending circle with its Retrying words (the send
    /// pipeline's SERVICE_THROTTLED, TASK-1179); `on` false takes it off
    /// (only that state: a send's own stays).
    fn mark_retrying(self: Pin<&mut Self>, chat: &str, id: &str, on: bool) {
        let note = api::outbox::pending_tooltip(
            api::outbox::SendState::Retrying,
            Some("SERVICE_THROTTLED"),
        );
        self.update_shown_in(chat, id, |m| {
            if on {
                m.send_state = "retrying".into();
                m.send_note = note.clone();
            } else if m.send_state == "retrying" && m.send_note == note {
                m.send_state.clear();
                m.send_note.clear();
            }
        });
    }

    /// failed_actions_json as the kept actions have it now (TASK-1204).
    pub(super) fn publish_failed_actions(self: Pin<&mut Self>) {
        let json = crate::user_actions::failed_json();
        if self.rust().failed_actions_json.to_string() != json {
            self.set_failed_actions_json(QString::from(json.as_str()));
        }
    }

    /// Run a message change in the open chat, then reload it: a person's
    /// own action, through a hold as Teams' (user_actions, TASK-1179).
    /// `act` makes one try.
    pub(super) fn message_action<F>(
        self: Pin<&mut Self>,
        message_id: &str,
        kind: crate::user_actions::Kind,
        act: F,
    ) where
        F: Fn(
                TeamsClient,
                String,
            )
                -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<()>> + Send>>
            + Send
            + Sync
            + 'static,
    {
        self.message_action_kept(message_id, kind, None, act);
    }

    /// The person's own action `kind` in `chat` (on `message`, "" for the
    /// chat's own) as kept while it waits, by the account signed in now;
    /// None while none is (TASK-1179).
    pub(super) fn waiting_of(
        &self,
        kind: crate::user_actions::Kind,
        chat: &str,
        message: &str,
    ) -> Option<crate::user_actions::Waiting> {
        // (Its file, should no start have opened it yet.)
        crate::user_actions::open(state_file(USER_ACTIONS_STEM));
        let account = crate::user_actions::me()?;
        let name = chat_logic::call_chat_name(&self.rust().chats, chat).unwrap_or_default();
        let w = crate::user_actions::Waiting::new(kind, chat, &name, &account).on_message(message);
        // (A delete's and an undelete's message as it is now, for the next
        // start to tell by; an edit's comes with its request. TASK-1204.)
        use crate::user_actions::Kind::{Delete, Undelete};
        Some(match kind {
            Delete | Undelete => w.of_message(self.stored_message(chat, message).as_ref()),
            _ => w,
        })
    }

    /// [`waiting_of`](Self::waiting_of) pressed now, on the Qt thread: kept
    /// from this moment, in line after what was pressed before on its
    /// target (TASK-1179). Nobody signed in: its run fails as "Not signed
    /// in.", so the caller's own failure path runs.
    pub(super) fn waiting_action(
        &self,
        kind: crate::user_actions::Kind,
        chat: &str,
        message: &str,
    ) -> crate::user_actions::Pressed {
        crate::user_actions::press(self.waiting_of(kind, chat, message))
    }

    /// An edit of `message_id` (edit_message_rich's or edit_message_with's)
    /// not saved, for `why`: what its box held kept as the message's edit
    /// draft ([`Self::edit_refused`]).
    fn refuse_edit(
        self: Pin<&mut Self>,
        message_id: &str,
        why: String,
        editor_html: &QString,
        quote_json: &QString,
        media_json: &QString,
        extras: &str,
    ) {
        let chat = self.chat_of(message_id);
        let quote = self.quote_from_view(&chat, quote_json);
        let back = refused_edit_back(
            editor_html.to_string(),
            &quote,
            media_json.to_string(),
            extras,
        );
        self.edit_refused(chat, message_id.to_string(), back, why);
    }

    /// An edit that isn't sent at all (`why`, on the status line): kept
    /// for its message's edit box and the person told where to find it, as
    /// one the service refused is. After the box let go of it, never
    /// before: queued. (Done asked first, send_refusal, and keeps the box
    /// open with the same words; this is the edit ways' own check.)
    fn edit_refused(
        self: Pin<&mut Self>,
        chat: String,
        message_id: String,
        back: crate::edit_drafts::EditBack,
        why: String,
    ) {
        let _ = self.qt_thread().queue(move |this| {
            core_status(QString::from(why.as_str()));
            // (Kept only where its message is: an edit with no chat to go
            // to would not have gone either, and its draft would be found
            // by none.)
            let refused = Err(anyhow::anyhow!("a picture would be lost"));
            let tell =
                !chat.is_empty() && crate::edit_drafts::settle(&chat, &message_id, back, &refused);
            if tell {
                this.edit_not_saved(
                    QString::from(chat.as_str()),
                    QString::from(message_id.as_str()),
                );
            }
        });
    }

    /// [`message_action`](Self::message_action) for an edit: when it fails,
    /// what the edit box held comes back with `edit_not_saved` (TASK-1012).
    pub(super) fn message_action_kept<F>(
        mut self: Pin<&mut Self>,
        message_id: &str,
        kind: crate::user_actions::Kind,
        edit: Option<crate::user_actions::Edit<'_>>,
        act: F,
    ) where
        F: Fn(
                TeamsClient,
                String,
            )
                -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<()>> + Send>>
            + Send
            + Sync
            + 'static,
    {
        let chat_id = self.chat_of(message_id);
        if chat_id.is_empty() {
            return;
        }
        // (Kept from the press, an edit with what its box held and what
        // the next start tells a saved one by; nobody signed in: a plain
        // failure, its own failure path runs.)
        let waiting =
            crate::user_actions::press(self.waiting_of(kind, &chat_id, message_id).map(|w| {
                match &edit {
                    Some(e) => w.edit(
                        e,
                        self.stored_message(&chat_id, message_id).as_ref(),
                        &my_mri().unwrap_or_default(),
                    ),
                    None => w,
                }
            }));
        self.as_mut().publish_failed_actions();
        let qt = self.qt_thread();
        let message_id = message_id.to_string();
        // (An edit's sign-in session, taken as it starts.)
        let back = edit.map(|e| crate::edit_drafts::EditBack {
            session: teams_cli::auth::session(),
            ..e.back
        });
        // (A refusal's restart waits for it until its answer is shown, or
        // what was sent is back: SEND_HOLD_MAX into the wait at most,
        // TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        // (An edit or an undone delete says it waits on the message.)
        let marks = matches!(
            kind,
            crate::user_actions::Kind::Edit | crate::user_actions::Kind::Undelete
        );
        let (tell, at_chat, at_id) = (qt.clone(), chat_id.clone(), message_id.clone());
        let account = waiting.account();
        let waits = move || {
            if marks {
                let (chat, id) = (at_chat.clone(), at_id.clone());
                let _ = tell.queue(move |this| this.mark_retrying(&chat, &id, true));
            }
        };
        runtime().spawn(async move {
            let changed = chat_id.clone();
            let result = crate::user_actions::run_telling(waiting, waits, |client| {
                act(client, chat_id.clone())
            })
            .await;
            // (A later edit of the message took its place while it waited:
            // that one says what comes of both, TASK-1204.)
            if result
                .as_ref()
                .err()
                .is_some_and(crate::user_actions::replaced)
            {
                return;
            }
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run.)
                let _held = held;
                this.as_mut().mark_retrying(&changed, &message_id, false);
                // (An edit: saved, its draft goes; not saved, what its box
                // held is kept as its draft and the person told.)
                let edit = back.is_some();
                let tell = back.is_some_and(|mut b| {
                    // (A renewal during a wait moved the session.)
                    if let Some(account) = &account {
                        b.session = crate::user_actions::session_of(account, b.session);
                    }
                    crate::edit_drafts::settle(&changed, &message_id, b, &result)
                });
                match result {
                    Ok(()) => this.as_mut().reload_where(&changed),
                    // (An edit's failure is the notice's, or no one's after
                    // a sign-out: not the request's raw line. A wait
                    // another account ended: nothing to say here.)
                    Err(e) if edit || api::client::user_action::stopped(&e) => {
                        core_status(QString::default())
                    }
                    Err(e) => core_status(QString::from(short_error(&e).as_str())),
                }
                if tell {
                    this.as_mut().edit_not_saved(
                        QString::from(changed.as_str()),
                        QString::from(message_id.as_str()),
                    );
                }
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
        let recent = on.then(|| crate::user_actions::RECENT.press(&key));
        if on {
            let now: Vec<String> =
                serde_json::from_str(&core_get(|b| b.recent_reactions_json().to_string()))
                    .unwrap_or_default();
            let recent = api::emoticons::note_recent(&now, &key);
            let text = serde_json::to_string(&recent).unwrap_or_default();
            with_core(|b| b.set_recent_reactions_json(QString::from(text.as_str())));
        }
        let mut this = self;
        // Teams shows the change at once and puts it back if the write
        // fails (573742; TASK-0616).
        let me = my_mri().unwrap_or_default();
        let now = teams_cli::clock::now_ms();
        this.as_mut().update_shown(&message_id, |m| {
            m.reactions = api::messages::with_my_reaction(&m.reactions, &key, on, &me, now);
        });
        let qt = this.qt_thread();
        let changed = chat_id.clone();
        let (shown_id, undo_key, replaced) = (message_id.clone(), key.clone(), replaces.clone());
        // (Kept from the press, before it waits its turn: TASK-1179.)
        let waiting = crate::user_actions::press(
            this.waiting_of(crate::user_actions::Kind::Reaction, &chat_id, &message_id)
                .map(|w| w.reaction(&key, on).replacing(replaces.clone())),
        );
        runtime().spawn(async move {
            // One reaction write at a time, an earlier run's too.
            let one = &crate::user_actions::REACTIONS;
            // (Through a hold, as Teams' (TASK-1179); a tone it replaces
            // is taken off once, not again by a later try.)
            let replaced_off = std::sync::atomic::AtomicBool::new(false);
            let result = crate::user_actions::run_one_at_a_time(waiting, one, |client| {
                let (chat_id, message_id, key) = (&chat_id, &message_id, &key);
                let (replaces, replaced_off) = (&replaces, &replaced_off);
                async move {
                    if let Some(old) = replaces
                        && !replaced_off.load(std::sync::atomic::Ordering::SeqCst)
                    {
                        let wire = api::emoticons::server_key(old);
                        api::messages::set_reaction(&client, chat_id, message_id, wire, false)
                            .await?;
                        replaced_off.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                    // The service keys a few emoticons differently (Teams' 77708).
                    let wire = api::emoticons::server_key(key);
                    api::messages::set_reaction(&client, chat_id, message_id, wire, on).await?;
                    anyhow::Ok(client)
                }
            })
            .await;
            let (result, went) = match result {
                Ok(client) => (Ok(()), recent.zip(Some(client))),
                Err(e) => (Err(e), None),
            };
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&changed),
                // (Another account's sign-in ended the wait: its view goes.)
                Err(e) if api::client::user_action::stopped(&e) => {}
                Err(e) => {
                    tracing::warn!("reaction not changed: {}", short_error(&e));
                    // Take this change back where it shows (only this one:
                    // a snapshot could hold another unconfirmed change), then
                    // ask the service for what it has (a tone it removed;
                    // agy on #359).
                    // (In the chat it was made in, the open one or not; a
                    // tone it replaced comes back.)
                    this.as_mut().update_shown_in(&changed, &shown_id, |m| {
                        m.reactions = match (&replaced, on) {
                            (Some(old), true) => {
                                api::messages::with_my_reaction(&m.reactions, old, true, &me, now)
                            }
                            _ => api::messages::with_my_reaction(
                                &m.reactions,
                                &undo_key,
                                !on,
                                &me,
                                now,
                            ),
                        };
                    });
                    this.as_mut().reload_where(&changed);
                    // (Saying which: added or taken off, TASK-1013.)
                    let text = crate::failed_actions::reaction_not_sent(on, &e, &short_error);
                    core_status(QString::from(text.as_str()));
                }
            });
            // (Into Recent as the service has it now, TASK-0883, after the
            // answer is shown: it can wait out a hold too. The reaction
            // stands when that fails.)
            if let Some((recent, client)) = went
                && let Err(e) = recent.save(&client).await
            {
                tracing::warn!("recent reactions not saved: {}", short_error(&e));
            }
        });
    }

    pub fn load_reaction_users(self: Pin<&mut Self>, message_id: &QString, key: &QString) {
        let (message_id, key) = (message_id.to_string(), key.to_string());
        let chat_id = self.chat_of(&message_id);
        if chat_id.is_empty() || message_id.is_empty() || key.is_empty() {
            return;
        }
        let me = my_mri().unwrap_or_default();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // (The service's key, as the reaction was written.)
                let wire = api::emoticons::server_key(&key);
                api::messages::reaction_users(&client, &chat_id, &message_id, wire, &me).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let complete = match result {
                    Ok(mut users) => {
                        // (Named by the pill's key, as the list shows it.)
                        for u in &mut users.people {
                            u.key = key.clone();
                        }
                        let text =
                            serde_json::to_string(&users.people).unwrap_or_else(|_| "[]".into());
                        // As the chat's meeting allows (TASK-0642).
                        let text = identity_mask::scrub_chat_json(&chat_id, &text);
                        this.as_mut().reaction_users_loaded(
                            // identity_mask: scrubbed above
                            QString::from(message_id.as_str()),
                            QString::from(key.as_str()),
                            QString::from(text.as_str()),
                        );
                        users.complete
                    }
                    Err(e) => {
                        tracing::warn!("who reacted unavailable: {}", short_error(&e));
                        false
                    }
                };
                if !complete {
                    this.as_mut().reaction_users_incomplete(
                        QString::from(message_id.as_str()),
                        QString::from(key.as_str()),
                    );
                }
            });
        });
    }

    pub fn user_typing(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        // (The open chat's members, as load_chat_members fetched them.)
        let members = serde_json::from_str::<Vec<serde_json::Value>>(&self.rust().members_raw)
            .map_or(0, |m| m.len());
        if !super::typing_goes_to(&chat_id, members) {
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

    /// What a push says of the open chat's messages, applied in place
    /// (TASK-0849): `messages` new and changed messages carried whole (each
    /// with its version), `receipts` read receipts. Nothing is read, unless
    /// a message isn't one a page shows as it came (its page is read again)
    /// or the chat's read horizons weren't read yet (they are, alone).
    pub(super) fn apply_from_push(
        self: Pin<&mut Self>,
        chat_id: String,
        messages: Vec<serde_json::Value>,
        receipts: Vec<teams_cli::event_hub::Receipt>,
        arrived: std::time::Instant,
    ) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let PushBatch {
                views,
                versions,
                seen,
                new_messages,
            } = prepare_push(&chat_id, messages, &receipts).await;
            if let Some(rule) = seen
                && let Some(x) = open_extras().lock().unwrap().get_mut(&chat_id)
            {
                x.seen = rule;
            }
            let _ = qt.queue(move |mut this| {
                // (Not applied, the chat left meanwhile: its kept copy is
                // behind the push after all, TASK-0917; Codex on #824.)
                if this.rust().current_chat_id.to_string() != chat_id {
                    super::note_chats_pushed(std::slice::from_ref(&chat_id));
                    return;
                }
                let Some(views) = views else {
                    note_unapplied(&["a message a page doesn't show as it came".to_string()]);
                    this.as_mut().reload_messages_page();
                    return;
                };
                let views: Vec<_> = views.into_iter().zip(versions).collect();
                // (A pinned message changed: the banner and Pinned show its
                // text from the pins' own read, read again; Codex on #726.)
                let pin_changed = {
                    let pins = pinned_order().lock().unwrap();
                    pins.0 == chat_id && views.iter().any(|(v, _)| pins.1.contains(&v.id))
                };
                let Some((changed, newest)) = apply_pushed_to_open(&chat_id, &views, seen, arrived)
                else {
                    super::note_chats_pushed(std::slice::from_ref(&chat_id));
                    return;
                };
                if changed {
                    this.as_mut().publish_open_timeline();
                    keep_shown_on_disk(my_mri().unwrap_or_default(), &chat_id);
                }
                if pin_changed {
                    this.as_mut().reload_messages();
                }
                if new_messages && newest.is_some() {
                    this.as_mut().rust_mut().newest_message_id = newest;
                    this.as_mut().mark_current_read();
                }
                tracing::info!(
                    messages = views.len(),
                    receipts = receipts.len(),
                    ms = arrived.elapsed().as_millis() as u64,
                    "applied from the push"
                );
            });
        });
    }

    /// Pushed chat events: `ids` the conversations they changed, `unread`
    /// those of them that got a new message from someone else, and `whole`
    /// the new messages the push carried whole, by chat (the open chat's
    /// are applied from the push, `apply_from_push`: when that is all it said
    /// about the chat, it isn't fetched again). The push came at `arrived`.
    pub(super) fn on_chat_push(
        mut self: Pin<&mut Self>,
        ids: Vec<String>,
        unread: Vec<String>,
        // (What the push says of each chat's messages: the open chat's
        // applied in place, TASK-0849; the rows' new messages and message
        // changes, TASK-0882.)
        (events, rows, edits): (
            Vec<teams_cli::event_hub::ChatEvents>,
            Vec<teams_cli::event_hub::WholeMessages>,
            Vec<teams_cli::event_hub::MessageChange>,
        ),
        mut changes: Vec<(String, teams_cli::event_hub::ListChange)>,
        horizons: Vec<(String, String)>,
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
        // The chat list's rows brought up to date from the new messages the
        // push carried whole (each chat's newest; files too, TASK-0882), as
        // Teams does without reading the list (TASK-0492.01).
        let mut applied: HashSet<String> = HashSet::new();
        for w in rows.iter().filter(|w| w.complete) {
            if let Some(m) = w.messages.iter().max_by_key(|m| chat_logic::message_ms(m))
                && chat_logic::apply_pushed_message(
                    &mut self.as_mut().rust_mut().chats,
                    &w.conversation_id,
                    m,
                )
            {
                applied.insert(w.conversation_id.clone());
            }
        }
        // Edits, deletes and reactions: a row settles them from the push
        // (TASK-0882), else its chat reads the list as a thread change did.
        // A chat they're all the push says of leaves its unread state as it
        // was (an edit or a reaction doesn't make a chat unread).
        let (settled_rows, unsettled) =
            chat_logic::settle_message_changes(&mut self.as_mut().rust_mut().chats, &edits);
        let mut edits_only: HashSet<String> = HashSet::new();
        for e in &edits {
            let id = &e.conversation_id;
            if unsettled.contains(id) {
                match changes.iter_mut().find(|(i, _)| i == id) {
                    Some((_, c)) => *c = (*c).max(teams_cli::event_hub::ListChange::Thread),
                    None => changes.push((id.clone(), teams_cli::event_hub::ListChange::Thread)),
                }
            } else if !changes.iter().any(|(i, _)| i == id) {
                edits_only.insert(id.clone());
            }
        }
        // Whether the list needs a read, and how soon: only for what the
        // push couldn't settle itself (TASK-0849).
        let known: HashSet<String> = self
            .rust()
            .chats
            .iter()
            .filter_map(|c| c["id"].as_str().map(str::to_string))
            .collect();
        let echoes: HashSet<String> = changes
            .iter()
            .filter(|(id, c)| {
                *c == teams_cli::event_hub::ListChange::Conversation
                    && take_own_read_echo(
                        id,
                        horizons
                            .iter()
                            .find(|(h, _)| h == id)
                            .map(|(_, v)| v.as_str()),
                    )
            })
            .map(|(id, _)| id.clone())
            .collect();
        let list_read = push_list_read(&changes, &applied, &known, &echoes);
        {
            use teams_cli::event_hub::ListChange;
            let stats = push_stats();
            for (id, change) in &changes {
                let counter = match change {
                    ListChange::Horizon => &stats.horizon,
                    ListChange::Conversation if echoes.contains(id) => &stats.echo,
                    ListChange::Conversation => &stats.conversation,
                    ListChange::Thread => &stats.thread,
                    ListChange::Message => &stats.message,
                };
                counter.fetch_add(1, Ordering::Relaxed);
            }
            tracing::debug!(
                ?changes,
                ?list_read,
                echoes = echoes.len(),
                "chat push classes"
            );
            note_push_stats();
        }
        // A read receipt or your own read's echo leaves the unread state
        // as it is: no read-back for those (TASK-0849).
        let mut quiet = quiet_pushes(&changes, &echoes);
        quiet.extend(edits_only.iter().cloned());
        let settled = edits
            .iter()
            .filter(|e| !unsettled.contains(&e.conversation_id))
            .count();
        push_stats()
            .settled
            .fetch_add(settled as u64, Ordering::Relaxed);
        // The open chat: what the push says of its messages applied in
        // place, as Teams does (new, edited, deleted and reacted messages,
        // files, read receipts; it reads nothing for them); what it can't
        // apply reads the newest page again, the rest kept (TASK-0849).
        let mut open_applied = false;
        let mut open_page_again = false;
        let mut open_full = false;
        if let Some(e) = events.into_iter().find(|e| e.conversation_id == current) {
            let plan = open_push(&e);
            if plan.full {
                // (A pin, a thread update, history removed: what the full
                // read's other parts bring; Codex on #726. Its roster is
                // read again with it, for its Seen; TASK-0916.)
                teams_cli::api::forget_members(&current);
                open_full = true;
            } else if plan.applied {
                open_applied = true;
                if !e.messages.is_empty() || !e.receipts.is_empty() {
                    self.as_mut()
                        .apply_from_push(current.clone(), e.messages, e.receipts, arrived);
                }
            } else {
                note_unapplied(&e.unapplied);
                open_page_again = true;
            }
            // Someone added or removed (AddMember and DeleteMember come
            // as events the page shows, so their page is read again): the
            // roster as kept is forgotten, for any read from now on, and
            // read again for the Seen rule, which follows it once it
            // answers; the page doesn't wait for it (TASK-0916; the push
            // path never saw these before, Codex on #980).
            if plan.roster {
                teams_cli::api::forget_members(&current);
                let qt = self.qt_thread();
                let chat = current.clone();
                runtime().spawn(seen_from_new_roster(qt, chat));
            }
        }
        let mut list_changed = !applied.is_empty() || settled_rows;
        // New notifications: refresh Activity (and its badge).
        if ids.iter().any(|i| api::activity::is_feed_conversation(i)) {
            api::activity::feed_read::changed();
            self.as_mut().load_activity_soon();
        }
        // (A stream a push names exists now: read it again, TASK-0893.)
        for id in ids.iter().filter(|i| i.starts_with("48:")) {
            api::quick_views::stream_changed(id);
        }
        // (Drafts roamed from another device: the drafts list, kept as
        // missing, is read again; a save, follow or reminder anywhere: any
        // chat's rcmetadata may exist now; TASK-0916.)
        if ids.iter().any(|i| i == "48:drafts") {
            api::missing::changed(api::missing::What::Drafts);
        }
        // (The chats it names have kept copies behind theirs, but for the
        // open chat when it applied in place; Saved, followed threads or
        // reminders: kept saved marks may be behind. TASK-0917.)
        {
            let named: Vec<String> = ids
                .iter()
                .filter(|i| !i.starts_with("48:"))
                .filter(|i| !(open_applied && **i == current))
                .cloned()
                .collect();
            if !named.is_empty() {
                super::note_chats_pushed(&named);
            }
            if ids
                .iter()
                .any(|i| i == "48:saved" || i == "48:threads" || i == "48:reminders")
            {
                super::note_rc_pushed();
            }
        }
        // (A chat a push names may have changed its members: its read
        // horizons, refused before, are asked for again.)
        for id in ids.iter().filter(|i| !i.starts_with("48:")) {
            api::missing::changed(api::missing::What::ReadHorizons(id));
        }
        if ids
            .iter()
            .any(|i| i == "48:saved" || i == "48:threads" || i == "48:reminders")
        {
            api::missing::rcmetadata_may_exist();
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
            // Not a quiet one's, which leaves that state as it was.
            self.as_mut().rust_mut().unread.pushed(&id, &quiet);
            // A thread's push names "<channel>;messageid=<post>": the open
            // channel shows its replies (and, in the Threads layout, their
            // counts and replies also sent to the channel).
            if id == current && open_full {
                reload = true;
            } else if id == current && (open_applied || open_page_again) {
                // (Applied in place, or its page read again below.)
            } else if id == current || id.split(';').next() == Some(current.as_str()) {
                reload = true;
            } else if unread.contains(&id) {
                list_changed |= self.as_mut().rust_mut().unread.insert(id);
            } else if id.starts_with("19:")
                && !id.contains(';')
                && !api::is_channel_thread(&id)
                && !quiet.contains(&id)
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
        } else if open_page_again {
            self.as_mut().reload_messages_page();
        }
        if list_changed {
            self.as_mut().publish_chats();
        }
        match list_read {
            ListRead::None => {
                // A read of the list already under way began before these
                // messages (or the edit a row settled: Codex on #733), and
                // its rows replace these: it reads once more when done.
                if (!applied.is_empty() || settled_rows)
                    && CHAT_RELOAD_RUNNING.load(Ordering::SeqCst)
                {
                    self.as_mut().reload_chats();
                }
                // (What a read of the list would also have checked: the
                // unread state of chats whose properties changed.)
                self.as_mut().check_unread();
            }
            ListRead::Soon => self.as_mut().reload_chats_soon(true),
            ListRead::Later => self.as_mut().reload_chats_soon(false),
        }
    }

    /// Read the chat list for pushes, as their burst settles (ListReadPlan,
    /// TASK-0849): `soon` for what a row shows at once, else a row's facts.
    /// One read waits at a time; one asked for while a read runs follows
    /// it (reload_chats' AGAIN).
    pub(super) fn reload_chats_soon(self: Pin<&mut Self>, soon: bool) {
        static PENDING: AtomicBool = AtomicBool::new(false);
        list_read_plan()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .ask(epoch_ms(), soon);
        if PENDING.swap(true, Ordering::SeqCst) {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            loop {
                let at = list_read_plan()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .start_at();
                let Some(at) = at else { break };
                let now = epoch_ms();
                if now >= at {
                    break;
                }
                // (Re-read: a later push moves it.)
                tokio::time::sleep(std::time::Duration::from_millis((at - now).min(500))).await;
            }
            let _ = qt.queue(|mut this| {
                PENDING.store(false, Ordering::SeqCst);
                list_read_plan()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .settled();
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
        // (One check at a time: one that comes while another waits or runs
        // leaves its chats for the next, which follows it; issue #671. The
        // handoff is one atomic state, as the check ends on the runtime's
        // thread: Codex on #694.)
        static CHECK: OneAtATime = OneAtATime::new();
        if !CHECK.start() {
            return;
        }
        let qt = self.qt_thread();
        let ids: Vec<String> = unread_to_check()
            .lock()
            .map(|mut s| s.drain().collect())
            .unwrap_or_default();
        if ids.is_empty() {
            if CHECK.finish() {
                let _ = qt.queue(|this| this.check_unread());
            }
            return;
        }
        // (A chat read back after a message loss can be older than the
        // latest hundred: read on until it comes.)
        let beyond = take_beyond_latest(&ids);
        // Where each chat stood as the request went out.
        let marks = self.rust().unread.marks(ids);
        push_stats().unread_checks.fetch_add(1, Ordering::Relaxed);
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // (Not while the service has asked OST to wait: after it.)
                client.wait_for_chat_gate().await;
                let states = if beyond.is_empty() {
                    api::messages::chat_unread_states(&client).await
                } else {
                    api::messages::chat_unread_states_covering(&client, &beyond).await
                };
                states.map(|s| (client.session(), s))
            }
            .await;
            let again = |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>| {
                if CHECK.finish() {
                    let _ = qt.queue(|this| this.check_unread());
                }
            };
            let (session, states): (u64, HashMap<String, bool>) = match result {
                Ok((session, s)) => (session, s.into_iter().collect()),
                Err(e) => {
                    tracing::warn!("unread state failed: {}", short_error(&e));
                    again(&qt);
                    return;
                }
            };
            again(&qt);
            let _ = qt.queue(move |mut this| {
                // (Not for a sign-in that has ended meanwhile.)
                if teams_cli::auth::session() != session {
                    return;
                }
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
        self.read_chat_list(false);
    }

    /// Pushes may have been lost: the chat list is read once more, so what
    /// is kept of the chats counts again where nothing changed (TASK-1376).
    pub(super) fn reload_chats_after_loss(self: Pin<&mut Self>) {
        let Some(wait) = super::loss_read::take_turn() else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            if !super::loss_read::due(wait).await
                || qt.queue(|this| this.read_chat_list(true)).is_err()
            {
                super::loss_read::over();
            }
        });
    }

    /// `after_loss`: [`Self::reload_chats_after_loss`]'s.
    fn read_chat_list(self: Pin<&mut Self>, after_loss: bool) {
        static AGAIN: AtomicBool = AtomicBool::new(false);
        if CHAT_RELOAD_RUNNING.swap(true, Ordering::SeqCst) {
            // (One begun since the report: it serves that too.)
            if after_loss {
                super::loss_read::over();
            } else {
                AGAIN.store(true, Ordering::SeqCst);
            }
            return;
        }
        list_read_plan()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .read_started(epoch_ms());
        push_stats().list_reads.fetch_add(1, Ordering::Relaxed);
        note_push_stats();
        let qt = self.qt_thread();
        // (What Teams' answers to your acts write after this read starts
        // isn't in its rows: shown on them as it lands, TASK-0894.)
        let since = teams_cli::clock::now_ms();
        runtime().spawn(async move {
            // (Not while the service has asked OST to wait: after it, the
            // reloads asked for meanwhile folded into this one; issue #671.)
            if let Ok(client) = TeamsClient::new().await {
                client.wait_for_chat_gate().await;
            }
            let started = std::time::Instant::now();
            let result = super::load_overview_as(after_loss).await;
            let read_ms = started.elapsed().as_millis() as u64;
            let _ = qt.queue(move |mut this| {
                CHAT_RELOAD_RUNNING.store(false, Ordering::SeqCst);
                if after_loss {
                    super::loss_read::over();
                }
                match result {
                    Ok(super::Overview { chats, losses, .. }) => {
                        let shown = std::time::Instant::now();
                        clear_status_after_success();
                        // (Untitled chats a throttle left unnamed: named by
                        // a read after the hold, TASK-0868, TASK-1031.)
                        this.as_mut().reload_chats_after_hold();
                        this.as_mut().rust_mut().chats = chats;
                        if let Some(losses) = losses {
                            super::note_list_read(losses);
                        }
                        for w in api::meeting_wake::woken_since(teams_cli::auth::session(), since) {
                            apply_woken(&mut this.as_mut().rust_mut().chats, &w);
                        }
                        if this.rust().chats_failed {
                            this.as_mut().set_chats_failed(false);
                        }
                        this.as_mut().publish_chats();
                        tracing::info!(
                            read_ms,
                            publish_ms = shown.elapsed().as_millis() as u64,
                            "chat list reloaded"
                        );
                    }
                    Err(e) => {
                        tracing::warn!("chat list reload failed: {}", short_error(&e));
                        if this.rust().chats.is_empty() {
                            this.as_mut().set_chats_failed(true);
                        }
                    }
                }
                if AGAIN.swap(false, Ordering::SeqCst) {
                    this.as_mut().reload_chats();
                }
            });
        });
    }

    /// Group chats a chat-service hold left unnamed (TASK-1031): the list
    /// is read once more [`NAMES_AFTER_HOLD`] after the hold ends, once per
    /// hold, under the same sign-in, so it doesn't go with the open chat's
    /// own retry (a second or two after the end: messages_retry_wait). A
    /// timer that ends under another sign-in arms itself again for that one
    /// when its own list read left names. (0.6.4's, which the merge of
    /// 0.6.4 into main dropped for a read after every list read that left
    /// names.)
    pub(super) fn reload_chats_after_hold(self: Pin<&mut Self>) {
        static ARMED: AtomicBool = AtomicBool::new(false);
        let Some(wait) = arm_names_read(&ARMED, api::chat_names_hold()) else {
            return;
        };
        let session = teams_cli::auth::session();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(wait).await;
            let _ = qt.queue(move |mut this| {
                if names_read_goes(&ARMED, session, teams_cli::auth::session()) {
                    tracing::info!("chat list read again for the names a hold left");
                    this.reload_chats();
                } else {
                    // (Another sign-in since: armed again for it if its own
                    // list read left names, else nothing.)
                    this.as_mut().reload_chats_after_hold();
                }
            });
        });
    }

    pub fn retry_chats(self: Pin<&mut Self>) {
        // (What's pinned too: not from the minute's kept answer, TASK-1371.)
        api::user_props::read_again();
        self.reload_chats();
    }

    pub fn select_chat(mut self: Pin<&mut Self>, chat_id: &QString, chat_name: &QString) {
        use crate::open_timing::{Watch, mark};
        // (Selected again while it opens: the load on its way serves both,
        // and what it set up for the open (its read position, its kept
        // page) stays. TASK-0849's ten opens read three chats twice from a
        // second select during the load; TASK-0916, Codex on #800.)
        let opening = self.rust().messages_loads.opening();
        if !chat_id.is_empty()
            && self.rust().current_chat_id == *chat_id
            && !select_loads(&chat_id.to_string(), opening)
        {
            tracing::debug!("chat selected again while it opens: its load serves");
            return;
        }
        crate::open_timing::open_started();
        // (Listed from now on in this sign-in even if nothing's been said in
        // it, as Teams lists a chat it fetched: TASK-0890.)
        api::note_chat_opened(&chat_id.to_string());
        if chat_logic::list_opened_chat(&mut self.as_mut().rust_mut().chats, &chat_id.to_string()) {
            self.as_mut().publish_chats();
        }
        // Its messages start loading first: the views' own work for the
        // switch (hundreds of ms) then overlaps the requests (TASK-0457).
        // (Unless the load of its last opening is still on its way: it
        // serves this one, so what it set up stays; TASK-1029.)
        let served = self
            .rust()
            .messages_loads
            .serves(&chat_id.to_string(), teams_cli::auth::session());
        if !served {
            read_at_open().lock().unwrap().remove(&chat_id.to_string());
        }
        // Opening a chat marks it read again, even after Mark as unread
        // (mark_current_read, unless its row says that it is).
        self.as_mut()
            .rust_mut()
            .marked_read
            .reopened(&chat_id.to_string());
        self.as_mut().open_messages_load(chat_id.to_string());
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
        self.as_mut().rust_mut().next_keeps_draft = false;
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
        if !served {
            kept_pages().lock().unwrap().remove(&chat_id.to_string());
        }
        let watch = Watch::start();
        // (A chat opened without its name takes the chat list's: the
        // conversation's header and compose box go by it, TASK-0785.)
        let name = if chat_name.is_empty() {
            let teams: serde_json::Value =
                serde_json::from_str(&self.teams_json().to_string()).unwrap_or_default();
            listed_chat_name(&self.rust().chats, &teams, &chat_id.to_string())
                .map(|n| QString::from(n.as_str()))
                .unwrap_or_default()
        } else {
            chat_name.clone()
        };
        self.as_mut().set_current_chat_name(name);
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
            let owner = my_mri().unwrap_or_default();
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
        // (Another chat: the last one's failed load and its retry go.)
        self.as_mut().clear_messages_error();
        let watch = Watch::start();
        self.as_mut()
            .show_messages(shown.as_deref().unwrap_or("[]"));
        match &shown {
            Some(json) => mark("gui: cached messages shown", watch.ms(), json.len() as i64),
            None => mark("select: messages cleared", watch.ms(), 0),
        }
        let watch = Watch::start();
        self.as_mut().set_chat_read_to(QString::default());
        self.as_mut().load_chat_members();
        self.as_mut().load_chat_meeting();
        let id = chat_id.to_string();
        // (The same chat chosen again keeps its scheduled messages until
        // they're read again; another chat's never show, TASK-1178.)
        if self.rust().scheduled_chat != id {
            self.as_mut().rust_mut().scheduled_chat = id.clone();
            self.as_mut().rust_mut().scheduled_stale = false;
            self.as_mut().set_scheduled_json(QString::from("[]"));
            // (Its own on their way are known: TASK-1002.)
            self.as_mut().redecorate_scheduled();
        }
        self.as_mut().rust_mut().scheduled_after_load = true;
        if self.is_channel_conversation(&id) {
            self.as_mut().check_channel_layout(id);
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
        let chat = self.rust().current_chat_id.to_string();
        // (The chat's last list stays until the service answers, a failed
        // read keeps it, marked: a message still waiting never looks gone,
        // TASK-1178. Another chat's never shows.)
        if self.rust().scheduled_chat != chat {
            self.as_mut().rust_mut().scheduled_chat = chat.clone();
            self.as_mut().rust_mut().scheduled_stale = false;
            self.as_mut().set_scheduled_json(QString::from("[]"));
        }
        // (The chat's messages are there: what its open left for then goes
        // once they're on screen, a turn later; TASK-1099.)
        let left = super::open_kept::loaded(&chat);
        let (qt, opened) = (self.qt_thread(), chat.clone());
        let _ = self.qt_thread().queue(move |this| {
            // (Asked for while the chat loads, for a scheduled message: its
            // open goes on, and ends with that load.)
            let running = this.rust().messages_loads.opening();
            super::open_kept::over(&opened, running);
            if !left {
                return;
            }
            runtime().spawn(async move {
                let after = super::open_kept::after_load(&opened).await;
                let _ = qt.queue(move |mut this| {
                    if this.rust().current_chat_id.to_string() != opened {
                        return;
                    }
                    if after.changed {
                        this.as_mut().publish_open_timeline();
                    }
                    if after.replies {
                        let me = my_mri().unwrap_or_default();
                        let set = api::smart_replies::kept(&me, &opened).flatten();
                        let json = serde_json::to_string(&set).unwrap_or_else(|_| "null".into());
                        let json = identity_mask::scrub_chat_json(&opened, &json);
                        let (chat, set) =
                            (QString::from(opened.as_str()), QString::from(json.as_str()));
                        // identity_mask: masked above
                        this.as_mut().smart_replies_ready(chat, set);
                    }
                });
            });
        });
        self.load_scheduled_for((!chat.is_empty() && !chat.starts_with("48:")).then_some(chat));
    }

    /// Only the windows' scheduled messages (a window opened): the open
    /// chat's list stays as it is.
    pub(super) fn load_window_scheduled(self: Pin<&mut Self>) {
        self.load_scheduled_for(None);
    }

    fn load_scheduled_for(mut self: Pin<&mut Self>, chat: Option<String>) {
        if chat.is_none() && self.rust().thread_windows.is_empty() {
            return;
        }
        // From now on this load supersedes the ones still on their way (their
        // pages and their pictures' downloads), so a refresh that fails
        // leaves nothing older to publish (Codex on #504).
        let revision = self
            .as_mut()
            .rust_mut()
            .scheduled_loads
            .publish(chat.is_some());
        // (The kept cancels read before any row shows: theirs say
        // "Cancelling…" from the first list on, also if this read fails;
        // and this read's start, after which a deleted message's row may
        // go once the list doesn't have it; TASK-1178.)
        crate::scheduled_cancels::open(state_file(USER_ACTIONS_STEM));
        let started = crate::scheduled_cancels::tick();
        let started_ms = teams_cli::clock::now_ms();
        // (Those on their way show now: under a hold the read waits too.)
        self.as_mut().redecorate_scheduled();
        let me = my_mri().unwrap_or_default();
        let name = core_user_name();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            // (The list as kept in this run while nothing changed it: it
            // counts as read when it was, `read`; TASK-1099.)
            let asked = api::drafts_kept::When {
                mark: started,
                ms: started_ms,
            };
            let (page, read) =
                api::drafts_kept::for_open(asked, chat_logic::scheduled_page()).await;
            let (client, page) = match page {
                Ok(pair) => pair,
                Err(e) => {
                    tracing::debug!("scheduled messages unavailable: {}", short_error(&e));
                    // (Not answered: what's shown stays, said to be maybe
                    // out of date, TASK-1178.)
                    let _ = qt.queue(move |mut this| {
                        let (windows, chat_current) = this.rust().scheduled_loads.current(revision);
                        if chat_current && chat.is_some() {
                            this.as_mut().rust_mut().scheduled_stale = true;
                        }
                        if windows {
                            this.as_mut().rust_mut().window_scheduled_stale = true;
                        }
                        this.as_mut().redecorate_scheduled();
                    });
                    return;
                }
            };
            let mut list = api::scheduled::scheduled_from(&page, &me, &name);
            // Whose list it is: the request's own account. (Not the window's,
            // `my_mri`: a chat of the kept list can be open before that is
            // known.)
            let reader = client.self_mri().unwrap_or_default();
            let _ = qt.queue(move |mut this| {
                if !drafts_list_still_ours(&reader, false) {
                    return;
                }
                // (Sealed: a chat opened before the window was told its
                // account. Its rows show, as no list is read when the seal
                // goes; what is kept here may still be the account before's,
                // and waits for the next list.)
                if !drafts_sealed() {
                    this.as_mut().apply_roamed(&page);
                    if super::open_kept::first_look(read) {
                        this.as_mut().return_gone_scheduled_edits(&page);
                    }
                    crate::scheduled_cancels::forget_cancelled(&page, read.mark, read.ms);
                    // (An answered list: cancels kept from an earlier run go
                    // now, once per sign-in session, TASK-1178.)
                    this.as_mut().resume_cancels(&page);
                }
                on_its_way::listed(read.mark);
                let (windows, chat_current) = this.rust().scheduled_loads.current(revision);
                let chat = chat
                    .filter(|id| chat_current && *id == this.rust().current_chat_id.to_string());
                let channels = if windows {
                    chat_logic::window_channels(&this.rust().thread_windows, |c| {
                        this.window_lists_scheduled(c)
                    })
                } else {
                    Vec::new()
                };
                list.retain(|s| chat_logic::displayed(&s.conversation, chat.as_deref(), &channels));
                if windows {
                    this.as_mut().rust_mut().window_scheduled_stale = false;
                    this.as_mut().show_window_scheduled(&list);
                }
                if let Some(id) = &chat {
                    this.as_mut().rust_mut().scheduled_stale = false;
                    this.as_mut().show_chat_scheduled(id, &list);
                }
                if list.is_empty() {
                    return;
                }
                let qt = this.qt_thread();
                runtime().spawn(async move {
                    chat_logic::localize_scheduled(&client, &mut list).await;
                    let _ = qt.queue(move |mut this| {
                        if !drafts_list_still_ours(&reader, false) {
                            return;
                        }
                        let (windows, chat_current) = this.rust().scheduled_loads.current(revision);
                        if windows {
                            this.as_mut().show_window_scheduled(&list);
                        }
                        if let Some(id) = chat
                            && chat_current
                            && this.rust().current_chat_id.to_string() == id
                        {
                            this.as_mut().show_chat_scheduled(&id, &list);
                        }
                    });
                });
            });
        });
    }

    /// The kept edits of scheduled messages that have gone by `page` (sent
    /// at their time as they were, or deleted elsewhere:
    /// edit_drafts::scheduled_gone), back in their chat's box as its
    /// draft, and said (TASK-1001): never lost without a word, never sent
    /// by themselves.
    pub(super) fn return_gone_scheduled_edits(mut self: Pin<&mut Self>, page: &serde_json::Value) {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
        for (chat, back) in crate::edit_drafts::take_gone_scheduled(page, now_ms) {
            let draft = crate::edit_drafts::as_box_draft(&back);
            let returned = self.as_mut().give_back(RichBack {
                chat,
                open: false,
                own_window: false,
                session: back.session,
                clip: serde_json::Value::Null,
                clip_files: Vec::new(),
                draft,
                loop_as_link: false,
            });
            if returned {
                core_status(QString::from(tr(
                    "Your scheduled message was sent or deleted before your edit was saved. Your edit is in the chat's message box.",
                )));
            }
        }
    }

    fn show_chat_scheduled(
        mut self: Pin<&mut Self>,
        chat: &str,
        list: &[api::scheduled::Scheduled],
    ) {
        self.as_mut().rust_mut().scheduled_chat = chat.to_string();
        let stale = self.rust().scheduled_stale;
        let json = chat_logic::scheduled_json(list, Some(chat), &[], stale);
        if self.rust().scheduled_json.to_string() != json {
            self.as_mut()
                .set_scheduled_json(QString::from(json.as_str()));
        }
    }

    /// Whether a window lists `conversation`'s scheduled messages.
    fn window_lists_scheduled(&self, conversation: &str) -> bool {
        window_lists(conversation, |c| self.is_channel_conversation(c))
    }

    /// window_scheduled_json from your scheduled messages: those in the
    /// channels that thread windows and channel pop-outs show, and in the
    /// chats that have windows of their own.
    pub(super) fn show_window_scheduled(
        mut self: Pin<&mut Self>,
        list: &[api::scheduled::Scheduled],
    ) {
        let channels = chat_logic::window_channels(&self.rust().thread_windows, |c| {
            self.window_lists_scheduled(c)
        });
        let json =
            chat_logic::scheduled_json(list, None, &channels, self.rust().window_scheduled_stale);
        if self.rust().window_scheduled_json.to_string() != json {
            self.as_mut()
                .set_window_scheduled_json(QString::from(json.as_str()));
        }
    }

    pub fn set_next_schedule(mut self: Pin<&mut Self>, ms: &QString) {
        self.as_mut().rust_mut().next_schedule_ms =
            ms.to_string().parse::<i64>().ok().filter(|m| *m > 0);
    }

    pub fn set_next_keeps_draft(mut self: Pin<&mut Self>, keeps: bool) {
        self.as_mut().rust_mut().next_keeps_draft = keeps;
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
        let Some(dir) = pasted_dir() else {
            return QString::default();
        };
        let name = format!("{}.{ext}", uuid::Uuid::new_v4());
        let dest = dir.join(&name);
        // (Owner-only: a copy never takes the picked file's rights.)
        let copied = std::fs::File::open(&src).and_then(|mut from| {
            let mut to = teams_cli::private_fs::create_private_file(&dir, &name)?;
            std::io::copy(&mut from, &mut to)
        });
        if let Err(e) = copied {
            tracing::warn!("attach media: {e}");
            let _ = teams_cli::private_fs::remove_file_inside(&dir, &dest);
            return QString::default();
        }
        QString::from(
            json!({ "path": dest.display().to_string() })
                .to_string()
                .as_str(),
        )
    }

    pub fn new_picture_path(&self) -> QString {
        let Some(dir) = pasted_dir() else {
            return QString::default();
        };
        match crate::account_files::new_picture_in(&dir) {
            Ok(path) => QString::from(path.display().to_string().as_str()),
            Err(e) => {
                tracing::warn!("picture file: {e}");
                QString::default()
            }
        }
    }

    pub fn paste_compose_picture(&self) -> QString {
        let Some(dir) = pasted_dir() else {
            return QString::default();
        };
        let name = format!("{}.png", uuid::Uuid::new_v4());
        let path = dir.join(&name);
        // Made owner-only first: Qt writes the picture over it, keeping
        // its rights (TASK-0996).
        if let Err(e) = teams_cli::private_fs::create_private_file(&dir, &name) {
            tracing::warn!("paste picture: {e}");
            return QString::default();
        }
        let Ok(c) = std::ffi::CString::new(path.display().to_string()) else {
            return QString::default();
        };
        let (mut w, mut h) = (0i32, 0i32);
        // SAFETY: a NUL-terminated path and two live ints, written by Qt.
        let r = unsafe { ost_save_clipboard_picture(c.as_ptr(), &mut w, &mut h) };
        let out = match r {
            1 => json!({ "path": format!("file://{}", path.display()), "width": w, "height": h }),
            -1 => {
                let _ = teams_cli::private_fs::remove_file_inside(&dir, &path);
                json!({ "failed": true })
            }
            _ => {
                let _ = teams_cli::private_fs::remove_file_inside(&dir, &path);
                return QString::default();
            }
        };
        QString::from(out.to_string().as_str())
    }

    pub fn paste_clipboard_image(&self, dir: &QString) -> QString {
        let dir = std::path::PathBuf::from(dir.to_string());
        // (Owner-only first, as paste_compose_picture: TASK-0996.)
        let path = match crate::account_files::new_pasted_image_in(&dir) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("paste picture: {e}");
                return QString::default();
            }
        };
        let Ok(c) = std::ffi::CString::new(path.display().to_string()) else {
            return QString::default();
        };
        // SAFETY: a NUL-terminated path, written by Qt before returning.
        if unsafe { ost_save_clipboard_image(c.as_ptr()) } {
            crate::report_files::made(&path);
            QString::from(path.display().to_string().as_str())
        } else {
            let _ = teams_cli::private_fs::remove_file_inside(&dir, &path);
            QString::default()
        }
    }

    pub fn find_file_action(self: Pin<&mut Self>, op: &QString, url: &QString) {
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
        core_status(QString::from(if op == "download" {
            teams_cli::i18n::tr_id("Downloading...", "files:k9b1qlyvw")
        } else {
            String::new()
        }));
        // (A download holds a refusal's restart from the click on, its
        // link's look-up too; the download itself in
        // account_restart::download, below.)
        let held = dir
            .is_some()
            .then(|| crate::account_restart::hold(crate::account_restart::HoldKind::Download));
        runtime().spawn(async move {
            let _held = held;
            let result = async {
                let client = TeamsClient::new().await?;
                let item = api::drive::item_by_url(&client, &url).await?;
                match dir {
                    Some(dir) => {
                        let path = crate::account_restart::download(api::drive::download(&client, &item, &dir)).await?;
                        tracing::info!(kind = %path.extension().and_then(|e| e.to_str()).unwrap_or(""), "file downloaded");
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
            let _ = qt.queue(move |_| core_status(QString::from(msg.as_str())));
        });
    }

    pub fn cancel_scheduled(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let rows: Vec<serde_json::Value> = [
            self.rust().scheduled_json.to_string(),
            self.rust().window_scheduled_json.to_string(),
        ]
        .iter()
        .filter_map(|j| serde_json::from_str::<Vec<serde_json::Value>>(j).ok())
        .flatten()
        .collect();
        let Some(row) = rows
            .into_iter()
            .find(|s| s["id"].as_str() == Some(id.as_str()))
        else {
            return;
        };
        // (Delete on a message sent first: its note is done with. A cancel
        // that failed goes again; one on its way isn't sent twice.)
        if row["cancel"].as_str() == Some("sent") {
            self.dismiss_cancel_note(&QString::from(id.as_str()));
            return;
        }
        if crate::scheduled_cancels::cancelling(&id) {
            return;
        }
        let Some(account) = signed_in_account() else {
            return;
        };
        crate::scheduled_cancels::open(state_file(USER_ACTIONS_STEM));
        let mut kept = row.clone();
        if let Some(o) = kept.as_object_mut() {
            o.remove("cancel");
            o.remove("stale");
        }
        let pending = crate::scheduled_cancels::Pending {
            id: id.clone(),
            conversation: row["conversation"].as_str().unwrap_or_default().to_string(),
            send_at_ms: row["send_at_ms"].as_i64().unwrap_or_default(),
            account,
            row: kept,
            // (Deleted here: an unsaved edit of it, TASK-1001's, is held
            // with the cancel, out of the kept edits, so a list read while
            // the cancel waits doesn't give the deleted words back; back
            // under the message only if the cancel fails for good.)
            edit: crate::edit_drafts::take_scheduled(&format!(
                "{}{id}",
                crate::edit_drafts::SCHEDULED
            )),
        };
        crate::scheduled_cancels::add(pending.clone());
        self.as_mut().redecorate_scheduled();
        self.run_cancel(pending, true);
    }

    /// Send a kept cancel (TASK-1178): through a hold and after a 429, as
    /// Teams' does; its row says what it came to. One worker per cancel, in
    /// the kept actions' runner (user_actions::run_cancel). Each try goes
    /// with the sign-in as it is then (its tokens renewed if they lapsed in
    /// a long wait), and only if that sign-in's own account is the one the
    /// cancel was made in. The wait ends when another account, or none, is
    /// signed in (the cancel goes with the account's other kept state, or is
    /// sent once it's back: restart_stopped_cancel); a quit keeps it, sent
    /// at the next start if the message still waits.
    /// (`clicked`: Delete chosen now, not a cancel kept from an earlier run.)
    fn run_cancel(self: Pin<&mut Self>, p: crate::scheduled_cancels::Pending, clicked: bool) {
        if !crate::scheduled_cancels::start_running(&p.id) {
            return;
        }
        // A channel reply's leaves its tombstone in the thread (TASK-0442).
        let tomb = draft_tombstone(&p.row);
        let session = teams_cli::auth::session();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let account = p.account.as_str();
            let (id, send_at) = (p.id.as_str(), p.send_at_ms);
            let result = crate::user_actions::run_cancel(account, id, |client| async move {
                // (A live check's hold, test-harness builds only.)
                #[cfg(feature = "test-harness")]
                if clicked {
                    crate::harness_hold::before("cancel", &client.chat_service_url());
                }
                #[cfg(not(feature = "test-harness"))]
                let _ = clicked;
                let renew = move || cancel_client(account);
                let still = crate::user_actions::still_in(account);
                api::scheduled::cancel_waiting(&client, renew, id, send_at, still).await
            })
            .await;
            if result
                .as_ref()
                .err()
                .is_some_and(api::client::user_action::stopped)
            {
                let _ = qt.queue(move |this| this.restart_stopped_cancel(p));
                return;
            }
            let _ = qt.queue(move |mut this| {
                crate::scheduled_cancels::stop_running(&p.id);
                // (Its unsaved edit: back under the message if the cancel
                // failed for good, else forgotten; answer. Back under the
                // sign-in now if it's still the cancel's account (a
                // renewal moves the session), else under the cancel's own
                // session, which counts as gone.)
                let edit_session = crate::user_actions::session_of(&p.account, session);
                use crate::scheduled_cancels::{State, answer, cancelled_now};
                match result {
                    Ok(api::scheduled::Cancelled::Done) => {
                        answer(&p.id, Some(cancelled_now()), edit_session);
                        if let Some(tomb) = tomb {
                            deleted_drafts().lock().unwrap().push(tomb);
                            this.as_mut().refresh_lies();
                        }
                    }
                    Ok(api::scheduled::Cancelled::SentFirst) => {
                        answer(&p.id, Some(State::SentFirst), edit_session);
                        core_status(QString::from(tr(
                            "The message was sent before it could be canceled.",
                        )));
                    }
                    Err(e) => {
                        answer(&p.id, Some(State::Failed), edit_session);
                        core_status(QString::from(
                            crate::failed_actions::Refused::CancelScheduled
                                .line(&e, &short_error)
                                .as_str(),
                        ));
                    }
                }
                this.as_mut().redecorate_scheduled();
                this.as_mut().load_scheduled();
            });
        });
    }

    /// A kept cancel whose wait a new sign-in session stopped before it
    /// went (TASK-1178), by scheduled_cancels::when_stopped: sent again if
    /// the sign-in's own account is still the cancel's (a renewal), gone if
    /// it's another's, left for the new session's resume if not known yet;
    /// nothing if a sign-out or another account cleared it. Its worker has
    /// ended, so nothing goes twice.
    fn restart_stopped_cancel(mut self: Pin<&mut Self>, p: crate::scheduled_cancels::Pending) {
        use crate::scheduled_cancels::{Stopped, answer, cancelling, stop_running, when_stopped};
        stop_running(&p.id);
        let me = signed_in_account();
        let decision = when_stopped(cancelling(&p.id), me.as_deref(), &p.account);
        tracing::info!(draft = %p.id, ?decision, "kept cancel's wait stopped by a new sign-in");
        match decision {
            Stopped::Again => self.run_cancel(p, false),
            Stopped::Forget => {
                // (Forgotten with its unsaved edit, never sent with
                // another account's sign-in.)
                answer(&p.id, None, teams_cli::auth::session());
                self.as_mut().redecorate_scheduled();
                runtime().spawn(async { crate::user_actions::flush() });
            }
            Stopped::Later => self.as_mut().rust_mut().cancels_resumed = None,
            Stopped::Nothing => {}
        }
    }

    /// Cancels kept from an earlier run of this account (TASK-1178), once
    /// the drafts list was answered (`page`), judged by at_start: one the
    /// list proves gone after its time was sent before the cancel could go
    /// (its row says so), before it cancelled elsewhere; any other (waiting,
    /// or not known: no list, a full page) is cancelled now.
    fn resume_cancels(mut self: Pin<&mut Self>, page: &serde_json::Value) {
        let session = teams_cli::auth::session();
        if self.rust().cancels_resumed == Some(session) {
            return;
        }
        // (The sign-in's own account, its token's: never another's kept
        // cancels.)
        let Some(account) = signed_in_account() else {
            return;
        };
        self.as_mut().rust_mut().cancels_resumed = Some(session);
        crate::scheduled_cancels::open(state_file(USER_ACTIONS_STEM));
        let now = teams_cli::clock::now_ms();
        let mut said = false;
        for p in crate::scheduled_cancels::pending_of(&account) {
            use crate::scheduled_cancels::{AtStart, State, answer, at_start};
            // (Its worker still on its way: it answers, or restarts itself.)
            if crate::scheduled_cancels::running(&p.id) {
                continue;
            }
            let decision = at_start(&p, page, now);
            // (What the list said decides it; a live check reads this.)
            tracing::info!(draft = %p.id, ?decision, "kept cancel at start");
            match decision {
                AtStart::Send => self.as_mut().run_cancel(p, false),
                AtStart::SentFirst => {
                    answer(&p.id, Some(State::SentFirst), teams_cli::auth::session());
                    said = true;
                }
                // (Gone before its time: cancelled after all.)
                AtStart::Cancelled => {
                    answer(&p.id, None, teams_cli::auth::session());
                }
            }
        }
        // (What was settled here goes from the file, off the Qt thread.)
        runtime().spawn(async { crate::user_actions::flush() });
        if said {
            core_status(QString::from(tr(
                "A message you canceled was sent before the cancel could reach Teams.",
            )));
        }
    }

    pub fn dismiss_cancel_note(mut self: Pin<&mut Self>, id: &QString) {
        if crate::scheduled_cancels::dismiss(&id.to_string()) {
            self.as_mut().redecorate_scheduled();
        }
    }

    /// scheduledJson and windowScheduledJson again from what they show,
    /// with what the cancels came to now (TASK-1178).
    fn redecorate_scheduled(mut self: Pin<&mut Self>) {
        let chat = self.rust().scheduled_chat.clone();
        let json = chat_logic::redecorated(
            &self.rust().scheduled_json.to_string(),
            Some(chat.as_str()),
            &[],
            self.rust().scheduled_stale,
        );
        if self.rust().scheduled_json.to_string() != json {
            self.as_mut()
                .set_scheduled_json(QString::from(json.as_str()));
        }
        let channels = chat_logic::window_channels(&self.rust().thread_windows, |c| {
            self.window_lists_scheduled(c)
        });
        let json = chat_logic::redecorated(
            &self.rust().window_scheduled_json.to_string(),
            None,
            &channels,
            self.rust().window_scheduled_stale,
        );
        if self.rust().window_scheduled_json.to_string() != json {
            self.as_mut()
                .set_window_scheduled_json(QString::from(json.as_str()));
        }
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
        let media =
            crate::compose_pictures::read_for_edit(&media_json.to_string(), &id.to_string());
        // (A picture the box shows that wouldn't go: refused below, once
        // where the edit is kept is known.)
        let lost = edit_picture_lost(&editor_html.to_string(), &media);
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let chat_id = self.rust().current_chat_id.to_string();
        if html.trim().is_empty() && lost.is_none() {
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
        let quote = self.quote_from_view(&timeline, quote_json);
        // (Kept as rebuilt from the stored message, never the box's masked
        // view; shown masked again by edit_draft_json.)
        let kept_quote = crate::edit_drafts::kept_quote(&quote);
        // (Its time and delivery option as scheduled, kept with a refused
        // edit: TASK-1001.)
        let was_at_ms = found
            .as_ref()
            .and_then(|s| s["send_at_ms"].as_i64())
            .unwrap_or(0);
        let kept_importance = importance.clone();
        let mut o = new_outgoing(
            &self.rust().teams_json,
            &timeline,
            conversation,
            html,
            mentions,
            quote,
            importance,
        );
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
        // What the edit box held, back in it when the edit isn't saved
        // (refused, throttled, offline): 0.6.0 to 0.6.7 closed the box at
        // Done and said only "Failed to edit scheduled message", and the
        // edit was gone (TASK-1001). Kept by its row's id, with the
        // conversation it goes to.
        let row = format!("{}{id}", crate::edit_drafts::SCHEDULED);
        let back = crate::edit_drafts::scheduled_back(
            editor_html.to_string(),
            kept_quote,
            media_json.to_string(),
            &extras_json.to_string(),
            at_ms,
            was_at_ms,
            kept_importance,
        );
        let went_to = o.conversation_id.clone();
        if let Some(why) = lost {
            self.edit_refused(went_to, row, back, why);
            return;
        }
        let qt = self.qt_thread();
        // (Teams' throttling can keep it for minutes: its row says so and
        // offers no other edit until it's answered, TASK-1002.)
        let on_its_way = on_its_way::keep_edit(&id);
        self.redecorate_scheduled();
        // (A refusal's restart waits for it until its answer is shown, or
        // what was sent is back: SEND_HOLD_MAX into the wait at most,
        // TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        runtime().spawn(async move {
            let mut o = o;
            let saving = async {
                let client = TeamsClient::new().await?;
                // (A live check's hold, test-harness builds only.)
                #[cfg(feature = "test-harness")]
                crate::harness_hold::before("edit", &client.chat_service_url());
                // Only onto the draft still waiting, with what it holds
                // (its files, link previews, cards, a post's subject and
                // announcement) carried over: TASK-1165. Sent, cancelled
                // or not found: no PUT, and the edit comes back as a
                // refused one does. (Each try as this account, with the
                // sign-in as it is then: schedule_as.)
                let me = client.self_mri().unwrap_or_default();
                let account = me.as_str();
                let renew = move || cancel_client(account);
                api::scheduled::edit_draft(
                    &client, renew, &id, &mut o, at_ms, was_at_ms, keep_clips, keep_loop,
                )
                .await
            };
            let late = || {
                on_its_way.late();
                let _ = qt.queue(|this| this.redecorate_scheduled());
            };
            let result = on_its_way::told_when_late(saving, late).await;
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run.)
                let _held = held;
                // (Answered: its row offers Edit again.)
                drop(on_its_way);
                this.as_mut().redecorate_scheduled();
                // (Saved, its kept edit goes; not saved, it's kept and
                // the person told where to find it, as for any edit; after
                // a sign-out, neither.)
                let tell = crate::edit_drafts::settle(&went_to, &row, back, &result);
                match result {
                    Ok(()) => this.as_mut().load_scheduled(),
                    Err(e) => {
                        tracing::warn!("scheduled edit failed: {}", short_error(&e));
                        let gone = e
                            .downcast_ref::<api::scheduled::NotWaiting>()
                            .is_some_and(|n| n.gone);
                        if tell && gone {
                            // (Sent or deleted: the list read again gives
                            // it back in the chat's box, with its words.)
                            this.as_mut().load_scheduled();
                        } else if tell {
                            this.as_mut().edit_not_saved(
                                QString::from(went_to.as_str()),
                                QString::from(row.as_str()),
                            );
                        }
                    }
                }
            });
        });
    }

    /// Schedule `o` (Teams' Schedule message), then show it waiting.
    /// `back`: the message as its box had it, put back in its chat's box
    /// or draft when Teams doesn't take it (offline, throttled, refused):
    /// its box and draft were cleared at Send, so nothing typed is lost.
    pub(super) fn schedule_outgoing(
        self: Pin<&mut Self>,
        o: api::outbox::Outgoing,
        at_ms: i64,
        back: Option<RichBack>,
    ) {
        let qt = self.qt_thread();
        // (A refusal's restart waits for it until its answer is shown, or
        // what was sent is back: SEND_HOLD_MAX into the wait at most,
        // TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        // (Teams' throttling can keep it for minutes: its row shows at once,
        // and a quit meanwhile puts it into its chat's draft, TASK-1002.)
        let on_its_way = on_its_way::keep(back.as_ref(), &o, at_ms);
        self.redecorate_scheduled();
        let (pictures, mut view) = (on_its_way.pictures(), on_its_way::view(&o));
        let shown = qt.clone();
        runtime().spawn(async move {
            // (Its pictures, as the listed ones': beside the request.)
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            localize_message(&client, &mut view).await;
            pictures.put(&view);
            let _ = shown.queue(|this| this.redecorate_scheduled());
        });
        runtime().spawn(async move {
            let mut o = o;
            let scheduling = async {
                let client = TeamsClient::new().await?;
                schedule_with_banner(&client, &mut o, at_ms).await
            };
            let late = || {
                on_its_way.late();
                let _ = qt.queue(|this| this.redecorate_scheduled());
            };
            let result = on_its_way::told_when_late(scheduling, late).await;
            // (Its banner picture still not uploaded: nothing reached Teams.)
            let banner_failed = result.is_err() && needs_banner_upload(&o);
            // (In Teams' drafts now: its device copies are done with,
            // TASK-0995. Not scheduled: they stay for the box it's back in.)
            if let Ok(id) = &result {
                outbox().release_files_of(&o);
                on_its_way.taken(id);
            }
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run.)
                let _held = held;
                match result {
                    Ok(_) => {
                        this.as_mut().picture_told_over(&o.conversation_id);
                        this.as_mut().load_scheduled();
                    }
                    Err(e) => {
                        tracing::warn!("schedule failed: {}", short_error(&e));
                        let kept = back.is_some_and(|b| this.as_mut().give_back(b));
                        // (Back in its box: its row goes.)
                        drop(on_its_way);
                        this.as_mut().redecorate_scheduled();
                        // (The request may have reached Teams all the same (a
                        // timeout, a lost answer): if it did, it's listed with
                        // the scheduled messages too, to delete one of the two.)
                        if !banner_failed {
                            this.as_mut().load_scheduled();
                        }
                        core_status(QString::from(tr(match (kept, banner_failed) {
                            (true, true) => {
                                "Couldn't upload the banner picture. The post is back in its box."
                            }
                            (true, false) => "Couldn't schedule the message. It's back in its box.",
                            (false, _) => "Failed to schedule.",
                        })))
                    }
                }
            });
        });
    }

    /// A message that didn't go, back where it was typed: the box showing
    /// its chat takes it (compose_returned; that box calls take_returned),
    /// else it goes to that chat's kept draft, after what's there. Never
    /// under another sign-in. Whether it was put back.
    pub(super) fn give_back(self: Pin<&mut Self>, back: RichBack) -> bool {
        self.give_back_to(back) != Returned::Nowhere
    }

    /// [`Self::give_back`], saying where it went.
    pub(super) fn give_back_to(mut self: Pin<&mut Self>, back: RichBack) -> Returned {
        if let Some(to) = self.as_mut().given_back_aside(&back) {
            return to;
        }
        say_app_card_lost(&back.draft);
        let mut handed = back.draft.clone();
        if !back.clip.is_null() {
            handed["clip"] = back.clip.clone();
        }
        let (taker, clip_taken) = self.as_mut().hand_back(&back, &handed);
        let taken = taker.is_some();
        // Its clip where no box took it (a draft can't hold one): its
        // recording to Downloads, never left for the clean-up to take.
        if !back.clip.is_null() && !clip_taken {
            keep_unsent_clip(&back.clip_files);
        }
        // Its files where no box took them: kept for its chat, for the box
        // that shows it next (a draft can't hold them; TASK-1014).
        let files: Vec<String> = back.draft["files"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|l| l.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        // (Not for a channel post's reply: its reply box doesn't take kept
        // files, and the status names them to attach again.)
        if !taken && !is_reply_key(&back.chat) {
            // (This sign-in's: the same account's, signed in again since
            // its Send maybe.)
            keep_returned_files(
                &mut self.as_mut().rust_mut().returned_files,
                &back.chat,
                teams_cli::auth::session(),
                files,
            );
        }
        let drafts = self.as_mut().drafts_mut();
        let changed = if let Some(key) = &taker {
            // Its quote, delivery option and schedule in that box's draft
            // too: the box's saves keep them from there (TASK-0978).
            returned_options_kept(drafts, key, &back.draft)
        } else if returns_text(&back.draft) {
            let old = drafts.remove(&back.chat).unwrap_or_default();
            drafts.insert(back.chat.clone(), returned_draft(back.draft, old));
            true
        } else {
            // (Files alone: no draft to write.)
            false
        };
        if changed {
            if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                tracing::warn!("saving drafts failed: {}", short_error(&e));
            }
            self.as_mut().publish_drafts();
        }
        if !taken && changed {
            self.as_mut().roam_draft(back.chat);
        }
        if taken { Returned::Box } else { Returned::Kept }
    }

    /// A message that didn't go, where this sign-in's boxes and drafts
    /// can't take it ([`back_goes`]): with the drafts sealed, into its own
    /// account's drafts file, here on the Qt thread as every drafts save,
    /// so before the hold its completion has on a refusal's restart goes
    /// (Codex on #1074); else nowhere, said without its content. None:
    /// here, as always.
    fn given_back_aside(mut self: Pin<&mut Self>, back: &RichBack) -> Option<Returned> {
        let aside = BackAside::now(back.session);
        match aside.goes() {
            BackGoes::Here => return None,
            BackGoes::Nowhere => {
                tracing::warn!(
                    "a message that didn't go wasn't put back: signed out or in as another account since"
                );
                return Some(Returned::Nowhere);
            }
            BackGoes::File => {}
        }
        // A box still on its chat takes it too, all but its clip: a call's
        // meeting chat in the call window, kept through the refusal while
        // the call holds the restart. Its save once the same account signs
        // in again then keeps it, never writes over it with what the box
        // held alone. (Its clip to Downloads, as for no box; its files for
        // its chat's box should the same account sign in again before the
        // restart.)
        let (taker, _) = self.as_mut().hand_back(back, &back.draft);
        let taken = taker.is_some();
        if !back.clip.is_null() {
            keep_unsent_clip(&back.clip_files);
        }
        if !taken && !is_reply_key(&back.chat) {
            let files: Vec<String> = back.draft["files"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|l| l.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            keep_returned_files(
                &mut self.as_mut().rust_mut().returned_files,
                &back.chat,
                teams_cli::auth::session(),
                files,
            );
        }
        if !returns_text(&back.draft) {
            return Some(if taken { Returned::Box } else { Returned::Kept });
        }
        // (Written here and now: the completion that gave it back, and the
        // hold it has on the restart, end after.)
        // (Under that box's own key, as its save.)
        let key = taker.unwrap_or_else(|| back.chat.clone());
        match aside.keep(&key, back.draft.clone()) {
            InFile::Written if taken => Some(Returned::Box),
            InFile::Written => Some(Returned::File),
            InFile::Failed => {
                tracing::warn!("a message that didn't go couldn't be put in the drafts file");
                // (In the box that took it all the same: only the restart
                // won't have it.)
                Some(if taken {
                    Returned::Box
                } else {
                    Returned::Nowhere
                })
            }
        }
    }

    pub fn take_returned(mut self: Pin<&mut Self>, chat_id: &QString, clip_taken: bool) -> bool {
        take_marker(
            &mut self.as_mut().rust_mut().returned_taken,
            &chat_id.to_string(),
            clip_taken,
        )
    }

    /// A message that didn't go (`draft`, its box as at Send) offered to the
    /// boxes of its chat (compose_returned; the one that takes it calls
    /// take_returned), first the one it was sent from
    /// (`draft_boxes::offered_keys`, TASK-1112): the draft key of the box
    /// that took it, and whether its clip too. Every way back goes through
    /// here (TASK-1014), so each is offered afresh: a second failure in a
    /// row comes back too.
    fn hand_back(
        mut self: Pin<&mut Self>,
        back: &RichBack,
        draft: &serde_json::Value,
    ) -> (Option<String>, bool) {
        // (Its quote as the chat's meeting allows, as the box shows it.)
        let json = identity_mask::shown_draft(&back.chat, draft).to_string();
        for key in draft_boxes::offered_keys(&back.chat, back.own_window) {
            offer_starts(&mut self.as_mut().rust_mut().returned_taken);
            let this = self.as_mut();
            // identity_mask: shown_draft (above)
            this.compose_returned(QString::from(key.as_str()), QString::from(json.as_str()));
            let (taken, clip) = offer_ends(&mut self.as_mut().rust_mut().returned_taken, &key);
            if taken {
                return (Some(key), clip);
            }
        }
        (None, false)
    }

    pub fn move_draft(mut self: Pin<&mut Self>, from: &QString, to: &QString) -> bool {
        // (Sealed: the box is the account's before, going away.)
        if drafts_sealed() {
            return false;
        }
        let (old, new) = (from.to_string(), to.to_string());
        if !draft_boxes::move_draft(self.as_mut().drafts_mut(), &old, &new) {
            return false;
        }
        if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        self.as_mut().publish_drafts();
        // (Any other view of either box follows, unless it was typed in
        // since: a call's chat pane shows the main window's draft too, and
        // would save its older copy over it.)
        self.as_mut().draft_arrived(from.clone());
        self.as_mut().draft_arrived(to.clone());
        true
    }

    pub fn take_returned_files(mut self: Pin<&mut Self>, chat_id: &QString) -> QString {
        let lines = take_returned_files_of(
            &mut self.as_mut().rust_mut().returned_files,
            &chat_id.to_string(),
            teams_cli::auth::session(),
        );
        if lines.is_empty() {
            return QString::default();
        }
        QString::from(json!(lines).to_string().as_str())
    }

    /// Fetch the open chat's members (names and e-mail from Graph).
    /// A meeting chat's meeting (for the header's Join).
    pub(super) fn load_chat_meeting(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.as_mut().set_chat_meeting_json(QString::default());
        if !chat_id.starts_with("19:meeting_") {
            return;
        }
        let reader = api::thread_read::reader(&chat_id, "meeting");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let id = &chat_id;
            let read = retry_throttled(|| async move {
                let client = TeamsClient::new().await?;
                api::chat_meeting(&client, id).await
            });
            let result = reader.read(read).await;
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
        let turn = member_names::CHAT.take();
        self.as_mut().show_chat_members("[]");
        if !chat_logic::loads_chat_members(&chat_id, || teams_value(&self.rust().teams_json)) {
            return;
        }
        let reader = api::thread_read::reader(&chat_id, "members");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            // (The open's reader for the first read; a later one, for a name
            // still missing, isn't the open's.)
            let (first, id) = (std::sync::Mutex::new(Some(reader)), &chat_id);
            let read = || {
                let reader = first.lock().unwrap_or_else(|e| e.into_inner()).take();
                async move {
                    let read = retry_throttled(|| members_with_presence(id));
                    match reader {
                        Some(reader) => reader.read(read).await,
                        None => read.await,
                    }
                }
            };
            let chat = chat_id.clone();
            member_names::read_until_named(&member_names::CHAT, turn, read, move |result| {
                let chat_id = chat.clone();
                let _ = qt.queue(move |mut this| {
                    if this.rust().current_chat_id.to_string() != chat_id {
                        return;
                    }
                    match result {
                        Ok(text) => this.as_mut().show_chat_members(&text),
                        Err(e) => tracing::warn!("chat members unavailable: {}", short_error(&e)),
                    }
                });
            })
            .await;
        });
    }

    pub fn send_message(mut self: Pin<&mut Self>, text: &QString) {
        let body = text.to_string();
        let chat_id = self.rust().current_chat_id.to_string();
        if body.trim().is_empty() || chat_id.is_empty() {
            return;
        }
        // (What the box set, for this chat.)
        let compose = self.as_mut().rust_mut().take_compose();
        let done = !compose.keeps_draft;
        self.send_composed(
            chat_id.clone(),
            chat_id,
            api::outbox::plain_html(&body),
            String::new(),
            compose,
            done,
            None,
        );
    }

    /// The messages shown for `chat` (JSON array): the open chat's, or
    /// those of the thread windows in that channel.
    pub(super) fn shown_json_of(&self, chat: &str) -> String {
        if chat == self.rust().current_chat_id.to_string() {
            return self.rust().messages_raw.clone();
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
        if !self.is_channel_conversation(&channel)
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
                let owner = my_mri().unwrap_or_default();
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
        if !self.is_channel_conversation(&channel) {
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
            self.as_mut().load_window_scheduled();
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
        mut self: Pin<&mut Self>,
        chat_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) -> QString {
        let (chat, own_window) = window_box(chat_id);
        if let Some(why) = window_send_refusal(&chat) {
            return QString::from(why.as_str());
        }
        let media = crate::compose_pictures::read(&media_json.to_string());
        let box_media: Vec<serde_json::Value> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let quote = self.quote_from_view(&chat, quote_json);
        // (The window's box asked send_refusal, "window", before it let
        // go.) As the main window's rich message: its pasted pictures and
        // captioned stickers uploaded first, then sent with what its box
        // set (its delivery option, link preview, app card and Loop
        // component, taken now); refused or not uploaded, back to its chat.
        let mut send =
            self.as_mut()
                .rust_mut()
                .window_send(chat, editor_html.to_string(), box_media, quote);
        send.own_window = own_window;
        self.send_rich_as(send, media);
        QString::default()
    }

    pub fn send_chat_window_files(
        mut self: Pin<&mut Self>,
        chat_id: &QString,
        paths: &QString,
        text: &QString,
    ) -> QString {
        let (chat, own_window) = window_box(chat_id);
        if let Some(why) = window_send_refusal(&chat) {
            return QString::from(why.as_str());
        }
        // (A chat window's files take nothing the main window's box set,
        // but the window's own delivery option and schedule, set just
        // before.)
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        let schedule_ms = self.as_mut().rust_mut().next_schedule_ms.take();
        let mut with = FilesWith::timed(importance, schedule_ms);
        with.own_window = own_window;
        self.send_files_in(chat.clone(), chat, paths, text, None, with);
        QString::default()
    }

    pub fn send_chat_window_files_html(
        mut self: Pin<&mut Self>,
        chat_id: &QString,
        paths: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) -> QString {
        let (chat, own_window) = window_box(chat_id);
        if let Some(why) = window_send_refusal(&chat) {
            return QString::from(why.as_str());
        }
        let media = crate::compose_pictures::read(&media_json.to_string());
        // (Its formatting, mentions, pictures and quote, and the window's
        // own delivery option and schedule, set just before: 0.6.4 sent
        // its text only. The quote rebuilt from the stored message,
        // TASK-0642.)
        let quote = self.quote_from_view(&chat, quote_json);
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        let schedule_ms = self.as_mut().rust_mut().next_schedule_ms.take();
        let mut with = FilesWith::timed(importance, schedule_ms);
        with.own_window = own_window;
        self.send_chat_files_html_as(
            chat,
            paths.to_string(),
            FilesText {
                html: editor_html.to_string(),
                media,
                quote,
            },
            with,
            teams_cli::auth::session(),
        );
        QString::default()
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
    ) -> QString {
        if let Some(why) = self.channel_send_refusal(&channel_id.to_string()) {
            return QString::from(why.as_str());
        }
        self.send_channel_post_as(
            channel_id,
            None,
            Vec::new(),
            editor_html,
            media_json,
            quote_json,
        );
        QString::default()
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
    ) -> QString {
        if let Some(why) = self.channel_send_refusal(&channel_id.to_string()) {
            return QString::from(why.as_str());
        }
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let files = clip_local_files(&clip);
        let Some(clip) = clip_message_html(&clip) else {
            return QString::from(clip_send_refusal().as_str());
        };
        self.send_channel_post_as(
            channel_id,
            Some(clip),
            files,
            editor_html,
            media_json,
            quote_json,
        );
        QString::default()
    }

    pub(super) fn send_channel_post_as(
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        clip: Option<(String, String)>,
        clip_files: Vec<String>,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let channel = channel_id.to_string();
        if !self.is_channel_conversation(&channel) {
            return;
        }
        let media = crate::compose_pictures::read(&media_json.to_string());
        // (A picture the box shows that wouldn't go, or a quote that can't
        // be read: not sent. Its box asked first, send_refusal, and kept it.)
        if let Some(why) = compose_loss(
            &editor_html.to_string(),
            false,
            &media,
            &quote_json.to_string(),
        ) {
            core_status(QString::from(why.as_str()));
            return;
        }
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
        if let Some(why) = refusal(html.len(), None, teams_cli::clock::now_ms()) {
            core_status(QString::from(why.as_str()));
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote = self.quote_from_view(&channel_id.to_string(), quote_json);
        // (Its own text, quote and post fields; no link preview or app card
        // of the main window's, 0.6.1.)
        let mut o = self
            .as_mut()
            .rust_mut()
            .channel_post_outgoing(&channel, html, mentions, quote);
        // (The clip's recording, as Teams lists it with the message.)
        o.ams_references.extend(clip_id);
        // (Its clip's and pictures' files go once it has: TASK-0995/0996.)
        o.local_files = clip_files;
        o.local_files.extend(uploaded_picture_files(&media));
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

    /// Why nothing can be sent to `channel` as a channel, or None: the
    /// teams list doesn't name it (a legacy `@thread.skype` id only). Its
    /// box keeps what was typed and shows this.
    fn channel_send_refusal(&self, channel: &str) -> Option<String> {
        (!self.is_channel_conversation(channel))
            .then(|| tr("This wasn't sent: the channel isn't in your list of teams."))
    }

    /// The same for a reply in the thread of the channel's post `root`
    /// (post ids are digits).
    fn thread_send_refusal(&self, channel: &str, root: &str) -> Option<String> {
        if root.is_empty() || !root.bytes().all(|b| b.is_ascii_digit()) {
            return Some(tr("This wasn't sent: its post can't be found."));
        }
        self.channel_send_refusal(channel)
    }

    fn is_channel_conversation(&self, id: &str) -> bool {
        chat_logic::is_channel_conversation(id, || {
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default()
        })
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
            let mut v = serde_json::to_value(&shown).unwrap_or_default();
            // As the thread's meeting allows (TASK-0642): by its chat (a
            // window's key is "win:<chat>", a channel thread's
            // "<channel>;messageid=<post>").
            if let Some(mask) = identity_mask::for_chat(window_channel(&thread)) {
                mask.scrub(&mut v, false);
            }
            all.insert(thread, v);
        }
        let json = serde_json::Value::Object(all).to_string();
        if self.rust().thread_windows_json.to_string() != json {
            self.as_mut()
                .set_thread_windows_json(QString::from(json.as_str())); // identity_mask: scrubbed above
        }
    }

    pub fn send_thread_reply(
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
        also_channel: bool,
    ) -> QString {
        if let Some(why) = self.thread_send_refusal(&channel_id.to_string(), &root_id.to_string()) {
            return QString::from(why.as_str());
        }
        let media = crate::compose_pictures::read(&media_json.to_string());
        // The link preview and app card set for this reply, kept with it:
        // another send could change them while its pictures upload.
        let reply = ThreadReply {
            channel: channel_id.to_string(),
            root: root_id.to_string(),
            html: editor_html.to_string(),
            quote: self
                .quote_from_view(&channel_id.to_string(), quote_json)
                .and_then(|q| serde_json::to_string(&q).ok())
                .unwrap_or_default(),
            also_channel,
            url_preview: self.as_mut().rust_mut().next_url_preview.take(),
            url_preview_on_send: std::mem::take(
                &mut self.as_mut().rust_mut().next_url_preview_on_send,
            ),
            app_card: self.as_mut().rust_mut().next_app_card.take(),
            importance: String::new(),
            loop_component: None,
            schedule_ms: None,
            clip: None,
            clip_files: Vec::new(),
            clip_json: serde_json::Value::Null,
            session: teams_cli::auth::session(),
        };
        self.send_thread_reply_with(reply, media);
        QString::default()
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
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
        also_channel: bool,
    ) -> QString {
        if let Some(why) = self.thread_send_refusal(&channel_id.to_string(), &root_id.to_string()) {
            return QString::from(why.as_str());
        }
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some((html, id)) = clip_message_html(&clip) else {
            return QString::from(clip_send_refusal().as_str());
        };
        let media = crate::compose_pictures::read(&media_json.to_string());
        let reply = ThreadReply {
            channel: channel_id.to_string(),
            root: root_id.to_string(),
            html: editor_html.to_string(),
            quote: self
                .quote_from_view(&channel_id.to_string(), quote_json)
                .and_then(|q| serde_json::to_string(&q).ok())
                .unwrap_or_default(),
            also_channel,
            url_preview: None,
            url_preview_on_send: false,
            // (An app's own card, set just before, goes with the clip, as
            // the main window's clip message carries it; a link's card or
            // preview isn't shown beside a clip, and isn't set.)
            app_card: self.as_mut().rust_mut().next_app_card.take(),
            importance: String::new(),
            loop_component: None,
            schedule_ms: None,
            clip: Some((html, id)),
            clip_files: clip_local_files(&clip),
            clip_json: clip.clone(),
            session: teams_cli::auth::session(),
        };
        self.send_thread_reply_with(reply, media);
        QString::default()
    }

    /// A channel reply as it goes: under the sign-in it was sent in, its
    /// pasted pictures uploaded first; one that can't upload, is refused or
    /// isn't scheduled after all is back in its thread's box or its post's
    /// draft whole (reply_back), never lost.
    pub(super) fn send_thread_reply_as(
        mut self: Pin<&mut Self>,
        reply: ThreadReply,
        media: Vec<api::messages::ComposeMedia>,
    ) {
        let (channel, root) = (reply.channel.clone(), reply.root.clone());
        if let Some(why) = self.thread_send_refusal(&channel, &root) {
            // (Checked at Send; the teams list changed while its pictures
            // uploaded: back in its box with them, with why.)
            core_status(QString::from(why.as_str()));
            let _ = self.give_back_to(reply_back(&reply, &media));
            return;
        }
        // (Signed in again since Send: nothing of it goes under the other
        // account.)
        if session_changed(reply.session, &media) {
            return;
        }
        // Pasted pictures and captioned stickers go to the media store
        // first; if they can't, the reply is back in its box (or its post's
        // draft), nothing of it sent (0.6.4 lost it).
        let waiting = reply.clone();
        let failed = reply_back(&reply, &media);
        if self.as_mut().upload_compose_pictures_or(
            channel.clone(),
            media.clone(),
            &reply.html,
            move |this, media| this.send_thread_reply_as(waiting, media),
            move |this| {
                let _ = this.give_back_to(failed);
            },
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
        if let Some(why) = refusal(html.len(), reply.schedule_ms, teams_cli::clock::now_ms()) {
            // Refused (its time passed while its pictures uploaded, or too
            // large): back in its box with them, with why (0.6.4: gone).
            core_status(QString::from(why.as_str()));
            let _ = self.give_back_to(reply_back(&reply, &media));
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> = serde_json::from_str(&reply.quote).ok();
        let thread = format!("{channel};messageid={root}");
        // (Not scheduled after all: back in its thread's box or draft, as
        // typed, with its pictures, quote, flag and time.)
        let back = reply.schedule_ms.map(|_| reply_back(&reply, &media));
        let mut o = new_outgoing(
            &self.rust().teams_json,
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
        // (Its pictures' and clip's files go once it has: TASK-0995/0996.)
        o.local_files = uploaded_picture_files(&media);
        o.local_files.extend(reply.clip_files);
        // Schedule message: Teams' drafts, in the post's thread.
        if let Some(ms) = reply.schedule_ms {
            self.schedule_outgoing(o, ms, back);
            return;
        }
        self.as_mut().picture_told_over(&o.conversation_id);
        let _rt = runtime().enter();
        outbox().submit(o);
    }

    /// A compose box's message to `chat` (`conversation` there), with what
    /// the box set (`compose`, taken at Send for that chat).
    pub(super) fn send_composed(
        mut self: Pin<&mut Self>,
        chat: String,
        conversation: String,
        content: String,
        mentions: String,
        mut compose: Compose,
        clears_draft: bool,
        box_state: Option<(String, serde_json::Value, serde_json::Value)>,
    ) -> bool {
        let schedule = compose.schedule_ms.take();
        if let Some(why) = refusal(content.len(), schedule, teams_cli::clock::now_ms()) {
            core_status(QString::from(why.as_str()));
            return false;
        }
        // (Not scheduled after all: back in its chat's box or draft, as the
        // box had it (`box_state`: its HTML and pictures), else as sent.)
        // (Sent at once with a banner picture to upload first: back the same
        // way if that upload fails, nothing of it posted, TASK-1024.)
        let banner = schedule.is_none()
            && compose
                .post
                .as_ref()
                .is_some_and(|p| !p.image.is_empty() && !p.theme.is_empty());
        let back = (schedule.is_some() || banner).then(|| {
            let ms = schedule.unwrap_or(0);
            // (The box's text in RichText's export, back through the
            // importer, TASK-1020.)
            let (html, media, clip) = match &box_state {
                Some((h, m, c)) => (h.clone(), m.clone(), c.clone()),
                None => (content.clone(), json!([]), serde_json::Value::Null),
            };
            RichBack {
                chat: chat.clone(),
                open: false,
                own_window: false,
                session: teams_cli::auth::session(),
                clip_files: if clip.is_null() {
                    Vec::new()
                } else {
                    compose.local_files.clone()
                },
                clip,
                loop_as_link: false,
                draft: back_draft(
                    &html,
                    media,
                    json!(compose.quote),
                    ms,
                    &compose.importance,
                    compose.post.as_ref().and_then(NextPost::to_json),
                ),
            }
        });
        let o = compose_outgoing(
            &self.rust().teams_json,
            &chat,
            conversation,
            content,
            mentions,
            compose,
        );
        // Sent: the draft for this chat is done.
        if clears_draft {
            self.as_mut()
                .set_draft(&QString::from(chat.as_str()), &QString::default());
        }
        match schedule {
            Some(ms) => self.schedule_outgoing(o, ms, back),
            None => self.submit_outgoing_back(o, back),
        }
        true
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
        // The message's conversation: where it's shown (the open one, or a
        // chat's own window), unless the view names its own (Discover's
        // cards are posts of other channels).
        let named = field(&place, "conversation").to_string();
        let conv = if named.is_empty() {
            self.chat_of(&message_id.to_string())
        } else {
            named
        };
        let id = message_id.to_string();
        let channel = self.is_channel_conversation(&conv);
        let (url, label) = if channel {
            let tenant = teams_cli::config::Config::of_window()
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
            let oid = core_get(|b| b.user_oid().to_string());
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

    pub fn copy_link_of_chat(self: Pin<&mut Self>, chat_id: &QString, chat_name: &QString) {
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
            core_toast(&tr("Copied to clipboard"), "success");
        }
    }

    pub fn custom_emoji_send_url(&self, document_id: &QString) -> QString {
        let base = teams_cli::config::Config::of_window()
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
                let policy = super::messaging_policy(&client).await;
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
                    core_toast(&tr("%1 was added").replace("%1", &name), "success");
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
                    core_toast(
                        &tr("%1 deleted for your organization.").replace("%1", &e.shortcut),
                        "success",
                    );
                    this.as_mut().load_custom_emoji();
                }
                Err(err) => {
                    tracing::warn!("custom emoji not deleted: {}", short_error(&err));
                    core_toast(&tr("Unable to delete. Please try again."), "error");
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
        note_own_read(&chat_id, None);
        let changed = if unread {
            self.as_mut().rust_mut().unread.insert(chat_id.clone())
        } else {
            self.as_mut().rust_mut().unread.remove(&chat_id)
        };
        if changed {
            self.as_mut().publish_chats();
        }
        let qt = self.qt_thread();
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
            if let Err(e) = &result {
                tracing::warn!("mark read/unread failed: {}", short_error(e));
            }
            // (Not marked: the list shows what the service has, and says
            // so, TASK-1013.)
            let what = crate::failed_actions::Shown::ChatUnread(unread);
            if let Some(line) = crate::failed_actions::after_shown(what, &result, &short_error) {
                let _ = qt.queue(move |this| this.unread_not_marked(chat_id, line));
            }
        });
    }

    /// A Mark as read or unread of `chat_id` that failed: the line says
    /// which didn't happen, and the chat's unread state is read back from
    /// the service (not put back from what the list showed before: that may
    /// be only another mark on its way), unless something marks it
    /// meanwhile (TASK-1013).
    fn unread_not_marked(self: Pin<&mut Self>, chat_id: String, line: String) {
        core_status(QString::from(line.as_str()));
        if let Ok(mut s) = unread_to_check().lock() {
            s.insert(chat_id);
        }
        self.check_unread();
    }

    /// chat_changed_here, for the windows that show `chat_id`.
    pub(super) fn tell_chat_changed(
        self: Pin<&mut Self>,
        chat_id: &str,
        change: &str,
        value: &str,
        error: &str,
    ) {
        self.chat_changed_here(
            QString::from(chat_id),
            QString::from(change),
            QString::from(value),
            QString::from(error),
        );
    }

    /// `chat_id`'s members changed: the open chat's roster loads again when
    /// that is the chat.
    pub(super) fn roster_changed(mut self: Pin<&mut Self>, chat_id: &str) {
        if self.rust().is_open(chat_id) {
            self.as_mut().load_chat_members();
        }
    }

    pub fn add_chat_members(
        self: Pin<&mut Self>,
        chat_id: &QString,
        mris_json: &QString,
        days: i32,
    ) {
        let chat_id = chat_id.to_string();
        let mris: Vec<String> = serde_json::from_str(&mris_json.to_string()).unwrap_or_default();
        if chat_id.is_empty() || mris.is_empty() {
            return;
        }
        let history = match days {
            d if d < 0 => api::msgactions::SharedHistory::None,
            0 => api::msgactions::SharedHistory::All,
            d => api::msgactions::SharedHistory::Days(d as u32),
        };
        core_status(QString::from(tr("Adding people…")));
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::AddMembers, &chat_id, "");
        let at = waiting.at_ms();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (chat_id, mris) = (&chat_id, &mris);
                async move {
                    api::msgactions::add_chat_members(&client, chat_id, mris, history, at).await
                }
            })
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    core_status(QString::from(""));
                    this.as_mut().roster_changed(&chat_id);
                    // Its picture shows its members.
                    with_core(|b| b.forget_photos(&format!("chat:{chat_id}")));
                    this.tell_chat_changed(&chat_id, "people", "", "");
                }
                Err(e) => {
                    tracing::warn!("add chat members: {}", short_error(&e));
                    let text = tr("We couldn't add one or more people to the chat");
                    core_status(QString::from(text.as_str()));
                    this.tell_chat_changed(&chat_id, "people", "", &text);
                }
            });
        });
    }

    pub fn remove_chat_member(self: Pin<&mut Self>, chat_id: &QString, mri: &QString) {
        let chat_id = chat_id.to_string();
        let mri = mri.to_string();
        if chat_id.is_empty() || mri.is_empty() {
            return;
        }
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::RemoveMember, &chat_id, "");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (chat_id, mri) = (&chat_id, &mri);
                async move { api::msgactions::remove_chat_member(&client, chat_id, mri).await }
            })
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().roster_changed(&chat_id);
                    with_core(|b| b.forget_photos(&format!("chat:{chat_id}")));
                    this.tell_chat_changed(&chat_id, "people", "", "");
                }
                Err(e) => {
                    tracing::warn!("remove chat member: {}", short_error(&e));
                    let text = tr("We couldn't remove one or more people from the chat");
                    core_status(QString::from(text.as_str()));
                    this.tell_chat_changed(&chat_id, "people", "", &text);
                }
            });
        });
    }

    /// A meeting chat Teams' answer to what you did in it unmuted or listed
    /// again (api::meeting_wake, TASK-0894): its row as Teams' store has
    /// it now, so the list and its badge count it at once.
    pub(super) fn show_woken_meeting_chat(mut self: Pin<&mut Self>, w: &api::meeting_wake::Woken) {
        if apply_woken(&mut self.as_mut().rust_mut().chats, w) {
            self.as_mut().publish_chats();
        }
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
            // (Yours now, not your meeting-chat settings'.)
            c["settingsMute"] = serde_json::Value::Null;
        }
        // (Yours from now: a meeting chat's wake of an act before this
        // doesn't undo it on the next list read; Codex on #835.)
        let (session, at) = (teams_cli::auth::session(), teams_cli::clock::now_ms());
        api::meeting_wake::own_act(session, &chat_id, api::meeting_wake::Field::Alerts, at);
        self.as_mut().publish_chats();
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Mute, &chat_id, "");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let chat_id = &chat_id;
                async move { api::msgactions::set_chat_muted(&client, chat_id, muted).await }
            })
            .await;
            if result.is_err() {
                api::meeting_wake::own_act_failed(
                    session,
                    &chat_id,
                    api::meeting_wake::Field::Alerts,
                    at,
                );
            }
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    let refused = crate::failed_actions::Refused::ChatMute(muted);
                    core_status(QString::from(refused.line(e, &short_error).as_str()));
                }
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn set_meeting_topic(self: Pin<&mut Self>, thread_id: &QString, topic: &QString) {
        let topic = topic.to_string().trim().to_string();
        let thread = thread_id.to_string();
        if topic.is_empty() || thread.is_empty() {
            return;
        }
        if topic.chars().count() > 250 {
            self.meeting_topic_not_saved(
                QString::from(thread.as_str()),
                QString::from(topic.as_str()),
            );
            return;
        }
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Rename, &thread, "");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (thread, topic) = (&thread, &topic);
                async move { api::msgactions::set_chat_topic(&client, thread, topic).await }
            })
            .await;
            match result {
                Ok(()) => {
                    let _ = qt.queue(|mut this| this.as_mut().reload_chats());
                }
                Err(e) => {
                    tracing::warn!("meeting title: {}", short_error(&e));
                    let _ = qt.queue(move |this| {
                        this.meeting_topic_not_saved(
                            QString::from(thread.as_str()),
                            QString::from(topic.as_str()),
                        )
                    });
                }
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
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::AnswerRequest, &chat_id, "");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result =
                crate::user_actions::run_as(waiting, |client| {
                    let (chat_id, mri) = (&chat_id, &mri);
                    async move {
                        api::msgactions::answer_chat_request(&client, chat_id, mri, answer).await
                    }
                })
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
                    let refused = crate::failed_actions::Refused::ChatRequest(&action);
                    core_status(QString::from(refused.line(e, &short_error).as_str()));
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

    pub fn rename_chat(mut self: Pin<&mut Self>, chat_id: &QString, topic: &QString) {
        let topic = topic.to_string().trim().to_string();
        let chat_id = chat_id.to_string();
        if topic.is_empty()
            || topic.chars().count() > 250
            || topic.contains(':')
            || chat_id.is_empty()
        {
            return;
        }
        // (The open chat's header shows the new name at once; a failure puts
        // back the name the service has and the typed one in the rename box,
        // TASK-1013. Another chat's, renamed in its own window, isn't the
        // open one's.)
        let open = self.rust().is_open(&chat_id);
        let before = if open {
            self.rust().current_chat_name.to_string()
        } else {
            chat_logic::call_chat_name(&self.rust().chats, &chat_id).unwrap_or_default()
        };
        let n = self
            .as_mut()
            .rust_mut()
            .renames
            .entry(chat_id.clone())
            .or_insert_with(|| crate::failed_actions::Confirmed::new(before))
            .change();
        if open {
            self.as_mut()
                .set_current_chat_name(QString::from(topic.as_str()));
        }
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Rename, &chat_id, "");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (chat_id, topic) = (&chat_id, &topic);
                async move { api::msgactions::set_chat_topic(&client, chat_id, topic).await }
            })
            .await;
            let _ = qt.queue(move |mut this| {
                let open = this.rust().current_chat_id.to_string();
                let shown = this.rust().current_chat_name.to_string();
                let back = (this.as_mut().rust_mut().renames.get_mut(&chat_id))
                    .and_then(|t| t.settled(n, topic.clone(), result.is_ok()));
                let has = this
                    .rust()
                    .renames
                    .get(&chat_id)
                    .map(|t| t.confirmed().clone());
                if this.rust().renames.get(&chat_id).is_some_and(|t| t.idle()) {
                    this.as_mut().rust_mut().renames.remove(&chat_id);
                }
                use crate::failed_actions::{RenameAfter, after_rename};
                match after_rename(
                    &chat_id,
                    back.as_deref(),
                    &topic,
                    &open,
                    &shown,
                    &result,
                    &short_error,
                ) {
                    RenameAfter::Saved => {
                        // (Saved after a later rename failed and went back:
                        // this name is the service's.)
                        if let Some(name) = back.filter(|_| open == chat_id) {
                            this.as_mut()
                                .set_current_chat_name(QString::from(name.as_str()));
                        }
                        this.as_mut().reload_chats();
                        // (Two renames may be answered out of turn: the
                        // window's title is the name the service has.)
                        this.tell_chat_changed(&chat_id, "name", &has.unwrap_or(topic), "");
                    }
                    RenameAfter::BackInBox {
                        name,
                        typed,
                        why,
                        named,
                    } => {
                        if let Some(name) = name {
                            this.as_mut()
                                .set_current_chat_name(QString::from(name.as_str()));
                        }
                        this.as_mut().rename_failed(
                            QString::from(chat_id.as_str()),
                            QString::from(typed.as_str()),
                            QString::from(why.as_str()),
                            QString::from(named.as_str()),
                        );
                    }
                    RenameAfter::Told { line, why } => {
                        core_status(QString::from(line.as_str()));
                        match why {
                            // (The box answers in the window that sent it.)
                            Some(why) => this.as_mut().rename_failed(
                                QString::from(chat_id.as_str()),
                                QString::from(topic.as_str()),
                                QString::from(why.as_str()),
                                QString::from(line.as_str()),
                            ),
                            None => this.tell_chat_changed(&chat_id, "name", "", &line),
                        }
                    }
                }
            });
        });
    }

    /// Change a flag on a message in the open chat's last timeline, then
    /// redraw.
    pub(super) fn update_shown(
        self: Pin<&mut Self>,
        message_id: &str,
        f: impl Fn(&mut api::messages::MessageView),
    ) {
        let chat_id = self.chat_of(message_id);
        self.update_shown_in(&chat_id, message_id, f);
    }

    /// [`Self::update_shown`] in a given conversation (one that may no
    /// longer be open).
    pub(super) fn update_shown_in(
        mut self: Pin<&mut Self>,
        chat_id: &str,
        message_id: &str,
        f: impl Fn(&mut api::messages::MessageView),
    ) {
        let chat_id = chat_id.to_string();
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
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&self.rust().current_chat_id.to_string());
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        // Teams flips the label at once and puts it back if the save fails.
        self.as_mut().update_shown(&id, |m| m.saved = save);
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Save, &chat_id, &id);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (chat_id, id) = (&chat_id, &id);
                async move { api::msgactions::set_saved(&client, chat_id, "", id, save).await }
            })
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
                    core_status(QString::from(msg));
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
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::MarkUnread, &chat_id, &id);
        let at = waiting.at_ms();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result =
                crate::user_actions::run_as(waiting, |client| {
                    let (chat_id, cmid) = (&chat_id, &cmid);
                    async move {
                        api::msgactions::mark_unread(&client, chat_id, arrival, cmid, at).await
                    }
                })
                .await;
            if let Err(e) = &result {
                tracing::warn!("mark as unread failed: {}", short_error(e));
            }
            let what = crate::failed_actions::Shown::MessageUnread;
            if let Some(line) = crate::failed_actions::after_shown(what, &result, &short_error) {
                let _ = qt.queue(move |this| this.unread_not_marked(chat_id, line));
            }
        });
    }

    pub fn set_message_pinned(mut self: Pin<&mut Self>, message_id: &QString, pin: bool) {
        // (A page-only read mustn't bring back the old state, TASK-0849.)
        forget_open_extras(&self.rust().current_chat_id.to_string());
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        self.as_mut().update_shown(&id, |m| m.pinned = pin);
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(
            if pin {
                crate::user_actions::Kind::Pin
            } else {
                crate::user_actions::Kind::Unpin
            },
            &chat_id,
            &id,
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (chat_id, id) = (&chat_id, &id);
                async move { api::msgactions::set_pinned(&client, chat_id, id, pin).await }
            })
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
                    core_status(QString::from(msg));
                }
            });
        });
    }

    pub fn load_message_readers(self: Pin<&mut Self>, message_id: &QString) {
        // (Where the message is shown: a chat's own window has its chat's
        // readers, not the open chat's.)
        let id = message_id.to_string();
        let chat_id = self.chat_of(&id);
        let Ok(arrival) = id.parse::<u64>() else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let read = api::msgactions::readers(&client, &chat_id, arrival).await?;
                // (Not read for this chat, as Teams: no Read by row.)
                let Some((mris, total)) = read else {
                    return anyhow::Ok(String::new());
                };
                let mut readers = Vec::new();
                for mri in mris {
                    let name = api::messages::person_name(&client, &mri)
                        .await
                        .unwrap_or_else(|| tr("Unknown user"));
                    readers.push(json!({ "mri": mri, "name": name }));
                }
                Ok(json!({ "message_id": id, "total": total, "readers": readers }).to_string())
            }
            .await;
            match result {
                Ok(raw) => {
                    // As the chat's meeting allows when it is shown (Codex).
                    let _ = qt.queue(move |mut this| this.as_mut().show_readers(&chat_id, &raw));
                }
                Err(e) => tracing::warn!("read receipts unavailable: {}", short_error(&e)),
            }
        });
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
        // A message that names a hidden attendee anywhere (its sender, a
        // quote, a forward, a mention, a reaction) isn't forwarded: the
        // service forwards the original, names and all (TASK-0642). That's
        // any message the masking would change; one not found is held back
        // too.
        if let Some(mask) = identity_mask::for_chat(&source) {
            // (The chat's messages wherever they show: a pop-out's too;
            // Codex.)
            let kept = self.chat_messages(&source);
            let hidden = ids.iter().any(|id| {
                kept.iter().find(|m| &m.id == id).is_none_or(|m| {
                    let raw = serde_json::to_value(m).unwrap_or_default();
                    let mut shown = raw.clone();
                    mask.scrub(&mut shown, false);
                    shown != raw
                })
            });
            if hidden {
                core_toast(
                    &tr(
                        "This meeting hides attendees' names, so a message that names one can't be forwarded.",
                    ),
                    "error",
                );
                return;
            }
        }
        let note = note.to_string();
        let targets: Vec<serde_json::Value> =
            serde_json::from_str(&targets_json.to_string()).unwrap_or_default();
        let group_chats = group_chat_ids(&self.rust().chats_json.to_string());
        let waiting = self.waiting_action(crate::user_actions::Kind::Forward, &source, &ids[0]);
        let qt = self.qt_thread();
        // (A refusal's restart waits for it until its answer is shown, or
        // what was sent is back: SEND_HOLD_MAX into the wait at most,
        // TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        runtime().spawn(async move {
            let note_html = if note.trim().is_empty() {
                String::new()
            } else {
                api::outbox::plain_html(&note)
            };
            // (The chat it goes to is found, or made, in the wait too, and
            // once for all its tries; TASK-1179.)
            let picked = tokio::sync::OnceCell::new();
            let result = crate::user_actions::run_as(waiting, |client| {
                let (source, ids, note_html) = (&source, &ids, &note_html);
                let (targets, groups, picked) = (&targets, &group_chats, &picked);
                async move {
                    forward_picked(&client, source, ids, targets, groups, picked, note_html).await
                }
            })
            .await;
            let _ = qt.queue(move |_| {
                // (Ends once this has run.)
                let _held = held;
                match result {
                    Ok(_) => core_toast(&tr("Message forwarded"), "success"),
                    // (Another account signed in meanwhile: nothing to say.)
                    Err(e) if api::client::user_action::stopped(&e) => {}
                    Err(e) => {
                        tracing::warn!("forward failed: {}", short_error(&e));
                        core_toast(&tr("Failed to forward"), "error");
                    }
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
        self.as_mut().rust_mut().next_importance = chat_logic::delivery_option(&v);
    }

    pub fn set_next_post(mut self: Pin<&mut Self>, post_json: &QString) {
        self.as_mut().rust_mut().next_post = NextPost::from_json(&post_json.to_string());
    }

    /// Send `o`: an announcement's picture goes to AMS first (readable in
    /// the channel), as Teams uploads it before posting.
    pub(super) fn submit_outgoing(self: Pin<&mut Self>, o: api::outbox::Outgoing) {
        self.submit_outgoing_back(o, None);
    }

    /// As [`Self::submit_outgoing`], with `back`, the post as its box had
    /// it: when its banner picture can't upload, nothing of it has been
    /// posted, and it goes back to its own channel's box or draft whole,
    /// with its subject, headline, banner, reply setting, text, pictures
    /// and time (TASK-1024; before, it was lost).
    pub(super) fn submit_outgoing_back(
        mut self: Pin<&mut Self>,
        o: api::outbox::Outgoing,
        back: Option<RichBack>,
    ) {
        // (With a banner picture to upload, the picture's sentence ends
        // once that is up: below.)
        if !needs_banner_upload(&o) {
            self.as_mut().picture_told_over(&o.conversation_id);
            let _rt = runtime().enter();
            outbox().submit(o);
            return;
        }
        let qt = self.qt_thread();
        // (A refusal's restart waits for it until its answer is shown, or
        // what was sent is back: SEND_HOLD_MAX into the wait at most,
        // TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        runtime().spawn(async move {
            let mut o = o;
            let result = async {
                let client = TeamsClient::new().await?;
                upload_banner(&client, &mut o).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run.)
                let _held = held;
                match result {
                    Ok(()) => {
                        this.as_mut().picture_told_over(&o.conversation_id);
                        let _rt = runtime().enter();
                        outbox().submit(o);
                    }
                    Err(e) => {
                        tracing::warn!("banner picture upload failed: {}", short_error(&e));
                        let kept = back.is_some_and(|b| this.as_mut().give_back(b));
                        core_status(QString::from(if kept {
                            tr("Couldn't upload the banner picture. The post is back in its box.")
                        } else {
                            tr("Couldn't upload the picture: %1").replace("%1", &short_error(&e))
                        }));
                    }
                }
            });
        });
    }

    /// A message as received from the service, by id: the chats' last
    /// timelines, else the open chat's as the backend made it. What is
    /// sent or saved about a message is built from this, never from the
    /// view, which a meeting that hides names has masked (TASK-0642).
    /// A card's action (or a suggested action's value) and its inputs as
    /// the bot sent them (Codex; TASK-0642). In a chat whose meeting hides
    /// names, QML's card is the masked view, so what it hands back is
    /// matched to the stored message's own, masked as the view masked it,
    /// and the stored one goes: the action itself, and each input value
    /// that is one of the card's choices or defaults. What it can't match
    /// (a card the bot sent back in an answer, which isn't masked) goes as
    /// given, as everything does in other chats.
    fn card_from_store(
        &self,
        target: &api::bot_invoke::Target,
        shown: Option<&str>,
        action: serde_json::Value,
        inputs: serde_json::Value,
    ) -> (serde_json::Value, serde_json::Value) {
        let chat = target.thread_id.as_str();
        if identity_mask::for_chat(chat).is_none() {
            return (action, inputs);
        }
        let id = target.server_message_id.as_str();
        // A card the bot sent back, as sent and as the view masked it.
        let reply_pairs = |reply: &str| {
            let (Ok(r), Ok(m)) = (
                serde_json::from_str::<serde_json::Value>(reply),
                serde_json::from_str::<serde_json::Value>(&identity_mask::scrub_chat_json(
                    chat, reply,
                )),
            ) else {
                return Vec::new();
            };
            card_pairs(&r, &m)
        };
        // The view shows the bot's answer in the card's place: only that
        // version's values map back (an input an earlier version also had
        // isn't taken from it; Codex).
        if let Some(reply) = shown.and_then(|k| self.rust().card_shown.get(k)) {
            return card_restored(&reply_pairs(reply), action, inputs);
        }
        // Else the message's own card, from the messages the view masked
        // together: the open chat's, else the first of the chat's timelines
        // (its window's, its channel's...: chat_timeline_keys) holding it.
        let list: Vec<serde_json::Value> = (self.rust().current_chat_id.to_string() == chat)
            .then(|| serde_json::from_str::<Vec<serde_json::Value>>(&self.rust().messages_raw).ok())
            .flatten()
            .filter(|l| l.iter().any(|m| m["id"].as_str() == Some(id)))
            .or_else(|| {
                let timelines = server_timelines().lock().unwrap_or_else(|e| e.into_inner());
                self.chat_timeline_keys(chat).iter().find_map(|k| {
                    let t = timelines.get(k.as_str())?;
                    t.iter().any(|m| m.id == id).then(|| {
                        t.iter()
                            .filter_map(|m| serde_json::to_value(m).ok())
                            .collect()
                    })
                })
            })
            .unwrap_or_default();
        let raw = serde_json::Value::Array(list);
        let masked: serde_json::Value =
            serde_json::from_str(&identity_mask::scrub_chat_json(chat, &raw.to_string()))
                .unwrap_or_default();
        let Some(at) = raw
            .as_array()
            .and_then(|l| l.iter().position(|m| m["id"].as_str() == Some(id)))
        else {
            return (action, inputs);
        };
        // Not from a card's own view (a suggested action's value): the
        // cards the bot sent back for it, newest first, then its own.
        let mut pairs = Vec::new();
        if shown.is_none() {
            for reply in self.rust().card_replies.get(id).into_iter().flatten().rev() {
                pairs.extend(reply_pairs(reply));
            }
        }
        // From a card's own view: that card alone (its key ends in the
        // card's index), so two cards' inputs that show alike map back to
        // their own (Codex); else the whole message (its suggested actions).
        let card = shown
            .and_then(shown_card_index)
            .and_then(|i| Some((raw[at]["cards"].get(i)?, masked[at]["cards"].get(i)?)));
        match card {
            Some((r, m)) => pairs.extend(card_pairs(r, m)),
            None => pairs.extend(card_pairs(&raw[at], &masked[at])),
        }
        card_restored(&pairs, action, inputs)
    }

    /// Chat `chat`'s messages as the backend holds them: the open chat's
    /// when it is the open one, then that chat's timelines (a channel
    /// post's thread is kept as its channel's, as the thread itself, or as
    /// that channel's thread windows'; a chat in a window of its own as
    /// "win:" and its id). Only that chat's: ids are arrival times, not
    /// unique across chats (Codex).
    fn chat_messages(&self, chat: &str) -> Vec<api::messages::MessageView> {
        let mut out: Vec<api::messages::MessageView> =
            if self.rust().current_chat_id.to_string() == chat {
                serde_json::from_str(&self.rust().messages_raw).unwrap_or_default()
            } else {
                Vec::new()
            };
        let timelines = server_timelines().lock().unwrap_or_else(|e| e.into_inner());
        for k in &self.chat_timeline_keys(chat) {
            if let Some(t) = timelines.get(k.as_str()) {
                out.extend(t.iter().cloned());
            }
        }
        out
    }

    /// The timelines chat `chat`'s messages are kept under (chat_messages).
    fn chat_timeline_keys(&self, chat: &str) -> Vec<String> {
        let channel = chat.split(';').next().unwrap_or(chat);
        let mut keys = vec![
            chat.to_string(),
            channel.to_string(),
            format!("win:{chat}"),
            format!("win:{channel}"),
        ];
        keys.extend(
            self.rust()
                .thread_windows
                .iter()
                .filter(|t| window_channel(t) == channel)
                .cloned(),
        );
        keys.dedup();
        keys
    }

    /// Message `id` of chat `chat` as the backend holds it (chat_messages).
    pub(super) fn stored_message(
        &self,
        chat: &str,
        id: &str,
    ) -> Option<api::messages::MessageView> {
        self.chat_messages(chat).into_iter().find(|m| m.id == id)
    }

    /// A quote as a compose box hands it back (`{message_id, sender_mri,
    /// sender_name, preview}` from the view): rebuilt from the stored
    /// message by its id, so a masked view's author and text are never
    /// sent (TASK-0642, Codex). A message the backend doesn't hold is
    /// quoted as the view has it only when the view isn't masked (no
    /// session token for its author); else not at all.
    pub(super) fn quote_from_view(
        &self,
        chat: &str,
        quote_json: &QString,
    ) -> Option<api::messages::Quote> {
        let view: api::messages::Quote = serde_json::from_str(&quote_json.to_string()).ok()?;
        match self.stored_message(chat, &view.message_id) {
            Some(m) => Some(api::messages::Quote {
                message_id: m.id.clone(),
                sender_mri: m.sender_mri.clone(),
                sender_name: m.sender.clone(),
                preview: if m.quote_text.is_empty() {
                    m.text.clone()
                } else {
                    m.quote_text.clone()
                },
            }),
            // A source that isn't loaded: as a stored message of that chat
            // quotes it (editing a reply keeps the quote it has; Codex).
            None => self
                .chat_messages(chat)
                .into_iter()
                .find_map(|m| m.quote.filter(|q| q.message_id == view.message_id))
                .or_else(|| {
                    (!identity_mask::identity_hidden_token(&view.sender_mri)).then_some(view)
                }),
        }
    }

    /// Reply with quote's quote, by the quoted message's id: its author
    /// and text from the stored message, never from the view, which a
    /// meeting that hides names has masked (TASK-0642, Codex: what is sent
    /// is built from what was received).
    pub fn set_reply_quote(mut self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        let quote = (!id.is_empty())
            .then(|| self.stored_message(&self.rust().current_chat_id.to_string(), &id))
            .flatten()
            .map(|m| api::messages::Quote {
                message_id: m.id.clone(),
                sender_mri: m.sender_mri.clone(),
                sender_name: m.sender.clone(),
                preview: if m.quote_text.is_empty() {
                    m.text.clone()
                } else {
                    m.quote_text.clone()
                },
            });
        self.as_mut().rust_mut().reply_quote = quote;
    }

    /// The box's quote, rebuilt from the stored message by its id when the
    /// chat holds it, else as a stored message quotes it, else as the box
    /// has it unless its author is masked (quote_from_view). A quote back
    /// from the chat's draft after a switch or a restart may be of a
    /// message no longer loaded (TASK-0978 on main, TASK-0642).
    pub fn set_reply_quote_from_box(mut self: Pin<&mut Self>, quote_json: &QString) {
        let quote = (!quote_json.is_empty())
            .then(|| self.quote_from_view(&self.rust().current_chat_id.to_string(), quote_json))
            .flatten();
        self.as_mut().rust_mut().reply_quote = quote;
    }

    /// Redraw the open chat's messages being sent over its last timeline.
    pub(super) fn refresh_lies(mut self: Pin<&mut Self>) {
        self.as_mut().refresh_thread_windows();
        self.publish_open_timeline();
    }

    /// The chat's kept Seen shown, while it is still the open one.
    pub(super) fn show_kept_seen(self: Pin<&mut Self>, chat_id: &str) {
        if self.rust().current_chat_id.to_string() == chat_id && apply_kept_seen(chat_id) {
            self.publish_open_timeline();
        }
    }

    /// The messaging policy (TASK-1177) or your own switch (TASK-1263)
    /// turned read receipts on or off: the open chat's Seen and the Read by
    /// list follow without a reload; every other chat does when it's opened.
    pub(super) fn follow_receipts_policy(mut self: Pin<&mut Self>) {
        let (chat, readers) = self.rust().readers_raw.clone();
        if !readers.is_empty() {
            self.as_mut().show_readers(&chat, &readers);
        }
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            if let Ok(client) = TeamsClient::new().await {
                seen_after_policy(&client, &chat_id).await;
                let _ = qt.queue(move |this| this.show_kept_seen(&chat_id));
            }
        });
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
        if self.rust().messages_raw != json {
            self.as_mut().show_messages(&json);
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
                // (A copy kept on disk, cut short, reads the newest page
                // again for its own older link: TASK-0917.)
                let again = token == api::messages::NEWEST_PAGE_AGAIN;
                crate::open_timing::timed(
                    "req: older page",
                    api::messages::read_timeline_page(
                        &client,
                        &chat_id,
                        api::messages::PAGE_SIZE,
                        (!again).then_some(token.as_str()),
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
    /// The open chat's load error and its automatic retry, gone (a load
    /// that worked, another chat opened).
    pub(super) fn clear_messages_error(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().messages_failures = 0;
        self.as_mut().rust_mut().drop_messages_retry();
        if !self.rust().messages_error.is_empty() {
            self.as_mut().set_messages_error(QString::default());
        }
        if self.rust().messages_retry_at != 0 {
            self.as_mut().set_messages_retry_at(0);
        }
    }

    /// Ask for `chat`'s messages again after `wait`, while it's still the
    /// open chat and nothing has replaced this retry (issue #671).
    pub(super) fn schedule_messages_retry(
        mut self: Pin<&mut Self>,
        chat: String,
        wait: std::time::Duration,
    ) {
        let seq = self.rust().messages_retry_seq + 1;
        self.as_mut().rust_mut().messages_retry_seq = seq;
        let at =
            teams_cli::clock::now_ms() + i64::try_from(wait.as_millis()).unwrap_or(i64::MAX / 2);
        self.as_mut().set_messages_retry_at(at);
        // (Only under the sign-in it was asked under: none after a sign-out.)
        let session = teams_cli::auth::session();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(wait).await;
            let _ = qt.queue(move |mut this| {
                if !messages_retry_due(this.rust(), &chat, seq, session, teams_cli::auth::session())
                {
                    return;
                }
                this.as_mut().set_messages_retry_at(0);
                this.as_mut().reload_messages();
            });
        });
    }

    /// The pane's Retry: the open chat's messages, asked for again now.
    pub fn retry_messages(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().drop_messages_retry();
        if self.rust().messages_retry_at != 0 {
            self.as_mut().set_messages_retry_at(0);
        }
        self.reload_messages();
    }

    /// The open chat's waiting retry goes no more: a load of it starts.
    fn cancel_messages_retry(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().drop_messages_retry();
        if self.rust().messages_retry_at != 0 {
            self.as_mut().set_messages_retry_at(0);
        }
    }

    #[track_caller]
    pub(super) fn reload_messages(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        self.start_messages_load(chat_id);
    }

    /// Read the open chat's newest page again, the rest kept from its last
    /// full read (TASK-0849: a push it couldn't apply in place, or pushes
    /// that may have been missed while the push channel reconnected).
    #[track_caller]
    pub(super) fn reload_messages_page(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        self.ask_messages_load(chat_id, true);
    }

    /// Load a chat's messages into the open chat's (applied only while it
    /// is the open one).
    #[track_caller]
    pub(super) fn start_messages_load(self: Pin<&mut Self>, chat_id: String) {
        self.ask_messages_load(chat_id, false);
    }

    fn recover_direct_title(mut self: Pin<&mut Self>, chat: &str) {
        let Some(owner) = super::my_mri() else { return };
        let title = server_timelines()
            .lock()
            .unwrap()
            .get(chat)
            .and_then(|messages| {
                chat_logic::fill_unresolved(
                    &mut self.as_mut().rust_mut().chats,
                    chat,
                    &owner,
                    messages,
                )
            });
        if let Some(title) = title {
            self.as_mut()
                .set_current_chat_name(QString::from(title.as_str()));
            self.publish_chats();
        }
    }

    /// The chat opened (empty: none is): its messages' load, unless one of
    /// its last visit is still on its way (opened, left and opened again
    /// while the chat service holds calls, it was asked for twice at once:
    /// TASK-1029).
    fn open_messages_load(mut self: Pin<&mut Self>, chat_id: String) {
        let mark = super::load_mark(&chat_id);
        let start = self.as_mut().rust_mut().messages_loads.open(
            &chat_id,
            teams_cli::auth::session(),
            mark,
            |since| super::missed_since(&chat_id, since),
        );
        self.as_mut().set_messages_loading(!chat_id.is_empty());
        if let Some(start) = start {
            self.start_messages_load_as(chat_id, false, start);
        } else if !chat_id.is_empty() {
            super::open_kept::resume(&chat_id, &self.row_now(&chat_id));
            crate::open_timing::mark("reload: a load of it runs", 0.0, 0);
        }
    }

    /// [`start_messages_load`], `page_only` reading the newest page alone.
    #[track_caller]
    fn ask_messages_load(mut self: Pin<&mut Self>, chat_id: String, page_only: bool) {
        let mark = super::load_mark(&chat_id);
        let start = self.as_mut().rust_mut().messages_loads.again(
            &chat_id,
            teams_cli::auth::session(),
            !page_only,
            mark,
        );
        let Some(start) = start else {
            // (Who asked: TASK-0849's ten opens ran three chats' open round
            // twice, from a load asked for while theirs ran; TASK-0916.)
            tracing::debug!(
                page_only,
                at = %std::panic::Location::caller(),
                "messages load asked again while one runs"
            );
            crate::open_timing::mark("reload: folded into the load running", 0.0, 0);
            return;
        };
        // (It serves the waiting retry too, and asks for its own if it
        // fails: the retry would only ask once more after it.)
        self.as_mut().cancel_messages_retry();
        self.as_mut().set_messages_loading(true);
        self.start_messages_load_as(chat_id, page_only, start);
    }

    /// `chat`'s row's newest message and thread version: whether its kept
    /// copy is current, and its kept pins and members (TASK-0917).
    fn row_now(&self, chat: &str) -> super::RowNow {
        self.rust()
            .chats
            .iter()
            .find(|c| c["id"].as_str() == Some(chat))
            .map(|c| super::RowNow {
                last: c["lastId"].as_str().map(str::to_string),
                thread: c["threadVersion"].as_str().map(str::to_string),
                read_at: super::list_read_at(),
            })
            .unwrap_or_default()
    }

    /// Run the load `start`, and show what it brings while its chat is
    /// still the open one.
    fn start_messages_load_as(
        self: Pin<&mut Self>,
        chat_id: String,
        page_only: bool,
        start: super::messages_loads::Start,
    ) {
        let super::messages_loads::Start { number, leave } = start;
        let tombstones = channel_keeps_tombstones(&chat_id, self.channel_is_threads(&chat_id));
        let qt = self.qt_thread();
        let row = self.row_now(&chat_id);
        // (Before anyone who reads its thread for this open is asked for,
        // the views' tabs above all, and before this load begins it.)
        super::open_kept::expect(&chat_id, !page_only);
        crate::open_timing::mark("reload: spawn", 0.0, 0);
        // (A Seen taken back from here on: the kept timeline, which has it
        // right, is shown after this load's own; Codex on #980.)
        let forgets = api::messages::seen_forgets(&chat_id);
        runtime().spawn(async move {
            let wanted = chat_id.clone();
            let load = load_messages(chat_id, tombstones, page_only, row);
            let result = super::messages_loads::run(leave, teams_cli::auth::session, load).await;
            tracing::info!(ok = result.is_ok(), "messages loaded");
            crate::open_timing::mark("load: done", 0.0, 0);
            let _ = qt.queue(move |mut this| {
                crate::open_timing::mark("gui: result applied", 0.0, 0);
                // Another chat was opened since: its load has taken over.
                let Some(done) = this.as_mut().rust_mut().messages_loads.done(number) else {
                    super::open_kept::over(&wanted, this.rust().messages_loads.opening());
                    return;
                };
                this.as_mut().set_messages_loading(false);
                // Ignore a late answer for a chat the user has already left.
                if this.rust().current_chat_id.to_string() != wanted {
                    super::open_kept::over(&wanted, None);
                    return;
                }
                // (An earlier visit's isn't this one's: the one read anew
                // below is, and what comes after it.)
                let scheduled = !done.stale
                    && std::mem::take(&mut this.as_mut().rust_mut().scheduled_after_load);
                if scheduled {
                    this.as_mut().load_scheduled();
                } else {
                    super::open_kept::over(&wanted, None);
                }
                match result {
                    // (An earlier visit's, the chat left and opened again
                    // since: read anew below, with this one's read
                    // position.)
                    _ if done.stale => {
                        read_at_open().lock().unwrap().remove(&wanted);
                        kept_pages().lock().unwrap().remove(&wanted);
                    }
                    Ok((json, last_id, has_older)) => {
                        // Someone changed the group's picture since: the
                        // chat's picture is read again (TASK-0611).
                        if picture_updates_changed(
                            &wanted,
                            json.matches("\"PictureUpdate\"").count(),
                        ) {
                            with_core(|b| b.forget_photos(&format!("chat:{wanted}")));
                        }
                        let banner = QString::from(pinned_banner_json(&wanted).as_str());
                        this.as_mut().set_pinned_json(banner); // identity_mask: pinned_banner_json masks it
                        this.as_mut().set_messages_has_older(has_older);
                        this.as_mut().set_messages_loading_older(false);
                        let watch = crate::open_timing::Watch::start();
                        let n = json.len() as i64;
                        this.as_mut().show_messages(&json);
                        // The chat's senders' pictures, ahead of the
                        // avatars made as it scrolls (TASK-0853): those the
                        // chat's meeting shows (no hidden person's;
                        // TASK-0642).
                        let shown = this.messages_json().to_string();
                        super::prefetch_photos(message_senders(&shown));
                        crate::open_timing::mark("gui: set messages_json", watch.ms(), n);
                        this.as_mut().recover_direct_title(&wanted);
                        // (A message shown from a push after this load kept
                        // its timeline is in the kept one, not in `json`;
                        // so is a Seen taken back since the load began.)
                        if has_pushed(&wanted) || api::messages::seen_forgets(&wanted) != forgets {
                            this.as_mut().publish_open_timeline();
                        }
                        this.as_mut().set_messages_cached(false);
                        this.as_mut().clear_messages_error();
                        clear_status_after_success();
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
                        // (The pane keeps what it shows, the cached
                        // timeline when there is one, says why, offers
                        // Retry and asks again by itself, as Teams: no
                        // app-wide error line for it; issue #671.)
                        let text = short_error(&e);
                        tracing::warn!("messages not loaded: {text}");
                        this.as_mut()
                            .set_messages_error(QString::from(text.as_str()));
                        let failures = this.rust().messages_failures + 1;
                        this.as_mut().rust_mut().messages_failures = failures;
                        // (Not an error waiting won't change: a chat left,
                        // or one you can't read; Retry stays.)
                        if let Some(wait) = messages_retry_wait(&e, failures) {
                            this.as_mut().schedule_messages_retry(wanted.clone(), wait);
                        }
                    }
                }
                // (Last: it takes the place of a retry asked for above.)
                if done.again_full {
                    this.as_mut().reload_messages();
                } else if done.again {
                    this.as_mut().reload_messages_page();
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
                            with_core(|b| b.forget_photos(id));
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
                // The chat sync first (at start, its delta from the kept
                // token, as Teams asks before it counts unread chats): an
                // empty chat made while OST was closed brings its AddMember
                // in it (TASK-0707). The Communities section asks for the
                // same sync, so this adds no request.
                if !client.is_personal()
                    && let Err(e) = api::engage_communities(&client).await
                {
                    tracing::debug!("chat sync before the unread read: {}", short_error(&e));
                }
                client.wait_for_chat_gate().await;
                anyhow::Ok((
                    client.session(),
                    api::messages::unread_chat_ids(&client).await?,
                ))
            }
            .await;
            match result {
                Ok((session, ids)) => {
                    let _ = qt.queue(move |mut this| {
                        // (Not for a sign-in that has ended meanwhile.)
                        if teams_cli::auth::session() != session {
                            return;
                        }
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
        if chat_id.is_empty() || !core_window_active() {
            return;
        }
        if !self.as_mut().rust_mut().marked_read.take(&chat_id, &last.0) {
            return;
        }
        // (Read to its end already, and the service has it so: nothing to
        // write, as Teams; TASK-1402.)
        let current = self.row_now(&chat_id).is_current();
        let Some(last) = api::read_marks::to_write(&chat_id, &last, current) else {
            tracing::info!("read up to the newest message already");
            return;
        };
        // (Its echo, the conversation update pushed back, reads nothing.)
        note_own_read(&chat_id, Some(&last.0));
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

    pub(super) fn drafts_mut(self: Pin<&mut Self>) -> &mut HashMap<String, Draft> {
        let rust = self.rust_mut().get_mut();
        let windows = &rust.chat_window_refs;
        rust.drafts.get_or_insert_with(|| {
            let mut all = load_drafts();
            // (Before their roaming places: each chat has one.)
            draft_boxes::windows_at_start(&mut all, |chat| {
                windows.contains_key(&format!("win:{chat}"))
            });
            // The roaming tasks start from the ids kept with the drafts, and
            // those of the drafts still to be deleted.
            let now = teams_cli::clock::now_ms();
            let kept = crate::draft_deletes::open(state_file(DRAFT_DELETES_STEM), now);
            let again = places_at_start(&all, kept, &mut roam_slots().lock().unwrap());
            for id in again {
                crate::draft_deletes::forget(&id);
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

    pub fn keep_draft_options(
        mut self: Pin<&mut Self>,
        chat_id: &QString,
        options_json: &QString,
    ) -> bool {
        // (Sealed: nothing kept, see store_draft; said, unless the box is
        // the account before's leaving its chat.)
        if drafts_sealed() {
            return sealed_options_kept();
        }
        let options: serde_json::Value =
            serde_json::from_str(&options_json.to_string()).unwrap_or_default();
        let id = chat_id.to_string();
        let now = teams_cli::clock::now_ms().max(0) as u64;
        let on = api::drafts::roaming_enabled();
        let drafts = self.as_mut().drafts_mut();
        let ((kept, changed), roams) = roaming_its_quote(drafts, &id, on.then_some(now), |all| {
            options_into_drafts(all, &id, &options, now)
        });
        if changed && let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        if roams {
            self.roam_draft(id);
        }
        kept
    }

    pub fn keep_box_beside(mut self: Pin<&mut Self>, key: &QString, box_json: &QString) -> QString {
        let id = key.to_string();
        if id.is_empty() || drafts_sealed() {
            return QString::default();
        }
        let back: serde_json::Value =
            serde_json::from_str(&box_json.to_string()).unwrap_or_default();
        let kept = self.as_mut().drafts_mut().get(&id).cloned();
        let Some((draft, joined)) = box_beside_kept(back, kept.clone()) else {
            return QString::default();
        };
        let how = QString::from(if joined { "joined" } else { "own" });
        // (Nothing new in the box: the draft stays as it is.)
        if kept.as_ref() == Some(&draft) {
            return how;
        }
        self.as_mut().drafts_mut().insert(id.clone(), draft);
        if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        self.as_mut().publish_drafts();
        self.as_mut().roam_draft(id);
        how
    }

    pub fn set_draft_options(mut self: Pin<&mut Self>, chat_id: &QString, options_json: &QString) {
        if drafts_sealed() {
            return;
        }
        let box_options: serde_json::Value =
            serde_json::from_str(&options_json.to_string()).unwrap_or_default();
        let id = chat_id.to_string();
        let now = teams_cli::clock::now_ms().max(0) as u64;
        let on = api::drafts::roaming_enabled();
        let drafts = self.as_mut().drafts_mut();
        let (changed, roams) = roaming_its_quote(drafts, &id, on.then_some(now), |all| {
            box_options_into_drafts(all, &id, &box_options)
        });
        if changed && let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        if roams {
            self.roam_draft(id);
        }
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
        // (Sealed: the box is the account's before, leaving its chat.)
        if id.is_empty() || drafts_sealed() {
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
            drafts.insert(id.clone(), saved_draft(old, text, html, media, now));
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
    ///
    /// Of a chat's two boxes (`changed`, a draft's key: the main window's or
    /// its own window's) one draft goes: `draft_boxes::to_roam`.
    pub(super) fn roam_draft(mut self: Pin<&mut Self>, changed: String) {
        // (Sealed: never with the next account's tokens.)
        if !api::drafts::roaming_enabled() || changed.starts_with("48:") || drafts_sealed() {
            return;
        }
        let Some(at) = draft_boxes::to_roam(self.as_mut().drafts_mut(), &changed) else {
            return;
        };
        let chat = draft_boxes::draft_chat(&at).to_string();
        let now = teams_cli::clock::now_ms();
        let name = core_user_name();
        // Whose draft it is: the window's account; its requests go only
        // with that account's sign-in (TASK-1153).
        let writer = my_mri().unwrap_or_default();
        // (A post's fields alone, no text yet, don't roam: as none.)
        let draft = self
            .as_mut()
            .drafts_mut()
            .get(&at)
            .filter(|d| !post_fields_only(d))
            .cloned();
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
        if let Some(d) = self
            .as_mut()
            .drafts_mut()
            .get_mut(&at)
            .filter(|d| !post_fields_only(d))
        {
            let r = d.roam.get_or_insert_with(Default::default);
            r.client_message_id = cmid.clone();
        }
        let form = draft.as_ref().map(draft_teams_form);
        let (generation, busy) = {
            let mut slots = roam_slots().lock().unwrap();
            let slot = slots.entry(chat.clone()).or_default();
            // (From now on: OST may be closed before the delete goes. The
            // time is this moment's, however long that waits.)
            slot.sent = form.is_none().then_some(now);
            slot.keep_delete(&chat, &writer);
            (slot.begin(), slot.busy.clone())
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
                .get_mut(&chat)
                .and_then(|s| s.turn(form.is_some()));
            let result: anyhow::Result<Option<String>> = async {
                let client = TeamsClient::new().await?;
                // After every wait (the 400 ms, the chat's turn, the
                // sign-in read), last before the request, a delete's too:
                // another account may have signed in meanwhile (TASK-1153).
                anyhow::ensure!(
                    draft_roams_as(client.identity(), &writer, drafts_sealed()),
                    DRAFTS_LEFT_ALONE
                );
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
            let id = match result {
                Ok(there) => {
                    let text = form.as_ref().map(|(c, _)| api::drafts::text_mark(c));
                    if let Some(slot) = roam_slots().lock().unwrap().get_mut(&chat) {
                        slot.saved(&chat, &writer, id.as_deref(), there.clone().zip(text));
                    }
                    there
                }
                Err(e) => {
                    tracing::warn!("DRAFT roam failed for {chat}: {}", short_error(&e));
                    None
                }
            };
            let _ = qt.queue(move |mut this| {
                let synced = teams_cli::clock::now_ms() as u64;
                // (The box it is in now: its window may have opened or
                // closed meanwhile.)
                let at = draft_boxes::roams_key(this.as_mut().drafts_mut(), &chat);
                if let Some(id) = id
                    && let Some(d) = this.as_mut().drafts_mut().get_mut(&at)
                {
                    let r = d.roam.get_or_insert_with(Default::default);
                    r.id = id;
                    r.synced = synced;
                    if let Err(e) = save_drafts(this.as_mut().drafts_mut()) {
                        tracing::warn!("saving drafts failed: {}", short_error(&e));
                    }
                }
                if let Some(slot) = roam_slots().lock().unwrap().get_mut(&chat) {
                    slot.answered(generation);
                }
            });
        });
    }

    /// Other devices' drafts from the chat service's drafts list, taken in
    /// as Teams does: one for a chat with no draft here becomes its draft;
    /// a change or a delete of the one this device shares replaces it
    /// unless it was edited here since; a different draft next to this
    /// device's own becomes its conflict ("There's a draft saved from
    /// another platform"), or its text where nothing is written here yet.
    pub(super) fn apply_roamed(mut self: Pin<&mut Self>, page: &serde_json::Value) {
        if !api::drafts::roaming_enabled() {
            return;
        }
        let me = my_mri().unwrap_or_default();
        let name = core_user_name();
        let raw: HashMap<String, serde_json::Value> = page["drafts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| Some((m["id"].as_str()?.to_string(), m.clone())))
            .collect();
        self.as_mut().resume_draft_deletes(page);
        let roamed = drafts_read(page, &roam_slots().lock().unwrap());
        let now = teams_cli::clock::now_ms() as u64;
        let view = |r: &api::drafts::Roamed| remote_draft(r, raw.get(&r.id)?, &me, &name);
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
            // (The box whose draft is the one there, TASK-1112.)
            let at = draft_boxes::roams_key(self.as_mut().drafts_mut(), &chat);
            let local = self.as_mut().drafts_mut().get(&at).cloned();
            let set_place = |there: Option<&api::drafts::Roamed>| {
                let (id, text) = there
                    .map(|r| (r.id.clone(), api::drafts::text_mark(&r.content)))
                    .unzip();
                roam_slots()
                    .lock()
                    .unwrap()
                    .entry(chat.clone())
                    .or_default()
                    .took(id, text.unwrap_or_default());
            };
            let step = roam_step(local.as_ref(), known.as_deref(), &chat, &roamed, |r| {
                view(r).is_some()
            });
            match step {
                RoamStep::Leave => {}
                RoamStep::Cleared { remove } => {
                    set_place(None);
                    if remove {
                        self.as_mut().drafts_mut().remove(&at);
                        tracing::info!("DRAFT cleared on another device: {chat}");
                        arrived.push(at);
                    }
                }
                RoamStep::Adopt(i) => {
                    let Some(rd) = view(&roamed[i]) else { continue };
                    let shared = known.as_ref() == Some(&rd.id);
                    set_place(Some(&roamed[i]));
                    let taken = taken_draft(&rd, local.as_ref(), rd.time.min(now), now);
                    self.as_mut().drafts_mut().insert(at.clone(), taken);
                    if shared {
                        tracing::info!("DRAFT changed on another device: {chat}");
                    } else {
                        tracing::info!("DRAFT from another device: {chat}");
                    }
                    arrived.push(at);
                }
                RoamStep::Quote(i) => {
                    let Some(rd) = view(&roamed[i]) else { continue };
                    if let Some(d) = local {
                        let d = with_their_quote(d, &rd, now);
                        self.as_mut().drafts_mut().insert(at.clone(), d);
                    }
                    tracing::info!("DRAFT quote changed on another device: {chat}");
                    arrived.push(at);
                }
                RoamStep::Conflict(i) => {
                    let Some(rd) = view(&roamed[i]) else { continue };
                    if let Some(d) = self.as_mut().drafts_mut().get_mut(&at) {
                        d.conflict = Some(rd);
                    }
                    tracing::info!("DRAFT conflict from another device: {chat}");
                    arrived.push(at);
                }
                RoamStep::Same(i) => {
                    let r = &roamed[i];
                    set_place(Some(r));
                    let quote = api::messages::split_quote(&r.content).0;
                    if let Some(d) = self.as_mut().drafts_mut().get_mut(&at) {
                        d.roam = Some(RoamState {
                            id: r.id.clone(),
                            client_message_id: r.client_message_id.clone(),
                            synced: now,
                            roamed_quote: quote,
                        });
                    }
                }
            }
        }
        if !arrived.is_empty() {
            if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                tracing::warn!("saving drafts failed: {}", short_error(&e));
            }
            self.as_mut().publish_drafts();
            for key in arrived {
                self.as_mut().draft_arrived(QString::from(key.as_str()));
            }
        }
    }

    /// Read the chat service's drafts and take in other devices' (startup,
    /// and each time a chat opens, as Teams' drafts sync).
    pub(super) fn sync_roamed_drafts(self: Pin<&mut Self>) {
        if !api::drafts::roaming_enabled() {
            return;
        }
        // The window's account's drafts, read and taken in only while it
        // is the one signed in (TASK-1153).
        let reader = my_mri().unwrap_or_default();
        // (Kept for the chats' opens, TASK-1099.)
        let asked = api::drafts_kept::When {
            mark: crate::scheduled_cancels::tick(),
            ms: teams_cli::clock::now_ms(),
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                anyhow::ensure!(
                    draft_roams_as(client.identity(), &reader, drafts_sealed()),
                    DRAFTS_LEFT_ALONE
                );
                let page = api::drafts::page(&client);
                api::drafts_kept::for_open(asked, page).await.0
            }
            .await;
            let _ = qt.queue(move |this| match result {
                Ok(page) => {
                    // Asked again after the reply's wait: a list read for
                    // the account before isn't taken into another's.
                    if drafts_list_still_ours(&reader, drafts_sealed()) {
                        this.apply_roamed(&page);
                    }
                }
                Err(e) => tracing::debug!("drafts unavailable: {}", short_error(&e)),
            });
        });
    }

    pub fn resolve_draft_conflict(mut self: Pin<&mut Self>, chat_id: &QString, use_it: bool) {
        let key = chat_id.to_string();
        // (Its place at Teams is the chat's, whichever box asks.)
        let chat = draft_boxes::draft_chat(&key).to_string();
        let Some(conflict) = self
            .as_mut()
            .drafts_mut()
            .get_mut(&key)
            .and_then(|d| d.conflict.take())
        else {
            return;
        };
        // Teams: "Use this version" makes the other device's draft this
        // chat's and deletes the one it replaces; Discard deletes it.
        let gone = if use_it {
            let mut slots = roam_slots().lock().unwrap();
            let slot = slots.entry(chat.clone()).or_default();
            let old = slot.id.take();
            slot.took(Some(conflict.id.clone()), String::new());
            drop(slots);
            let now = teams_cli::clock::now_ms() as u64;
            let local = self.as_mut().drafts_mut().remove(&key);
            self.as_mut().drafts_mut().insert(
                key.clone(),
                taken_draft(&conflict, local.as_ref(), now, now),
            );
            old.filter(|o| *o != conflict.id)
        } else {
            Some(conflict.id.clone())
        };
        if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        self.as_mut().publish_drafts();
        self.as_mut().draft_arrived(QString::from(key.as_str()));
        if let Some(id) = gone {
            // (Not offered again by a list read before it's gone.)
            roam_slots()
                .lock()
                .unwrap()
                .entry(chat.clone())
                .or_default()
                .discard(&id, false);
            runtime().spawn(async move {
                let result = async {
                    let client = TeamsClient::new().await?;
                    api::drafts::delete(&client, &id).await
                }
                .await;
                match result {
                    Ok(()) => tracing::info!("DRAFT roam deleted {id} (conflict resolved)"),
                    Err(e) => {
                        tracing::warn!("DRAFT conflict delete failed: {}", short_error(&e));
                        // (Still there: the next list offers it again.)
                        if let Some(slot) = roam_slots().lock().unwrap().get_mut(&chat) {
                            slot.discard(&id, true);
                        }
                    }
                }
            });
        }
    }

    /// The drafts sent or cleared here whose delete isn't answered, one of an
    /// earlier run or one that failed in this: every drafts list (`page`)
    /// decides about those it shows (`deletes_by_list`). Those still there as
    /// they went from here are deleted once more, each only with its own
    /// account's sign-in; until then, and where that fails again, no list
    /// brings them back. One that another device wrote in since arrives.
    fn resume_draft_deletes(mut self: Pin<&mut Self>, page: &serde_json::Value) {
        use crate::draft_deletes::kept;
        // (Reads what is kept.)
        self.as_mut().drafts_mut();
        let list = api::drafts::roamed_from(page);
        let deletes = deletes_by_list(kept(), &list, &mut roam_slots().lock().unwrap());
        if deletes.is_empty() {
            return;
        }
        runtime().spawn(async move {
            for k in deletes {
                let busy = roam_slots()
                    .lock()
                    .unwrap()
                    .entry(k.chat.clone())
                    .or_default()
                    .busy
                    .clone();
                // (A text written in the chat meanwhile goes after this: to
                // a new draft, never to one that is just being deleted.)
                let _turn = busy.lock().await;
                let result = async {
                    let client = TeamsClient::new().await?;
                    anyhow::ensure!(
                        draft_roams_as(client.identity(), &k.account, drafts_sealed()),
                        DRAFTS_LEFT_ALONE
                    );
                    // (Asked again last: it may be the chat's own by now.)
                    let ours = still_to_delete(&k, &kept(), &roam_slots().lock().unwrap());
                    if ours {
                        api::drafts::delete(&client, &k.id).await?;
                        tracing::info!("DRAFT {} deleted after its send", k.id);
                    }
                    anyhow::Ok(ours)
                }
                .await;
                if let Err(e) = &result {
                    tracing::warn!("DRAFT {} not deleted: {}", k.id, short_error(e));
                }
                if let Some(slot) = roam_slots().lock().unwrap().get_mut(&k.chat) {
                    slot.deleted(&k.id, matches!(result, Ok(true)));
                }
            }
        });
    }

    pub fn send_refusal(
        &self,
        kind: &QString,
        body: &QString,
        media_json: &QString,
        quote_json: &QString,
        schedule_ms: &QString,
        clip_json: &QString,
    ) -> QString {
        // (An edit box asks as "edit:<message id>": the message's own kept
        // pictures go with its edit, and it is measured as a reply is.)
        let kind = kind.to_string();
        let media = match edit_check_of(&kind) {
            Some(id) => crate::compose_pictures::read_for_edit(&media_json.to_string(), id),
            None => crate::compose_pictures::read(&media_json.to_string()),
        };
        // (Measured as it would be sent: rebuilt from the stored message by
        // its id, TASK-0642.)
        let quote = self.quote_from_view(&self.rust().current_chat_id.to_string(), quote_json);
        let schedule = schedule_ms.to_string().trim().parse::<i64>().ok();
        let clip: Option<serde_json::Value> = serde_json::from_str(&clip_json.to_string()).ok();
        // A picture the box shows that wouldn't go, or a quote it shows
        // that can't be read: nothing goes, and the box keeps it all
        // (0.6.5's live check: the message went without them, unsaid).
        let plain = kind == "message";
        if let Some(why) = compose_loss(&body.to_string(), plain, &media, &quote_json.to_string()) {
            return QString::from(why.as_str());
        }
        let len = sent_len(
            &kind,
            &body.to_string(),
            &media,
            quote.as_ref(),
            clip.as_ref(),
        );
        QString::from(
            refusal(len, schedule, teams_cli::clock::now_ms())
                .unwrap_or_default()
                .as_str(),
        )
    }

    pub fn compose_too_large(&self, editor_html: &QString, media_json: &QString) -> bool {
        let media = crate::compose_pictures::read(&media_json.to_string());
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

    pub fn held_json(self: Pin<&mut Self>) -> QString {
        QString::from(held_json().as_str())
    }

    pub fn set_held(self: Pin<&mut Self>, json: &QString) -> bool {
        set_held(&json.to_string())
    }

    pub fn new_held_id(self: Pin<&mut Self>) -> QString {
        QString::from(api::outbox::new_client_message_id().as_str())
    }

    pub fn send_next_as(self: Pin<&mut Self>, chat_id: &QString, id: &QString) {
        crate::held::preset_client_message_id(&chat_id.to_string(), &id.to_string());
    }

    pub fn missing_files(self: Pin<&mut Self>, id: &QString, paths_json: &QString) -> QString {
        let paths: Vec<String> = serde_json::from_str(&paths_json.to_string()).unwrap_or_default();
        let gone = held_files_missing(&id.to_string(), &paths);
        QString::from(json!(gone).to_string().as_str())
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
                let mut j = json!({
                    "text": d.text, "html": html, "media": media,
                    "editHtml": edit_html, "editMedia": edit_media,
                    "conflict": d.conflict.as_ref().map(|c| json!({
                        "text": c.text, "editHtml": c.edit_html, "editMedia": c.edit_media, "time": c.time,
                    })),
                });
                // A message that couldn't go, back as at Send (0.6.1): in the
                // box's own HTML until the box saves it, its send options
                // kept through those saves.
                if d.qt_html {
                    j["qtHtml"] = true.into();
                }
                if d.quote.is_some()
                    || d.schedule_ms > 0
                    || !d.importance.is_empty()
                    || d.post.is_some()
                {
                    // (As the chat's meeting allows: the box shows it.)
                    j["quote"] = identity_mask::shown_quote(
                        draft_boxes::draft_chat(&id),
                        &json!(d.quote),
                    );
                    j["scheduleAt"] = d.schedule_ms.into();
                    j["importance"] = d.importance.clone().into();
                    j["post"] = json!(d.post);
                }
                j.to_string()
            })
            .unwrap_or_default();
        QString::from(json.as_str())
    }

    /// The drafts list for Quick views > Drafts, newest first.
    /// The drafts read from disk go (another account's, gone from disk
    /// too): read again when next asked for.
    pub(super) fn forget_kept_drafts(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().drafts = None;
        self.publish_drafts();
    }

    pub(super) fn publish_drafts(mut self: Pin<&mut Self>) {
        let mut list: Vec<(String, String, u64)> = self
            .as_mut()
            .drafts_mut()
            .iter()
            // (A post's fields alone, no text yet: its channel's box only.)
            .filter(|(_, d)| !post_fields_only(d))
            .map(|(id, d)| (id.clone(), draft_preview(&d.text), d.time))
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.2));
        let chats = &self.rust().chats;
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let json: Vec<serde_json::Value> = list
            .into_iter()
            .map(|(id, text, t)| {
                let chat = draft_boxes::draft_chat(&id);
                let (name, peer) = draft_row_name(chat, chats, &teams);
                json!({
                    "id": id,
                    // (Its chat, and whether it is in that chat's own
                    // window: the row opens that window, TASK-1112.)
                    "chat": chat,
                    "window": draft_boxes::is_window_key(&id),
                    "name": name,
                    "peerMri": peer,
                    "text": text,
                    "time": t,
                })
            })
            .collect();
        let text = serde_json::to_string(&json).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_drafts_json(QString::from(text.as_str()));
    }

    pub fn load_message_action_usage(self: Pin<&mut Self>) {
        if core_personal_account() {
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
        if id.is_empty() || core_personal_account() {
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

    pub fn create_group_chat(
        mut self: Pin<&mut Self>,
        oids: &QString,
        topic: &QString,
        first_message: &QString,
    ) {
        let Some(me) = teams_cli::config::Config::of_window()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            self.as_mut().answer_new_chat(
                &oids.to_string(),
                NewChatAnswer::Failed(String::new()),
                "",
            );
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
        with_core(|b| b.set_busy(true));
        let asked = oids.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let answer = match TeamsClient::new().await {
                Ok(client) => made_group_chat(&client, &members, &topic, &text).await,
                Err(e) => NewChatAnswer::of(Err(e)),
            };
            let _ = qt.queue(move |mut this| {
                with_core(|b| b.set_busy(false));
                if let NewChatAnswer::Made(id) = &answer {
                    tracing::info!("group chat created");
                    // (Listed though nothing's been sent in it yet.)
                    api::note_chat_opened(id);
                }
                let name = if topic.trim().is_empty() {
                    tr("New group chat")
                } else {
                    topic
                };
                this.as_mut().answer_new_chat(&asked, answer, &name);
            });
        });
    }

    pub fn set_chat_hidden(mut self: Pin<&mut Self>, chat_id: &QString, hidden: bool) {
        let id = chat_id.to_string();
        // (Through a hold, as Teams', TASK-1179: hidden as of now, so what
        // is said while it waits lists the chat again.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Hide, &id, "");
        let at = waiting.at_ms();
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
        // (As Mute's: yours from now, against earlier wakes.)
        let session = teams_cli::auth::session();
        api::meeting_wake::own_act(session, &id, api::meeting_wake::Field::Hidden, at);
        self.as_mut().publish_chats();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let id = &id;
                async move { api::msgactions::set_chat_hidden(&client, id, hidden, at).await }
            })
            .await;
            if result.is_err() {
                api::meeting_wake::own_act_failed(
                    session,
                    &id,
                    api::meeting_wake::Field::Hidden,
                    at,
                );
            }
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("hide chat failed: {}", short_error(e));
                }
                // (Not hidden or unhidden: says so; the list read back just
                // below shows what the service has, TASK-1013.)
                let what = crate::failed_actions::Shown::ChatHidden(hidden);
                if let Some(line) = crate::failed_actions::after_shown(what, &result, &short_error)
                {
                    core_status(QString::from(line.as_str()));
                }
                this.as_mut().reload_chats_soon(true);
            });
        });
    }

    pub fn remove_chat_history(mut self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        // (Through a hold, as Teams', TASK-1179: the history up to now,
        // whatever comes while it waits; Codex on #1155.)
        let waiting = self.waiting_action(crate::user_actions::Kind::ClearHistory, &id, "");
        let at = waiting.at_ms();
        self.as_mut().chat_removed(chat_id.clone());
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
            let result = crate::user_actions::run_as(waiting, |client| {
                let id = &id;
                async move { api::msgactions::clear_chat_history(&client, id, at).await }
            })
            .await;
            // (Removed: what is kept of its messages goes too. On a failed
            // removal nothing does.)
            if result.is_ok() {
                forget_removed_history(&id, at);
            }
            let _ = qt.queue(move |mut this| {
                match &result {
                    // (Open again since, as after a message that came while
                    // it waited: read again, without what was removed.)
                    Ok(()) => this.as_mut().reload_where(&id),
                    Err(e) => {
                        tracing::warn!("remove chat history failed: {}", short_error(e));
                        core_toast(
                            &tr("Something went wrong on our end. Please try again."),
                            "error",
                        );
                    }
                }
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn leave_chat(self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = self.waiting_action(crate::user_actions::Kind::Leave, &id, "");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let id = &id;
                async move {
                    let me = client.self_mri().context("not signed in")?;
                    api::msgactions::leave_chat(&client, id, &me).await
                }
            })
            .await;
            let _ = qt.queue(move |mut this| match result {
                // Teams keeps a chat you left in your list ("This chat will
                // stay in your list"), read-only; its roster no longer has you.
                Ok(()) => {
                    this.as_mut().reload_chats();
                    if this.rust().current_chat_id.to_string() == id {
                        this.as_mut().load_chat_members();
                    }
                    this.as_mut().chat_left(QString::from(id.as_str()));
                }
                Err(e) => {
                    tracing::warn!("leave chat failed: {}", short_error(&e));
                    core_toast(&tr("Unable to leave the chat"), "error");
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

    pub fn community_action(self: Pin<&mut Self>, action: &QString, id: &QString) {
        let id = id.to_string();
        let list: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        let Some(c) = list.iter().find(|c| c["id"].as_str() == Some(id.as_str())) else {
            return;
        };
        let text = |k: &str| c[k].as_str().unwrap_or_default().to_string();
        let action = action.to_string();
        if action == "hide" || action == "leave" {
            let leave = action == "leave";
            let qt = self.qt_thread();
            runtime().spawn(async move {
                let result = async {
                    api::community_unfollow_or_leave(&TeamsClient::new().await?, &id, leave).await
                }
                .await;
                match result {
                    Ok(list) => {
                        let _ = qt.queue(move |mut this| {
                            let text = serde_json::to_string(&list).unwrap_or_default();
                            this.as_mut()
                                .set_communities_json(QString::from(text.as_str()));
                        });
                    }
                    Err(e) => tracing::warn!("community {action}: {}", short_error(&e)),
                }
            });
            return;
        }
        if action == "link" {
            // Teams puts the link and its HTML (no toast).
            let url = api::community_link(&id, &text("community_id"));
            let html = api::msgactions::copy_link_html(
                &url,
                &api::community_link_text(&text("name")),
                false,
            );
            if let (Ok(u), Ok(h)) = (std::ffi::CString::new(url), std::ffi::CString::new(html)) {
                // SAFETY: two NUL-terminated strings, copied by Qt before returning.
                unsafe { ost_set_clipboard(u.as_ptr(), h.as_ptr()) };
            }
        }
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
        // So do a section's View, Sort and Display, and a slice's Show.
        if action == "update" || action == "slice" {
            let mut next = current.clone();
            if let Some(f) = next.folders.iter_mut().find(|f| f.id == arg(&args, "id")) {
                if let Some(v) = args.get("sort").and_then(|v| v.as_str()) {
                    f.sort = v.to_string();
                }
                if let Some(v) = args.get("view").and_then(|v| v.as_str()) {
                    f.view = v.to_string();
                }
                if let Some(v) = args.get("hierarchical").and_then(|v| v.as_bool()) {
                    f.hierarchical = v;
                }
                if action == "slice" {
                    let item = arg(&args, "item");
                    let gesture = arg(&args, "gesture");
                    let nav = args.get("firstNav").and_then(|v| v.as_i64());
                    match f.slices.iter_mut().find(|x| x.id == item) {
                        Some(x) => {
                            x.gesture = gesture;
                            if let Some(t) = nav {
                                x.first_nav = t;
                            }
                        }
                        None => f.slices.push(api::folders::SliceItem {
                            id: item,
                            gesture,
                            first_seen: 0,
                            first_nav: nav.unwrap_or(0),
                        }),
                    }
                }
            }
            let text = serde_json::to_string(&next).unwrap_or_default();
            self.as_mut().rust_mut().folders = next;
            self.as_mut().set_folders_json(QString::from(text.as_str()));
        }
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
                            args.get("emoji").and_then(|e| e.as_str()),
                        )
                        .await
                    }
                    "rename" => {
                        let f = find(&a("id")).context("No such section")?;
                        // (The icon only when the dialog changed it: "" takes it off.)
                        folders::rename(
                            &client,
                            version,
                            &f,
                            &a("name"),
                            args.get("emoji").and_then(|e| e.as_str()),
                        )
                        .await
                    }
                    "delete" => folders::delete(&client, version, &a("id")).await,
                    "move" => {
                        let from = a("from");
                        let index = args.get("index").and_then(|v| v.as_i64()).unwrap_or(0);
                        folders::move_item_at(
                            &client,
                            version,
                            &a("item"),
                            &a("to"),
                            (!from.is_empty()).then_some(from.as_str()),
                            index,
                        )
                        .await
                    }
                    // At the end, no index (a community's Move to section).
                    "add" => {
                        let from = a("from");
                        folders::add_item(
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
                    // The sections' order (a section header dragged).
                    "reorder-sections" => {
                        // The server's whole order: folders OST doesn't show
                        // (meeting chats, muted, …) too.
                        let all: Vec<String> = if current.order.is_empty() {
                            current
                                .folders
                                .iter()
                                .map(|f| f.id.clone())
                                .filter(|id| !id.is_empty())
                                .collect()
                        } else {
                            current.order.clone()
                        };
                        folders::reorder_folders(
                            &client,
                            version,
                            &folders::full_folder_order(&all, &order),
                        )
                        .await
                    }
                    "update" => {
                        let f = find(&a("id")).context("No such section")?;
                        folders::update_folder(
                            &client,
                            version,
                            &f,
                            args.get("sort").and_then(|v| v.as_str()),
                            args.get("view").and_then(|v| v.as_str()),
                            args.get("hierarchical").and_then(|v| v.as_bool()),
                        )
                        .await
                    }
                    "slice" => {
                        folders::set_slice_gesture(
                            &client,
                            version,
                            &a("id"),
                            &a("item"),
                            &a("gesture"),
                            args.get("firstNav").and_then(|v| v.as_i64()),
                        )
                        .await
                    }
                    _ => anyhow::bail!("Unknown section action"),
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("section action failed: {}", short_error(e));
                    let text = format!("{e:#}");
                    if let Some(code) = ["MaxFolderThreshold", "MaxItemsPerFolderThreshold"]
                        .into_iter()
                        .find(|c| text.contains(c))
                    {
                        let n = this
                            .rust()
                            .folder_limit
                            .to_string()
                            .split('|')
                            .next()
                            .and_then(|n| n.parse::<u32>().ok())
                            .unwrap_or(0)
                            + 1;
                        this.as_mut()
                            .set_folder_limit(QString::from(format!("{n}|{code}").as_str()));
                    }
                }
                // The server's state wins (and the next change needs its version).
                this.as_mut().folders_load();
            });
        });
    }

    /// The team `moved` put where `thread_ids` has it: shown at once, and
    /// saved as a move in the order the service has now (TASK-0883), one
    /// move after another. A move that can't be saved is said, and the
    /// order goes back to the last one saved.
    pub fn reorder_teams(mut self: Pin<&mut Self>, thread_ids: &QString, moved: &QString) {
        let order: Vec<String> = serde_json::from_str(&thread_ids.to_string()).unwrap_or_default();
        if order.is_empty() {
            return;
        }
        let before = chat_logic::team_ids(&teams_value(&self.rust().teams_json));
        // Shown at once (Teams' optimistic update), the rest after them.
        self.as_mut().show_teams_order(&order);
        let shown = chat_logic::team_ids(&teams_value(&self.rust().teams_json));
        let first = team_moves().add(
            before,
            chat_logic::TeamMove {
                session: teams_cli::auth::session(),
                shown,
                moved: moved.to_string(),
            },
        );
        // (One being saved: this one goes after it.)
        let Some(first) = first else { return };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut next = Some(first);
            while let Some(m) = next.take() {
                let result = async {
                    let client = TeamsClient::new().await?;
                    anyhow::ensure!(client.session() == m.session, "the sign-in has ended");
                    api::teams::move_team(&client, &m.shown, &m.moved).await
                }
                .await;
                match &result {
                    Ok(_) => tracing::info!("team order saved"),
                    Err(e) => tracing::warn!("team order failed: {}", short_error(e)),
                }
                let failed = result.is_err();
                let show;
                (show, next) = team_moves().ended(m.session, result.ok());
                let _ = qt.queue(move |mut this| {
                    // (Not in another account's window.)
                    if teams_cli::auth::session() != m.session {
                        return;
                    }
                    if failed {
                        // (Teams' words and its 5 s: 26334's ReorderTeam.)
                        let text = tr("We couldn't reorder the teams. Please try again.");
                        with_core(|b| b.toast_for(&text, "error", 5000));
                    }
                    if let Some(order) = show {
                        this.as_mut().show_teams_order(&order);
                    }
                });
            }
        });
    }

    /// The teams list in `order` (thread ids), the rest after them.
    fn show_teams_order(mut self: Pin<&mut Self>, order: &[String]) {
        let mut teams = teams_value(&self.rust().teams_json);
        chat_logic::sort_teams(&mut teams, order);
        self.as_mut()
            .set_teams_json(QString::from(teams.to_string().as_str()));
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
        // The team's thread id and the channel's facts, from the list.
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        if !channel_action_reaches(&op, &channel, &teams) {
            tracing::warn!("channel {op}: not a team's or channel's thread");
            return;
        }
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
        // Tags: a private or shared channel's own (Teams' tags in private and
        // shared channels, enableTagsInPrivateChannels / ...SharedChannels:
        // scoped to the channel's thread); a team's otherwise.
        let tag_thread = team_entry["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| {
                c["id"].as_str() == Some(channel.as_str())
                    && c["channel_type"].as_u64().unwrap_or(0) != 0
            })
            .map(|_| channel.clone())
            .unwrap_or_else(|| team_thread.clone());
        if op == "copy-link" || op == "team-link" {
            let tenant = teams_cli::config::Config::of_window()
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
                let _ = self;
                core_toast(&tr("Copied to clipboard"), "success");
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
                    // Leave channel (a private or shared channel's menu).
                    "leave-channel" => {
                        api::channels::leave_channel(&client, &team_thread, &team, &channel).await?;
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
                    // A team folded or unfolded in the list (its General
                    // channel's thread is the team's): "true" / "false".
                    "team-collapsed" => {
                        api::channels::set_team_collapsed(&client, &channel, arg == "true").await?;
                        Ok(json!({ "collapsed": arg == "true" }))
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
                        let people = chat_logic::reportable_people(&members);
                        Ok(serde_json::json!({ "title": m.subject, "start": m.start, "organizer": organizer, "ical": m.ical_uid, "people": people }))
                    }
                    // Quick views ▸ Saved and Followed threads (Teams'
                    // 48:saved / 48:threads); unsave {thread, chain, message};
                    // unfollow {thread, chain}.
                    "quick-saved" => super::kept_start::saved_answer(&client, &arg).await,
                    "quick-followed" => super::kept_start::followed_answer(&client).await,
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
                        // (A person's own change: it waits out a hold, TASK-1179.)
                        let (thread, chain, message) = (f("thread"), f("chain"), f("message"));
                        let w = crate::user_actions::mine(crate::user_actions::Kind::Save, &thread, &message);
                        crate::user_actions::run_as(w, |client| {
                            let (thread, chain, message) = (&thread, &chain, &message);
                            async move { api::msgactions::set_saved(&client, thread, chain, message, false).await }
                        })
                        .await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Quick views ▸ Mentions (Teams' 48:mentions); read
                    // {record, activity, read}: the record's isread and its
                    // Activity record's, as Teams keeps them in step.
                    "quick-mentions" => super::kept_start::mentions_answer(&client).await,
                    "quick-mention-read" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::quick_views::set_mention_read(&client, &f("record"), &f("activity"), a["read"].as_bool().unwrap_or(true)).await?;
                        Ok(serde_json::json!({ "record": f("record"), "read": a["read"] }))
                    }
                    "quick-unfollow" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        // (A person's own change: it waits out a hold, TASK-1179.)
                        let (thread, chain) = (f("thread"), f("chain"));
                        let w = crate::user_actions::mine(crate::user_actions::Kind::Follow, &thread, &chain);
                        crate::user_actions::run_as(w, |client| {
                            let (thread, chain) = (&thread, &chain);
                            async move { api::msgactions::set_following(&client, thread, chain, false).await }
                        })
                        .await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A chat's Manage apps: its installed apps with names,
                    // publishers and pictures from their definitions.
                    "chat-apps" | "channel-apps" => {
                        // A private or shared channel's own apps (Manage
                        // channel ▸ Apps, TASK-0640), else a chat's.
                        let ents = if op == "channel-apps" {
                            api::store_content::private_channel_apps(&client, &channel).await?
                        } else {
                            api::store_content::chat_apps(&client, &channel).await?
                        };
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
                        let list = api::teams::tag_list(&client, &tag_thread).await?;
                        Ok(json!(list))
                    }
                    // arg: the tag id, or {tag, req} → its people.
                    "tag-members" => {
                        let (tag, _) = tag_members_arg(&arg);
                        let mris = api::teams::tag_members(&client, &tag_thread, &tag).await?;
                        let people = api::teams::tag_people(&client, &mris).await;
                        Ok(json!({ "tag": tag, "people": people }))
                    }
                    "tag-member-search" => {
                        let people = api::channels::search_team_members(&client, &tag_thread, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": people }))
                    }
                    // arg {name, description, members}.
                    "tag-create" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        let members: Vec<String> = a["members"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        api::teams::create_tag(&client, &tag_thread, a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default(), &members).await?;
                        Ok(json!({ "name": a["name"] }))
                    }
                    // arg {id, version, name, description}.
                    "tag-update" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        api::teams::update_tag(&client, &tag_thread, a["id"].as_str().unwrap_or_default(), a["version"].as_u64().unwrap_or(0), a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default()).await?;
                        Ok(json!({ "id": a["id"] }))
                    }
                    "tag-delete" | "tag-restore" => {
                        api::teams::delete_tag(&client, &tag_thread, arg.trim(), op == "tag-restore").await?;
                        Ok(json!({ "id": arg }))
                    }
                    // arg {id, name, members}.
                    "tag-add-members" | "tag-remove-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        let members: Vec<String> = a["members"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        api::teams::change_tag_members(&client, &tag_thread, a["id"].as_str().unwrap_or_default(), a["name"].as_str().unwrap_or_default(), &members, op == "tag-add-members").await?;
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
                    // {groupId}, join with a code {code}, a team as the
                    // join dialog shows it {groupId}.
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
                    "team-join-info" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let g = a["groupId"].as_str().unwrap_or_default();
                        Ok(serde_json::to_value(api::team_create::join_info(&client, g).await?)?)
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
                // (A saved count that still stands has an answer of its own.)
                let name = super::kept_start::answer_name(&op, &result);
                let outcome = channel_action_outcome(name, &channel, &arg, &result).to_string();
                let shown = QString::from(channel_answer_shown(&channel, &outcome).as_str());
                // (Kept as made, for a masking change: Codex.)
                this.as_mut().rust_mut().channel_result_raw = (channel.clone(), outcome);
                this.as_mut().set_channel_action_result(shown); // identity_mask: masked above
                if result.is_ok() && op == "team-picture" {
                    with_core(|b| b.forget_photos(&format!("team:{team}")));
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
                // Priority access or Notify when available changed: the
                // toast rule and the followed presence follow.
                if result.is_ok()
                    && matches!(op.as_str(), "notify-on" | "notify-off" | "people-list-add" | "people-list-remove")
                {
                    this.as_mut().load_presence_lists();
                }
                if op.starts_with("chat-notify") {
                    if op != "chat-notify-load" {
                        this.as_mut().reload_chats();
                    }
                    return;
                }
                if !matches!(op.as_str(), "notify-load" | "email" | "email-senders" | "email-remove" | "posts-at-top" | "posts-at-bottom" | "moderation-load" | "moderation" | "channel-settings-load" | "channel-settings" | "moderator-search" | "moderators" | "team-members-load" | "add-member-search" | "group-people" | "add-members" | "tags-load" | "tag-members" | "tag-member-search" | "tag-create" | "tag-update" | "tag-delete" | "tag-restore" | "tag-add-members" | "tag-remove-members" | "team-roster" | "team-membership" | "join-requests" | "join-answer" | "team-settings-load" | "team-settings" | "team-tag-settings" | "team-code" | "team-apps" | "team-app-remove" | "team-webhook" | "channel-add-members" | "analytics" | "cross-team-analytics" | "invitations" | "chat-apps" | "channel-apps" | "chat-app-remove" | "meeting-chat-report-info" | "notify-tagged" | "notify-on" | "notify-off" | "people-list" | "people-list-add" | "people-list-remove" | "quick-saved" | "quick-followed" | "quick-mentions" | "quick-mention-read" | "quick-unsave" | "quick-unfollow" | "team-templates" | "team-template" | "my-groups" | "teams-suggested" | "teams-find" | "channel-meetings" | "channel-audience" | "channel-organizers") {
                    this.as_mut().load_teams();
                }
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
        let channel_ids = chat_logic::team_channel_ids(&teams);
        let unread =
            chat_logic::with_unread_channels(self.rust().unread.iter().cloned().collect(), &teams);
        let ids = mark_all_targets(&app_type, &unread, &channel_ids);
        // Communities: All, the Teams list's All and All communities mark
        // the unread ones read too (Teams' markAsReadEngageCommunity each).
        let mut communities: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        let community_ids: Vec<String> = if marks_communities(&app_type) {
            chat_logic::unread_community_ids(&communities)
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
        if chat_logic::clear_channel_unread(&mut teams, &ids) {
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

    pub fn banner_reply(self: Pin<&mut Self>, chat_id: &QString, text: &QString) {
        // (Its text alone: nothing the compose boxes set goes with it.)
        let Some(o) = self
            .rust()
            .banner_outgoing(&chat_id.to_string(), &text.to_string())
        else {
            return;
        };
        self.submit_outgoing(o);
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
        // (Through a hold, as Teams', TASK-1179.)
        let waiting = crate::user_actions::press(
            self.waiting_of(crate::user_actions::Kind::Reaction, &chat, &message)
                .map(|w| w.reaction(&key, true)),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = crate::user_actions::run_as(waiting, |client| {
                let (chat, message, key) = (&chat, &message, &key);
                async move {
                    let wire = api::emoticons::server_key(key);
                    api::messages::set_reaction(&client, chat, message, wire, true).await
                }
            })
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&chat),
                Err(e) if api::client::user_action::stopped(&e) => {}
                Err(e) => {
                    tracing::warn!("reaction from a notification not sent: {}", short_error(&e));
                    // (The overlay played: the status line says it didn't
                    // go, TASK-1013.)
                    let text = crate::failed_actions::reaction_not_sent(true, &e, &short_error);
                    core_status(QString::from(text.as_str()));
                }
            });
        });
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
                    QString::from(chat.as_str()),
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
                            QString::from(chat.as_str()),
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

    /// Remove a message's link preview, by the message's id: the preview as
    /// stored, not as the view shows it (TASK-0642).
    pub fn remove_url_preview(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        // (In the chat the message shows in: a pop-out's or a thread
        // pane's too, as message_action finds it; Codex.)
        let chat = self.chat_of(&id);
        let Some(preview) = self
            .stored_message(&chat, &id)
            .and_then(|m| m.url_preview.clone())
        else {
            return;
        };
        let message_id = id.clone();
        self.message_action(
            &message_id,
            crate::user_actions::Kind::RemovePreview,
            move |client, chat| {
                let (id, preview) = (id.clone(), preview.clone());
                Box::pin(async move {
                    api::url_preview::remove_from_message(&client, &chat, &id, &preview).await
                })
            },
        );
    }

    pub fn send_files(mut self: Pin<&mut Self>, paths: &QString, text: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        // (What the box set goes with this message, and with no other.)
        let (quote, with) = self.as_mut().rust_mut().take_files_with();
        // (A quote goes only in the files message's HTML, before its text:
        // 0.6.4 dropped it here. The box sends those as filesHtml.)
        let rich = quote.map(|q| FilesText {
            html: plain_files_html(&text.to_string()),
            media: Vec::new(),
            quote: Some(q),
        });
        self.send_files_in(chat_id.clone(), chat_id, paths, text, rich, with);
    }

    pub fn load_bot_messaging(self: Pin<&mut Self>, chat_id: &QString, bot: &QString) {
        let (chat, bot) = (chat_id.to_string(), bot.to_string());
        if !bot.starts_with("28:") {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let quiet = match TeamsClient::new().await {
                Ok(client) => api::app_details::bot_is_notification_only(&client, &bot)
                    .await
                    .unwrap_or(false),
                Err(_) => false,
            };
            let _ = qt.queue(move |this| {
                this.bot_messaging_known(QString::from(chat.as_str()), quiet);
            });
        });
    }

    pub fn is_group_thread(&self, chat_id: &QString) -> bool {
        is_group_thread(&chat_id.to_string())
    }

    pub fn has_group_picture(&self, chat_id: &QString) -> bool {
        api::thread_picture(&chat_id.to_string()).is_some()
    }

    pub fn set_group_picture(self: Pin<&mut Self>, chat_id: &QString, source: &QString) {
        let (chat, source) = (chat_id.to_string(), source.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // The members' merged picture again: the chat's own goes.
                if source == "default" {
                    return api::directory::remove_group_picture(&client, &chat).await;
                }
                let png = if let Some(name) = source.strip_prefix("preset:") {
                    let url = api::directory::group_picture_preset_url(name)
                        .context("Not one of Teams' pictures")?;
                    let resp = client.http().get(&url).send().await?;
                    anyhow::ensure!(resp.status().is_success(), "Picture not found");
                    resp.bytes().await?.to_vec()
                } else if let Some(id) = source.strip_prefix("emoji:") {
                    // Teams' emoticon at 100 px (Teams web 2026-12-09).
                    anyhow::ensure!(
                        !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
                        "Not an emoticon"
                    );
                    let url = format!(
                        "https://statics.teams.cdn.office.net/evergreen-assets/personal-expressions/v2/assets/emoticons/{id}/default/100_f.png"
                    );
                    let resp = client.http().get(&url).send().await?;
                    anyhow::ensure!(resp.status().is_success(), "Emoticon not found");
                    resp.bytes().await?.to_vec()
                } else if let Some(path) = source.strip_prefix("file:") {
                    let bytes = tokio::fs::read(path)
                        .await
                        .context("Cannot read the picture")?;
                    anyhow::ensure!(
                        bytes.len() <= 4 * 1024 * 1024,
                        "The picture is larger than 4 MB"
                    );
                    anyhow::ensure!(api::emoticons::is_raster(&bytes), "Not a picture");
                    bytes
                } else {
                    anyhow::bail!("No picture")
                };
                let own = source.starts_with("file:");
                api::directory::set_group_picture(&client, &chat, png, own).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let error = match &result {
                    Ok(()) => String::new(),
                    Err(e) => {
                        tracing::warn!("group picture not saved: {}", short_error(e));
                        short_error(e)
                    }
                };
                if result.is_ok() {
                    // (Read again: the chat's thread now names its picture.)
                    with_core(|b| b.forget_photos(&format!("chat:{chat}")));
                }
                this.as_mut().group_picture_saved(
                    QString::from(chat.as_str()),
                    QString::from(error.as_str()),
                );
            });
        });
    }

    pub fn start_attach_upload(self: Pin<&mut Self>, chat_id: &QString, path: &QString) {
        let (chat, path) = (chat_id.to_string(), local_attach_path(&path.to_string()));
        if chat.is_empty() || path.is_empty() {
            return;
        }
        let key = (chat.clone(), path.clone());
        let upload_id = next_attach_upload_id();
        // (One that failed is tried again.)
        if attach_uploads()
            .lock()
            .unwrap()
            .get(&key)
            .is_some_and(|u| u.error.is_empty())
        {
            return;
        }
        attach_uploads().lock().unwrap().insert(
            key.clone(),
            AttachUpload {
                id: upload_id,
                ..Default::default()
            },
        );
        publish_attach_uploads();
        let task_key = key.clone();
        // (A refused sign-in's restart waits for it, TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Upload);
        let handle = runtime().spawn(async move {
            let _held = held;
            let watch_key = task_key.clone();
            let progress: std::sync::Arc<dyn Fn(u64, u64) + Send + Sync> =
                std::sync::Arc::new(move |done: u64, total: u64| {
                    let changed = match attach_uploads().lock().unwrap().get_mut(&watch_key) {
                        Some(u) if u.id == upload_id => note_attach_progress(u, done, total),
                        _ => false,
                    };
                    if changed {
                        publish_attach_uploads();
                    }
                });
            let result = api::files::UPLOAD_PROGRESS
                .scope(progress, async {
                    let client = TeamsClient::new().await?;
                    api::files::upload_for_chat(
                        &client,
                        &task_key.0,
                        std::path::Path::new(&task_key.1),
                    )
                    .await
                })
                .await;
            // (Removed while it finished, or attached again since as a new
            // upload: the file goes back.)
            let orphan = {
                let mut store = attach_uploads().lock().unwrap();
                match (
                    store.get_mut(&task_key).filter(|u| u.id == upload_id),
                    result,
                ) {
                    (Some(u), Ok(record)) => {
                        u.task = None;
                        u.progress = 1.0;
                        u.record = Some(record);
                        None
                    }
                    (Some(u), Err(e)) => {
                        u.task = None;
                        u.error = short_error(&e);
                        None
                    }
                    (None, Ok(record)) => Some(record),
                    (None, Err(_)) => None,
                }
            };
            match orphan {
                Some(record) => {
                    if let Ok(client) = TeamsClient::new().await {
                        let _ = api::files::recycle_uploaded(&client, &record).await;
                    }
                }
                None => publish_attach_uploads(),
            }
        });
        if let Some(u) = attach_uploads().lock().unwrap().get_mut(&key)
            && u.id == upload_id
        {
            u.task = Some(handle.abort_handle());
        }
    }

    pub fn cancel_attach_upload(self: Pin<&mut Self>, chat_id: &QString, path: &QString) {
        let key = (chat_id.to_string(), local_attach_path(&path.to_string()));
        let Some(u) = attach_uploads().lock().unwrap().remove(&key) else {
            return;
        };
        publish_attach_uploads();
        // Stopped while its last request can't have started; else the
        // file exists or is being made, and the task finishes, finds its
        // entry gone and recycles it (an abort then would leave it there).
        // A channel's upload makes its file first (channel_upload's stub),
        // so it always finishes and is recycled.
        // (The uploader's exact byte count: the bar's whole percent steps
        // can lag a finished chunk, Codex on #354.)
        let size = if u.total > 0 {
            u.total
        } else {
            std::fs::metadata(&key.1).map(|m| m.len()).unwrap_or(0)
        };
        if let Some(t) = u.task
            && api::channel_upload::channel_of(&key.0).is_none()
            && api::files::upload_can_stop(size, u.done)
        {
            t.abort();
        }
        if let Some(record) = u.record {
            runtime().spawn(async move {
                if let Ok(client) = TeamsClient::new().await
                    && let Err(e) = api::files::recycle_uploaded(&client, &record).await
                {
                    tracing::warn!("removed attachment not recycled: {}", short_error(&e));
                }
            });
        }
    }

    pub fn send_files_html(
        mut self: Pin<&mut Self>,
        paths: &QString,
        editor_html: &QString,
        media_json: &QString,
    ) {
        let chat_id = self.rust().current_chat_id.to_string();
        let media = crate::compose_pictures::read(&media_json.to_string());
        // (What the box set goes with this message, its quote too, and with
        // no other: 0.6.1, a quote left set went with the next quick reply.)
        let (quote, with) = self.as_mut().rust_mut().take_files_with();
        self.send_chat_files_html_as(
            chat_id,
            paths.to_string(),
            FilesText {
                html: editor_html.to_string(),
                media,
                quote,
            },
            with,
            teams_cli::auth::session(),
        );
    }

    /// A chat's message with files and its box's HTML (`text`): its
    /// pasted pictures and captioned stickers uploaded first, as a
    /// thread reply's are (send_thread_files_html_as), then sent with the
    /// files; its emoticons, GIFs and stickers go in its HTML. (0.6.4: the
    /// main window's went without any picture, and a chat window's with
    /// plain text only.) Pictures that can't upload: the message is back
    /// in its box (or its chat's kept draft) with its files.
    pub(super) fn send_chat_files_html_as(
        mut self: Pin<&mut Self>,
        chat: String,
        paths: String,
        text: FilesText,
        with: FilesWith,
        session: u64,
    ) {
        // (Signed in again since Send: nothing of it goes under the other
        // account.)
        if session_changed(session, &text.media) {
            return;
        }
        let waiting = (chat.clone(), paths.clone(), text.clone(), with.clone());
        // (Back only under the account it was sent under.)
        let back = (
            chat.clone(),
            paths.clone(),
            text.clone(),
            with.clone(),
            session,
        );
        let held = crate::held::preset_for(&chat);
        if self.as_mut().upload_compose_pictures_or(
            chat.clone(),
            text.media.clone(),
            &text.html,
            move |this, media| {
                let (chat, paths, text, with) = waiting;
                this.send_chat_files_html_as(
                    chat,
                    paths,
                    FilesText { media, ..text },
                    with,
                    session,
                );
            },
            move |mut this| {
                let (chat, paths, text, with, session) = back;
                let mut draft = pictures_failed_files_draft(&paths, &text, &with.importance);
                with.onto(&mut draft);
                let _ = this.as_mut().give_back_to(RichBack {
                    chat,
                    open: false,
                    own_window: with.own_window,
                    session,
                    clip: serde_json::Value::Null,
                    clip_files: Vec::new(),
                    draft,
                    loop_as_link: false,
                });
                this.held_let_go(held, session);
            },
        ) {
            return;
        }
        // (Its pictures' references are this message's, never the next's.)
        let mut with = with;
        with.pictures = self.as_mut().rust_mut().take_picture_refs();
        // (Its uploaded pictures' files go once it has: send_files_in.)
        self.send_files_in(
            chat.clone(),
            chat,
            &QString::from(paths.as_str()),
            &QString::default(),
            Some(text),
            with,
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
        if !self.is_channel_conversation(&channel)
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let thread = format!("{channel};messageid={root}");
        self.send_files_in(channel, thread, paths, text, None, FilesWith::default());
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
    ) -> QString {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if let Some(why) = self.thread_send_refusal(&channel, &root) {
            return QString::from(why.as_str());
        }
        let media = crate::compose_pictures::read(&media_json.to_string());
        // (Its delivery option and schedule, set just before, wait with it
        // through the pictures' upload.)
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        let schedule_ms = self.as_mut().rust_mut().next_schedule_ms.take();
        let with = FilesWith::timed(importance, schedule_ms);
        self.send_thread_files_html_as(
            channel,
            root,
            paths.to_string(),
            editor_html.to_string(),
            media,
            quote_json.to_string(),
            with,
            teams_cli::auth::session(),
        );
        QString::default()
    }

    /// [`Self::send_thread_files_html`] with what its box set taken.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn send_thread_files_html_as(
        mut self: Pin<&mut Self>,
        channel: String,
        root: String,
        paths_in: String,
        html_in: String,
        media: Vec<api::messages::ComposeMedia>,
        quote_in: String,
        with: FilesWith,
        session: u64,
    ) {
        // (Signed in again since Send: nothing of it goes under the other
        // account.)
        if session_changed(session, &media) {
            return;
        }
        let thread = format!("{channel};messageid={root}");
        let waiting = (
            channel.clone(),
            root.clone(),
            paths_in.clone(),
            html_in.clone(),
            quote_in.clone(),
            with.clone(),
        );
        // Pictures that can't upload: the reply is back in its box (or its
        // post's draft) with its files, nothing of it sent (0.6.4 lost it).
        let back = (
            thread.clone(),
            paths_in.clone(),
            FilesText {
                html: html_in.clone(),
                media: media.clone(),
                quote: serde_json::from_str(&quote_in).ok(),
            },
            with.clone(),
        );
        if self.as_mut().upload_compose_pictures_or(
            channel.clone(),
            media.clone(),
            &html_in,
            move |this, media| {
                let (channel, root, paths, html, quote, with) = waiting;
                this.send_thread_files_html_as(
                    channel, root, paths, html, media, quote, with, session,
                );
            },
            move |this| {
                let (thread, paths, text, with) = back;
                let mut draft = pictures_failed_files_draft(&paths, &text, &with.importance);
                with.onto(&mut draft);
                let _ = this.give_back_to(RichBack {
                    chat: thread,
                    open: false,
                    own_window: false,
                    session,
                    clip: serde_json::Value::Null,
                    clip_files: Vec::new(),
                    draft,
                    loop_as_link: false,
                });
            },
        ) {
            return;
        }
        // (Its pictures' references are this message's, never the next's.)
        let mut with = with;
        with.pictures = self.as_mut().rust_mut().take_picture_refs();
        // (Its uploaded pictures' files go once it has: send_files_in.)
        let quote_view = self.quote_from_view(&thread, &QString::from(quote_in.as_str()));
        self.send_files_in(
            channel,
            thread,
            &QString::from(paths_in.as_str()),
            &QString::default(),
            Some(FilesText {
                html: html_in,
                media,
                quote: quote_view,
            }),
            with,
        );
    }

    /// Upload `paths` for `chat_id`'s files and send them, with `text` and
    /// what its box set (`with`), to `conversation`: now, in other channels
    /// too, or at its time ([`FilesMessage`]).
    pub(super) fn send_files_in(
        self: Pin<&mut Self>,
        chat_id: String,
        conversation: String,
        paths: &QString,
        text: &QString,
        editor_html: Option<FilesText>,
        with: FilesWith,
    ) {
        let text = text.to_string();
        // (A held message's id, set for its Send: its item goes once the
        // files are posted, TASK-1083.)
        let held_id = crate::held::take_client_message_id(&chat_id)
            .or_else(|| crate::held::take_client_message_id(&conversation));
        // Formatted text (the compose box's HTML) goes as Teams HTML, with
        // its mentions and the delivery option set for this message (the
        // caller's: taken at Send, 0.6.1).
        // (A quoted message goes first, as Teams' reply with a quote.)
        let rich = editor_html
            .as_ref()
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
            // A file uploaded for an earlier try that didn't go: its
            // record as made then, not uploaded again (TASK-1014).
            Uploaded(serde_json::Value),
        }
        // (Each with its line, for the box it goes back to if it can't go.)
        let parts: Vec<(String, Part)> = crate::link_gate::file_lines(&paths.to_string())
            .filter_map(|l| {
                let part = if let Some(j) = l.strip_prefix("cloud:") {
                    serde_json::from_str(j).ok().map(Part::Cloud)?
                } else if let Some(j) = l.strip_prefix("reshare:") {
                    let v: serde_json::Value = serde_json::from_str(j).ok()?;
                    v["id"]
                        .as_str()
                        .filter(|i| !i.is_empty())
                        .map(|i| Part::Reshare(i.to_string()))?
                } else if let Some(j) = l.strip_prefix(UPLOADED_LINE) {
                    // (Changed since, or gone: uploaded again, as it is now.)
                    // (Its line then is its path: if this try fails too,
                    // the new upload's record comes back.)
                    let v: serde_json::Value = serde_json::from_str(j).ok()?;
                    match current_upload(&v) {
                        Some(record) => Part::Uploaded(record),
                        None => {
                            let path = v["path"].as_str()?;
                            return Some((
                                path.to_string(),
                                Part::Local(std::path::PathBuf::from(path)),
                            ));
                        }
                    }
                } else {
                    Part::Local(crate::link_gate::file_url_to_path(l))
                };
                Some((l.to_string(), part))
            })
            .collect();
        if chat_id.is_empty() || parts.is_empty() {
            return;
        }
        // Back where it was typed if it can't go (TASK-1014): its chat's
        // box or kept draft, under this sign-in only.
        let mut back = files_back_draft(&text, editor_html.as_ref(), &with.importance);
        with.onto(&mut back);
        let own_window = with.own_window;
        let session = teams_cli::auth::session();
        let lines: Vec<String> = parts.iter().map(|(l, _)| l.clone()).collect();
        // (A reply's pictures are uploaded already: their files go once it
        // has, else they're back in its box with it.)
        let pictures: Vec<api::messages::ComposeMedia> = editor_html
            .as_ref()
            .map(|t| t.media.clone())
            .unwrap_or_default();
        let mut message = FilesMessage::new(
            &self.rust().teams_json,
            &conversation,
            &text,
            rich,
            editor_html.as_ref().and_then(|t| t.quote.clone()),
            &with,
            session,
        );
        with_core(|b| b.set_busy(true));
        let names: Vec<String> = parts
            .iter()
            .filter_map(|(_, p)| match p {
                Part::Local(p) => p.file_name().and_then(|n| n.to_str()).map(str::to_string),
                Part::Cloud(_) | Part::Reshare(_) | Part::Uploaded(_) => None,
            })
            .collect();
        let shared: Vec<String> = parts
            .iter()
            .filter_map(|(_, p)| {
                if let Part::Cloud(f) = p {
                    Some(f.name.clone())
                } else {
                    None
                }
            })
            .collect();
        if !names.is_empty() {
            core_status(QString::from(
                tr("Uploading %1").replace("%1", &names.join(", ")).as_str(),
            ));
        }
        let uploaded: Vec<(std::path::PathBuf, serde_json::Value)> = parts
            .iter()
            .filter_map(|(_, p)| match p {
                Part::Local(p) => {
                    take_attach_record(&conversation, &chat_id, p).map(|r| (p.clone(), r))
                }
                _ => None,
            })
            .collect();
        // (A listed legacy channel's id doesn't say it's a channel.)
        let in_channel =
            self.is_channel_conversation(conversation.split(';').next().unwrap_or_default());
        let qt = self.qt_thread();
        // (A refusal's restart waits for it from the press until its answer
        // is shown or its message is back in its box: SEND_HOLD_MAX into
        // the wait at most, TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        runtime().spawn(async move {
            // The records made so far, and whether the message itself was
            // posted (its answer lost or not).
            let mut files = Vec::new();
            let mut stamps = Vec::new();
            let mut posted = false;
            let result = async {
                let client = TeamsClient::new().await?;
                for (line, p) in &parts {
                    message.still_ours()?;
                    // (Uploaded as it was attached, as Teams does.)
                    let up = match p {
                        Part::Local(p) => uploaded.iter().find(|(q, _)| q == p),
                        _ => None,
                    };
                    // (A held message's: only the file it was held with,
                    // asked of the one that's open, which is what's read.)
                    let opened = match (p, up, &held_id) {
                        (Part::Local(_), None, Some(id)) => Some(held_file_opened(id, line)?),
                        _ => None,
                    };
                    // (A file's size and time as it's uploaded.)
                    stamps.push(match (p, &opened) {
                        (Part::Local(_), Some(f)) => stamp_of(f.metadata()),
                        (Part::Local(p), None) => file_stamp(p),
                        _ => None,
                    });
                    files.push(match p {
                        Part::Local(p) => match up {
                            Some((_, record)) => record.clone(),
                            None => {
                                api::files::upload_opened_for_chat(&client, &chat_id, p, opened)
                                    .await?
                            }
                        },
                        Part::Uploaded(r) => r.clone(),
                        // (Below: nothing is shared before every upload
                        // is there.)
                        Part::Cloud(_) | Part::Reshare(_) => serde_json::Value::Null,
                    });
                }
                // Only now the files are shared with the chat, as Teams does
                // at Send (a channel post invites no one). One that can't be
                // shared stops the message, its uploads kept (TASK-1373).
                message.still_ours()?;
                api::files::share_with_chat(&client, &chat_id, &mut files).await?;
                for (i, (_, p)) in parts.iter().enumerate() {
                    message.still_ours()?;
                    match p {
                        Part::Cloud(f) => {
                            files[i] = api::cloud_attach::send_record_in(
                                &client,
                                &conversation,
                                f,
                                in_channel,
                            )
                            .await?;
                        }
                        Part::Reshare(id) => {
                            files[i] = api::personal_files::reshare_record(&client, id).await?;
                        }
                        Part::Local(_) | Part::Uploaded(_) => {}
                    }
                }
                message.send(&client, files.clone(), &mut posted).await
            }
            .await;
            let sent_to = chat_id.clone();
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run: the message shown, or back.)
                let _held = held;
                with_core(|b| b.set_busy(false));
                let e = match result {
                    Ok(()) => {
                        core_status(QString::default());
                        // (A held one is let go before its pictures' files
                        // are: one its held file still names stays.)
                        if let Some(id) = held_id {
                            this.as_mut().held_files_sent(QString::from(id.as_str()));
                        }
                        Self::remove_uploaded_pictures(&pictures);
                        this.as_mut().files_message_shown(&message, &sent_to);
                        // Teams' toast after sending a cloud file.
                        if let Some(name) = shared.first() {
                            core_toast(&tr("You've shared %1").replace("%1", name), "success");
                        }
                        return;
                    }
                    Err(e) => e,
                };
                // (Not its error's text: it can name a file.)
                tracing::warn!(
                    posted,
                    throttled = api::client::is_throttled(&e),
                    "message with files not sent"
                );
                // Back in its box (or its chat's kept draft) with its files,
                // those uploaded already as their records (TASK-1014).
                let mut draft = back;
                // (Not a held one's file that's gone or leads elsewhere now:
                // it's named, and stays with the held message.)
                let (lines, gone): (Vec<String>, Vec<String>) =
                    returned_file_lines(&lines, &files, &stamps)
                        .into_iter()
                        .partition(|l| match &held_id {
                            Some(id) if is_local_line(l) => held_file_stands(id, l),
                            _ => true,
                        });
                let names = file_line_names(&lines);
                let reply = is_reply_key(&conversation);
                // (A reply's draft opens with its post: a threads channel's
                // thread view keeps it, a posts channel's reply box takes it
                // when it opens empty.)
                let in_drafts = reply && returns_text(&draft);
                draft["files"] = json!(lines);
                let to = this.as_mut().give_back_to(RichBack {
                    chat: conversation,
                    open: false,
                    own_window,
                    session,
                    clip: serde_json::Value::Null,
                    clip_files: Vec::new(),
                    draft,
                    loop_as_link: false,
                });
                if let Some(id) = held_id {
                    this.as_mut()
                        .held_files_back(QString::from(id.as_str()), QString::from(to.place()));
                }
                let maybe_sent = files_may_have_gone(&e, posted);
                // (A lost answer: if it went after all, it shows.)
                if maybe_sent {
                    this.as_mut().files_message_shown(&message, &sent_to);
                }
                let names = message.names_to_say(to, names);
                // A full OneDrive: Teams free's compose banner.
                if api::personal_files::is_storage_full(&e) {
                    core_status(QString::default());
                    FILES.with(|f| {
                        // identity_mask: no people (the chat's id)
                        f.drive_action_done(
                            QString::from("personal-storage-full"),
                            QString::from(json!({ "chat": sent_to }).to_string().as_str()),
                            QString::default(),
                        )
                    });
                    return;
                }
                let why = Some(&e).filter(|_| gone.is_empty());
                let said = files_not_sent_text(to, reply, in_drafts, &names, maybe_sent, why);
                let told = message.with_gone_files(to, message.not_sent_words(to, said), &gone);
                core_status(QString::from(told.as_str()));
            });
        });
    }

    /// A files message that went, or may have: its chat's messages read
    /// again, or the scheduled ones.
    fn files_message_shown(self: Pin<&mut Self>, message: &FilesMessage, chat: &str) {
        if message.is_scheduled() {
            self.load_scheduled();
        } else {
            self.reload_where(chat);
        }
    }

    pub fn send_rich(self: Pin<&mut Self>, editor_html: &QString) {
        self.send_rich_media(editor_html, &QString::default());
    }

    /// Captioned stickers are pictures we drew, and pasted pictures are the
    /// clipboard's: they go to the media store (for `chat_id`) before the
    /// message. When the box holds any, they are uploaded and `then` runs
    /// with them resolved (Teams' amsreferences and BlurHash set for the
    /// next message), and this answers true; else false and the caller
    /// sends at once. When they couldn't upload, `failed` runs (after the
    /// status line says why): every caller gives its message back then (a
    /// way with none lost the message, 0.6.4); the pasted pictures stay on
    /// disk until all are up, for the message to go back to its box.
    pub(super) fn upload_compose_pictures_or<F, G>(
        self: Pin<&mut Self>,
        chat_id: String,
        mut media: Vec<api::messages::ComposeMedia>,
        html: &str,
        then: F,
        failed: G,
    ) -> bool
    where
        F: FnOnce(Pin<&mut Self>, Vec<api::messages::ComposeMedia>) + Send + 'static,
        G: FnOnce(Pin<&mut Self>) + Send + 'static,
    {
        let pending = |m: &api::messages::ComposeMedia| {
            (m.kind == "image" || m.kind == "pasted") && m.id.is_empty()
        };
        let qt = self.qt_thread();
        // A picture the box's HTML (`html`, as at Send) shows that wouldn't
        // go with it: nothing is sent, and the message is back whole, as
        // when a picture can't upload (after the box let go of it). Send
        // asked first (send_refusal); this is every way's own check.
        if api::messages::lost_pictures(html, &media) > 0 {
            let _ = qt.queue(move |mut this| {
                core_status(QString::from(picture_lost_text().as_str()));
                this.as_mut().picture_told(&chat_id, picture_lost_text());
                failed(this);
            });
            return true;
        }
        if !pictures_to_upload(&media) {
            return false;
        }
        // (A held message's id, set for its Send: the message goes once the
        // pictures are up, under that id still, TASK-1083.)
        let held_id = crate::held::take_client_message_id(&chat_id).map(|id| (chat_id.clone(), id));
        // A picture whose file is gone (removed since it was pasted): the
        // message is back whole with why, before anything goes.
        if let Some(why) = unreadable_picture(&media) {
            let _ = qt.queue(move |mut this| {
                core_status(QString::from(why.as_str()));
                this.as_mut().picture_told(&chat_id, why);
                failed(this);
            });
            return true;
        }
        // (The sign-in the pictures go under: their references are for a
        // message under it only.)
        let session = teams_cli::auth::session();
        // (A refusal's restart waits for it from the press until the
        // message goes on (`then`: the outbox, or a send holding the
        // restart itself) or is back in its box (`failed`): SEND_HOLD_MAX
        // into the wait at most, TASK-1188.)
        let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);
        runtime().spawn(async move {
            // (Where it stopped, for the log line if it does.)
            let mut stage = "sign-in";
            let result = async {
                let client = TeamsClient::new().await?;
                stage = "media store";
                let base = client.ams_url().context("No media store address")?;
                let mut hashes = Vec::new();
                for m in media.iter_mut().filter(|m| pending(m)) {
                    stage = "read";
                    let path = crate::link_gate::file_url_to_path_string(&m.path);
                    let bytes = std::fs::read(&path).context("Reading the picture")?;
                    m.file_size = bytes.len() as u64;
                    let pasted = m.kind == "pasted";
                    stage = "upload";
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
                }
                // (Their files stay until the message is taken, for it to
                // go back to its box if it's refused: remove_uploaded_pictures.)
                anyhow::Ok((media, hashes))
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // (Ends once this has run: `then` or `failed` with it.)
                let _held = held;
                match result {
                    Ok((media, hashes)) => {
                        // Teams lists the pasted pictures in amsreferences
                        // with their BlurHash, for the message that goes next:
                        // never when the sign-in changed since (every caller
                        // then drops the message, and the next one, under the
                        // other account, would carry them; Codex on #939).
                        if let Some((refs, hashes)) =
                            staged_picture_refs(&media, hashes, session, teams_cli::auth::session())
                        {
                            this.as_mut().rust_mut().next_ams_refs = refs;
                            this.as_mut().rust_mut().next_blur_hash = hashes;
                        }
                        // (Taken by its message, or refused: never the next's.)
                        crate::held::send_as(held_id.as_ref(), || then(this, media));
                    }
                    Err(e) => {
                        // Its stage and code only: never the picture's file or
                        // an address (the status bar says the reason).
                        tracing::warn!(
                            stage,
                            code = %picture_upload_failure_code(&e),
                            "picture upload failed"
                        );
                        // (Signed out or in again meanwhile: the message goes
                        // back to no box, and the next account isn't told.)
                        if session == teams_cli::auth::session() {
                            let why = picture_not_sent_text(stage, &e);
                            core_status(QString::from(why.as_str()));
                            this.as_mut().picture_told(&chat_id, why);
                        }
                        failed(this);
                    }
                }
            });
        });
        true
    }

    /// The status line says `text` of a picture in `chat`'s message: gone
    /// once a message goes there ([`Self::picture_told_over`]).
    fn picture_told(mut self: Pin<&mut Self>, chat: &str, text: String) {
        self.as_mut().rust_mut().picture_told = Some(PictureTold {
            chat: reply_channel(chat).to_string(),
            text,
        });
    }

    /// A message has gone to `conversation` (to the outbox, which shows how
    /// it does from there, or to Teams' scheduled drafts): what the status
    /// line said of a picture there is over (TASK-1023; it stayed up).
    pub(super) fn picture_told_over(mut self: Pin<&mut Self>, conversation: &str) {
        let shown = core_get(|b| b.status_text().to_string());
        let over = self
            .rust()
            .picture_told
            .as_ref()
            .is_some_and(|t| picture_told_ends(t, conversation, &shown));
        if over {
            self.as_mut().rust_mut().picture_told = None;
            core_status(QString::default());
        }
    }

    /// A held message (`id`, its own; none for any other) whose pictures
    /// had to go up first is in the outbox now, or back in its box or
    /// draft: its held item is let go. Until then that item was its only
    /// copy on disk (TASK-1083), and it stays so when somebody signed in
    /// since Send (`session`, the one it was sent in).
    fn held_let_go(self: Pin<&mut Self>, id: Option<String>, session: u64) {
        if let Some(id) = crate::held::done_with(id, session, teams_cli::auth::session()) {
            self.held_files_sent(QString::from(id.as_str()));
        }
    }

    /// The pictures we drew or pasted, once uploaded and their message
    /// gone without sending: their files go.
    pub(super) fn remove_uploaded_pictures(media: &[api::messages::ComposeMedia]) {
        remove_picture_files(media);
    }

    pub fn send_rich_media(mut self: Pin<&mut Self>, editor_html: &QString, media_json: &QString) {
        let media = crate::compose_pictures::read(&media_json.to_string());
        // Where it goes and what its box set: as at Send, carried through
        // the pictures' upload (0.6.1).
        let box_media: Vec<serde_json::Value> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        // (Its chat's draft as at Send: loaded.)
        self.as_mut().drafts_mut();
        let Some(send) = self
            .as_mut()
            .rust_mut()
            .rich_send(editor_html.to_string(), box_media)
        else {
            return;
        };
        self.send_rich_as(send, media);
    }

    /// A rich message sent (`send`), its pictures uploaded first.
    pub(super) fn send_rich_as(
        mut self: Pin<&mut Self>,
        send: RichSend,
        media: Vec<api::messages::ComposeMedia>,
    ) {
        let waiting = send.clone();
        let back = send.clone();
        let session = send.session;
        let held = crate::held::preset_for(&send.chat);
        let held_back = held.clone();
        if self.as_mut().upload_compose_pictures_or(
            send.chat.clone(),
            media.clone(),
            &send.html,
            move |mut this, media| {
                this.as_mut().send_rich_as(waiting, media);
                this.held_let_go(held, session);
            },
            move |mut this| {
                this.as_mut().rich_failed(back);
                this.held_let_go(held_back, session);
            },
        ) {
            return;
        }
        let chat = send.chat.clone();
        let draft_done = self.rust().sent_draft_is_done(&send);
        let refused_back = send.clone();
        let Some((o, schedule)) = self.as_mut().rust_mut().finish_rich(send, &media) else {
            // (Not sent: signed in again since, or nothing to send.)
            Self::remove_uploaded_pictures(&media);
            return;
        };
        // Refused once its pictures are up (its schedule passed meanwhile;
        // the box asked send_refusal before it let go): back to its chat,
        // as one whose pictures couldn't upload, with the reason (0.6.2).
        if let Some(why) = refusal(o.content.len(), schedule, teams_cli::clock::now_ms()) {
            self.as_mut().rich_failed(refused_back);
            core_status(QString::from(why.as_str()));
            return;
        }
        // (Its pictures' files go once it has: TASK-0996.)
        let mut o = o;
        o.local_files.extend(uploaded_picture_files(&media));
        // (Not scheduled after all: back where it was typed, as at Send.)
        // (Or sent at once with a banner picture to upload first: back the
        // same way if that upload fails, TASK-1024.)
        let back = (schedule.is_some() || needs_banner_upload(&o))
            .then(|| self.rust().rich_back(refused_back));
        // Sent: the draft for its chat is done, unless written since.
        if draft_done {
            self.as_mut()
                .set_draft(&QString::from(chat.as_str()), &QString::default());
        }
        match schedule {
            Some(ms) => self.schedule_outgoing(o, ms, back),
            None => self.submit_outgoing_back(o, back),
        }
    }

    /// A rich message whose pictures couldn't upload: back in its chat's
    /// box when that chat is shown (as at Send, the text typed since after
    /// it), or, sent from a chat's own window, in that window's box; else in
    /// its kept draft; never in another chat's (0.6.1).
    pub(super) fn rich_failed(mut self: Pin<&mut Self>, send: RichSend) {
        let window = send.window;
        let back = self.rust().rich_back(send);
        if self.as_mut().given_back_aside(&back).is_some() {
            return;
        }
        if back.loop_as_link {
            let why =
                tr("Couldn't send the picture. Your Loop component is in the message as a link.");
            core_status(QString::from(why.as_str()));
            self.as_mut().picture_told(&back.chat, why);
        }
        say_app_card_lost(&back.draft);
        // (Offered to the boxes when its chat is shown in the main window,
        // or it came from a chat's own window: that window's box takes it
        // while the main window shows another chat.)
        if offered_to_boxes(back.open, window) {
            // (No box took it, a window's say: its kept draft, below.)
            let (taker, _) = self.as_mut().hand_back(&back, &back.draft);
            if let Some(key) = taker {
                // Its quote, delivery option and schedule in that box's
                // draft too: its saves keep them from there (TASK-0978).
                if returned_options_kept(self.as_mut().drafts_mut(), &key, &back.draft) {
                    if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                        tracing::warn!("saving drafts failed: {}", short_error(&e));
                    }
                    self.as_mut().publish_drafts();
                }
                return;
            }
        }
        let drafts = self.as_mut().drafts_mut();
        let old = drafts.remove(&back.chat).unwrap_or_default();
        let draft = returned_draft(back.draft, old);
        drafts.insert(back.chat.clone(), draft);
        if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        self.as_mut().publish_drafts();
        self.as_mut().roam_draft(back.chat);
    }
}

/// The last meeting-started notification shown by the system (Teams'
/// toast keys act on it while it is up).
struct MeetingToast {
    at: std::time::Instant,
    chat_id: String,
    chat_name: String,
    join_url: String,
    scheduled: bool,
}

fn last_meeting_toast() -> &'static std::sync::Mutex<Option<MeetingToast>> {
    static LAST: OnceLock<std::sync::Mutex<Option<MeetingToast>>> = OnceLock::new();
    LAST.get_or_init(|| std::sync::Mutex::new(None))
}

/// Whether `channel_action` sends `op` for `channel`: an op about all your
/// teams (or a chat's notifications) always; any other only for a team's or
/// channel's thread. That's a `@thread.tacv2` id, or a legacy team's
/// `@thread.skype` one (GitHub #614), which only the team list tells from a
/// group chat's: those share the suffix, so it counts only when `teams`
/// (teams_json) names it as a team's thread or one of its channels.
pub(crate) fn channel_action_reaches(op: &str, channel: &str, teams: &serde_json::Value) -> bool {
    if op.starts_with("chat-notify")
        || matches!(
            op,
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
                | "channel-apps"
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
                | "team-join-info"
                | "discover-feed"
                | "discover-feedback"
                | "discover-exclude"
                | "discover-include"
                | "discover-excluded"
        )
    {
        return true;
    }
    if channel.ends_with("@thread.tacv2") {
        return true;
    }
    channel.ends_with("@thread.skype")
        && teams.as_array().into_iter().flatten().any(|t| {
            t["thread_id"].as_str() == Some(channel)
                || t["channels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|c| c["id"].as_str() == Some(channel))
        })
}

/// When the chat list is read for pushes (TASK-0849). A burst of pushes
/// is one read, LIST_READ_QUIET_MS after its last push (never more than
/// LIST_READ_MAX_WAIT_MS after its first), and reads follow each other no
/// closer than LIST_READ_GAP_SOON_MS for what a row shows at once (a new
/// chat, a new message not carried whole, a call) or LIST_READ_GAP_LATER_MS
/// for a row's facts. Randy's 0.6.0 log: bursts of pushes read the whole
/// list 7 to 10 times in 2 to 3 minutes, and seven drew a throttle.
#[derive(Debug, Clone, Default)]
pub(super) struct ListReadPlan {
    /// The burst's first and last push (ms), and whether one asked soon.
    first: Option<u64>,
    last: u64,
    soon: bool,
    /// When the last read of the list began (any read, ms).
    last_read: Option<u64>,
}

pub(super) const LIST_READ_QUIET_MS: u64 = 2_000;
pub(super) const LIST_READ_MAX_WAIT_MS: u64 = 10_000;
pub(super) const LIST_READ_GAP_SOON_MS: u64 = 10_000;

/// How long the Activity feed's read waits after a push names it, for the
/// rest of the burst (TASK-0893).
const ACTIVITY_PUSH_WAIT: std::time::Duration = std::time::Duration::from_secs(1);
pub(super) const LIST_READ_GAP_LATER_MS: u64 = 30_000;

impl ListReadPlan {
    /// A push asked for a read at `now`.
    pub(super) fn ask(&mut self, now: u64, soon: bool) {
        self.first.get_or_insert(now);
        self.last = now;
        self.soon |= soon;
    }

    /// When the read asked for may begin (ms), or None: nothing asked.
    pub(super) fn start_at(&self) -> Option<u64> {
        let first = self.first?;
        let settled = (self.last + LIST_READ_QUIET_MS).min(first + LIST_READ_MAX_WAIT_MS);
        let gap = if self.soon {
            LIST_READ_GAP_SOON_MS
        } else {
            LIST_READ_GAP_LATER_MS
        };
        Some(self.last_read.map_or(settled, |r| settled.max(r + gap)))
    }

    /// The asked-for read is starting: the burst is over.
    pub(super) fn settled(&mut self) {
        self.first = None;
        self.soon = false;
    }

    /// A read of the list began (asked for by pushes or not).
    pub(super) fn read_started(&mut self, now: u64) {
        self.last_read = Some(now);
    }
}

fn list_read_plan() -> &'static std::sync::Mutex<ListReadPlan> {
    static PLAN: OnceLock<std::sync::Mutex<ListReadPlan>> = OnceLock::new();
    PLAN.get_or_init(Default::default)
}

fn epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

/// What pushes did to the chat list, counted for a line a minute in the log
/// (TASK-0849: to show a build reads the list less than 0.6.0 did).
#[derive(Default)]
pub(super) struct PushStats {
    pub(super) horizon: AtomicU64,
    pub(super) echo: AtomicU64,
    pub(super) conversation: AtomicU64,
    pub(super) thread: AtomicU64,
    pub(super) message: AtomicU64,
    /// Edits, deletes and reactions rows settled from the push (TASK-0882).
    pub(super) settled: AtomicU64,
    pub(super) list_reads: AtomicU64,
    pub(super) unread_checks: AtomicU64,
    logged_ms: AtomicU64,
}

pub(super) fn push_stats() -> &'static PushStats {
    static STATS: OnceLock<PushStats> = OnceLock::new();
    STATS.get_or_init(Default::default)
}

/// Once a minute (when there is something to say): the counts since the
/// last line, at info.
pub(super) fn note_push_stats() {
    let s = push_stats();
    let now = epoch_ms();
    let last = s.logged_ms.load(Ordering::Relaxed);
    if last == 0 {
        s.logged_ms.store(now, Ordering::Relaxed);
        return;
    }
    if now.saturating_sub(last) < 60_000
        || s.logged_ms
            .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
            .is_err()
    {
        return;
    }
    let take = |c: &AtomicU64| c.swap(0, Ordering::Relaxed);
    tracing::info!(
        horizon = take(&s.horizon),
        own_read_echo = take(&s.echo),
        conversation = take(&s.conversation),
        thread = take(&s.thread),
        // (Not `message`: tracing's own field, the event's text.)
        new_message = take(&s.message),
        settled = take(&s.settled),
        list_reads = take(&s.list_reads),
        unread_checks = take(&s.unread_checks),
        "chat pushes in the last minute"
    );
}

/// Whether a chat push needs the chat list read, and how soon (TASK-0849).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ListRead {
    /// The push settled it: rows from its whole messages, unread states read
    /// back (check_unread).
    None,
    /// A row's facts (a rename, members, a hide or mute elsewhere, an edit or
    /// a delete): read, at most once every LIST_READ_GAP_LATER_MS.
    Later,
    /// What a row shows at once (a chat the list doesn't have, a new message
    /// the push didn't carry whole from anyone, you included, a call
    /// starting or ending), and a channel's or a thread's change as before.
    Soon,
}

/// A pushed message's version (the chat service counts each change of a
/// message): an older one than one applied changes nothing (TASK-0849).
fn message_version(m: &serde_json::Value) -> Option<u64> {
    let v = m.get("version")?;
    v.as_u64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

/// Log, once per kind and session, what the open chat couldn't apply from
/// a push (its page is read again; TASK-0849).
fn note_unapplied(kinds: &[String]) {
    static SEEN: std::sync::Mutex<Option<HashSet<String>>> = std::sync::Mutex::new(None);
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let seen = seen.get_or_insert_with(Default::default);
    for k in kinds {
        if seen.insert(k.clone()) {
            tracing::debug!(kind = %k, "open chat: a push not applied in place, its page read again");
        }
    }
}

/// One refresh at a time (issue #671): a call while one waits for the
/// chat service or runs asks for one more after it, however many come.
/// One atomic state (idle, running, running with one more asked for), so a
/// call as a run ends is never lost between the two (Codex on #694).
pub(super) struct OneAtATime(std::sync::atomic::AtomicU8);

impl OneAtATime {
    const IDLE: u8 = 0;
    const RUNNING: u8 = 1;
    const AGAIN: u8 = 2;

    pub(super) const fn new() -> Self {
        Self(std::sync::atomic::AtomicU8::new(Self::IDLE))
    }

    /// Whether this call runs now; else the one running is followed by one
    /// more.
    pub(super) fn start(&self) -> bool {
        let mut now = self.0.load(Ordering::SeqCst);
        loop {
            let (next, runs) = match now {
                Self::IDLE => (Self::RUNNING, true),
                _ => (Self::AGAIN, false),
            };
            match self
                .0
                .compare_exchange(now, next, Ordering::SeqCst, Ordering::SeqCst)
            {
                Ok(_) => return runs,
                Err(seen) => now = seen,
            }
        }
    }

    /// The run ended: whether one more is due (asked for while it ran). That
    /// one starts as any call does, so a call meanwhile may run it instead.
    pub(super) fn finish(&self) -> bool {
        self.0.swap(Self::IDLE, Ordering::SeqCst) == Self::AGAIN
    }
}

/// The conversations whose push leaves your unread state as it was
/// (TASK-0849): a read receipt (someone else's read), or your own read's
/// echo (`echoes`; the read itself already counted, as a local mark).
/// Neither is read back, nor makes a read-back under way for another change
/// stale (Codex on #694: a receipt arriving while another client's Mark as
/// unread was being read back dropped that read-back, and nothing read it
/// again).
pub(super) fn quiet_pushes(
    changes: &[(String, teams_cli::event_hub::ListChange)],
    echoes: &HashSet<String>,
) -> HashSet<String> {
    use teams_cli::event_hub::ListChange;
    changes
        .iter()
        .filter(|(id, c)| {
            *c == ListChange::Horizon || (*c == ListChange::Conversation && echoes.contains(id))
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// [`ListRead`] for a push's changes (`changes`, by conversation),
/// `applied`: the chats whose rows its whole messages updated, `known`: the
/// listed chats, `echoes`: those whose conversation update is your own
/// read's echo. A read receipt, or your own read pushed back, reads
/// nothing: before, each of those read the whole list (Randy's 0.6.0 log:
/// six chats opened in 17 s read it six times, and bursts of pushes up to
/// ten times in three minutes, each a throttle trip).
pub(super) fn push_list_read(
    changes: &[(String, teams_cli::event_hub::ListChange)],
    applied: &HashSet<String>,
    known: &HashSet<String>,
    echoes: &HashSet<String>,
) -> ListRead {
    use teams_cli::event_hub::ListChange;
    changes
        .iter()
        // (Notes, unlike the other 48: streams, has a row: Codex on #694.)
        .filter(|(i, _)| {
            (!i.starts_with("48:") || i == "48:notes") && !api::activity::is_feed_conversation(i)
        })
        .map(|(id, change)| {
            let chat = id == "48:notes"
                || ((id.starts_with("19:") || id.starts_with("8:"))
                    && !id.contains(';')
                    && !api::is_channel_thread(id));
            if !chat {
                return ListRead::Soon;
            }
            match change {
                ListChange::Horizon => ListRead::None,
                ListChange::Message if applied.contains(id) => ListRead::None,
                ListChange::Message => ListRead::Soon,
                ListChange::Conversation if known.contains(id) && echoes.contains(id) => {
                    ListRead::None
                }
                ListChange::Conversation | ListChange::Thread => ListRead::Later,
            }
        })
        .max()
        .unwrap_or(ListRead::None)
}

/// Your own reads (a chat marked read here, or Mark as read or unread),
/// for telling their echo (the conversation update the service pushes
/// back) from another client's change (TASK-0849).
fn own_reads() -> &'static std::sync::Mutex<OwnReads> {
    static READS: OnceLock<std::sync::Mutex<OwnReads>> = OnceLock::new();
    READS.get_or_init(Default::default)
}

/// Each chat's own read: when, and up to which message (if it says).
type OwnReads = HashMap<String, (std::time::Instant, Option<String>)>;

/// How long a conversation update after your own read counts as its echo.
const OWN_READ_ECHO: std::time::Duration = std::time::Duration::from_secs(20);

/// Your own read of `chat`: up to message `read_to` (the read horizon it
/// writes), or None for a Mark as read or unread (its echo carries no
/// horizon of ours to match).
pub(super) fn note_own_read(chat: &str, read_to: Option<&str>) {
    let mut reads = own_reads().lock().unwrap_or_else(|e| e.into_inner());
    reads.retain(|_, (at, _)| at.elapsed() < OWN_READ_ECHO);
    reads.insert(
        chat.to_string(),
        (std::time::Instant::now(), read_to.map(str::to_string)),
    );
}

/// Whether a conversation update of `chat` (its read horizon `horizon`) is
/// your own read's echo: within OWN_READ_ECHO of the read, its horizon the
/// one the read wrote, and only once, so another client's change after it
/// (a hide, a mute, Mark as unread) still reads the list (Codex on #694).
pub(super) fn take_own_read_echo(chat: &str, horizon: Option<&str>) -> bool {
    let mut reads = own_reads().lock().unwrap_or_else(|e| e.into_inner());
    let echo = reads.get(chat).is_some_and(|(at, read_to)| {
        at.elapsed() < OWN_READ_ECHO
            && match read_to {
                Some(id) => horizon.is_some_and(|h| h.split(';').next() == Some(id.as_str())),
                None => true,
            }
    });
    if echo {
        reads.remove(chat);
    }
    echo
}

/// How long after a chat-service hold that left group chats unnamed the
/// list is read again for them (TASK-1031): later than the open chat's own
/// retry after the same hold ([`messages_retry_wait`], at most 2 s after
/// it), so the two don't go out together.
pub(super) const NAMES_AFTER_HOLD: std::time::Duration = std::time::Duration::from_secs(5);

/// When the list is read again for the names a hold left, `hold` being
/// what is left of it ([`NAMES_AFTER_HOLD`]).
pub(super) fn names_read_after(hold: std::time::Duration) -> std::time::Duration {
    hold + NAMES_AFTER_HOLD
}

/// The names a hold left, read once per hold ([`ChatBackend::reload_chats_after_hold`]):
/// how long to wait, when `armed` wasn't already and some were left
/// (`hold`, from api::chat_names_hold); None when none were left or a read
/// is already waiting.
pub(super) fn arm_names_read(
    armed: &AtomicBool,
    hold: Option<std::time::Duration>,
) -> Option<std::time::Duration> {
    let hold = hold?;
    if armed.swap(true, Ordering::SeqCst) {
        return None;
    }
    Some(names_read_after(hold))
}

/// The wait armed by [`arm_names_read`] over: armed no more, and whether
/// the read goes (the sign-in it was armed under, `asked`, is the one now).
pub(super) fn names_read_goes(armed: &AtomicBool, asked: u64, now: u64) -> bool {
    armed.store(false, Ordering::SeqCst);
    asked == now
}

/// How long before the open chat's messages are asked for again after
/// `failures` failed loads in a row (issue #671): a throttle's own wait (the
/// chat-service gate opening, at most its 144 s hold), a second more and a
/// spread of up to one more, so it doesn't go with another read waiting for
/// the same hold's end (the chat list's names, 5 s after it); else 5, 15,
/// 30, then every 60 s (a network error, a timeout). None for an error
/// waiting won't change: forbidden, not found, a bad request (a chat left,
/// or one you can't read, was asked for every 60 s for ever; 0.6.4).
pub(super) fn messages_retry_wait(e: &anyhow::Error, failures: u32) -> Option<std::time::Duration> {
    use std::time::Duration;
    let http = e
        .chain()
        .find_map(|c| c.downcast_ref::<teams_cli::api::client::HttpError>());
    if teams_cli::api::client::is_throttled(e) {
        let left = http
            .and_then(|h| h.retry_after)
            .unwrap_or(Duration::from_secs(10));
        let spread = Duration::from_millis((uuid::Uuid::new_v4().as_u128() % 1000) as u64);
        return Some(
            left.min(teams_cli::api::client::chat_gate::MAX_HOLD) + Duration::from_secs(1) + spread,
        );
    }
    if http.is_some_and(|h| (400..500).contains(&h.status) && h.status != 408) {
        return None;
    }
    Some(Duration::from_secs(match failures {
        0 | 1 => 5,
        2 => 15,
        3 => 30,
        _ => 60,
    }))
}

/// How often, and how many more times, Teams notifies an unread urgent
/// message: every 2 minutes for 20 minutes (TASK-0811).
pub(super) const URGENT_REPEAT_EVERY: std::time::Duration = std::time::Duration::from_secs(120);
pub(super) const URGENT_REPEATS: u32 = 10;

/// Claim the repeats of one urgent message (`chat:id`) for the sign-in it
/// came in ([`teams_cli::auth::sign_in`]): true the first time only, so a
/// repeat (or an edit) doesn't schedule them again. Another sign-in that
/// gets the message (an account in the same chat) claims its own
/// (TASK-1069).
pub(super) fn claim_urgent_repeats(sign_in: u64, key: &str) -> bool {
    static CLAIMED: OnceLock<std::sync::Mutex<std::collections::HashSet<(u64, String)>>> =
        OnceLock::new();
    CLAIMED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert((sign_in, key.to_string()))
}

/// Whether an urgent message has been read, on any device: your read
/// position (`my_read_horizon`) has reached it (message ids are their
/// arrival times). A later message doesn't make it unread again.
pub(super) fn urgent_message_read(read_position: Option<u64>, message_id: &str) -> bool {
    matches!((read_position, message_id.parse::<u64>()), (Some(p), Ok(id)) if p >= id)
}

/// Whether an urgent message was withdrawn (deleted, or edited so it's no
/// longer urgent): its reminders stop, as the message they repeat is gone.
pub(super) fn urgent_withdrawn(deleted: bool, importance: &str) -> bool {
    deleted || importance != "urgent"
}

/// Whether a reminder of an urgent message goes out: not once it's read
/// (`read`, the service's answer, None when it couldn't be asked) or while
/// its chat is open in front of you. Without the service's answer: while
/// its chat is unread here, or open in a window you aren't looking at
/// (the open chat isn't in the unread set, nor marked read unfocused).
pub(super) fn urgent_reminder_due(
    read: Option<bool>,
    unread_here: bool,
    open: bool,
    window_active: bool,
) -> bool {
    if open && window_active {
        return false;
    }
    match read {
        Some(read) => !read,
        None => unread_here || open,
    }
}

/// Notify an urgent message again ([`urgent_repeats`]), each time through
/// maybe_notify. `session`: the session the message came in; none when that
/// has ended already.
fn schedule_urgent_repeats(
    m: &teams_cli::event_hub::PushedMessage,
    session: u64,
    qt: cxx_qt::CxxQtThread<qobject::ChatBackend>,
) {
    let sign_in = teams_cli::auth::sign_in();
    let key = format!("{}:{}", m.conversation_id, m.message_id);
    if session != teams_cli::auth::session() || !claim_urgent_repeats(sign_in, &key) {
        return;
    }
    let m = m.clone();
    runtime().spawn(async move {
        let (chat, id) = (m.conversation_id.clone(), m.message_id.clone());
        urgent_repeats(sign_in, &chat, &id, |read| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let (again, qt2) = (m.clone(), qt.clone());
            let queued = qt.queue(move |mut this| {
                let open = this.rust().current_chat_id.to_string() == again.conversation_id;
                let unread_here = this.rust().unread.contains(&again.conversation_id);
                // (Signed out or refused while this waited for the Qt
                // thread, where both run too: not under the next account,
                // nor over the sign-in page.)
                let due = crate::account_restart::still_notifies(sign_in)
                    && urgent_reminder_due(read, unread_here, open, core_window_active());
                if due {
                    tracing::info!("urgent message notified again (unread)");
                    this.as_mut()
                        .maybe_notify(again, teams_cli::auth::session(), qt2);
                }
                let _ = tx.send(due);
            });
            async move { queued.is_ok() && rx.await.unwrap_or(false) }
        })
        .await;
    });
}

/// The reminders of the urgent message `id` in `chat`: every
/// URGENT_REPEAT_EVERY, at most URGENT_REPEATS times, until it's read (on
/// any device), seen or withdrawn, or the sign-in it came in (`sign_in`)
/// ends. After a sign-out or a switch nothing more is asked and nobody is
/// notified, not when the same account signs in again either (TASK-1069);
/// the silent renewal of its sign-in ends nothing.
/// `remind` notifies, given whether the service says it's read (None: it
/// couldn't be asked), and says whether to go on. Each wait begins after
/// the last reminder, so a PC that slept through several gets one.
pub(super) async fn urgent_repeats<F: std::future::Future<Output = bool>>(
    sign_in: u64,
    chat: &str,
    id: &str,
    remind: impl Fn(Option<bool>) -> F,
) {
    let ended = || teams_cli::auth::sign_in() != sign_in;
    for _ in 0..URGENT_REPEATS {
        tokio::time::sleep(URGENT_REPEAT_EVERY).await;
        if ended() {
            return;
        }
        // (This message's own read state, not the chat's unread flag: a
        // newer message sets that again after a read; and the message
        // itself, which its sender may have deleted since.)
        let mut read = None;
        let mut withdrawn = false;
        if let Ok(client) = TeamsClient::new().await {
            // (Another sign-in's, made while this one's tokens renewed.)
            if ended() {
                return;
            }
            read = api::messages::my_read_horizon(&client, chat)
                .await
                .ok()
                .map(|position| urgent_message_read(position, id));
            if ended() {
                return;
            }
            // (None: its sender deleted it, or you're out of the chat,
            // TASK-1262. One that couldn't be read may still be there.)
            withdrawn = api::messages::read_message_if_shown(&client, chat, id)
                .await
                .is_ok_and(|m| m.is_none_or(|v| urgent_withdrawn(v.deleted, &v.importance)));
        }
        if withdrawn || ended() || !remind(read).await {
            return;
        }
    }
}

/// One round of the presence poll: asks about `mris`, the people of the
/// sign-in `sign_in`, and gives `apply` the answer while that lasts. After a
/// sign-out or a switch the answer is about somebody else's chats
/// (TASK-1264).
pub(super) async fn presence_round(
    http: &reqwest::Client,
    sign_in: u64,
    mris: &[String],
    apply: impl FnOnce(Vec<api::presence::UserPresence>),
) {
    let answer = api::presence::get_presences(http, mris).await;
    if sign_in != teams_cli::auth::sign_in() {
        return;
    }
    match answer {
        Ok(list) => apply(list),
        Err(e) => tracing::warn!("presence lookup failed: {}", short_error(&e)),
    }
}

/// The sign-in `sign_in`'s priority access list and the people it's told
/// about when they become available (lower-case MRIs), whose presence is
/// followed from here on. Each is None when it couldn't be read, and both
/// are left alone, nobody followed, once that sign-in has ended (TASK-1264).
pub(super) async fn presence_lists(
    sign_in: u64,
) -> Option<(Option<Vec<String>>, Option<Vec<String>>)> {
    let lasts = || sign_in == teams_cli::auth::sign_in();
    let client = TeamsClient::new().await.ok().filter(|_| lasts())?;
    let (priority, tagged) = tokio::join!(
        api::contacts::people_list(&client, api::contacts::PeopleList::Priority),
        api::contacts::tagged(&client)
    );
    let priority = priority
        .map_err(|e| tracing::warn!("priority access list: {}", short_error(&e)))
        .ok();
    let tagged: Option<Vec<String>> = tagged
        .map_err(|e| tracing::warn!("notify when available list: {}", short_error(&e)))
        .ok()
        .map(|t| {
            t.into_iter()
                .map(|(mri, _, _)| mri.to_ascii_lowercase())
                .collect()
        });
    if !lasts() {
        return None;
    }
    if let Some(t) = &tagged {
        let http = teams_cli::auth::token_hosts::http_client();
        api::presence::follow(&http, t.clone()).await;
    }
    Some((priority, tagged))
}

/// Wakes the presence poll at once ([`poll_presence_now`]).
fn presence_now() -> &'static tokio::sync::Notify {
    static NOW: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();
    NOW.get_or_init(tokio::sync::Notify::new)
}

/// Reads the watched people's presence now instead of at the next minute:
/// Trouter said presence pushes may have been lost while the socket was
/// away (`trouter.message_loss`, tag "", Teams' TrouterPresenceListener).
pub(crate) fn poll_presence_now() {
    presence_now().notify_one();
}

/// The picture a chat list row asks for (ChatList.qml's avatar): the 1:1
/// person's, or a group chat's merged one (not a meeting's), with its name.
fn chat_picture_id(c: &serde_json::Value) -> Option<(String, String)> {
    let name = c["name"].as_str().unwrap_or_default().to_string();
    let id = c["id"].as_str().unwrap_or_default();
    // (ChatList.qml's isMeeting: a truthy `meeting`, or a meeting's id)
    let meeting = match &c["meeting"] {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::String(s) => !s.is_empty(),
        _ => true,
    } || id.starts_with("19:meeting_");
    match c["peerMri"].as_str().filter(|m| !m.is_empty()) {
        Some(mri) => Some((mri.to_string(), name)),
        None if c["isGroup"].as_bool() == Some(true) && !meeting && !id.is_empty() => {
            Some((format!("chat:{id}"), name))
        }
        None => None,
    }
}

/// A chat's senders (newest first, people only) with their names, as its
/// message avatars ask for their pictures.
fn message_senders(json: &str) -> Vec<(String, String)> {
    let Ok(serde_json::Value::Array(list)) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    list.iter()
        .rev()
        .filter(|m| m["sender_app"].as_str().unwrap_or_default().is_empty())
        .filter_map(|m| {
            let mri = m["sender_mri"]
                .as_str()
                .filter(|s| s.starts_with("8:orgid:"))?;
            Some((
                mri.to_string(),
                m["sender"].as_str().unwrap_or_default().to_string(),
            ))
        })
        .collect()
}

/// new_chat_answered's outcomes.
const NEW_CHAT_MADE: &str = "made";
const NEW_CHAT_REFUSED: &str = "refused";
const NEW_CHAT_FAILED: &str = "failed";

/// What a start_external_chat or create_group_chat request got.
#[derive(Clone, Debug, PartialEq, Eq)]
enum NewChatAnswer {
    /// Made, as this chat id.
    Made(String),
    /// Refused by Teams (Teams free's groups service, ChatRefused).
    Refused,
    /// Not made: the error for the status line ("" for none).
    Failed(String),
}

impl NewChatAnswer {
    fn of(result: anyhow::Result<String>) -> Self {
        match result {
            Ok(id) => Self::Made(id),
            Err(e) if api::is_chat_refused(&e) => Self::Refused,
            Err(e) => Self::Failed(short_error(&e)),
        }
    }
}

/// start_external_chat's request: the chat with `mri` (a Teams free person,
/// or anyone on a personal account), made.
async fn made_external_chat(client: &TeamsClient, me: &str, mri: &str) -> NewChatAnswer {
    NewChatAnswer::of(api::start_external_chat(client, me, mri).await)
}

/// create_group_chat's request: the group chat with `members` and `topic`
/// made, with `text` sent in it first when there is any.
async fn made_group_chat(
    client: &TeamsClient,
    members: &[String],
    topic: &str,
    text: &str,
) -> NewChatAnswer {
    NewChatAnswer::of(
        async {
            let id = api::create_group_chat(client, members, topic).await?;
            if !text.trim().is_empty() {
                api::send_message_with_client(client, &id, text).await?;
            }
            anyhow::Ok(id)
        }
        .await,
    )
}

/// What an answer does, one step each (answer_new_chat).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NewChatStep {
    /// select_chat: the chat opens (current_chat_id is the new id).
    Select,
    /// group_chat_created(id).
    Created,
    /// new_chat_answered(asked, id, outcome): every request's, once.
    Answered,
    /// reload_chats: the chat list (and the chat's row) comes after.
    Reload,
    /// new_chat_refused (Teams refused it).
    Refused,
    /// The error on the status line.
    Status,
}

/// The order a made chat is announced in. What waits for it can't rely on
/// the chat list having its row yet: the list reloads last. The QML tests'
/// fake backends follow the same order (backend_chat_new_chat_tests.rs
/// checks they match).
const NEW_CHAT_MADE_ORDER: [NewChatStep; 4] = [
    NewChatStep::Select,
    NewChatStep::Created,
    NewChatStep::Answered,
    NewChatStep::Reload,
];

/// An answer's steps: each has new_chat_answered once.
fn new_chat_steps(answer: &NewChatAnswer) -> &'static [NewChatStep] {
    match answer {
        NewChatAnswer::Made(_) => &NEW_CHAT_MADE_ORDER,
        NewChatAnswer::Refused => &[NewChatStep::Refused, NewChatStep::Answered],
        NewChatAnswer::Failed(_) => &[NewChatStep::Status, NewChatStep::Answered],
    }
}

#[cfg(test)]
#[path = "backend_chat_new_chat_tests.rs"]
mod new_chat_tests;

#[cfg(test)]
#[path = "backend_chat_held_open_tests.rs"]
mod held_open_tests;

#[cfg(test)]
#[path = "backend_chat_scheduled_tests.rs"]
mod scheduled_tests;

#[cfg(test)]
#[path = "backend_chat_reach_tests.rs"]
mod reach_tests;

#[cfg(test)]
#[path = "backend_chat_upload_tests.rs"]
mod upload_tests;

#[cfg(test)]
#[path = "backend_chat_roam_account_tests.rs"]
mod roam_account_tests;

/// A compose picture's failed upload as its log line names it: the
/// service's HTTP status, a file error's kind, or how the connection
/// failed. Never the error's text, which can carry the picture's path or
/// the service's address.
pub(super) fn picture_upload_failure_code(e: &anyhow::Error) -> String {
    if let Some(h) = e
        .chain()
        .find_map(|c| c.downcast_ref::<api::client::HttpError>())
    {
        return format!("http {}", h.status);
    }
    // (A connection's error first: a refused or reset one carries an
    // io::Error too, and isn't the file's.)
    if let Some(r) = e.chain().find_map(|c| c.downcast_ref::<reqwest::Error>()) {
        return if r.is_timeout() {
            "timeout"
        } else if r.is_connect() {
            "connect"
        } else {
            "network"
        }
        .into();
    }
    if let Some(io) = e.chain().find_map(|c| c.downcast_ref::<std::io::Error>()) {
        return format!("io {:?}", io.kind());
    }
    "other".into()
}

/// Every card action and value in a stored message (`raw`) with its masked
/// view (`masked`, the same message as the view masked it): (shown, sent)
/// pairs, for card_from_store. An action is a whole object whose `type`
/// starts with "Action."; an input's default is keyed by its input,
/// `[id, shown]`, so only that input's value maps back (not free text that
/// happens to read the same; Codex); any other `value` string the masking
/// changed (a suggested action's) is a pair of its own. (The values a card
/// sends, never draws, aren't masked: card_operational.)
pub(super) fn card_pairs(
    raw: &serde_json::Value,
    masked: &serde_json::Value,
) -> Vec<(serde_json::Value, serde_json::Value)> {
    fn walk(
        r: &serde_json::Value,
        m: &serde_json::Value,
        out: &mut Vec<(serde_json::Value, serde_json::Value)>,
    ) {
        match (r, m) {
            (serde_json::Value::Object(ro), serde_json::Value::Object(mo)) => {
                // (A suggested action names its kind under "kind".)
                let kind = ro
                    .get("type")
                    .or_else(|| ro.get("kind"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                // (A hero or thumbnail card's sending buttons too: Codex.)
                let button = matches!(
                    kind.as_str(),
                    "messageback" | "imback" | "invoke" | "postback"
                );
                if (kind.starts_with("action.") || button) && r != m {
                    out.push((m.clone(), r.clone()));
                }
                if let (Some(rv @ serde_json::Value::String(_)), Some(mv)) =
                    (ro.get("value"), mo.get("value"))
                    && rv != mv
                {
                    match ro.get("id").and_then(serde_json::Value::as_str) {
                        Some(id) if kind.starts_with("input.") => {
                            out.push((serde_json::json!([id, mv]), rv.clone()));
                        }
                        _ => out.push((mv.clone(), rv.clone())),
                    }
                }
                for (k, rv) in ro {
                    if let Some(mv) = mo.get(k) {
                        walk(rv, mv, out);
                    }
                }
            }
            (serde_json::Value::Array(ra), serde_json::Value::Array(ma)) => {
                for (rv, mv) in ra.iter().zip(ma) {
                    walk(rv, mv, out);
                }
            }
            // (A card's content kept as JSON text.)
            (serde_json::Value::String(rs), serde_json::Value::String(ms))
                if rs != ms && rs.starts_with('{') =>
            {
                if let (Ok(rv), Ok(mv)) = (
                    serde_json::from_str::<serde_json::Value>(rs),
                    serde_json::from_str::<serde_json::Value>(ms),
                ) {
                    walk(&rv, &mv, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(raw, masked, &mut out);
    out
}

/// `action` and `inputs` with what the view showed (`pairs`' first) put
/// back as it was sent (their second): the action whole, and each input's
/// value by that input's own pair.
/// The card version a request's `op` is about, the same for every request
/// on that card (a refresh's too): the view's tag and the card's key, from
/// "<tag><key>" or BotCardActions' "<tag><seq>|[refresh:]<key>". What the
/// bot's answer replaced the card with is kept by it (card_shown), so the
/// next action on the card maps back to what the bot sent (TASK-0642).
pub(super) fn card_shown_key(op: &str) -> String {
    let op = op.replacen("refresh:", "", 1);
    match op.split_once('|') {
        Some((head, key)) => {
            let tag = head.trim_end_matches(|c: char| c.is_ascii_digit());
            format!("{tag}{key}")
        }
        None => op,
    }
}

/// A request's sequence number in its op (BotCardActions'
/// "<tag><seq>|...": the digits before "|"); None for a view that numbers
/// none.
pub(super) fn card_request_seq(op: &str) -> Option<u64> {
    let (head, _) = op.split_once('|')?;
    let digits: String = head
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse().ok()
}

/// Whether an answer to request `seq` replaces the version kept from
/// request `kept`: not when it is older (the view keeps the newer card).
pub(super) fn newer_card_request(seq: Option<u64>, kept: Option<u64>) -> bool {
    match (seq, kept) {
        (Some(seq), Some(kept)) => seq >= kept,
        _ => true,
    }
}

/// The card a view's key names (its message's card index: "<tag><message
/// id>:<index>").
pub(super) fn shown_card_index(key: &str) -> Option<usize> {
    key.rsplit(':').next()?.parse().ok()
}

pub(super) fn card_restored(
    pairs: &[(serde_json::Value, serde_json::Value)],
    action: serde_json::Value,
    mut inputs: serde_json::Value,
) -> (serde_json::Value, serde_json::Value) {
    let sent = |v: &serde_json::Value| pairs.iter().find(|(m, _)| m == v).map(|(_, r)| r.clone());
    let action = sent(&action).unwrap_or(action);
    if let serde_json::Value::Object(map) = &mut inputs {
        for (id, v) in map.iter_mut() {
            if let Some(r) = sent(&serde_json::json!([id, v])) {
                *v = r;
            }
        }
    }
    (action, inputs)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod picture_prefetch_tests {
    use super::*;

    // TASK-0853: the pictures asked for ahead are the ones the rows and the
    // message avatars ask for.
    #[test]
    fn prefetched_pictures_are_the_rows_and_senders() {
        let p = "8:orgid:4287e791-1b98-4963-8b94-281c50472683";
        assert_eq!(
            chat_picture_id(
                &json!({"id": "19:a_b@unq.gbl.spaces", "name": "Ann Lee", "peerMri": p})
            ),
            Some((p.to_string(), "Ann Lee".to_string()))
        );
        assert_eq!(
            chat_picture_id(&json!({"id": "19:g@thread.v2", "name": "Crew", "isGroup": true})),
            Some(("chat:19:g@thread.v2".to_string(), "Crew".to_string()))
        );
        // a meeting's chat keeps its glyph; a channel or a row without a
        // person has no picture to ask for
        assert_eq!(
            chat_picture_id(&json!({"id": "19:meeting_x@thread.v2", "isGroup": true})),
            None
        );
        assert_eq!(
            chat_picture_id(
                &json!({"id": "19:g@thread.v2", "isGroup": true, "meeting": {"id": "m"}})
            ),
            None
        );
        assert_eq!(chat_picture_id(&json!({"id": "19:c@thread.tacv2"})), None);
        let msgs = json!([
            {"sender_mri": p, "sender": "Ann Lee"},
            {"sender_mri": "28:bot", "sender": "Bot"},
            {"sender_mri": "8:orgid:00000000-0000-0000-0000-000000000001", "sender": "Bo", "sender_app": "x"},
            {"sender_mri": "8:orgid:00000000-0000-0000-0000-000000000002", "sender": "Cy"}
        ])
        .to_string();
        assert_eq!(
            message_senders(&msgs),
            vec![
                (
                    "8:orgid:00000000-0000-0000-0000-000000000002".to_string(),
                    "Cy".to_string()
                ),
                (p.to_string(), "Ann Lee".to_string())
            ]
        );
        assert!(message_senders("not json").is_empty());
    }

    // TASK-1087: the picture someone changed is asked for by the address its
    // chat's thread names now, so the thread as read before goes.
    #[tokio::test]
    async fn a_changed_pictures_thread_is_read_again() {
        let server = teams_cli::test_support::MockServer::start();
        let client = server.sign_in();
        let chat = "19:pictures1087@thread.v2";
        server.json(
            "GET",
            "https://amer.ng.msg.teams.microsoft.com/v1/threads/",
            200,
            json!({"members": [{"id": "8:orgid:a"}]}),
        );
        let known = || api::known_member_ids(chat).is_some();
        api::thread_member_ids(&client, chat).await.unwrap();
        assert!(!picture_updates_changed(chat, 1), "seen for the first time");
        assert!(!picture_updates_changed(chat, 1) && known());
        assert!(picture_updates_changed(chat, 2) && !known());
    }
}

#[path = "backend_chat_files_post.rs"]
mod files_post;
use files_post::{FilesMessage, FilesWith, window_lists};
#[path = "backend_chat_on_its_way.rs"]
pub(super) mod on_its_way;
pub(crate) use on_its_way::drafts_at_quit;
#[cfg(test)]
#[path = "backend_chat_clip_tests.rs"]
mod clip_tests;
#[cfg(test)]
#[path = "backend_chat_edit_pictures_tests.rs"]
mod edit_pictures_tests;
#[cfg(test)]
#[path = "backend_chat_files_back_tests.rs"]
mod files_back_tests;
#[cfg(test)]
#[path = "backend_chat_own_chat_tests.rs"]
mod own_chat_tests;
#[cfg(test)]
#[path = "backend_chat_picture_list_tests.rs"]
mod picture_list_tests;
#[cfg(test)]
#[path = "backend_chat_picture_room_tests.rs"]
mod picture_room_tests;
#[cfg(test)]
#[path = "backend_chat_picture_status_tests.rs"]
mod picture_status_tests;
#[cfg(test)]
#[path = "backend_chat_refusal_tests.rs"]
mod refusal_tests;
#[cfg(test)]
#[path = "backend_chat_send_paths_tests.rs"]
mod send_paths_tests;
#[cfg(test)]
#[path = "backend_chat_sent_files_tests.rs"]
mod sent_files_tests;
#[cfg(test)]
#[path = "backend_chat_sent_pictures_tests.rs"]
mod sent_pictures_tests;
