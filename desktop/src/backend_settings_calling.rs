// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Saving the calling settings (TASK-1383): call forwarding with the call
//! group, the ringtones, voicemail, the personal attendant and its booking
//! page. The service takes each of them as one whole. So a change starts
//! from what the service has at that moment, not from what Settings read
//! when it was opened (another device may have changed the rest since), and
//! when that can't be read, nothing is written. The changes of one of them
//! go one after the other, in the order they were made.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use super::{
    TeamsClient, call_group_change, delegation_change, forwarding_change, ringtone_choice,
    short_error,
};
use crate::user_actions::Turn;
use teams_cli::api::call_forwarding::call_group_empty;
use teams_cli::api::{self, call_delegation as cd, preferences};
use teams_cli::auth;

/// The calling settings the service keeps as one whole each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Whole {
    /// Call forwarding, unanswered calls and the call group.
    Forwarding,
    Ringtones,
    Voicemail,
    /// (Changed one delegate at a time: `api::call_delegation`.)
    Delegates,
    Attendant,
    Bookings,
}

impl Whole {
    /// The one a change is part of (`kind` and `name` as change_setting is
    /// given them).
    pub(super) fn of(kind: &str, name: &str) -> Option<Self> {
        Some(match (kind, name) {
            ("mt", "forwarding" | "callGroup") => Self::Forwarding,
            ("mt", "ringtone") => Self::Ringtones,
            ("mt", "voicemail") => Self::Voicemail,
            ("mt", "delegate") => Self::Delegates,
            ("mt", "attendant") => Self::Attendant,
            ("mt", "bookings") => Self::Bookings,
            _ => return None,
        })
    }

    /// Those whose changes are saved here, one after the other. (Delegates
    /// are changed one by one, each with a request of its own.)
    pub(super) fn in_line(kind: &str, name: &str) -> Option<Self> {
        Self::of(kind, name).filter(|w| *w != Self::Delegates)
    }

    /// Where settings_json has it.
    fn path(self) -> &'static [&'static str] {
        match self {
            Self::Forwarding => &["mt", "voice", "callRedirectionSettings"],
            Self::Ringtones => &["mt", "voice", "ringtoneSettings"],
            Self::Voicemail => &["mt", "vm"],
            Self::Delegates => &["mt", "delegation"],
            Self::Attendant => &["mt", "attendant"],
            Self::Bookings => &["mt", "bookings"],
        }
    }

    /// As `all` (settings_json) has it; None: it wasn't read.
    pub(super) fn shown(self, all: &Value) -> Option<&Value> {
        self.path().iter().try_fold(all, |v, k| v.get(*k))
    }

    pub(super) fn put(self, all: &mut Value, now: Value) {
        *self.path().iter().fold(all, |v, k| &mut v[*k]) = now;
    }

    /// `v` as a save writes it, without its empty values. Two answers, or a
    /// save and an answer, are compared as this: the service gives a save
    /// back as it was written, with an empty value for every voicemail
    /// setting there is, say.
    fn written(self, v: &Value) -> Value {
        let mut body = match self {
            Self::Forwarding => preferences::voice_setting_body("redirection", v),
            Self::Voicemail => preferences::voice_setting_body("voicemail", v),
            Self::Ringtones | Self::Delegates => v.clone(),
            Self::Attendant => cd::attendant_body(v),
            Self::Bookings => cd::bookings_update_body(v),
        };
        without_empty(&mut body);
        body
    }

    /// The line its changes wait in. (The booking page's address is among
    /// the attendant's settings.)
    fn line(self) -> &'static str {
        match self {
            Self::Forwarding => "forwarding",
            Self::Ringtones => "ringtones",
            Self::Voicemail => "voicemail",
            Self::Delegates => "delegates",
            Self::Attendant | Self::Bookings => "attendant",
        }
    }
}

