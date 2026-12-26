// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a call's data-channel and speaker events say, decided apart from
//! on_call_event's Qt-thread glue and the live calls, so it's measured and
//! unit-tested (TASK-0943, group 7). on_call_event reads the event here
//! and applies the answer on the Qt thread. People are given by their MRI
//! alone, and rows that carry names go on as they came: the setters they
//! reach (`calling::set_call_transcript_json`, `set_call_captions_json`)
//! mask the names a meeting hides, never this module.

use teams_cli::calling::roster::Participant;
use teams_cli::calling::transcript;

/// The event's `body`; None when the event isn't JSON or has none.
fn body(json: &str) -> Option<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()
        .and_then(|v| v.get("body").cloned())
}

/// What a message of the meeting's speech recognition holds.
#[derive(Debug, Default)]
pub(super) struct Heard {
    /// The Transcript pane's rows: results and transcript events.
    pub rows: Vec<transcript::Entry>,
    /// The captions: the results alone.
    pub captions: Vec<transcript::Entry>,
    /// The speech service's spoken-language check (TASK-0646).
    pub mismatch: Option<LanguageCheck>,
    /// Whether the other person's app sent it over a 1:1 call's own data
    /// channel, not the meeting's service (the pane keeps 200 rows then).
    pub peer: bool,
}

/// The language the speech service heard, the one it says the meeting is
/// in, and whose speech it was (an MRI).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LanguageCheck {
    pub detected: String,
    pub current: String,
    pub speaker: String,
}

impl Heard {
    pub(super) fn read(json: &str) -> Self {
        let event: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
        let body = event.get("body");
        Heard {
            rows: body.map(transcript::from_live).unwrap_or_default(),
            captions: body.map(transcript::results_from_live).unwrap_or_default(),
            mismatch: body.and_then(transcript::language_mismatch).map(
                |(detected, current, speaker)| LanguageCheck {
                    detected,
                    current,
                    speaker,
                },
            ),
            peer: event["peer"] == true,
        }
    }

    /// Whether there is anything for the window.
    pub(super) fn has_words(&self) -> bool {
        !self.rows.is_empty() || !self.captions.is_empty()
    }
}

impl LanguageCheck {
    /// What the window asks with (call_language_mismatch), or "" to ask
    /// nothing. Teams asks whoever started the transcript (`starter`), or
    /// the meeting's organizer (the QML knows the role), and offers a
    /// locale if it asks at all (a language you read; not English in a
    /// code-switching meeting). `spoken` is your spokenLanguage setting
    /// ("" when never set), `at` when the check came.
    pub(super) fn prompt(
        &self,
        starter: Option<&str>,
        me: &str,
        spoken: String,
        ui_locale: &str,
        at: i64,
    ) -> String {
        let differs = transcript::language_differs(&self.detected, &self.current);
        let initiator = starter.is_some_and(|u| u.eq_ignore_ascii_case(me));
        let saved: Vec<String> = Some(spoken).filter(|l| !l.is_empty()).into_iter().collect();
        let locale = transcript::mismatch_locale(
            &self.detected,
            // The language the service says the meeting is in.
            &self.current,
            &saved,
            ui_locale,
        );
        match locale {
            Some(locale) if differs => serde_json::json!({
                "detected": self.detected, "current": self.current, "locale": locale,
                "locales": transcript::detected_locales(&self.detected),
                "speaker": self.speaker, "initiator": initiator, "at": at,
            })
            .to_string(),
            _ => String::new(),
        }
    }
}

/// A signer's "actively signing" event: the data source it came from and
/// whether they sign now. None when it lacks either.
pub(super) fn signing(json: &str) -> Option<(u32, bool)> {
    let body = body(json);
    let source = body
        .as_ref()
        .and_then(|b| b.get("sourceId")?.as_u64())
        .and_then(|s| u32::try_from(s).ok());
    let detected = body.as_ref().and_then(|b| b.get("signDetected")?.as_bool());
    source.zip(detected)
}

/// Whose data stream `source` is (their MRI); None when nobody in the
/// roster sends it.
pub(super) fn sender_of(roster: &[Participant], source: u32) -> Option<String> {
    roster
        .iter()
        .find(|p| p.data_sources.contains(&i64::from(source)))
        .map(|p| p.id.clone())
}

/// Someone's real-time text (Teams' RTT): the data source it came from
/// and what was typed. None when it lacks either.
pub(super) fn real_time_text(json: &str) -> Option<(u32, String)> {
    let body = body(json);
    let source = body.as_ref().and_then(|b| b.get("sourceId")?.as_u64());
    let text = body
        .as_ref()
        .and_then(|b| b.get("s")?.as_str().map(str::to_string));
    source.and_then(|s| u32::try_from(s).ok()).zip(text)
}

/// Who speaks now: the people whose audio sources (`ids`) are in the mix,
/// in the roster's order, as call_speaking_json has them; None when that
/// is what it shows already.
pub(super) fn speaking_now(roster: &[Participant], ids: &[i64], shown: &str) -> Option<String> {
    let mris: Vec<&str> = roster
        .iter()
        .filter(|p| p.audio_source.is_some_and(|a| ids.contains(&a)))
        .map(|p| p.id.as_str())
        .collect();
    let json = serde_json::to_string(&mris).unwrap_or_else(|_| "[]".into());
    (shown != json).then_some(json)
}

/// The media processor's dominant speakers (`ids`, audio sources) as
/// people: the speaker's MRI ("" for nobody) and the whole history, most
/// recent first, as call_speakers_json has it (Teams' stage ranks
/// speakers by it); the first is the speaker.
pub(super) fn dominant_speakers(roster: &[Participant], ids: &[i64]) -> (String, String) {
    let mut mris: Vec<String> = Vec::new();
    for id in ids {
        if let Some(p) = roster.iter().find(|p| p.audio_source == Some(*id))
            && !mris.contains(&p.id)
        {
            mris.push(p.id.clone());
        }
    }
    let mri = mris.first().cloned().unwrap_or_default();
    let json = serde_json::to_string(&mris).unwrap_or_else(|_| "[]".into());
    (mri, json)
}

#[cfg(test)]
#[path = "data_channel_logic_tests.rs"]
mod tests;
