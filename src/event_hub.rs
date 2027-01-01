// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! In-process hub for Trouter push events, so embedders (the desktop app)
//! receive them as data instead of only seeing them printed.
//!
//! Based on the event hub and data-frame decoding by @mrowlinson in
//! eisbaw/ost#10 and eisbaw/ost#89. This version uses a broadcast channel,
//! so each subscriber is woken per event instead of polling a queue.

use std::sync::OnceLock;

use serde_json::Value;
use tokio::sync::broadcast;

/// What a pushed event is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// A chat-service event: new or edited message, conversation update.
    Chat,
    /// A call notification (incoming call, call state).
    Call,
    /// Trouter (re)connected; `json` is empty. Teams replays its offline
    /// queue then.
    Connected,
    /// A Better Together command from one of the user's Teams devices
    /// (`api::better_together::Message` JSON), already acknowledged.
    BetterTogether,
    /// A message on a room remote session (`{url, body}`: the Trouter path
    /// it came to and its JSON body), already acknowledged.
    RoomRemote,
    /// Your calendar changed (an event created, updated or deleted, by you
    /// anywhere or by someone else): Teams' `tpsUpdate/calendar` push, a
    /// `CalendarScenario` (`{eventType, rawPayload: {ActionType,
    /// EventInfo}}`). Teams' calendar reloads on it.
    Calendar,
    /// A presence push (`{"presence": [{mri, presence: {…}}]}`) for the
    /// people the socket follows (`api::presence::parse_push`).
    Presence,
    /// Trouter says pushes may have been lost while the socket was away
    /// (`trouter.message_loss`): `{"tags": [...]}`, the flows to read again
    /// ("messaging", "" for presence, "tps", ...), each told once per loss.
    MessageLoss,
}

/// One pushed event; `json` is the decoded event body.
#[derive(Debug, Clone)]
pub struct Event {
    pub kind: EventKind,
    pub json: String,
    /// The sign-in session it was published in ([`crate::auth::session`]):
    /// what it brings is kept only while that sign-in holds (TASK-0707).
    pub session: u64,
}

/// Events buffered per slow subscriber before the oldest are dropped.
const CAPACITY: usize = 1024;

fn sender() -> &'static broadcast::Sender<Event> {
    static TX: OnceLock<broadcast::Sender<Event>> = OnceLock::new();
    TX.get_or_init(|| broadcast::channel(CAPACITY).0)
}

/// Publish one event. Never blocks; with no subscribers it is dropped.
pub fn publish(kind: EventKind, json: String) {
    let _ = sender().send(Event {
        kind,
        json,
        session: crate::auth::session(),
    });
}

/// Receive every event published from now on.
pub fn subscribe() -> broadcast::Receiver<Event> {
    sender().subscribe()
}

/// The conversation ids a chat-service event changed. Handles a single
/// event or an `eventMessages` batch, and reads the id from
/// `resource.conversationLink` (`…/conversations/<id>`), `resourceLink`, or
/// `resource.id` for conversation updates.
fn conversation_ids_in(events: &[Value]) -> Vec<String> {
    let mut ids = Vec::new();
    for ev in events {
        if is_control(ev) {
            continue;
        }
        if let Some(id) = event_conversation_id(ev)
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }
    ids
}

/// The conversations a chat-service event brought a new message to from
/// someone other than `me` (an MRI): the ones it makes unread, as Teams
/// does. Conversation and thread updates (a chat hidden or shown by any of
/// your clients, members, read horizons) and your own messages (sent from
/// another device) leave the unread state alone. Ids as `conversation_ids`.
fn unread_conversation_ids_in(events: &[Value], me: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for ev in events {
        let new_message = ev
            .get("resourceType")
            .and_then(|t| t.as_str())
            .is_some_and(|t| t == "NewMessage");
        if !new_message || is_control(ev) || is_read_horizon(ev) {
            continue;
        }
        let from = ev
            .pointer("/resource/from")
            .and_then(|f| f.as_str())
            .and_then(|f| f.rsplit("/contacts/").next())
            .unwrap_or_default();
        if !me.is_empty() && from.eq_ignore_ascii_case(me) {
            continue;
        }
        if let Some(id) = event_conversation_id(ev)
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }
    ids
}

/// The events of a chat-service push: a single event or an
/// `eventMessages` batch (none when it isn't JSON).
fn chat_events(json: &str) -> Vec<Value> {
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    match v.get_mut("eventMessages").map(Value::take) {
        Some(Value::Array(list)) => list,
        Some(other) => {
            // (not a batch after all: the event as it came)
            v["eventMessages"] = other;
            vec![v]
        }
        None => vec![v],
    }
}

/// A chat-service push, parsed once for everything read from it (each
/// free function below parses its argument anew).
pub struct ChatPush {
    events: Vec<Value>,
}

impl ChatPush {
    pub fn parse(json: &str) -> Self {
        Self {
            events: chat_events(json),
        }
    }

    /// [`conversation_ids`].
    pub fn conversation_ids(&self) -> Vec<String> {
        conversation_ids_in(&self.events)
    }

    /// [`unread_conversation_ids`].
    pub fn unread_conversation_ids(&self, me: &str) -> Vec<String> {
        unread_conversation_ids_in(&self.events, me)
    }

    /// The new messages that leave a chat listed as empty (TASK-0707): a
    /// member change or other `ThreadActivity/…`, or a call's
    /// `Event/Call`, by conversation, with the pushed message.
    pub fn quiet_messages(&self) -> Vec<(String, Value)> {
        self.events
            .iter()
            .filter(|ev| ev.get("resourceType").and_then(|t| t.as_str()) == Some("NewMessage"))
            .filter(|ev| {
                ev.pointer("/resource/messagetype")
                    .and_then(|t| t.as_str())
                    .is_some_and(|t| t.starts_with("ThreadActivity/") || t == "Event/Call")
            })
            .filter_map(|ev| Some((event_conversation_id(ev)?, ev.get("resource")?.clone())))
            .collect()
    }

    /// The notifications it brought to your Activity feed, by their ids
    /// there: what the feed's next page has to hold (TASK-1465).
    pub fn feed_items(&self) -> Vec<String> {
        self.events
            .iter()
            .filter(|ev| ev.get("resourceType").and_then(|t| t.as_str()) == Some("NewMessage"))
            .filter(|ev| {
                event_conversation_id(ev)
                    .is_some_and(|id| crate::api::activity::is_feed_conversation(&id))
            })
            .filter_map(|ev| Some(ev.pointer("/resource/id")?.as_str()?.to_string()))
            .collect()
    }

    /// [`notification_streams`].
    pub fn notification_streams(&self) -> Vec<String> {
        notification_streams_in(&self.events)
    }

    /// [`call_activity`].
    pub fn call_activity(&self) -> bool {
        call_activity_in(&self.events)
    }

    /// [`message_events`].
    pub fn message_events(&self) -> Vec<PushedMessage> {
        message_events_in(&self.events)
    }

    /// [`typing_events`].
    pub fn typing_events(&self) -> Vec<Typing> {
        typing_events_in(&self.events)
    }

    /// The new messages this push carries whole, by conversation: what a
    /// client can show straight from the push, as Teams does, instead of
    /// fetching the conversation's page again. A conversation is
    /// `complete` when that is everything the push says about it; any
    /// other event for it (an edit, a delete, a reaction, a read receipt,
    /// a member change, a message without its content) still needs the
    /// fetch. Typing indicators say nothing either way. Only chats (not a
    /// channel, its posts or replies, nor a `48:` stream) are listed.
    pub fn whole_messages(&self) -> Vec<WholeMessages> {
        whole_messages_in(&self.events)
    }

    /// What the push says about each chat's messages, for an open chat to
    /// apply in place as Teams does ([`ChatEvents`], TASK-0849).
    pub fn chat_events(&self) -> Vec<ChatEvents> {
        chat_events_in(&self.events)
    }

    /// [`list_changes`]: what each chat's events change of its row, but
    /// for the message changes a client settles itself
    /// ([`Self::message_changes`]).
    pub fn list_changes(&self) -> Vec<(String, ListChange)> {
        list_changes_in(&self.events)
    }

    /// The new messages this push carries whole for the chat list's rows
    /// (TASK-0882): as [`Self::whole_messages`], files too (a row's preview
    /// is made from the message alone, `row_preview`, as a list read makes
    /// it from the chat's last message).
    pub fn row_messages(&self) -> Vec<WholeMessages> {
        whole_messages_by(&self.events, &ROW_MESSAGE_TYPES)
    }

    /// The edits, deletes and reactions this push carries of chat messages
    /// (TASK-0882), each with the message as it is now: a client settles a
    /// chat's row from them (a reaction, or a change to an older message
    /// than the row's newest, changes nothing it shows; an edit of the
    /// newest changes its preview) instead of reading the list.
    /// [`Self::list_changes`] leaves them out.
    pub fn message_changes(&self) -> Vec<MessageChange> {
        self.events
            .iter()
            .filter(|ev| !is_control(ev))
            .filter_map(|ev| {
                let kind = message_change_kind(ev)?;
                Some(MessageChange {
                    conversation_id: event_conversation_id(ev)?,
                    kind,
                    message: ev.get("resource")?.clone(),
                })
            })
            .collect()
    }