/// The settings `now` with a change in them, as Teams makes it. None: it
/// changes nothing (someone in the call group already, a full group, calls
/// sent to a group another device emptied, the booking page only read).
pub(super) fn changed(name: &str, now: &Value, value: &Value, voicemail: bool) -> Option<Value> {
    Some(match name {
        // (Teams and Settings don't offer an empty group.)
        "forwarding" if value["targetType"] == "Group" && call_group_empty(now) => return None,
        "forwarding" => forwarding_change(now, value, voicemail),
        "callGroup" => return call_group_change(now, value, voicemail),
        "ringtone" => {
            let (kind, ringtone) = ringtone_choice(value);
            preferences::ringtone_body_for(now, &kind, &ringtone)
        }
        "delegate" => delegation_change(now, value),
        "attendant" => {
            let mut value = value.clone();
            if let Some(custom) = value.as_object_mut().and_then(|v| v.remove("custom")) {
                value["calleeName"] = json!(with_custom(&now["calleeName"], &custom));
            }
            preferences::merged(object(now), &value)
        }
        "bookings" if value["op"] == "load" => return None,
        "bookings" => {
            let mut next = object(now);
            for (k, v) in value.as_object().into_iter().flatten() {
                match k.as_str() {
                    "day" => {}
                    "hours" => {
                        let saved = &now["bookingServiceWindows"];
                        next["bookingServiceWindows"] = with_hours(saved, v, &value["day"]);
                    }
                    _ => next[k] = v.clone(),
                }
            }
            next
        }
        _ => preferences::merged(object(now), value),
    })
}

/// Whether the calling policy (settings_json's `all`) lets calls go to
/// voicemail.
pub(super) fn voicemail_allowed(all: &Value) -> bool {
    all["mt"]["callingPolicy"]["allowVoicemail"] != "AlwaysDisabled"
}

fn object(v: &Value) -> Value {
    if v.is_object() { v.clone() } else { json!({}) }
}

/// The attendant's greeting and instructions with some of them changed, as
/// Teams keeps them in `calleeName`: a JSON object in Base64, without its
/// empty values ("" when none is left).
fn with_custom(saved: &Value, patch: &Value) -> String {
    let saved: Option<Value> = (STANDARD
        .decode(saved.as_str().unwrap_or_default().trim())
        .ok())
    .and_then(|json| serde_json::from_slice(&json).ok());
    let mut all = preferences::merged(object(&saved.unwrap_or_default()), patch);
    if let Some(all) = all.as_object_mut() {
        all.retain(|_, v| !v.is_null() && *v != "");
    }
    if all == json!({}) {
        return String::new();
    }
    STANDARD.encode(all.to_string())
}

/// The booking page's own hours with those of `day` as in `hours`: the week
/// as Settings shows it, which is all of them where none are saved.
fn with_hours(saved: &Value, hours: &Value, day: &Value) -> Value {
    let mut saved = saved.clone();
    let week = (saved.pointer_mut("/0/bookableHours"))
        .and_then(Value::as_array_mut)
        .filter(|week| !week.is_empty());
    let Some(week) = week else {
        return json!([{ "bookableHours": hours }]);
    };
    let new = (hours.as_array().into_iter().flatten()).find(|h| h["day"] == *day);
    if let Some(new) = new {
        match week.iter_mut().find(|h| h["day"] == *day) {
            Some(old) => *old = new.clone(),
            None => week.push(new.clone()),
        }
    }
    saved
}

/// Takes the nulls out of `v`'s objects.
fn without_empty(v: &mut Value) {
    match v {
        Value::Object(all) => {
            all.retain(|_, v| !v.is_null());
            all.values_mut().for_each(without_empty);
        }
        Value::Array(all) => all.iter_mut().for_each(without_empty),
        _ => {}
    }
}

fn empty(v: &Value) -> bool {
    v.is_null() || *v == json!({})
}

/// What was saved here in the last [`SAVED_FOR`]: a read that is still from
/// before it isn't taken for a change made elsewhere.
#[derive(Debug, Default)]
pub(super) struct Saves(Mutex<Vec<Save>>);

