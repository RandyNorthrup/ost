// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' recording notice and its explicit recording consent
//! (ExplicitRecordingConsentMixin and the composed recording alerts of
//! Teams' current web build, as served to Teams desktop 26304/26334;
//! measured on testpc1/testpc2 2026-12-03, TASK-0513):
//!
//! - The meeting says whether it needs your agreement in
//!   `meetingDetails.recordingConsentDetails`: `explicitRecordingConsentEnabled`
//!   (the organizer's meeting policy ExplicitRecordingConsent, "Require
//!   participant agreement for recording, transcription, and Copilot") and
//!   `consentActivelyRequired` (true while a recording or transcript runs).
//! - Your agreement is a published state about yourself (`publishState`,
//!   level "user", content `{}`): "consentToRecording" for Yes,
//!   "denyConsentToRecording" for No. You have agreed when your
//!   participant carries a consentToRecording state (isSelfConsented).
//! - While consent is actively required and you haven't agreed, Teams stops
//!   your camera and sharing and mutes you (the meeting server-mutes you
//!   too); unmuting, the camera or sharing first asks "Do you agree to the
//!   use of your audio and video?" (Yes / No). Yes publishes your
//!   agreement, waits for the meeting to lift its mute, then does what you
//!   asked; No publishes the refusal and leaves you view-only. Whoever
//!   starts the recording is asked "First we'll need everyone to agree"
//!   and is consented by the service.
//! - The recording notice (a dismissable warning with the record glyph)
//!   joins Teams' parts (the composed text helper): who started it, the AI
//!   sentence when the meeting has intelligent recap
//!   (`meetingCapability.isRecapEnabled`), your agreement (implied, asked
//!   for, given; or for the starter what everyone is told) and the privacy
//!   policy link. Its title adds "and AI" with recap on.

use serde_json::Value;

use super::roster::Processing;
use super::update_order::{UpdateOrder, is_unnumbered, is_update};

/// Your agreement's published state type.
pub const CONSENT_STATE: &str = "consentToRecording";
/// Your refusal's published state type.
pub const DENY_STATE: &str = "denyConsentToRecording";
/// The meeting license Teams' AI archive text needs (ECS copilotLicenseName).
const COPILOT_LICENSE: &str = "M365CopilotTeams";
/// The recording privacy link when the tenant has no privacy statement
/// (Teams' default, 18250 `P1`).
pub const DEFAULT_PRIVACY_URL: &str = "https://aka.ms/teamsprivacy";

/// What the meeting says of recording consent and its AI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Details {
    /// The meeting asks participants to agree (explicitRecordingConsentEnabled).
    pub enabled: bool,
    /// A recording or transcript runs, so agreement is needed now
    /// (consentActivelyRequired).
    pub actively_required: bool,
    /// Intelligent recap is on (`meetingCapability.isRecapEnabled` not
    /// false): the notice says AI uses the meeting's data.
    pub recap: bool,
    /// AI keeps the meeting (`allowMeetingKnowledgeGeneration` with the
    /// Copilot meeting license): "…and will create meeting memory".
    pub ai_archive: bool,
}

impl Details {
    /// Teams' consentRequiredAndNotGiven.
    pub fn required(self, consent: Consent) -> bool {
        self.enabled && self.actively_required && consent != Consent::Agreed
    }
}

/// Where you stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Consent {
    /// Not asked yet, or not answered.
    #[default]
    None,
    Agreed,
    Declined,
}

fn as_bool(v: Option<&Value>) -> Option<bool> {
    match v {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::String(s)) => Some(s.eq_ignore_ascii_case("true")),
        _ => None,
    }
}

fn meeting_details(json: &Value) -> Option<&Value> {
    const AT: [&str; 7] = [
        "/meetingDetails",
        "/conversationResponse/meetingDetails",
        "/conversation/meetingDetails",
        "/conversationUpdate/meetingDetails",
        "/body/meetingDetails",
        "/body/conversationUpdate/meetingDetails",
        "/body/conversation/meetingDetails",
    ];
    AT.iter().find_map(|p| json.pointer(p))
}

/// What a join response or conversation update says of the recording's
/// consent, when it says anything of it.
pub fn consent_details(json: &Value) -> Option<&Value> {
    meeting_details(json)?
        .get("recordingConsentDetails")
        .filter(|c| c.is_object())
}

/// Whether it says that our agreement is needed.
fn asks(json: &Value) -> bool {
    details(json).is_some_and(|d| d.required(Consent::None))
}

/// Note what a join response or conversation update says (its
/// recordingConsentDetails and meetingCapability); false when it says
/// nothing of either.
pub fn apply(d: &mut Details, json: &Value) -> bool {
    let Some(md) = meeting_details(json) else {
        return false;
    };
    let mut seen = false;
    if let Some(c) = consent_details(json) {
        d.enabled = as_bool(c.get("explicitRecordingConsentEnabled")).unwrap_or(false);
        d.actively_required = as_bool(c.get("consentActivelyRequired")).unwrap_or(false);
        seen = true;
    }
    if let Some(cap) = md.get("meetingCapability").filter(|c| c.is_object()) {
        d.recap = as_bool(cap.get("isRecapEnabled")) != Some(false);
        d.ai_archive = as_bool(cap.get("allowMeetingKnowledgeGeneration")) == Some(true)
            && cap
                .get("meetingLicenses")
                .and_then(|l| l.as_array())
                .is_some_and(|l| l.iter().any(|x| x.as_str() == Some(COPILOT_LICENSE)));
        seen = true;
    }
    seen
}