    /// The suggested replies each conversation update in the push carries
    /// (`properties.quickReplyAugmentation`, the JSON text Cortana writes a
    /// few seconds after a message lands): Teams shows them from the push
    /// and reads nothing (TASK-0879).
    pub fn suggested_replies(&self) -> Vec<(String, String)> {
        self.events
            .iter()
            .filter(|ev| {
                ev.get("resourceType")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.eq_ignore_ascii_case("ConversationUpdate"))
            })
            .filter_map(|ev| {
                let id = event_conversation_id(ev)?;
                let p = ev
                    .pointer("/resource/properties/quickReplyAugmentation")
                    .and_then(Value::as_str)?;
                Some((id, p.to_string()))
            })
            .collect()
    }

    /// Each conversation update in the push: its conversation, and the read
    /// horizon and the "Mark as unread" bookmark it carries
    /// (`api::read_marks`).
    pub fn conversation_reads(&self) -> Vec<(String, Option<String>, Option<String>)> {
        self.events
            .iter()
            .filter(|ev| {
                ev.get("resourceType")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.eq_ignore_ascii_case("ConversationUpdate"))
            })
            .filter_map(|ev| {
                let property = |name: &str| {
                    ev.pointer(&format!("/resource/properties/{name}"))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                };
                Some((
                    event_conversation_id(ev)?,
                    property("consumptionhorizon"),
                    property("consumptionHorizonBookmark"),
                ))
            })
            .collect()
    }

    /// The read horizon each conversation update in the push carries
    /// (`properties.consumptionhorizon`, "{id};{time};{clientMessageId}"),
    /// for telling a client's own read's echo from another client's change
    /// (TASK-0849).
    pub fn conversation_horizons(&self) -> Vec<(String, String)> {
        self.events
            .iter()
            .filter(|ev| {
                ev.get("resourceType")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.eq_ignore_ascii_case("ConversationUpdate"))
            })
            .filter_map(|ev| {
                let id = event_conversation_id(ev)?;
                let h = ev
                    .pointer("/resource/properties/consumptionhorizon")
                    .and_then(Value::as_str)?;
                Some((id, h.to_string()))
            })
            .collect()
    }
}

/// What a push changed of one conversation, as a client's chat list sees
/// it (TASK-0849): the strongest of its events'.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListChange {
    /// Read horizons only: someone's read receipt
    /// (`ThreadActivity/MemberConsumptionHorizonUpdate`). A row doesn't
    /// show it.
    Horizon,
    /// Its conversation's properties (`ConversationUpdate`): your read
    /// horizon (each read pushes one back), or a hide, a mute, Mark as
    /// unread on another device. Only the client knows its own read's echo.
    Conversation,
    /// Thread facts a row shows: its topic, its members (`ThreadUpdate`,
    /// `ThreadActivity/*`), or an edit or a delete (maybe of its newest
    /// message).
    Thread,
    /// A new message: shown in the row at once. One carried whole is the
    /// client's to apply ([`ChatPush::whole_messages`]); any other (a file,
    /// a card, a call starting or ending) is read.
    Message,
}

/// What a pushed change did to a chat message (TASK-0882).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageChangeKind {
    /// Reacted to, or another property a row doesn't show changed.
    Reaction,
    Edit,
    Delete,
}

/// A chat message's pushed edit, delete or reaction
/// ([`ChatPush::message_changes`]).
#[derive(Debug, Clone, PartialEq)]
pub struct MessageChange {
    pub conversation_id: String,
    pub kind: MessageChangeKind,
    /// The message as it is now (the push's `resource`, as a conversation's
    /// page lists it).
    pub message: Value,
}

/// The message types whose changes [`ChatPush::message_changes`] carries:
/// people's text, rich text and files. A card's, a call's or a system
/// message's change may change what its row shows in other ways.
const CHANGED_MESSAGE_TYPES: [&str; 4] = [
    "Text",
    "RichText",
    "RichText/Html",
    "RichText/Media_GenericFile",
];

/// Whether `ev` changes a chat message a client can settle its row from:
/// an edit, a delete or a reaction (a `MessageUpdate`, or a `NewMessage`
/// that edits or deletes, Skype's way) of a person's message, numbered,
/// with its arrival time, in a chat.
fn message_change_kind(ev: &Value) -> Option<MessageChangeKind> {
    let kind = ev.get("resourceType").and_then(Value::as_str)?;
    let r = ev.get("resource")?;
    let text = |k: &str| r.get(k).and_then(Value::as_str);
    let deleted = r.get("deletetime").is_some() || r.pointer("/properties/deletetime").is_some();
    let edited = r.get("skypeeditedid").is_some() || r.pointer("/properties/edittime").is_some();
    let update = kind.eq_ignore_ascii_case("MessageUpdate");
    let numbered =
        text("id").is_some_and(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit()));
    let ok = (update || (kind.eq_ignore_ascii_case("NewMessage") && (deleted || edited)))
        && CHANGED_MESSAGE_TYPES.contains(&text("messagetype").unwrap_or_default())
        && numbered
        && text("originalarrivaltime").is_some_and(|t| !t.is_empty())
        && text("conversationLink").is_none_or(|l| !l.contains(";messageid="))
        && event_conversation_id(ev).is_some_and(|id| is_chat_conversation(&id));
    ok.then_some(if deleted {
        MessageChangeKind::Delete
    } else if edited {
        MessageChangeKind::Edit
    } else {
        MessageChangeKind::Reaction
    })
}

/// [`ChatPush::list_changes`].
fn list_changes_in(events: &[Value]) -> Vec<(String, ListChange)> {
    let mut out: Vec<(String, ListChange)> = Vec::new();
    for ev in events {
        // (A message change a client settles itself: message_changes.)
        if is_control(ev) || message_change_kind(ev).is_some() {
            continue;
        }
        let Some(id) = event_conversation_id(ev) else {
            continue;
        };
        let kind = ev
            .get("resourceType")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let r = ev.get("resource");
        let mtype = r
            .and_then(|r| r.get("messagetype"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let changed = r.is_some_and(|r| {
            r.get("skypeeditedid").is_some()
                || r.get("deletetime").is_some()
                || r.pointer("/properties/deletetime").is_some()
                || r.pointer("/properties/edittime").is_some()
        });
        let change = if kind.eq_ignore_ascii_case("ConversationUpdate") {
            ListChange::Conversation
        } else if kind.eq_ignore_ascii_case("NewMessage") {
            if mtype.eq_ignore_ascii_case("ThreadActivity/MemberConsumptionHorizonUpdate") {
                ListChange::Horizon
            } else if mtype.starts_with("ThreadActivity/") || changed {
                ListChange::Thread
            } else {
                ListChange::Message
            }
        } else if kind.eq_ignore_ascii_case("MessageUpdate") {
            ListChange::Thread
        } else {
            // ThreadUpdate and anything else: thread facts.
            ListChange::Thread
        };
        match out.iter_mut().find(|(i, _)| *i == id) {
            Some((_, c)) => *c = (*c).max(change),
            None => out.push((id, change)),
        }
    }
    out
}

/// The new messages a push carries whole for one chat
/// ([`ChatPush::whole_messages`]).
#[derive(Debug, Clone, PartialEq)]
pub struct WholeMessages {
    pub conversation_id: String,
    /// The messages, as the chat service lists them in a conversation's
    /// page (the push's `resource`), in the push's order.
    pub messages: Vec<Value>,
    /// Nothing else in the push is about this chat.
    pub complete: bool,
}

/// What a push says about one chat's messages (TASK-0849: Teams applies
/// edits, deletes, reactions, files and read receipts from the push and
/// reads nothing; OST read the open chat again for each, six requests a
/// time). `messages` are new and changed messages carried whole (each the
/// message as a page lists it: an edit's new content, a delete's empty one,
/// a reaction's `properties.emotions`), in the push's order; `receipts` the
/// read receipts. `unapplied` names what an open chat can't apply from the
/// push (its page is read again): a system event, a call, a card, a
/// message without its content.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatEvents {
    pub conversation_id: String,
    pub messages: Vec<Value>,
    pub receipts: Vec<Receipt>,
    pub unapplied: Vec<String>,
    /// Something a page alone doesn't bring changed (the chat is read in
    /// full): a pin (`ThreadActivity/PinnedItemsUpdate`, the thread's pins
    /// are read with it), a thread update (its topic, members, pins), your
    /// history removed (`properties.clearHistoryTime`).
    pub full: bool,
    /// Someone was added or removed (`ThreadActivity/AddMember` or
    /// `DeleteMember`): the chat's Seen follows its new roster, as Teams'
    /// does (TASK-0916). The event itself is in `unapplied` (its page shows
    /// it).
    pub roster_changed: bool,
}

/// A member's read receipt (`ThreadActivity/MemberConsumptionHorizonUpdate`,
/// its content `{"user", "consumptionhorizon", "messageVisibilityTime"}`).
#[derive(Debug, Clone, PartialEq)]
pub struct Receipt {
    pub user: String,
    /// "{arrival ms};{time};{client message id}".
    pub horizon: String,
    /// None when the receipt doesn't say (Teams free's leave it out).
    pub visibility_time: Option<u64>,
}

/// Message types an open chat applies from a push: text, rich text and a
/// file (a page lists each the same way).
const CARRIED_MESSAGE_TYPES: [&str; 4] = [
    "Text",
    "RichText",
    "RichText/Html",
    "RichText/Media_GenericFile",
];

/// A NewMessage or MessageUpdate carrying its message whole: a numbered id,
/// a carried type, its sender and content. A delete carries no content
/// (the chat service gives a deleted message with `deletetime` and none:
/// TASK-0849's 2026-12-17 21:38 UTC re-measure read the page again for
/// each of the sender's deletes); its id is what it says. Skype's edit form
/// (a new message naming the old one, `skypeeditedid`) isn't carried.
fn carried_message(ev: &Value) -> Option<&Value> {
    let r = ev.get("resource")?;
    let text = |k: &str| r.get(k).and_then(Value::as_str);
    let numbered =
        text("id").is_some_and(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit()));
    let deleted = r.get("deletetime").is_some() || r.pointer("/properties/deletetime").is_some();
    // (Skype's edit form is a new message naming the one it edits; the
    // service's update of a message may name it too: its deletes do,
    // TASK-0849's 2026-12-18 23:55 UTC re-measure.)
    let skype_edit = ev.get("resourceType").and_then(Value::as_str) == Some("NewMessage")
        && r.get("skypeeditedid").is_some();
    (CARRIED_MESSAGE_TYPES.contains(&text("messagetype").unwrap_or_default())
        && numbered
        && (deleted || text("from").is_some_and(|f| !f.is_empty()))
        && (deleted || text("content").is_some())
        && !skype_edit
        && text("conversationLink").is_none_or(|l| !l.contains(";messageid=")))
    .then_some(r)
}