#[derive(Debug)]
struct Save {
    whole: Whole,
    sign_in: u64,
    at: Instant,
    /// What the read before it had, and those of the saves before it, each
    /// as [`Whole::written`] has it.
    over: Vec<Value>,
    now: Value,
}

/// How long a read is compared with what was saved here.
const SAVED_FOR: Duration = Duration::from_secs(10);
/// How long to wait for a read that has it, and how often.
const READ_AGAIN: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 1000 });
const READS_AGAIN: usize = 2;

impl Saves {
    fn lately(&self) -> MutexGuard<'_, Vec<Save>> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|s| s.at.elapsed() < SAVED_FOR);
        all
    }
}

/// A change to one of them, from the click until it's saved.
pub(super) struct Change {
    whole: Whole,
    name: String,
    value: Value,
    /// settings_json at the click.
    shown: Value,
    /// The sign-in it was made in ([`auth::sign_in`]).
    sign_in: u64,
    saves: Arc<Saves>,
    turn: Turn,
}

impl Change {
    /// Takes its place in line, so it's made at the click. None: not one of
    /// the settings saved here.
    pub(super) fn new(
        saves: &Arc<Saves>,
        kind: &str,
        name: &str,
        value: &Value,
        shown: &str,
    ) -> Option<Self> {
        let whole = Whole::in_line(kind, name)?;
        Some(Self {
            whole,
            name: name.to_string(),
            value: value.clone(),
            shown: serde_json::from_str(shown).unwrap_or_default(),
            sign_in: auth::sign_in(),
            saves: saves.clone(),
            turn: Turn::take("calling settings", whole.line()),
        })
    }

    /// Saves it once its turn comes: the settings as the service has them
    /// then, or an error and nothing written.
    pub(super) async fn save(self, client: &TeamsClient) -> Result<Value> {
        self.turn.come().await;
        self.still_signed_in()?;
        let now = self.now(client).await?;
        let voicemail = voicemail_allowed(&self.shown);
        let Some(mut next) = changed(&self.name, &now, &self.value, voicemail) else {
            let members = now["callGroupDetails"]["targets"].as_array();
            let there = members.is_some_and(|m| m.contains(&self.value["member"]));
            ensure!(self.name != "callGroup" || there, "Call group full");
            return Ok(now);
        };
        // The first turn-on where Bookings is allowed also makes the
        // follow-ups' booking page and saves its ids.
        let policy = &self.shown["mt"]["attendantPolicy"];
        let first_on = self.whole == Whole::Attendant
            && cd::wants_bookings(policy, &now, self.value["isEnabled"] == true)
            && api::ecs::setting("calling", "enableBookingsByDefaultForPA")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
        if first_on {
            next["enableBookingCalendar"] = json!(true);
        }
        self.write(client, now, &next).await?;
        if first_on {
            self.still_signed_in()?;
            let email = client.user_principal_name().unwrap_or_default();
            match cd::create_bookings_service(client, &email).await {
                Ok((service, code)) => {
                    let before = next.clone();
                    next["bookingServiceId"] = json!(service);
                    next["bookingCode"] = json!(code);
                    self.write(client, before, &next).await?;
                }
                Err(e) => tracing::warn!("follow-up booking page not made: {}", short_error(&e)),
            }
        }
        Ok(next)
    }

    /// The account it was made in is still the one signed in: a request
    /// carries the token of whoever is.
    fn still_signed_in(&self) -> Result<()> {
        ensure!(auth::sign_in() == self.sign_in, "Signed out since");
        Ok(())
    }

    /// The settings as the service has them, what was saved here a moment
    /// ago included.
    async fn now(&self, client: &TeamsClient) -> Result<Value> {
        let mut again = 0;
        loop {
            let now = self.read(client).await?;
            let Some(saved) = self.saved_since(&now) else {
                return self.none_saved_or(now);
            };
            if again == READS_AGAIN {
                return Ok(saved);
            }
            again += 1;
            tokio::time::sleep(READ_AGAIN).await;
        }
    }