/// The details a join response or update carries on their own.
pub fn details(json: &Value) -> Option<Details> {
    let mut d = Details::default();
    apply(&mut d, json).then_some(d)
}

/// What counts of an update that could be any of several calls': only that
/// a recording asks for our agreement now, as an update for each of them.
/// Never that it asks no more, nor that we agreed: that may be another
/// call's. It keeps its place in the order of the conversation's updates
/// ([`UpdateOrder`]): an older one that asked no more, coming late with its
/// call's tag, would open that call again (Codex on #1675). In a call it
/// isn't of, its number can only keep the question standing. None when it
/// doesn't ask.
pub fn asks_now(json: &Value) -> Option<Value> {
    let d = details(json)?;
    if !d.enabled || !d.actively_required {
        return None;
    }
    let mut asks = serde_json::json!({ "meetingDetails": { "recordingConsentDetails": {
        "explicitRecordingConsentEnabled": true,
        "consentActivelyRequired": true,
    } } });
    if is_update(json) {
        asks["callAgentPath"] = json["callAgentPath"].clone();
        if let Some(number) = json.pointer("/body/sequenceNumber") {
            asks["body"] = serde_json::json!({ "sequenceNumber": number });
        }
    }
    Some(asks)
}

fn consent_of_states(states: &Value) -> Option<Consent> {
    let states = states.as_array()?;
    let has = |t: &str| {
        states
            .iter()
            .any(|s| s.get("stateType").and_then(|x| x.as_str()) == Some(t))
    };
    if has(CONSENT_STATE) {
        Some(Consent::Agreed)
    } else if has(DENY_STATE) {
        Some(Consent::Declined)
    } else {
        Some(Consent::None)
    }
}

/// Your agreement as a roster update (or a join response's roster) shows
/// it: your participant's published states. `None` when it doesn't name
/// you with your states.
pub fn own_consent(json: &Value, me: &str) -> Option<Consent> {
    let participants = json
        .pointer("/body/participants")
        .or_else(|| json.pointer("/roster/participants"))
        .or_else(|| json.pointer("/conversationResponse/roster/participants"))?
        .as_object()?;
    let p = participants
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(me))
        .map(|(_, p)| p)?;
    consent_of_states(p.get("publishedStates")?)
}

/// A call's recording consent: what the meeting says of it and where we
/// stand, kept the same way by a call we placed or joined and by one we
/// answered (TASK-1200: before, only a placed call kept it, so a call we
/// answered was never asked).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Standing {
    pub details: Details,
    pub consent: Consent,
    /// The newest update that said what the meeting asks. An older one that
    /// comes late counts as long as no newer one said it: a newer update
    /// about something else doesn't answer whether we're asked (TASK-1200;
    /// the call leaves the rest of it out, TASK-1286).
    said: UpdateOrder,
}

impl Standing {
    /// As a join response or the attach's answer has it (the meeting's
    /// details, our published states in its roster).
    pub fn of_reply(json: &Value, me: &str) -> Self {
        let mut s = Self {
            details: details(json).unwrap_or_default(),
            consent: own_consent(json, me).unwrap_or_default(),
            said: UpdateOrder::default(),
        };
        if consent_details(json).is_some() {
            s.said_by_answer(json);
        }
        s
    }

    /// What we know is what `answer`, the service's to our join or attach,
    /// said: an update older than it changes nothing.
    pub fn said_by_answer(&mut self, answer: &Value) {
        self.said = UpdateOrder::from_answer(answer);
    }

    /// The pair the window shows.
    pub fn get(self) -> (Details, Consent) {
        (self.details, self.consent)
    }

    /// Our agreement is needed now and not given (Teams'
    /// consentRequiredAndNotGiven): mic, camera and sharing stay shut.
    pub fn required(self) -> bool {
        self.details.required(self.consent)
    }

    /// Note what a conversation or roster update says of recording consent
    /// (the meeting's details, our published agreement); true when it
    /// changed. A roster update without our state keeps what we know: an
    /// answer we gave stays given (Teams logs a change from agreed back to
    /// not as invalid). An update older than the one that last said what the
    /// meeting asks changes nothing of that; one without a number, whose
    /// place can't be told, counts only when it asks.
    pub fn apply(&mut self, json: &Value, me: &str) -> bool {
        let before = self.get();
        let older = consent_details(json).is_some() && self.said.is_late(json);
        if !older || (is_unnumbered(json) && asks(json)) {
            apply(&mut self.details, json);
        }
        if let Some(c) = own_consent(json, me)
            && (c != Consent::None || self.consent == Consent::None)
        {
            self.consent = c;
        }
        self.get() != before
    }