/// A pushed message's field names (its resource's, and its properties'),
/// whether its id is numbered: no values.
fn shape_of(ev: &Value) -> String {
    let names = |v: Option<&Value>| {
        let mut k: Vec<&str> = v
            .and_then(Value::as_object)
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        k.sort_unstable();
        k.join(",")
    };
    let r = ev.get("resource");
    let numbered = r
        .and_then(|r| r.get("id"))
        .and_then(Value::as_str)
        .is_some_and(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit()));
    format!(
        "numbered id {numbered}; keys {}; properties {}",
        names(r),
        names(r.and_then(|r| r.get("properties")))
    )
}

/// A read receipt's member, horizon and visibility time.
fn receipt_of(ev: &Value) -> Option<Receipt> {
    let content = ev.pointer("/resource/content")?.as_str()?;
    let v: Value = serde_json::from_str(content).ok()?;
    let user = v.get("user")?.as_str()?.to_ascii_lowercase();
    let horizon = v.get("consumptionhorizon")?.as_str()?.to_string();
    let visibility_time = v.get("messageVisibilityTime").and_then(|t| {
        t.as_u64()
            .or_else(|| t.as_str().and_then(|s| s.parse().ok()))
    });
    (!user.is_empty() && !horizon.is_empty()).then_some(Receipt {
        user,
        horizon,
        visibility_time,
    })
}

/// [`ChatPush::chat_events`]: one entry per chat the push names. A
/// conversation update (a read horizon, a hide, a mute) changes nothing
/// shown; one removing your history, a thread update and a pin read the
/// chat in full (`full`).
fn chat_events_in(events: &[Value]) -> Vec<ChatEvents> {
    let mut out: Vec<ChatEvents> = Vec::new();
    for ev in events {
        if is_control(ev) {
            continue;
        }
        let Some(id) = event_conversation_id(ev).filter(|i| is_chat_conversation(i)) else {
            continue;
        };
        let i = match out.iter().position(|c| c.conversation_id == id) {
            Some(i) => i,
            None => {
                out.push(ChatEvents {
                    conversation_id: id,
                    ..Default::default()
                });
                out.len() - 1
            }
        };
        let kind = ev
            .get("resourceType")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let mtype = ev
            .pointer("/resource/messagetype")
            .and_then(Value::as_str)
            .unwrap_or_default();
        // (Your read horizon, a hide, a mute: nothing shown changes.)
        if kind.eq_ignore_ascii_case("ConversationUpdate") {
            if ev
                .pointer("/resource/properties/clearHistoryTime")
                .is_some()
            {
                out[i].full = true;
            }
            continue;
        }
        if kind.eq_ignore_ascii_case("ThreadUpdate")
            || mtype.eq_ignore_ascii_case("ThreadActivity/PinnedItemsUpdate")
        {
            out[i].full = true;
            continue;
        }
        let message =
            kind.eq_ignore_ascii_case("NewMessage") || kind.eq_ignore_ascii_case("MessageUpdate");
        if message
            && (mtype.eq_ignore_ascii_case("ThreadActivity/AddMember")
                || mtype.eq_ignore_ascii_case("ThreadActivity/DeleteMember"))
        {
            out[i].roster_changed = true;
        }
        if message && mtype.eq_ignore_ascii_case("ThreadActivity/MemberConsumptionHorizonUpdate") {
            match receipt_of(ev) {
                Some(r) => out[i].receipts.push(r),
                None => out[i]
                    .unapplied
                    .push(format!("{kind} {mtype} (no receipt)")),
            }
        } else if let Some(r) = carried_message(ev).filter(|_| message) {
            out[i].messages.push(r.clone());
        } else if message && CARRIED_MESSAGE_TYPES.contains(&mtype) {
            // (What it carries, by name only: the run's log tells why a
            // message of a carried type wasn't applied in place.)
            out[i]
                .unapplied
                .push(format!("{kind} {mtype} ({})", shape_of(ev)));
        } else {
            out[i].unapplied.push(format!("{kind} {mtype}"));
        }
    }
    out
}

/// Message types shown from a push without a fetch: a person's (or bot's)
/// text and rich text. Cards, media, calls and system events have parts a
/// page adds (names, recaps, linked calls), so they're fetched.
const WHOLE_MESSAGE_TYPES: [&str; 3] = ["Text", "RichText", "RichText/Html"];

/// The message types a chat list row is brought up to date from: as
/// [`WHOLE_MESSAGE_TYPES`], and files (TASK-0882).
const ROW_MESSAGE_TYPES: [&str; 4] = [
    "Text",
    "RichText",
    "RichText/Html",
    "RichText/Media_GenericFile",
];

/// Whether an event is a new message a client can show as it came: a
/// NewMessage of a [`WHOLE_MESSAGE_TYPES`] type in a chat, not an edit or
/// a delete, with its id, sender, time and content.
fn is_whole_new_message(ev: &Value, types: &[&str]) -> bool {
    if ev.get("resourceType").and_then(Value::as_str) != Some("NewMessage") {
        return false;
    }
    let Some(r) = ev.get("resource") else {
        return false;
    };
    let text = |k: &str| r.get(k).and_then(Value::as_str);
    let has = |k: &str| text(k).is_some_and(|v| !v.is_empty());
    let kind = text("messagetype").unwrap_or_default();
    // (An edit of an older message, Skype's way, or a delete.)
    let changed = r.get("skypeeditedid").is_some()
        || r.get("deletetime").is_some()
        || r.pointer("/properties/deletetime").is_some()
        || r.pointer("/properties/edittime").is_some();
    // The chat service numbers messages by arrival; a page orders by it.
    let numbered =
        text("id").is_some_and(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit()));
    types.contains(&kind)
        && !changed
        && numbered
        && has("from")
        && (has("originalarrivaltime") || has("composetime"))
        && text("content").is_some()
        // A channel reply's link names its post (`…;messageid=<post>`).
        && text("conversationLink").is_some_and(|l| !l.contains(";messageid="))
}

/// Whether a conversation id is a chat's (not a channel's or a stream's).
fn is_chat_conversation(id: &str) -> bool {
    (id.starts_with("19:") || id.starts_with("8:"))
        && !id.contains(';')
        && !crate::api::is_channel_thread(id)
}

/// [`ChatPush::whole_messages`].
fn whole_messages_in(events: &[Value]) -> Vec<WholeMessages> {
    whole_messages_by(events, &WHOLE_MESSAGE_TYPES)
}

/// The new messages of these types carried whole, by conversation.
fn whole_messages_by(events: &[Value], types: &[&str]) -> Vec<WholeMessages> {
    let mut out: Vec<WholeMessages> = Vec::new();
    for ev in events {
        if is_control(ev) {
            continue;
        }
        let Some(id) = event_conversation_id(ev) else {
            continue;
        };
        let whole = is_chat_conversation(&id) && is_whole_new_message(ev, types);
        let i = match out.iter().position(|w| w.conversation_id == id) {
            Some(i) => i,
            None => {
                out.push(WholeMessages {
                    conversation_id: id,
                    messages: Vec::new(),
                    complete: true,
                });
                out.len() - 1
            }
        };
        if whole && let Some(r) = ev.get("resource") {
            out[i].messages.push(r.clone());
        } else {
            out[i].complete = false;
        }
    }
    out
}

/// The conversation ids a chat-service event changed. Handles a single
/// event or an `eventMessages` batch, and reads the id from
/// `resource.conversationLink` (`…/conversations/<id>`), `resourceLink`, or
/// `resource.id` for conversation updates.
pub fn conversation_ids(json: &str) -> Vec<String> {
    ChatPush::parse(json).conversation_ids()
}

/// The conversations a chat-service event brought a new message to from
/// someone other than `me` (an MRI): the ones it makes unread, as Teams
/// does. Conversation and thread updates (a chat hidden or shown by any of
/// your clients, members, read horizons) and your own messages (sent from
/// another device) leave the unread state alone. Ids as `conversation_ids`.
pub fn unread_conversation_ids(json: &str, me: &str) -> Vec<String> {
    ChatPush::parse(json).unread_conversation_ids(me)
}

/// The conversations a push names as Activity threads (Teams free's feed,
/// threadType `streamofnotifications`, made when the first activity
/// comes).
pub fn notification_streams(json: &str) -> Vec<String> {
    ChatPush::parse(json).notification_streams()
}