    /// What was saved here a moment ago, when `read` is from before it.
    fn saved_since(&self, read: &Value) -> Option<Value> {
        let read = self.whole.written(read);
        (self.saves.lately().iter())
            .find(|s| s.whole == self.whole && s.sign_in == self.sign_in)
            .filter(|s| self.whole.written(&s.now) != read && s.over.contains(&read))
            .map(|s| s.now.clone())
    }

    /// Reads the settings. An answer without them is a failed read.
    async fn read(&self, client: &TeamsClient) -> Result<Value> {
        let admin = match self.whole {
            Whole::Forwarding => {
                let voice = preferences::voice_settings(client).await?;
                return (voice.get("callRedirectionSettings").cloned())
                    .filter(|v| *v != json!({}))
                    .context("No call handling in the answer");
            }
            Whole::Bookings => {
                let [email, service, code] = self.page(client).await?;
                let page = cd::bookings_service(client, &email, &service, &code).await?;
                ensure!(
                    page["defaultDuration"].is_string() && page["minimumLeadTime"].is_string(),
                    "No booking page in the answer"
                );
                return Ok(page);
            }
            Whole::Ringtones => "ringtoneSettings",
            Whole::Voicemail => "electedSettings",
            Whole::Delegates => "delegationSettings",
            Whole::Attendant => "personalAttendantSettings",
        };
        let all = preferences::voice_admin_settings(client).await?;
        ensure!(all.is_object(), "No calling settings in the answer");
        Ok(all[admin].clone())
    }

    /// `now` as read; none saved is taken for true only when Settings read
    /// the same.
    fn none_saved_or(&self, now: Value) -> Result<Value> {
        ensure!(
            !empty(&now) || self.whole.shown(&self.shown).is_some_and(empty),
            "The saved settings aren't in the answer"
        );
        Ok(now)
    }

    /// Writes `next`, made from the read `now`.
    async fn write(&self, client: &TeamsClient, now: Value, next: &Value) -> Result<()> {
        let page = match self.whole {
            Whole::Bookings => self.page(client).await?,
            _ => Default::default(),
        };
        self.still_signed_in()?;
        match self.whole {
            Whole::Forwarding => {
                preferences::set_voice_setting(client, "redirection", next).await?
            }
            Whole::Ringtones => preferences::set_voice_setting(client, "ringtone", next).await?,
            Whole::Voicemail => preferences::set_voice_setting(client, "voicemail", next).await?,
            Whole::Delegates => anyhow::bail!("Not saved as a whole"),
            Whole::Attendant => {
                cd::set_attendant(client, next).await?;
            }
            Whole::Bookings => {
                let [email, service, code] = page;
                cd::update_bookings_service(client, &email, &service, &code, next).await?
            }
        }
        let mut saves = self.saves.lately();
        let mut over = Vec::new();
        if let Some(at) = saves.iter().position(|s| s.whole == self.whole) {
            let last = saves.remove(at);
            if last.sign_in == self.sign_in {
                over = last.over;
            }
        }
        over.push(self.whole.written(&now));
        saves.push(Save {
            whole: self.whole,
            sign_in: self.sign_in,
            at: Instant::now(),
            over,
            now: next.clone(),
        });
        Ok(())
    }

    /// The follow-ups' booking page: your address, its id and its code.
    async fn page(&self, client: &TeamsClient) -> Result<[String; 3]> {
        let ids = |attendant: &Value| {
            ["bookingServiceId", "bookingCode"]
                .map(|k| attendant[k].as_str().unwrap_or_default().to_string())
        };
        let mut page = ids(&self.shown["mt"]["attendant"]);
        if page[0].is_empty() {
            // (Maybe made since, by the change before this one.)
            let admin = preferences::voice_admin_settings(client).await?;
            page = ids(&admin["personalAttendantSettings"]);
        }
        let [service, code] = page;
        ensure!(
            !service.is_empty() && !code.is_empty(),
            "No follow-up booking page yet"
        );
        let email = client.user_principal_name().unwrap_or_default();
        Ok([email, service, code])
    }
}

#[cfg(test)]
#[path = "backend_settings_calling_tests.rs"]
mod tests;