    /// Our answer went out: agreed (Yes) or declined (No).
    pub fn answered(&mut self, agree: bool) {
        self.consent = if agree {
            Consent::Agreed
        } else {
            Consent::Declined
        };
    }
}

/// What the updates for a call that isn't there yet (answered or joined just
/// now) say of its recording consent, until it takes them (TASK-1200).
///
/// Not a list that drops its oldest: eight updates about other people
/// pushed out the one that asks (Codex on #1139). Kept is only what a call
/// that takes every update in turn ([`Standing::apply`]) would still have of
/// them in the end, five short updates at most however many come:
///
/// - what the meeting asks, twice: the newest update by its number, and the
///   last that counts whatever its number. Which of the two holds is known
///   only once the call is there: the service's answer to our join or attach
///   may be newer than the first;
/// - the meeting's AI (the notice's words), twice in the same way;
/// - our own last Yes or No. Other people's aren't kept, and no answer at
///   all takes none back.
///
/// An update that says several of these is kept once, for as long as any of
/// them holds, in the order they came.
#[derive(Debug, Clone, Default)]
pub struct Kept {
    /// The newest of them that says what the meeting asks.
    said: UpdateOrder,
    updates: Vec<(Vec<Says>, Value)>,
}

/// What a kept update is kept for. `always`: it counts whatever the call
/// knows by then; else only if the call has had no newer one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Asks { always: bool },
    Ai { always: bool },
    OwnAnswer,
}

impl Kept {
    /// Keep what `json` says of it, for us (`me`). Whether it says anything
    /// that counts.
    pub fn note(&mut self, json: &Value, me: &str) -> bool {
        let details = consent_details(json);
        let unplaced = is_unnumbered(json) && asks(json);
        // As Standing::apply decides it; one older than another kept here is
        // older than what the call will know too.
        let older = details.is_some() && self.said.is_late(json);
        let always = details.is_none() || unplaced || !is_update(json);
        let mut says = Vec::new();
        let mut meeting = serde_json::Map::new();
        let mut body = serde_json::Map::new();
        if !older || unplaced {
            if let Some(d) = details {
                says.push(Says::Asks { always });
                meeting.insert("recordingConsentDetails".into(), d.clone());
            }
            if let Some(ai) = meeting_details(json)
                .and_then(|m| m.get("meetingCapability"))
                .filter(|c| c.is_object())
            {
                says.push(Says::Ai { always });
                meeting.insert("meetingCapability".into(), ai.clone());
            }
        }
        if !meeting.is_empty() {
            body.insert("meetingDetails".into(), meeting.into());
        }
        let own = match own_consent(json, me) {
            Some(Consent::Agreed) => Some(CONSENT_STATE),
            Some(Consent::Declined) => Some(DENY_STATE),
            Some(Consent::None) | None => None,
        };
        if let Some(own) = own {
            says.push(Says::OwnAnswer);
            let states = serde_json::json!({ "publishedStates": [{ "stateType": own }] });
            body.insert("participants".into(), serde_json::json!({ me: states }));
        }
        if says.is_empty() {
            return false;
        }
        if let Some(n) = json.pointer("/body/sequenceNumber") {
            body.insert("sequenceNumber".into(), n.clone());
        }
        for (had, _) in &mut self.updates {
            had.retain(|s| !says.contains(s));
        }
        self.updates.retain(|(had, _)| !had.is_empty());
        let short = serde_json::json!({ "callAgentPath": json["callAgentPath"], "body": body });
        self.updates.push((says, short));
        true
    }

    /// Whether a call that knows no more than these needs our agreement
    /// (`me`), as [`Standing::required`]: asked while the call is set up,
    /// before it's there to take them.
    pub fn required(&self, me: &str) -> bool {
        let mut standing = Standing::default();
        for (_, update) in &self.updates {
            standing.apply(update, me);
        }
        standing.required()
    }

    /// The updates to apply to the call, in the order they came.
    pub fn into_updates(self) -> impl Iterator<Item = Value> {
        self.updates.into_iter().map(|(_, update)| update)
    }
}

/// A call without the conversation's publishState link can't take our
/// answer (the error its publish fails with).
pub const NO_CONSENT_LINK: &str = "This meeting doesn't take recording consent";

/// The publishState body for Yes (`agree`) or No.
pub fn publish_body(from: &Value, agree: bool, seq: u64) -> Value {
    serde_json::json!({
        "from": from,
        "publishedState": {
            "content": {},
            "level": "user",
            "stateType": if agree { CONSENT_STATE } else { DENY_STATE },
            "sequenceNumber": seq,
        },
    })
}