/// Whether a chat-service push says a call started or ended in a chat
/// (a NewMessage of type `Event/Call`: a meeting or call starting, or its
/// `<ended/>` record). Your call on another device starts and ends with
/// one, so the user call store is worth reading again then (Teams hears
/// of it as SlimCore's pushed ActiveCallStart / ActiveCallEnd).
pub fn call_activity(json: &str) -> bool {
    ChatPush::parse(json).call_activity()
}

/// New user messages (text and rich text) in a chat-service event; typing
/// and other control messages, edits and system events are skipped.
pub fn message_events(json: &str) -> Vec<PushedMessage> {
    ChatPush::parse(json).message_events()
}

/// Typing indicators in a chat-service event (`Control/Typing` and
/// `Control/ClearTyping` messages).
pub fn typing_events(json: &str) -> Vec<Typing> {
    ChatPush::parse(json).typing_events()
}

/// Someone read the chat (`ThreadActivity/MemberConsumptionHorizonUpdate`,
/// how Teams free pushes a read receipt): it changes the Seen marks, not
/// what is unread.
fn is_read_horizon(ev: &serde_json::Value) -> bool {
    ev.pointer("/resource/messagetype")
        .and_then(|t| t.as_str())
        .is_some_and(|t| t.eq_ignore_ascii_case("ThreadActivity/MemberConsumptionHorizonUpdate"))
}

/// The conversations a push names as Activity threads (Teams free's feed,
/// threadType `streamofnotifications`, made when the first activity
/// comes).
fn notification_streams_in(events: &[Value]) -> Vec<String> {
    let mut ids = Vec::new();
    for ev in events {
        let Some(r) = ev.get("resource") else {
            continue;
        };
        let kind = [
            "/threadtype",
            "/threadProperties/threadType",
            "/properties/threadType",
        ]
        .iter()
        .find_map(|p| r.pointer(p).and_then(|t| t.as_str()));
        if !kind.is_some_and(|k| k.eq_ignore_ascii_case("streamofnotifications")) {
            continue;
        }
        let id = event_conversation_id(ev)
            .or_else(|| r.get("id").and_then(|i| i.as_str()).map(str::to_string));
        if let Some(id) = id.filter(|i| i.starts_with("19:"))
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }
    ids
}

/// Typing indicators and other control messages change nothing shown.
fn is_control(ev: &serde_json::Value) -> bool {
    ev.pointer("/resource/messagetype")
        .and_then(|t| t.as_str())
        .is_some_and(|t| t.starts_with("Control/"))
}

/// The conversation an event is about (chats "19:…", "48:…" streams and
/// one-on-ones "8:…" only).
fn event_conversation_id(ev: &serde_json::Value) -> Option<String> {
    let resource = ev.get("resource");
    // Messages link to …/conversations/<id>; thread changes (members,
    // read horizons) to …/threads/<id>.
    let from_link = |link: Option<&serde_json::Value>| {
        let l = link.and_then(|l| l.as_str())?;
        l.split("/conversations/")
            .nth(1)
            .or_else(|| l.split("/threads/").nth(1))
            .map(|rest| rest.split(['/', '?']).next().unwrap_or(rest).to_string())
    };
    from_link(resource.and_then(|r| r.get("conversationLink")))
        .or_else(|| from_link(ev.get("resourceLink")))
        .or_else(|| {
            let is_conv = ev
                .get("resourceType")
                .and_then(|t| t.as_str())
                .is_some_and(|t| t.eq_ignore_ascii_case("ConversationUpdate"));
            is_conv
                .then(|| resource.and_then(|r| r.get("id")).and_then(|i| i.as_str()))
                .flatten()
                .map(str::to_string)
        })
        .filter(|i| i.starts_with("19:") || i.starts_with("48:") || i.starts_with("8:"))
}

/// Whether a chat-service push says a call started or ended in a chat
/// (a NewMessage of type `Event/Call`: a meeting or call starting, or its
/// `<ended/>` record). Your call on another device starts and ends with
/// one, so the user call store is worth reading again then (Teams hears
/// of it as SlimCore's pushed ActiveCallStart / ActiveCallEnd).
fn call_activity_in(events: &[Value]) -> bool {
    events.iter().any(|ev| {
        ev.get("resourceType").and_then(|t| t.as_str()) == Some("NewMessage")
            && ev
                .pointer("/resource/messagetype")
                .and_then(|t| t.as_str())
                .is_some_and(|t| t.eq_ignore_ascii_case("Event/Call"))
    })
}

/// A chat message pushed to us.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushedMessage {
    pub conversation_id: String,
    pub sender_name: String,
    /// Sender MRI, e.g. `8:orgid:<oid>`.
    pub sender_mri: String,
    /// The banner's words: the message's text; for one with no text of its
    /// own, Teams' toast words for it ("Message has no preview", …:
    /// api::no_text, TASK-1140). A file, a picture, a voice message, a
    /// location or a video is named even when there is text ("Sent an
    /// image"), as in Teams. Only the banner reads it; it is never stored,
    /// quoted or sent on.
    pub text: String,
    /// `text` is a label Teams keeps with message previews off (a file, a
    /// picture, a voice message, a location, a video).
    pub label: bool,
    /// The message's own text, empty when it has none: what the banner of a
    /// message that @mentions you shows, also beside a picture or a file.
    pub own_text: String,
    /// The words of the call's chat bubble, which Teams makes in a function
    /// of its own (api::no_text's `bubble_words`); empty: no bubble.
    pub bubble: String,
    /// Who the message @mentions (MRIs, lowercase).
    pub mentions: Vec<String>,
    /// Sent as Urgent (`properties.importance`): Teams lets it through Do
    /// not disturb.
    pub urgent: bool,
    /// The message's id (for reacting to it from a notification).
    pub message_id: String,
    /// A channel reply: the post it replies to (its thread).
    pub root_id: Option<String>,
    /// The message's `version` as pushed (empty when it has none): the
    /// same message delivered again has the same one (TASK-1135).
    pub version: String,
}

/// The MRIs a message mentions, from `properties.mentions` (a JSON array,
/// usually sent as a string holding one).
fn mentions_of(props: Option<&serde_json::Value>) -> Vec<String> {
    let Some(raw) = props.and_then(|p| p.get("mentions")) else {
        return Vec::new();
    };
    let list = match raw {
        serde_json::Value::String(s) => serde_json::from_str(s).unwrap_or_default(),
        v => v.clone(),
    };
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m.get("mri")?.as_str())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// New user messages (text and rich text) in a chat-service event; typing
/// and other control messages, edits and system events are skipped.
fn message_events_in(events: &[Value]) -> Vec<PushedMessage> {
    events
        .iter()
        .filter_map(|ev| {
            if ev.get("resourceType")?.as_str()? != "NewMessage" {
                return None;
            }
            let r = ev.get("resource")?;
            let kind = r.get("messagetype")?.as_str()?;
            if !(kind == "Text" || kind.starts_with("RichText")) {
                return None;
            }
            // (Deleted either way, top level or in properties: never
            // words for it, TASK-1140.)
            if r.get("skypeeditedid").is_some()
                || r.get("deletetime").is_some()
                || r.pointer("/properties/deletetime").is_some()
            {
                return None;
            }
            let link = r
                .get("conversationLink")
                .or_else(|| ev.get("resourceLink"))?
                .as_str()?;
            // A channel reply's link names its post too
            // ("…@thread.tacv2;messageid=<post>"); the conversation is the
            // channel.
            let conversation_id = link
                .split("/conversations/")
                .nth(1)?
                .split(['/', ';'])
                .next()?
                .to_string();
            let message_id = r
                .get("id")
                .and_then(|i| i.as_str())
                .unwrap_or_default()
                .to_string();
            let root_id = link
                .split(";messageid=")
                .nth(1)
                .map(|m| m.split('/').next().unwrap_or_default().to_string())
                .filter(|m| !m.is_empty() && *m != message_id);
            // (No content, or null: a file-only message may come so; it is
            // still a message.)
            // Without the messages it quotes: those are someone else's
            // words, or pictures (TASK-1141).
            let content = crate::api::preview_text::own_content(
                r.get("content").and_then(Value::as_str).unwrap_or_default(),
            );
            // (Emoticons alone aren't words: TASK-1140 answers for them.)
            let wordless = crate::api::strip_html(&content).trim().is_empty();
            let sender_mri = r
                .get("from")
                .and_then(|f| f.as_str())
                .and_then(|f| f.rsplit("/contacts/").next())
                .unwrap_or_default()
                .to_string();
            // No text of its own: Teams' toast words for what it is, for
            // the types Teams toasts; an edit gets none (TASK-1140).
            let edited = r.pointer("/properties/edittime").is_some();
            let mentions = mentions_of(r.get("properties"));
            // Its label comes before its text ("Sent an image" for a picture
            // with words, read live 2026-12-28), but not for a forwarded
            // message, nor for one that mentions everyone here (Teams shows
            // those by another toast type, with the text); one that mentions
            // you is told apart where the banner is made.
            let names_everyone = mentions.contains(&conversation_id.to_ascii_lowercase());
            let forwarded = r
                .pointer("/properties/forwardTemplateId")
                .is_some_and(|v| !v.is_null());
            let label_first = !forwarded && !names_everyone;
            let words = (!edited)
                .then(|| {
                    crate::api::no_text::toast_words_for(
                        kind,
                        &content,
                        r.get("properties"),
                        &sender_mri,
                    )
                })
                .flatten()
                .filter(|w| wordless || (w.label && label_first));
            // (An edit that leaves no words says nothing.)
            let own_text = if edited && wordless {
                String::new()
            } else {
                crate::api::preview_text::preview_text(&content)
            };
            let bubble = if own_text.is_empty() && !edited {
                crate::api::no_text::bubble_words(&crate::api::no_text::kind(
                    kind,
                    &content,
                    r.get("properties"),
                    &sender_mri,
                ))
            } else {
                own_text.clone()
            };
            let (text, label) = match words {
                Some(w) => (w.text, w.label),
                None if wordless => (String::new(), false),
                None => (own_text.clone(), false),
            };
            let sender_name = r
                .get("imdisplayname")
                .and_then(|n| n.as_str())
                .unwrap_or_default()
                .to_string();
            let urgent = r
                .pointer("/properties/importance")
                .and_then(|i| i.as_str())
                .is_some_and(|i| i.eq_ignore_ascii_case("urgent"));
            let version = match r.get("version") {
                Some(Value::String(v)) => v.clone(),
                Some(Value::Number(n)) => n.to_string(),
                _ => String::new(),
            };
            Some(PushedMessage {
                conversation_id,
                sender_name,
                sender_mri,
                text,
                label,
                own_text,
                bubble,
                mentions,
                urgent,
                message_id,
                root_id,
                version,
            })
        })
        .collect()
}

