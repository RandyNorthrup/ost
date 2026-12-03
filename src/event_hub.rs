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
}

/// One pushed event; `json` is the decoded event body.
#[derive(Debug, Clone)]
pub struct Event {
    pub kind: EventKind,
    pub json: String,
}

/// Events buffered per slow subscriber before the oldest are dropped.
const CAPACITY: usize = 1024;

fn sender() -> &'static broadcast::Sender<Event> {
    static TX: OnceLock<broadcast::Sender<Event>> = OnceLock::new();
    TX.get_or_init(|| broadcast::channel(CAPACITY).0)
}

/// Publish one event. Never blocks; with no subscribers it is dropped.
pub fn publish(kind: EventKind, json: String) {
    let _ = sender().send(Event { kind, json });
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
    /// Plain text of the message.
    pub text: String,
    /// Who the message @mentions (MRIs, lowercase).
    pub mentions: Vec<String>,
    /// Sent as Urgent (`properties.importance`): Teams lets it through Do
    /// not disturb.
    pub urgent: bool,
    /// The message's id (for reacting to it from a notification).
    pub message_id: String,
    /// A channel reply: the post it replies to (its thread).
    pub root_id: Option<String>,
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
            if r.get("skypeeditedid").is_some() || r.get("deletetime").is_some() {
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
            let text = crate::api::strip_html(r.get("content")?.as_str()?)
                .trim()
                .to_string();
            let sender_mri = r
                .get("from")
                .and_then(|f| f.as_str())
                .and_then(|f| f.rsplit("/contacts/").next())
                .unwrap_or_default()
                .to_string();
            let sender_name = r
                .get("imdisplayname")
                .and_then(|n| n.as_str())
                .unwrap_or_default()
                .to_string();
            let mentions = mentions_of(r.get("properties"));
            let urgent = r
                .pointer("/properties/importance")
                .and_then(|i| i.as_str())
                .is_some_and(|i| i.eq_ignore_ascii_case("urgent"));
            Some(PushedMessage {
                conversation_id,
                sender_name,
                sender_mri,
                text,
                mentions,
                urgent,
                message_id,
                root_id,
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

    #[test]
    fn conversation_ids_ignores_unrelated_payloads() {
        assert!(conversation_ids("not json").is_empty());
        assert!(
            conversation_ids(r#"{"resourceType":"UserPresence","resource":{"id":"x"}}"#).is_empty()
        );
    }
}