/// The recording notice: its title and its text (HTML, ending in the
/// privacy policy link).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    pub title: String,
    pub text: String,
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The notice for what the recorder does (`None` while nothing runs):
/// `me` is your MRI, `name` an MRI to a display name ("" if unknown),
/// `privacy` the privacy policy link.
pub fn notice(
    p: &Processing,
    details: Details,
    consent: Consent,
    me: &str,
    name: impl Fn(&str) -> String,
    privacy: &str,
) -> Option<Notice> {
    use crate::i18n::{fill, tr_id};
    let (rec, tr) = (p.recording.as_deref(), p.transcript.as_deref());
    if rec.is_none() && tr.is_none() {
        return None;
    }
    let mine = |id: Option<&str>| id.is_some_and(|i| i.eq_ignore_ascii_case(me));
    // Teams names the recording's starter, else the transcript's.
    let by_self = if rec.is_some() { mine(rec) } else { mine(tr) };
    let title = match (rec.is_some(), tr.is_some()) {
        (true, true) if details.recap => {
            tr_id("Recording, transcription, and AI", "calling:kdabc70w5")
        }
        (true, false) if details.recap => tr_id("Recording and AI", "calling:km795ahq"),
        (false, _) if details.recap => tr_id("Transcription and AI", "calling:k3q9w28lj"),
        (true, true) if by_self => tr_id("Recording and transcription", "calling:k20cabjwc"),
        (true, true) => tr_id("Recording and transcription", "calling:k77tbtbl8"),
        (true, false) if by_self => tr_id("Recording has started", "calling:k1ouri2fc"),
        (true, false) => tr_id("Recording has started.", "calling:ksr0zfl1"),
        (false, _) if by_self => tr_id("Transcription has started", "calling:k6owb15yq"),
        (false, _) => tr_id("Transcription has started", "calling:ktx4uogy"),
    };
    // Who started it (Teams' getInitiatorText; you are "You").
    let you = tr_id("You", "calling:k5yshbohq");
    let who = |id: Option<&str>| match id {
        Some(i) if i.eq_ignore_ascii_case(me) => you.clone(),
        Some(i) => name(i),
        None => String::new(),
    };
    let (rec_name, tr_name) = if by_self {
        (you.clone(), you.clone())
    } else {
        (who(rec), who(tr))
    };
    let started_by = |n: &str| fill(&tr_id("Started by %1.", "calling:khkhym28"), &[&escape(n)]);
    let initiator = match (rec.is_some(), tr.is_some()) {
        (true, true) if rec_name.is_empty() || tr_name.is_empty() => String::new(),
        (true, true) if rec_name == tr_name => started_by(&rec_name),
        (true, true) => fill(
            &tr_id(
                "%1 started recording. %2 started transcription.",
                "calling:k70nqusd9",
            ),
            &[&escape(&rec_name), &escape(&tr_name)],
        ),
        (true, false) if !rec_name.is_empty() => started_by(&rec_name),
        (false, true) if !tr_name.is_empty() => started_by(&tr_name),
        _ => String::new(),
    };
    // Teams' AI sentence (intelligent recap, or the archive of a
    // transcribed meeting).
    let ai = if details.recap {
        if details.ai_archive {
            tr_id(
                "AI uses meeting data to generate content and will create meeting memory.",
                "calling:k59i43jis",
            )
        } else {
            tr_id(
                "AI uses meeting data to generate content.",
                "calling:kdzubbgcr",
            )
        }
    } else if details.ai_archive && tr.is_some() {
        tr_id(
            "AI uses meeting data to generate content and will create an archive of the meeting.",
            "calling:k32q13qbv",
        )
    } else {
        String::new()
    };
    let agreement = match (details.enabled, by_self, consent == Consent::Agreed) {
        (false, true, _) => tr_id(
            "Let everyone know they're being included.",
            "calling:kde5z3fd2",
        ),
        (false, false, _) => tr_id(
            "By attending this meeting, you agree to being included.",
            "calling:k98mteyaq",
        ),
        (true, true, _) => tr_id(
            "We've asked everyone if they'll agree to be included.",
            "calling:k6yy1xzpn",
        ),
        (true, false, true) => tr_id("You've agreed to be included.", "calling:kbifzo7sn"),
        (true, false, false) => tr_id(
            "You must agree to be included. To continue, unmute, turn on your camera, or share your screen.",
            "calling:k5j9vepib",
        ),
    };
    let link = fill(
        &tr_id(
            "<a href=\"%1\" target=\"_blank\">Privacy policy</a>.",
            "calling:kc15fw72t",
        ),
        &[&escape(privacy)],
    );
    let text = [initiator, ai, agreement, link]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Some(Notice { title, text })
}