/// A typing change pushed for a chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typing {
    pub conversation_id: String,
    /// The typist's display name, if the event carries it.
    pub sender_name: String,
    /// The typist's MRI (`from`), e.g. `8:orgid:<oid>`.
    pub sender_mri: String,
    /// `Control/ClearTyping`: they stopped.
    pub stopped: bool,
}

/// Typing indicators in a chat-service event (`Control/Typing` and
/// `Control/ClearTyping` messages).
fn typing_events_in(events: &[Value]) -> Vec<Typing> {
    events
        .iter()
        .filter_map(|ev| {
            let r = ev.get("resource")?;
            let kind = r.get("messagetype")?.as_str()?;
            let stopped = match kind {
                "Control/Typing" => false,
                "Control/ClearTyping" => true,
                _ => return None,
            };
            let link = r
                .get("conversationLink")
                .or_else(|| ev.get("resourceLink"))?
                .as_str()?;
            let conversation_id = link
                .split("/conversations/")
                .nth(1)?
                .split('/')
                .next()?
                .to_string();
            let sender_name = r
                .get("imdisplayname")
                .and_then(|n| n.as_str())
                .unwrap_or_default()
                .to_string();
            let sender_mri = r
                .get("from")
                .and_then(|f| f.as_str())
                .and_then(|f| f.rsplit("/contacts/").next())
                .unwrap_or_default()
                .to_string();
            Some(Typing {
                conversation_id,
                sender_name,
                sender_mri,
                stopped,
            })
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "event_hub_preview_tests.rs"]
mod preview_tests;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {

    #[test]
    fn call_activity_is_a_call_event_message() {
        use super::call_activity;
        let started = r#"{"resourceType":"NewMessage","resource":{"messagetype":"Event/Call","content":"<partlist alt=\"\"></partlist>"}}"#;
        assert!(call_activity(started));
        let ended = r#"{"eventMessages":[{"resourceType":"ThreadUpdate","resource":{}},{"resourceType":"NewMessage","resource":{"messagetype":"Event/Call","content":"<ended/>"}}]}"#;
        assert!(call_activity(ended));
        let text =
            r#"{"resourceType":"NewMessage","resource":{"messagetype":"Text","content":"hi"}}"#;
        assert!(!call_activity(text));
        let topic = r#"{"resourceType":"NewMessage","resource":{"messagetype":"ThreadActivity/TopicUpdate"}}"#;
        assert!(!call_activity(topic));
        assert!(!call_activity("not json"));
    }

    #[test]
    fn mentions_and_channel_replies() {
        // Shaped like a real push for an @mention (content trimmed).
        let ev = serde_json::json!({ "eventMessages": [{
            "resourceType": "NewMessage",
            "resource": {
                "id": "1793889790000",
                "messagetype": "RichText/Html",
                "conversationLink": "https://x/v1/users/ME/conversations/19:abc@thread.tacv2;messageid=1793889784763",
                "from": "https://x/v1/users/ME/contacts/8:orgid:them",
                "imdisplayname": "Them",
                "content": "<p>hello <span itemtype=\"http://schema.skype.com/Mention\" itemscope=\"\" itemid=\"0\">OST Test 1</span></p>",
                "properties": { "mentions": "[{\"@type\":\"http://schema.skype.com/Mention\",\"itemid\":0,\"mri\":\"8:orgid:ME-OID\",\"mentionType\":\"person\",\"displayName\":\"OST Test 1\"}]" }
            }
        }]});
        let m = &message_events(&ev.to_string())[0];
        assert_eq!(m.conversation_id, "19:abc@thread.tacv2");
        assert_eq!(m.mentions, vec!["8:orgid:me-oid".to_string()]);
        assert_eq!(m.text, "hello OST Test 1");
        // A reply: its own id, and the post it replies to.
        assert_eq!(m.message_id, "1793889790000");
        assert_eq!(m.root_id.as_deref(), Some("1793889784763"));
        assert!(mentions_of(None).is_empty());
        assert!(mentions_of(Some(&serde_json::json!({ "mentions": "not json" }))).is_empty());
    }

    use super::*;

    #[test]
    fn subscribers_receive_published_events() {
        let mut rx = subscribe();
        publish(EventKind::Chat, "{\"a\":1}".into());
        let ev = rx.try_recv().unwrap();
        assert_eq!(ev.kind, EventKind::Chat);
        assert_eq!(ev.json, "{\"a\":1}");
    }

    #[test]
    fn conversation_ids_from_new_message_and_batches() {
        let one = r#"{"resourceType":"NewMessage","resourceLink":"https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19:a_b@unq.gbl.spaces/messages/17","resource":{"conversationLink":"https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19:a_b@unq.gbl.spaces","content":"hi"}}"#;
        assert_eq!(conversation_ids(one), vec!["19:a_b@unq.gbl.spaces"]);
        let batch = r#"{"eventMessages":[
            {"resourceType":"NewMessage","resourceLink":"https://x/v1/users/ME/conversations/19:c@thread.v2/messages/1"},
            {"resourceType":"ConversationUpdate","resource":{"id":"19:d@thread.v2"}},
            {"resourceType":"NewMessage","resourceLink":"https://x/v1/users/ME/conversations/19:c@thread.v2/messages/2"}]}"#;
        assert_eq!(
            conversation_ids(batch),
            vec!["19:c@thread.v2", "19:d@thread.v2"]
        );
    }

    #[test]
    fn conversation_ids_skips_typing_indicators() {
        let typing = r#"{"resourceType":"NewMessage","resourceLink":"https://x/v1/users/ME/conversations/19:a@thread.v2/messages/1","resource":{"messagetype":"Control/Typing","content":""}}"#;
        assert!(conversation_ids(typing).is_empty());
        let text = r#"{"resourceType":"NewMessage","resourceLink":"https://x/v1/users/ME/conversations/19:a@thread.v2/messages/2","resource":{"messagetype":"RichText/Html","content":"<p>hi</p>"}}"#;
        assert_eq!(conversation_ids(text), vec!["19:a@thread.v2"]);
    }

    #[test]
    fn message_events_extract_sender_and_text() {
        let m = r#"{"resourceType":"NewMessage","resource":{"messagetype":"RichText/Html","content":"<p>Hi &amp; bye</p>","imdisplayname":"Randy Northrup","from":"https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:abc","conversationLink":"https://x/v1/users/ME/conversations/19:a_b@unq.gbl.spaces"}}"#;
        let got = message_events(m);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].text, "Hi & bye");
        assert_eq!(got[0].sender_mri, "8:orgid:abc");
        assert_eq!(got[0].conversation_id, "19:a_b@unq.gbl.spaces");
        assert_eq!(got[0].root_id, None);
        let typing = m.replace("RichText/Html", "Control/Typing");
        assert!(message_events(&typing).is_empty());
    }

    #[test]
    fn typing_events_start_and_stop() {
        let start = r#"{"resourceType":"NewMessage","resource":{"messagetype":"Control/Typing","imdisplayname":"Randy Northrup","from":"https://x/v1/users/ME/contacts/8:orgid:abc","conversationLink":"https://x/v1/users/ME/conversations/19:a_b@unq.gbl.spaces"}}"#;
        assert_eq!(
            typing_events(start),
            vec![Typing {
                conversation_id: "19:a_b@unq.gbl.spaces".into(),
                sender_name: "Randy Northrup".into(),
                sender_mri: "8:orgid:abc".into(),
                stopped: false
            }]
        );
        let stop = start.replace("Control/Typing", "Control/ClearTyping");
        assert!(typing_events(&stop)[0].stopped);
        assert!(typing_events(r#"{"resource":{"messagetype":"RichText/Html"}}"#).is_empty());
    }

    #[test]
    fn conversation_ids_from_thread_updates() {
        let ev = r#"{"resourceType":"ThreadUpdate","resourceLink":"https://x/v1/threads/19:abc_def@unq.gbl.spaces?view=x","resource":{}}"#;
        assert_eq!(
            conversation_ids(ev),
            vec!["19:abc_def@unq.gbl.spaces".to_string()]
        );
    }

    #[test]
    fn unread_ids_only_for_others_new_messages() {
        // Hiding a chat (from any client) pushes conversation updates;
        // they make nothing unread, nor do your own messages.
        let batch = r#"{"eventMessages":[
            {"resourceType":"ConversationUpdate","resource":{"id":"19:hidden@thread.v2"}},
            {"resourceType":"ThreadUpdate","resourceLink":"https://x/v1/threads/19:t@thread.v2"},
            {"resourceType":"NewMessage","resource":{"messagetype":"Control/Typing","from":"https://x/v1/users/ME/contacts/8:orgid:them","conversationLink":"https://x/v1/users/ME/conversations/19:typing@thread.v2"}},
            {"resourceType":"NewMessage","resource":{"messagetype":"RichText/Html","from":"https://x/v1/users/ME/contacts/8:orgid:ME","conversationLink":"https://x/v1/users/ME/conversations/19:mine@thread.v2"}},
            {"resourceType":"NewMessage","resource":{"messagetype":"RichText/Html","from":"https://x/v1/users/ME/contacts/8:orgid:them","conversationLink":"https://x/v1/users/ME/conversations/19:new@thread.v2"}}]}"#;
        assert_eq!(
            unread_conversation_ids(batch, "8:orgid:me"),
            vec!["19:new@thread.v2"]
        );
        // Every one of them still changes the list.
        assert_eq!(conversation_ids(batch).len(), 4);
        assert!(unread_conversation_ids("not json", "8:orgid:me").is_empty());
    }

    #[test]
    fn read_receipts_change_seen_not_unread() {
        // Teams free's read receipt (captured 2026-11-28): a NewMessage
        // "from" the thread itself.
        let ev = r#"{"type":"EventMessage","resourceType":"NewMessage","resource":{"messagetype":"ThreadActivity/MemberConsumptionHorizonUpdate","type":"Message","isactive":false,"from":"https://notifications.skype.net/v1/users/ME/contacts/19:uni01_x@thread.v2","conversationLink":"https://notifications.skype.net/v1/users/ME/conversations/19:uni01_x@thread.v2","content":"{\"user\":\"8:live:.cid.b\",\"consumptionhorizon\":\"1795869453021;1795869470632;242\"}"}}"#;
        assert!(unread_conversation_ids(ev, "8:live:.cid.a").is_empty());
        // The open chat still reloads (its Seen marks).
        assert_eq!(conversation_ids(ev), vec!["19:uni01_x@thread.v2"]);
        assert!(message_events(ev).is_empty());
    }

    #[test]
    fn notification_streams_from_pushes() {
        // The pushes that make a personal account's Activity thread and
        // bring its first item (captured 2026-11-28).
        let thread = r#"{"resourceLink":"https://notifications.skype.net/v1/threads/19:stream01_t3u@thread.v2","resourceType":"ThreadUpdate","resource":{"id":"19:stream01_t3u@thread.v2","properties":{"productContext":"TFL","threadType":"streamofnotifications"}}}"#;
        let conv = r#"{"resourceLink":"https://notifications.skype.net/v1/users/ME/conversations/19:stream01_t3u@thread.v2","resourceType":"ConversationUpdate","resource":{"id":"19:stream01_t3u@thread.v2","threadProperties":{"threadType":"streamofnotifications"}}}"#;
        let item = r#"{"resourceType":"NewMessage","resource":{"messagetype":"Text","from":"https://notifications.skype.net/v1/users/ME/contacts/8:live:.cid.a","conversationLink":"https://notifications.skype.net/v1/users/ME/conversations/19:stream01_t3u@thread.v2","threadtype":"streamofnotifications","properties":{"activity":{"activityType":"reactionInChat"}}}}"#;
        for ev in [thread, conv, item] {
            assert_eq!(
                notification_streams(ev),
                vec!["19:stream01_t3u@thread.v2"],
                "{ev}"
            );
        }
        let chat = r#"{"resourceType":"NewMessage","resource":{"messagetype":"RichText/Html","conversationLink":"https://x/v1/users/ME/conversations/19:uni01_x@thread.v2","threadtype":"chat"}}"#;
        assert!(notification_streams(chat).is_empty());
        assert!(notification_streams("not json").is_empty());
    }

    /// One parse of a push answers every question the free functions do.
    #[test]
    fn a_parsed_push_reads_as_the_free_functions() {
        let batch = r#"{"eventMessages":[
            {"resourceType":"NewMessage","resource":{"messagetype":"Control/Typing","from":"https://x/v1/users/ME/contacts/8:orgid:them","conversationLink":"https://x/v1/users/ME/conversations/19:t@thread.v2"}},
            {"resourceType":"NewMessage","resource":{"id":"5","messagetype":"RichText/Html","content":"<p>hi</p>","from":"https://x/v1/users/ME/contacts/8:orgid:them","conversationLink":"https://x/v1/users/ME/conversations/19:new@thread.v2"}},
            {"resourceType":"NewMessage","resource":{"messagetype":"Event/Call","content":"<ended/>","conversationLink":"https://x/v1/users/ME/conversations/19:new@thread.v2"}}]}"#;
        for json in [
            batch,
            "not json",
            r#"{"eventMessages":"x","resourceType":"NewMessage"}"#,
        ] {
            let push = ChatPush::parse(json);
            assert_eq!(push.conversation_ids(), conversation_ids(json));
            assert_eq!(
                push.unread_conversation_ids("8:orgid:me"),
                unread_conversation_ids(json, "8:orgid:me")
            );
            assert_eq!(push.notification_streams(), notification_streams(json));
            assert_eq!(push.call_activity(), call_activity(json));
            assert_eq!(push.message_events(), message_events(json));
            assert_eq!(push.typing_events(), typing_events(json));
        }
        let push = ChatPush::parse(batch);
        assert!(push.call_activity());
        assert_eq!(push.message_events()[0].text, "hi");
        assert_eq!(push.typing_events().len(), 1);
        assert_eq!(
            push.unread_conversation_ids("8:orgid:me"),
            vec!["19:new@thread.v2"]
        );
        // A non-array `eventMessages` is one event, kept whole.
        let odd = ChatPush::parse(r#"{"eventMessages":"x","resourceType":"NewMessage"}"#);
        assert_eq!(odd.events.len(), 1);
        assert_eq!(odd.events[0]["eventMessages"], "x");
    }

    /// A pushed message shaped as the chat service sends it (content
    /// trimmed): `extra` adds or overrides resource fields.
    fn pushed(conv: &str, id: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut r = serde_json::json!({
            "id": id,
            "clientmessageid": format!("c{id}"),
            "type": "Message",
            "messagetype": "RichText/Html",
            "contenttype": "text",
            "content": "<p>OST perf ping 1795000000000</p>",
            "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:them",
            "imdisplayname": "OST Test 2",
            "conversationLink": format!("https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/{conv}"),
            "composetime": "2026-12-04T20:00:00.0000000Z",
            "originalarrivaltime": "2026-12-04T20:00:00.0000000Z",
        });
        for (k, v) in extra.as_object().cloned().unwrap_or_default() {
            if v.is_null() {
                r.as_object_mut().unwrap().remove(&k);
            } else {
                r[k] = v;
            }
        }
        serde_json::json!({ "resourceType": "NewMessage", "resource": r })
    }

    fn batch(events: &[serde_json::Value]) -> String {
        serde_json::json!({ "eventMessages": events }).to_string()
    }

    /// An @mention in a channel as its pushes come when the channel's own
    /// message isn't among them (TASK-1465): the channel changed, and a
    /// record each for your feed and your Mentions, both of them "from" you.
    /// Nothing unread, no message to announce; the feed's item is named.
    #[test]
    fn a_mention_pushed_through_the_feed_names_its_item() {
        const ME: &str = "8:orgid:me";
        let channel = serde_json::json!({
            "resourceType": "ConversationUpdate",
            "resourceLink": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19:c@thread.tacv2",
            "resource": { "id": "19:c@thread.tacv2" },
        });
        let mine = serde_json::json!({
            "from": format!("https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/{ME}"),
            "imdisplayname": "",
        });
        let feed = pushed("48:notifications", "1795000000101", mine.clone());
        let mentions = pushed("48:mentions", "1795000000201", mine);
        for (ev, items) in [
            (&channel, vec![]),
            (&feed, vec!["1795000000101"]),
            (&mentions, vec![]),
        ] {
            let push = ChatPush::parse(&ev.to_string());
            assert_eq!(push.conversation_ids().len(), 1, "{ev}");
            assert!(push.unread_conversation_ids(ME).is_empty(), "{ev}");
            assert_eq!(push.feed_items(), items, "{ev}");
        }
        // In one batch too; an item read elsewhere (an update) isn't new.
        let push = ChatPush::parse(&batch(&[channel, feed.clone(), mentions]));
        assert_eq!(push.feed_items(), ["1795000000101"]);
        let mut read = feed;
        read["resourceType"] = "MessageUpdate".into();
        assert!(ChatPush::parse(&read.to_string()).feed_items().is_empty());
    }

    #[test]
    fn whole_new_messages_are_listed_by_chat() {
        let a = "19:a@thread.v2";
        let push = ChatPush::parse(&batch(&[
            pushed(a, "1795000000001", serde_json::json!({})),
            pushed(
                a,
                "1795000000002",
                serde_json::json!({ "messagetype": "Text" }),
            ),
        ]));
        let w = push.whole_messages();
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].conversation_id, a);
        assert!(w[0].complete);
        let ids: Vec<&str> = w[0]
            .messages
            .iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["1795000000001", "1795000000002"]);
        // A single event (not a batch) and a 1:1 chat.
        let one = pushed(
            "19:x_y@unq.gbl.spaces",
            "1795000000003",
            serde_json::json!({}),
        );
        let w = ChatPush::parse(&one.to_string()).whole_messages();
        assert!(w[0].complete && w[0].messages.len() == 1);
    }

    #[test]
    fn a_whole_pushed_message_reads_as_a_page_message() {
        let ev = pushed("19:a@thread.v2", "1795000000001", serde_json::json!({}));
        let w = ChatPush::parse(&ev.to_string()).whole_messages();
        let v = crate::api::messages::message_view(&w[0].messages[0], "8:orgid:me", "Me").unwrap();
        assert_eq!(v.id, "1795000000001");
        assert_eq!(v.client_message_id, "c1795000000001");
        assert_eq!(v.sender, "OST Test 2");
        assert_eq!(v.sender_mri, "8:orgid:them");
        assert_eq!(v.text, "OST perf ping 1795000000000");
        assert!(!v.mine && !v.deleted && !v.edited);
    }

    #[test]
    fn typing_says_nothing_about_a_chat() {
        let a = "19:a@thread.v2";
        let typing = pushed(
            a,
            "1",
            serde_json::json!({ "messagetype": "Control/Typing", "content": "" }),
        );
        assert!(
            ChatPush::parse(&typing.to_string())
                .whole_messages()
                .is_empty()
        );
        let w = ChatPush::parse(&batch(&[
            typing,
            pushed(a, "1795000000001", serde_json::json!({})),
        ]))
        .whole_messages();
        assert!(w[0].complete && w[0].messages.len() == 1);
    }

    #[test]
    fn anything_but_a_whole_new_message_needs_a_fetch() {
        let a = "19:a@thread.v2";
        let fetch = |ev: serde_json::Value| {
            let w = ChatPush::parse(&ev.to_string()).whole_messages();
            assert_eq!(w.len(), 1, "{ev}");
            assert!(!w[0].complete, "{ev}");
            assert!(w[0].messages.is_empty(), "{ev}");
        };
        // Edits and deletes, both ways the service marks them.
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "skypeeditedid": "c1" }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "properties": { "edittime": "1795000000500" } }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "properties": { "deletetime": "1795000000500" } }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "deletetime": "1795000000500" }),
        ));
        // Message updates (reactions) and thread changes.
        let mut update = pushed(
            a,
            "1795000000001",
            serde_json::json!({ "properties": { "emotions": "[]" } }),
        );
        update["resourceType"] = "MessageUpdate".into();
        fetch(update);
        fetch(
            serde_json::json!({ "resourceType": "ThreadUpdate", "resourceLink": format!("https://x/v1/threads/{a}"), "resource": {} }),
        );
        // A read receipt, a card, a call, a system event.
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "messagetype": "ThreadActivity/MemberConsumptionHorizonUpdate" }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "messagetype": "RichText/Media_Card" }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "messagetype": "Event/Call" }),
        ));
        // Without its content, sender, time or a numeric id.
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "content": null }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "from": null }),
        ));
        fetch(pushed(
            a,
            "1795000000001",
            serde_json::json!({ "composetime": null, "originalarrivaltime": null }),
        ));
        fetch(pushed(a, "", serde_json::json!({})));
        fetch(pushed(a, "abc", serde_json::json!({})));
        // A new message with something else in the same push: shown, and
        // fetched too.
        let w = ChatPush::parse(&batch(&[
            pushed(a, "1795000000001", serde_json::json!({})),
            pushed(
                a,
                "1795000000002",
                serde_json::json!({ "skypeeditedid": "c1" }),
            ),
        ]))
        .whole_messages();
        assert!(!w[0].complete);
        assert_eq!(w[0].messages.len(), 1);
    }

    #[test]
    fn channels_and_streams_are_never_shown_from_a_push() {
        for conv in [
            "19:c@thread.tacv2",
            "19:c@thread.tacv2;messageid=1795000000000",
            "19:c@thread.skype",
            "48:notifications",
        ] {
            let w =
                ChatPush::parse(&pushed(conv, "1795000000001", serde_json::json!({})).to_string())
                    .whole_messages();
            assert!(
                w.iter().all(|w| !w.complete && w.messages.is_empty()),
                "{conv}"
            );
        }
    }

    #[test]
    fn conversation_ids_ignores_unrelated_payloads() {
        assert!(conversation_ids("not json").is_empty());
        assert!(
            conversation_ids(r#"{"resourceType":"UserPresence","resource":{"id":"x"}}"#).is_empty()
        );
    }

    /// TASK-1402: a chat's properties as a push carries them: a read, "Mark
    /// as unread" on another device, a mute that says neither.
    #[test]
    fn a_push_says_what_a_chat_is_read_to() {
        let update = |properties: &str| {
            format!(
                r#"{{"resourceType":"ConversationUpdate","resource":{{"id":"19:r@thread.v2","properties":{properties}}}}}"#
            )
        };
        let of = |properties: &str| {
            let mut reads = ChatPush::parse(&update(properties)).conversation_reads();
            assert_eq!(reads.len(), 1);
            let (id, horizon, bookmark) = reads.remove(0);
            assert_eq!(id, "19:r@thread.v2");
            (horizon, bookmark)
        };
        let some = |s: &str| Some(s.to_string());
        assert_eq!(
            of(r#"{"consumptionhorizon":"1;2;3"}"#),
            (some("1;2;3"), None)
        );
        assert_eq!(
            of(r#"{"consumptionhorizon":"1;2;3","consumptionHorizonBookmark":"0;4;3"}"#),
            (some("1;2;3"), some("0;4;3"))
        );
        assert_eq!(of(r#"{"alerts":"false"}"#), (None, None));
        let message = r#"{"resourceType":"NewMessage","resource":{"id":"1","conversationLink":"https://x/v1/users/ME/conversations/19:r@thread.v2"}}"#;
        assert!(ChatPush::parse(message).conversation_reads().is_empty());
    }

    /// TASK-0849: what an open chat applies from a push in place (Teams
    /// reads nothing for these) and what makes it read its page again.
    #[test]
    fn a_push_says_what_an_open_chat_applies_in_place() {
        let link = "https://x/v1/users/ME/conversations/19:o_p@unq.gbl.spaces";
        let msg = |kind: &str, id: &str, extra: &str| {
            format!(
                r#"{{"resourceType":"{kind}","resource":{{"id":"{id}","messagetype":"RichText/Html","from":"https://x/v1/users/ME/contacts/8:orgid:o","content":"<p>x</p>","conversationLink":"{link}","originalarrivaltime":"2026-12-17T15:00:00.000Z"{extra}}}}}"#
            )
        };
        let edit = msg(
            "MessageUpdate",
            "101",
            r#","properties":{"edittime":"1797520000000"}"#,
        );
        // (A delete as the chat service gives it: no content, and naming
        // the message it deletes, skypeeditedid.)
        let delete = msg(
            "MessageUpdate",
            "102",
            r#","skypeeditedid":"c102","properties":{"deletetime":"1797520000001"}"#,
        )
        .replace(r#""content":"<p>x</p>","#, "");
        assert!(!delete.contains("content"));
        let reaction = msg(
            "MessageUpdate",
            "103",
            r#","properties":{"emotions":[{"key":"like","users":[{"mri":"8:orgid:p","time":1}]}]}"#,
        );
        let new = msg("NewMessage", "104", "");
        let file =
            msg("NewMessage", "105", "").replace("RichText/Html", "RichText/Media_GenericFile");
        let receipt = format!(
            r#"{{"resourceType":"NewMessage","resource":{{"messagetype":"ThreadActivity/MemberConsumptionHorizonUpdate","conversationLink":"{link}","content":"{{\"user\":\"8:orgid:P\",\"consumptionhorizon\":\"104;1797520000002;c104\",\"messageVisibilityTime\":1700000000000,\"version\":5}}"}}}}"#
        );
        let echo = r#"{"resourceType":"ConversationUpdate","resource":{"id":"19:o_p@unq.gbl.spaces","properties":{"consumptionhorizon":"104;2;c104"}}}"#;
        let typing = format!(
            r#"{{"resourceType":"NewMessage","resource":{{"messagetype":"Control/Typing","conversationLink":"{link}"}}}}"#
        );
        let push = format!(
            r#"{{"eventMessages":[{edit},{delete},{reaction},{new},{file},{receipt},{echo},{typing}]}}"#
        );
        let events = ChatPush::parse(&push).chat_events();
        assert_eq!(events.len(), 1);
        let e = &events[0];
        assert_eq!(e.conversation_id, "19:o_p@unq.gbl.spaces");
        assert!(e.unapplied.is_empty(), "{:?}", e.unapplied);
        let ids: Vec<&str> = e
            .messages
            .iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["101", "102", "103", "104", "105"]);
        assert_eq!(
            e.receipts,
            [Receipt {
                user: "8:orgid:p".into(),
                horizon: "104;1797520000002;c104".into(),
                visibility_time: Some(1700000000000)
            }]
        );
        // An echo alone (your own read pushed back) or a thread's update:
        // nothing to apply, nothing to read.
        let alone = ChatPush::parse(echo).chat_events();
        assert!(
            alone[0].messages.is_empty()
                && alone[0].receipts.is_empty()
                && alone[0].unapplied.is_empty()
        );
        // What an open chat can't apply: a call, Skype's edit form, a
        // message without its content, a receipt without its horizon.
        let call = msg("NewMessage", "106", "").replace("RichText/Html", "Event/Call");
        let skype_edit = msg("NewMessage", "107", r#","skypeeditedid":"c101""#);
        let bare = r#"{"resourceType":"MessageUpdate","resource":{"id":"108","messagetype":"RichText/Html","conversationLink":"https://x/v1/users/ME/conversations/19:o_p@unq.gbl.spaces"}}"#;
        let no_horizon = format!(
            r#"{{"resourceType":"NewMessage","resource":{{"messagetype":"ThreadActivity/MemberConsumptionHorizonUpdate","conversationLink":"{link}","content":"{{}}"}}}}"#
        );
        for (what, ev) in [
            ("a call", call),
            ("Skype's edit", skype_edit),
            ("no content", bare.to_string()),
            ("no horizon", no_horizon),
        ] {
            let e = ChatPush::parse(&ev).chat_events();
            assert_eq!(e[0].unapplied.len(), 1, "{what}");
            assert!(
                e[0].messages.is_empty() && e[0].receipts.is_empty(),
                "{what}"
            );
        }
        // (A message of a carried type says what it carries, by name.)
        assert_eq!(
            ChatPush::parse(bare).chat_events()[0].unapplied,
            [
                "MessageUpdate RichText/Html (numbered id true; keys conversationLink,id,messagetype; properties )"
            ]
        );
        // What a page alone doesn't bring: read in full (Codex on #726).
        let pin = format!(
            r#"{{"resourceType":"NewMessage","resource":{{"messagetype":"ThreadActivity/PinnedItemsUpdate","conversationLink":"{link}","content":"<p/>"}}}}"#
        );
        let thread = r#"{"resourceType":"ThreadUpdate","resourceLink":"https://x/v1/threads/19:o_p@unq.gbl.spaces","resource":{}}"#;
        let cleared = r#"{"resourceType":"ConversationUpdate","resource":{"id":"19:o_p@unq.gbl.spaces","properties":{"clearHistoryTime":"1797520000000"}}}"#;
        for (what, ev) in [
            ("a pin", pin),
            ("a thread update", thread.to_string()),
            ("history removed", cleared.to_string()),
        ] {
            let e = ChatPush::parse(&ev).chat_events();
            assert!(e[0].full, "{what}");
        }
        assert!(!ChatPush::parse(echo).chat_events()[0].full);
        // Channels and streams aren't chats.
        let channel =
            msg("MessageUpdate", "109", "").replace("19:o_p@unq.gbl.spaces", "19:c@thread.tacv2");
        assert!(ChatPush::parse(&channel).chat_events().is_empty());
    }

    /// TASK-0879: the suggested replies a conversation update carries.
    #[test]
    fn a_conversation_update_carries_its_suggested_replies() {
        let set = r#"{"suggestedActivities":[{"id":"1","replyToId":"1797520000001","suggestedActions":{"actions":[{"type":"imBack","title":"Yes","value":"Yes","channelData":{"type":"reply","targetMessageId":"1797520000001"}}]}}]}"#;
        let push = serde_json::json!({"resourceType": "ConversationUpdate",
            "resource": {"id": "19:o_p@unq.gbl.spaces", "properties": {"quickReplyAugmentation": set}}})
        .to_string();
        assert_eq!(
            ChatPush::parse(&push).suggested_replies(),
            [("19:o_p@unq.gbl.spaces".to_string(), set.to_string())]
        );
        // A read horizon's echo carries none.
        let echo = r#"{"resourceType":"ConversationUpdate","resource":{"id":"19:o_p@unq.gbl.spaces","properties":{"consumptionhorizon":"1;2;3"}}}"#;
        assert!(ChatPush::parse(echo).suggested_replies().is_empty());
    }

    /// TASK-0849: what a push changed of each conversation, for whether a
    /// client's chat list needs a read.
    #[test]
    fn a_push_says_what_it_changed_of_each_conversation() {
        let changes = |json: &str| ChatPush::parse(json).list_changes();
        let receipt = r#"{"resourceType":"NewMessage","resource":{"messagetype":"ThreadActivity/MemberConsumptionHorizonUpdate","conversationLink":"https://x/v1/users/ME/conversations/19:g@thread.v2"}}"#;
        assert_eq!(
            changes(receipt),
            vec![("19:g@thread.v2".to_string(), ListChange::Horizon)]
        );
        let echo = r#"{"resourceType":"ConversationUpdate","resource":{"id":"19:a_b@unq.gbl.spaces","properties":{"consumptionhorizon":"1;2;3"}}}"#;
        assert_eq!(
            changes(echo),
            vec![(
                "19:a_b@unq.gbl.spaces".to_string(),
                ListChange::Conversation
            )]
        );
        let topic = r#"{"resourceType":"ThreadUpdate","resourceLink":"https://x/v1/threads/19:g@thread.v2","resource":{}}"#;
        assert_eq!(
            changes(topic),
            vec![("19:g@thread.v2".to_string(), ListChange::Thread)]
        );
        let edit = r#"{"resourceType":"NewMessage","resource":{"messagetype":"RichText/Html","skypeeditedid":"9","conversationLink":"https://x/v1/users/ME/conversations/19:g@thread.v2"}}"#;
        assert_eq!(
            changes(edit),
            vec![("19:g@thread.v2".to_string(), ListChange::Thread)]
        );
        let file = r#"{"resourceType":"NewMessage","resource":{"messagetype":"RichText/Media_GenericFile","conversationLink":"https://x/v1/users/ME/conversations/19:g@thread.v2"}}"#;
        assert_eq!(
            changes(file),
            vec![("19:g@thread.v2".to_string(), ListChange::Message)]
        );
        // Typing says nothing; the strongest change of a conversation wins.
        let mixed = r#"{"eventMessages":[
            {"resourceType":"NewMessage","resource":{"messagetype":"Control/Typing","conversationLink":"https://x/v1/users/ME/conversations/19:t@thread.v2"}},
            {"resourceType":"NewMessage","resource":{"messagetype":"ThreadActivity/MemberConsumptionHorizonUpdate","conversationLink":"https://x/v1/users/ME/conversations/19:g@thread.v2"}},
            {"resourceType":"ThreadUpdate","resourceLink":"https://x/v1/threads/19:g@thread.v2","resource":{}}]}"#;
        assert_eq!(
            changes(mixed),
            vec![("19:g@thread.v2".to_string(), ListChange::Thread)]
        );
    }

    /// TASK-0882: a person's message edited, deleted or reacted to is a
    /// change a client settles its row from (message_changes), not one the
    /// list is read for; a file message updates a row (row_messages) as a
    /// text one does, though the open chat still reads it.
    #[test]
    fn edits_deletes_reactions_and_files_are_settled_from_the_push() {
        let update = |props: &str, mtype: &str| {
            format!(
                r#"{{"resourceType":"MessageUpdate","resource":{{"id":"1797000000001","messagetype":"{mtype}","content":"<p>c</p>","from":"https://x/v1/users/ME/contacts/8:orgid:b","originalarrivaltime":"2026-12-17T19:08:35.000Z","conversationLink":"https://x/v1/users/ME/conversations/19:a_b@unq.gbl.spaces","properties":{props}}}}}"#
            )
        };
        let kinds = |json: &str| -> Vec<(String, MessageChangeKind)> {
            ChatPush::parse(json)
                .message_changes()
                .into_iter()
                .map(|c| (c.conversation_id, c.kind))
                .collect()
        };
        let chat = "19:a_b@unq.gbl.spaces".to_string();
        let edit = update(r#"{"edittime":"1797000000100"}"#, "RichText/Html");
        let delete = update(r#"{"deletetime":"1797000000200"}"#, "RichText/Html");
        let react = update(
            r#"{"emotions":[{"key":"like","users":[{"mri":"8:orgid:b","time":1}]}]}"#,
            "RichText/Html",
        );
        assert_eq!(kinds(&edit), vec![(chat.clone(), MessageChangeKind::Edit)]);
        assert_eq!(
            kinds(&delete),
            vec![(chat.clone(), MessageChangeKind::Delete)]
        );
        assert_eq!(
            kinds(&react),
            vec![(chat.clone(), MessageChangeKind::Reaction)]
        );
        for json in [&edit, &delete, &react] {
            assert!(ChatPush::parse(json).list_changes().is_empty(), "{json}");
        }
        let c = &ChatPush::parse(&edit).message_changes()[0];
        assert_eq!(c.message["content"], "<p>c</p>");
        // A card's change, or one without its arrival time, is read as
        // before (a thread change).
        let card = update(r#"{"edittime":"1"}"#, "RichText/Media_Card");
        assert!(kinds(&card).is_empty());
        assert_eq!(
            ChatPush::parse(&card).list_changes(),
            vec![(chat.clone(), ListChange::Thread)]
        );
        let timeless = edit.replace(r#""originalarrivaltime":"2026-12-17T19:08:35.000Z","#, "");
        assert!(kinds(&timeless).is_empty());
        // A new file message: a row's, not the open chat's whole message.
        let file = r#"{"resourceType":"NewMessage","resource":{"id":"1797000000002","messagetype":"RichText/Media_GenericFile","content":"<p>f</p>","from":"https://x/v1/users/ME/contacts/8:orgid:b","originalarrivaltime":"2026-12-17T19:08:52.000Z","conversationLink":"https://x/v1/users/ME/conversations/19:a_b@unq.gbl.spaces","properties":{"files":"[]"}}}"#;
        let push = ChatPush::parse(file);
        let rows = push.row_messages();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].complete && rows[0].messages.len() == 1);
        assert!(push.whole_messages().iter().all(|w| w.messages.is_empty()));
        assert_eq!(push.list_changes(), vec![(chat, ListChange::Message)]);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "event_hub_no_text_tests.rs"]
mod no_text_tests;