/// What the recorder runs, as a key that changes when a recording or
/// transcript starts (the notice shows again then, as Teams' alert does).
pub fn started_key(p: &Processing) -> String {
    match (p.recording.is_some(), p.transcript.is_some()) {
        (false, false) => String::new(),
        (r, t) => format!("{}{}", if r { "r" } else { "" }, if t { "t" } else { "" }),
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const ME: &str = "8:orgid:me";
    const ANN: &str = "8:orgid:ann";
    const PRIV: &str = "https://privacy.example/";
    const LINK: &str = "<a href=\"https://privacy.example/\" target=\"_blank\">Privacy policy</a>.";

    /// The meeting's consent details as an update has them.
    fn asks(actively_required: bool) -> Value {
        serde_json::json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": actively_required,
        } } })
    }

    /// Our published states in a roster update.
    fn ours(states: &[&str]) -> Value {
        let states: Vec<Value> = states
            .iter()
            .map(|s| serde_json::json!({ "stateType": s }))
            .collect();
        serde_json::json!({ "body": { "participants": { ME: { "publishedStates": states } } } })
    }

    // An update that could be several calls' asks each of them, and does
    // nothing else: it neither ends a question nor counts as our agreement.
    #[test]
    fn an_update_of_an_unknown_call_can_only_ask() {
        let mut both = asks(true);
        both["body"] = ours(&[CONSENT_STATE])["body"].clone();
        both["meetingDetails"]["meetingCapability"] = serde_json::json!({ "isRecapEnabled": true });
        for v in [asks(true), both] {
            let asked = asks_now(&v).expect("it asks");
            let mut s = Standing::default();
            assert!(s.apply(&asked, ME));
            assert!(s.required(), "taken as agreed: {v}");
            assert!(!s.details.recap, "more than the question was taken");
        }
        let off = serde_json::json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": false,
            "consentActivelyRequired": true,
        } } });
        for v in [asks(false), off, ours(&[CONSENT_STATE]), Value::Null] {
            assert_eq!(asks_now(&v), None, "{v}");
        }
    }

    // Its question keeps its number: an older update that asked no more, or
    // one without a number, doesn't take it back when it comes late; a newer
    // one does. And one older than what the call has had asks nothing again
    // (Codex on #1675).
    #[test]
    fn a_question_of_an_unknown_call_keeps_its_place_in_the_order() {
        let numbered = |number: Value, asked: bool| {
            let mut v = asks(asked);
            v["callAgentPath"] = "conversation/conversationUpdate/".into();
            v["body"] = serde_json::json!({ "sequenceNumber": number });
            v
        };
        let asked = asks_now(&numbered(10.into(), true)).expect("it asks");
        let mut s = Standing::default();
        assert!(s.apply(&asked, ME) && s.required());
        for late in [Value::from(9), Value::Null] {
            s.apply(&numbered(late.clone(), false), ME);
            assert!(s.required(), "the older {late} took the question back");
        }
        assert!(s.apply(&numbered(11.into(), false), ME));
        assert!(!s.required());
        assert!(!s.apply(&asked, ME), "older than the call's own news");
        assert!(!s.required());
        // Without a number it asks whenever it comes, as any update does.
        let unnumbered = asks_now(&numbered(Value::Null, true)).expect("it asks");
        assert!(s.apply(&unnumbered, ME) && s.required());
    }

    // TASK-1200: one consent state for placed and answered calls, as
    // Teams' mixin keeps it for every call kind (the call's own data).
    #[test]
    fn a_calls_consent_standing_follows_the_meeting_and_our_answer() {
        let mut s = Standing::default();
        // No data (a 1:1 call, or consent off): nothing asked.
        assert!(!s.required());
        assert!(!s.apply(&serde_json::json!({ "body": {} }), ME));
        // Consent on, no recording yet; then one starts: asked.
        assert!(s.apply(&asks(false), ME));
        assert!(!s.required());
        assert!(s.apply(&asks(true), ME));
        assert!(s.required());

        // No: published, view-only; the meeting's roster then shows it,
        // and it stays asked (each later press asks again).
        s.answered(false);
        assert_eq!(s.consent, Consent::Declined);
        assert!(s.required(), "declined, the mic opened");
        s.apply(&ours(&[DENY_STATE]), ME);
        assert!(s.required());

        // Yes later: open.
        s.answered(true);
        assert!(!s.required());
        assert!(
            !s.apply(&ours(&[CONSENT_STATE]), ME),
            "the roster shows what we sent"
        );
        assert_eq!(s.consent, Consent::Agreed);

        // A second recording in the same call: the agreement stands (a
        // roster without our state keeps it; Teams logs agreed back to not
        // as invalid).
        s.apply(&asks(false), ME);
        s.apply(&ours(&[]), ME);
        assert!(s.apply(&asks(true), ME));
        assert_eq!(s.consent, Consent::Agreed);
        assert!(!s.required(), "a second recording asked again");

        // As a join response or the attach's answer has it.
        let reply = serde_json::json!({
            "meetingDetails": asks(true)["meetingDetails"].clone(),
            "roster": { "participants": { ME: { "publishedStates": [
                { "stateType": CONSENT_STATE }
            ] } } },
        });
        let s = Standing::of_reply(&reply, ME);
        assert!(s.details.enabled && s.details.actively_required);
        assert_eq!(s.get(), (s.details, Consent::Agreed));
        assert!(!s.required());
        assert!(Standing::of_reply(&asks(true), ME).required());
    }

    /// `body` as the conversation's update number `n`; none without one.
    fn numbered(n: Option<u64>, mut body: Value) -> Value {
        if let Some(n) = n {
            body["sequenceNumber"] = n.into();
        }
        serde_json::json!({ "callAgentPath": "conversation/conversationUpdate/", "body": body })
    }

    // TASK-1200: updates that come in another order than they were sent.
    // What the meeting asks is what the newest update that says it says.
    #[test]
    fn the_newest_update_that_says_it_decides_whether_were_asked() {
        // A newer one about something else came first: we're still asked.
        let mut s = Standing::default();
        let other = serde_json::json!({ "meetingDetails": { "meetingCapability": {} } });
        s.apply(&numbered(Some(9), other), ME);
        assert!(s.apply(&numbered(Some(8), asks(true)), ME));
        assert!(s.required(), "the late one that asks was left out");

        // An older "not asked" never undoes a newer "asked", nor the other
        // way round; the same number again and a newer one count.
        assert!(!s.apply(&numbered(Some(7), asks(false)), ME));
        assert!(s.required(), "an older one opened the mic");
        assert!(s.apply(&numbered(Some(8), asks(false)), ME));
        assert!(!s.required());
        assert!(!s.apply(&numbered(Some(7), asks(true)), ME));
        assert!(!s.required(), "asked by an update that's out of date");
        assert!(s.apply(&numbered(Some(10), asks(true)), ME));
        assert!(s.required());

        // Without a number its place can't be told: it can ask, but it
        // can't say that we aren't asked any more.
        assert!(!s.apply(&numbered(None, asks(false)), ME));
        assert!(s.required(), "one without a number opened the mic");
        s.apply(&numbered(Some(11), asks(false)), ME);
        assert!(!s.required());
        assert!(s.apply(&numbered(None, asks(true)), ME));
        assert!(s.required(), "one without a number that asks was left out");
    }

    // TASK-1200: an update kept while we joined may be older than the
    // join's answer.
    #[test]
    fn an_update_older_than_the_joins_answer_changes_nothing_it_said() {
        let mut answer = asks(true);
        answer["sequenceNumber"] = 5.into();
        let mut s = Standing::of_reply(&answer, ME);
        assert!(!s.apply(&numbered(Some(4), asks(false)), ME));
        assert!(s.required(), "an older update opened the mic");
        assert!(s.apply(&numbered(Some(6), asks(false)), ME));
        assert!(!s.required());

        // An answer that says nothing of it: the update does.
        let mut s = Standing::of_reply(&serde_json::json!({ "sequenceNumber": 5 }), ME);
        assert!(s.apply(&numbered(Some(4), asks(true)), ME));
        assert!(s.required(), "nobody is asked");
    }

    // TASK-1200: whatever comes while a call is set up, in whatever order:
    // the call has the same of it from what was kept as if it had taken
    // every update itself, and goes on the same from there. All rows of up
    // to three updates, after each answer the service may have given.
    #[test]
    fn a_call_has_the_same_from_what_was_kept_as_from_every_update() {
        let with = |mut a: Value, more: Value| {
            let more = more["meetingDetails"]["meetingCapability"].clone();
            a["meetingDetails"]["meetingCapability"] = more;
            a
        };
        let ai = |on: bool| {
            let capability = serde_json::json!({ "isRecapEnabled": on });
            serde_json::json!({ "meetingDetails": { "meetingCapability": capability } })
        };
        let state = |who: &str, state: Option<&str>| {
            let states: Vec<_> = state
                .iter()
                .map(|s| serde_json::json!({ "stateType": s }))
                .collect();
            serde_json::json!({ "callAgentPath": "conversation/rosterUpdate/", "body": {
                "participants": { who: { "publishedStates": states } } } })
        };
        let updates = [
            numbered(Some(4), asks(true)),
            numbered(Some(6), asks(false)),
            numbered(Some(6), with(asks(true), ai(true))),
            numbered(Some(8), with(asks(false), ai(false))),
            numbered(None, asks(true)),
            numbered(None, with(asks(false), ai(true))),
            numbered(Some(5), ai(false)),
            // (Not a conversationUpdate: it has no place in their order.)
            with(asks(true), ai(true)),
            state(ME, Some(CONSENT_STATE)),
            state(ME, Some(DENY_STATE)),
            state(ME, None),
            state(ANN, Some(CONSENT_STATE)),
        ];
        let answers = [None, Some(5), Some(7), Some(9)].map(|n| {
            let mut a = asks(n != Some(7));
            if let Some(n) = n {
                a["sequenceNumber"] = n.into();
            }
            Standing::of_reply(&a, ME)
        });
        let answers = [answers.as_slice(), &[Standing::default()]].concat();
        let n = updates.len();
        for len in 1..=3 {
            for row in 0..n.pow(len) {
                let row: Vec<_> = (0..len).map(|i| row / n.pow(i) % n).collect();
                let mut kept = Kept::default();
                for &i in &row {
                    kept.note(&updates[i], ME);
                }
                for answer in &answers {
                    let (mut every, mut from_kept) = (*answer, *answer);
                    for &i in &row {
                        every.apply(&updates[i], ME);
                    }
                    for u in kept.clone().into_updates() {
                        from_kept.apply(&u, ME);
                    }
                    // (Its order too: what comes next counts the same.)
                    assert_eq!(from_kept, every, "{row:?} after {answer:?}");
                    // And before there's any answer: asked as a call would be.
                    if *answer == Standing::default() {
                        assert_eq!(kept.required(ME), every.required(), "{row:?}");
                    }
                }
            }
        }
    }

    // TASK-1200: other people's answers, however many, push nothing out
    // (Codex on #1139), and only what counts is kept of a long update.
    #[test]
    fn other_peoples_answers_never_push_out_that_were_asked() {
        let mut kept = Kept::default();
        assert!(kept.note(&numbered(Some(3), asks(true)), ME));
        for i in 0..200 {
            let who = format!("8:orgid:{i}");
            let theirs = serde_json::json!({ "callAgentPath": "conversation/rosterUpdate/", "body": {
                "participants": { who: { "publishedStates": [{ "stateType": CONSENT_STATE }] } } } });
            assert!(!kept.note(&theirs, ME));
        }
        let mut s = Standing::default();
        for u in kept.clone().into_updates() {
            s.apply(&u, ME);
        }
        assert!(s.required(), "the recording asks nobody");
        // Our own Yes in a roster of many: that alone.
        let none = serde_json::json!({ "publishedStates": [], "state": "active" });
        let mut all: serde_json::Map<String, Value> = (0..200)
            .map(|i| (format!("8:orgid:{i}"), none.clone()))
            .collect();
        let mut agreed = none;
        agreed["publishedStates"] = serde_json::json!([{ "stateType": CONSENT_STATE }]);
        all.insert(ME.to_uppercase(), agreed);
        let roster = serde_json::json!({ "body": { "participants": all } });
        assert!(kept.note(&roster, ME));
        let updates: Vec<_> = kept.into_updates().collect();
        assert_eq!(updates.len(), 2);
        assert!(updates[1].to_string().len() < 200, "{}", updates[1]);
        s.apply(&updates[1], ME);
        assert!(!s.required(), "our own Yes is lost");
    }

    // TASK-1200: it stays short whatever comes, each kind over and over.
    #[test]
    fn what_is_kept_of_a_calls_consent_stays_short() {
        let ai = serde_json::json!({ "meetingDetails": { "meetingCapability": {} } });
        let mut kept = Kept::default();
        for n in 0..100 {
            let mut both = asks(n % 2 == 0);
            both["meetingDetails"]["meetingCapability"] = serde_json::json!({});
            for update in [
                numbered(Some(2 * n), both.clone()),
                numbered(Some(2 * n + 1), asks(n % 2 == 1)),
                numbered(None, both),
                numbered(None, asks(true)),
                numbered(Some(1), ai.clone()),
                asks(false),
                ours(&[CONSENT_STATE]),
                ours(&[DENY_STATE]),
            ] {
                kept.note(&update, ME);
                assert!(kept.updates.len() <= 5, "{}: {kept:?}", kept.updates.len());
            }
        }
    }

    fn name(id: &str) -> String {
        match id {
            ANN => "Ann".into(),
            "8:orgid:bob" => "Bob <B>".into(),
            _ => String::new(),
        }
    }

    fn proc(rec: Option<&str>, tr: Option<&str>) -> Processing {
        Processing {
            recording: rec.map(str::to_string),
            transcript: tr.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn reads_the_meetings_consent_details() {
        // As the test tenant's meeting reported it (2026-12-03).
        let v = serde_json::json!({"meetingDetails": {"recordingConsentDetails": {"consentActivelyRequired": false, "explicitRecordingConsentEnabled": true}}});
        assert_eq!(
            details(&v),
            Some(Details {
                enabled: true,
                ..Default::default()
            })
        );
        let v = serde_json::json!({"body": {"meetingDetails": {"recordingConsentDetails": {"explicitRecordingConsentEnabled": "True", "consentActivelyRequired": true}}}});
        let d = details(&v).unwrap();
        assert!(d.enabled && d.actively_required);
        assert!(d.required(Consent::None) && d.required(Consent::Declined));
        assert!(!d.required(Consent::Agreed));
        assert_eq!(details(&serde_json::json!({"meetingDetails": {}})), None);
        // Policy off: nothing is ever required.
        let off = Details {
            actively_required: true,
            ..Default::default()
        };
        assert!(!off.required(Consent::None));
    }

    #[test]
    fn a_capability_update_keeps_the_consent_details() {
        let mut d = Details::default();
        let join = serde_json::json!({"meetingDetails": {"recordingConsentDetails": {"explicitRecordingConsentEnabled": true, "consentActivelyRequired": true}, "meetingCapability": {"isRecapEnabled": true}}});
        assert!(apply(&mut d, &join));
        assert!(d.enabled && d.actively_required && d.recap && !d.ai_archive);
        let cap = serde_json::json!({"body": {"meetingDetails": {"meetingCapability": {"allowMeetingKnowledgeGeneration": true, "meetingLicenses": ["M365CopilotTeams"]}}}});
        assert!(apply(&mut d, &cap));
        assert!(d.enabled && d.actively_required, "consent details kept");
        assert!(d.recap, "isRecapEnabled missing counts as on");
        assert!(d.ai_archive);
        let off =
            serde_json::json!({"meetingDetails": {"meetingCapability": {"isRecapEnabled": false}}});
        assert!(apply(&mut d, &off));
        assert!(!d.recap && !d.ai_archive);
        assert!(!apply(&mut d, &serde_json::json!({"body": {}})));
    }

    #[test]
    fn reads_your_agreement_from_the_roster() {
        let v = serde_json::json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": {
            "8:orgid:ME": {"publishedStates": [{"stateType": "raiseHands"}, {"stateType": "consentToRecording", "stateId": "1"}]},
            ANN: {"publishedStates": [{"stateType": "denyConsentToRecording"}]}
        }}});
        assert_eq!(own_consent(&v, ME), Some(Consent::Agreed));
        assert_eq!(own_consent(&v, ANN), Some(Consent::Declined));
        assert_eq!(own_consent(&v, "8:orgid:x"), None);
        let none = serde_json::json!({"roster": {"participants": {ME: {"publishedStates": []}}}});
        assert_eq!(own_consent(&none, ME), Some(Consent::None));
        let unnamed = serde_json::json!({"roster": {"participants": {ME: {"state": "active"}}}});
        assert_eq!(own_consent(&unnamed, ME), None);
    }

    #[test]
    fn publishes_yes_and_no_as_teams() {
        let from = serde_json::json!({"id": ME});
        let yes = publish_body(&from, true, 4);
        assert_eq!(yes["publishedState"]["stateType"], "consentToRecording");
        assert_eq!(yes["publishedState"]["level"], "user");
        assert_eq!(yes["publishedState"]["content"], serde_json::json!({}));
        assert_eq!(yes["publishedState"]["sequenceNumber"], 4);
        assert_eq!(yes["from"]["id"], ME);
        let no = publish_body(&from, false, 5);
        assert_eq!(no["publishedState"]["stateType"], "denyConsentToRecording");
    }

    #[test]
    fn the_notice_reads_as_teams_measured_it() {
        // Teams on testpc2 (OST Test 2), OST Test 1 recording with consent
        // on and recap on (2026-12-03).
        let on = Details {
            enabled: true,
            actively_required: true,
            recap: true,
            ai_archive: false,
        };
        let p = proc(Some(ANN), Some(ANN));
        assert_eq!(
            notice(&proc(None, None), on, Consent::None, ME, name, PRIV),
            None
        );
        let n = notice(&p, on, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Recording, transcription, and AI");
        assert_eq!(
            n.text,
            format!(
                "Started by Ann. AI uses meeting data to generate content. You must agree to be included. To continue, unmute, turn on your camera, or share your screen. {LINK}"
            )
        );
        // No counts as not agreed: still asked.
        assert_eq!(
            notice(&p, on, Consent::Declined, ME, name, PRIV)
                .unwrap()
                .text,
            n.text
        );
        let n = notice(&p, on, Consent::Agreed, ME, name, PRIV).unwrap();
        assert_eq!(
            n.text,
            format!(
                "Started by Ann. AI uses meeting data to generate content. You've agreed to be included. {LINK}"
            )
        );
        // The starter's own (Teams on testpc1).
        let mine = proc(Some(ME), Some(ME));
        let n = notice(&mine, on, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(
            n.text,
            format!(
                "Started by You. AI uses meeting data to generate content. We've asked everyone if they'll agree to be included. {LINK}"
            )
        );
    }

    #[test]
    fn the_notice_without_consent_or_recap() {
        let off = Details::default();
        let p = proc(Some(ANN), Some(ANN));
        let n = notice(&p, off, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Recording and transcription");
        assert_eq!(
            n.text,
            format!(
                "Started by Ann. By attending this meeting, you agree to being included. {LINK}"
            )
        );
        let mine = proc(Some(ME), Some(ME));
        let n = notice(&mine, off, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(
            n.text,
            format!("Started by You. Let everyone know they're being included. {LINK}")
        );
        // Different starters, names escaped.
        let two = proc(Some(ANN), Some("8:orgid:bob"));
        let n = notice(&two, off, Consent::None, ME, name, PRIV).unwrap();
        assert!(n.text.starts_with(
            "Ann started recording. Bob &lt;B&gt; started transcription. By attending"
        ));
        // Nobody named.
        let anon = proc(Some("28:x"), None);
        let n = notice(&anon, off, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Recording has started.");
        assert_eq!(
            n.text,
            format!("By attending this meeting, you agree to being included. {LINK}")
        );
        // Only the transcript, with recap on.
        let recap = Details {
            recap: true,
            ..Default::default()
        };
        let n = notice(&proc(None, Some(ANN)), recap, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Transcription and AI");
        assert!(
            n.text
                .starts_with("Started by Ann. AI uses meeting data to generate content.")
        );
    }

    #[test]
    fn a_new_start_changes_the_key() {
        assert_eq!(started_key(&proc(None, None)), "");
        assert_eq!(started_key(&proc(Some(ANN), None)), "r");
        assert_eq!(started_key(&proc(Some(ANN), Some(ANN))), "rt");
        assert_eq!(started_key(&proc(None, Some(ANN))), "t");
    }
}

#[cfg(test)]
#[path = "recording_consent_notice_tests.rs"]
mod notice_tests;
