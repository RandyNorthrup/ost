// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Settings domain's decisions, apart from its Qt glue
//! (backend_settings.rs), so they're unit-tested.

use serde_json::{Value, json};

use super::personal_setting_shown;
use super::settings_calling::{Whole, changed, voicemail_allowed};
use teams_cli::api;

/// What a change to one of this device's settings (set_setting) touches
/// besides the saved value.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SettingEffects {
    /// The theme (theme_mode).
    pub theme: bool,
    /// The audio devices and their processing.
    pub audio_devices: bool,
    /// A meeting's audio negotiated again (spatial audio, the speaker).
    pub unmixed_audio: bool,
    /// The camera's video effects.
    pub video_effects: bool,
    /// Editor's overrides (editor_settings_changed).
    pub editor: bool,
    /// The translation settings (and the language lists shown with them).
    pub translation: bool,
    /// Start with the system.
    pub autostart: bool,
}

/// The effects of changing `name` (set_setting).
pub(crate) fn setting_effects(name: &str) -> SettingEffects {
    SettingEffects {
        theme: name == "theme",
        audio_devices: [
            "micDevice",
            "speakerDevice",
            "secondaryRinger",
            "autoGainControl",
            "efficiencyMode",
            "ttyMode",
            "spatialAudio",
            "audioDeviceSyncEnabled",
        ]
        .contains(&name),
        unmixed_audio: ["spatialAudio", "speakerDevice"].contains(&name),
        video_effects: [
            "videoBackground",
            "videoBlur",
            "adjustBrightness",
            "softFocus",
            "videoDenoising",
            "greenScreen",
            "greenScreenColor",
        ]
        .contains(&name),
        editor: name == "editorCritiques" || name == "editorAutoCorrect",
        translation: ["translationTarget", "translationMode", "translationKnown"].contains(&name),
        autostart: name == "autoStart",
    }
}

/// settings_json with a change_setting shown at once (before the service
/// answers; ShownSettings takes it back if the save fails): `kind` is
/// "personal" (a personal account's own settings), "mt" (the middle tier's:
/// calling, voicemail, delegates, bookings…) or "prop" (user properties).
pub(crate) fn settings_shown(before: &str, kind: &str, name: &str, value: &Value) -> Value {
    let mut all: Value =
        serde_json::from_str(before).unwrap_or_else(|_| json!({ "props": {}, "mt": {} }));
    if kind == "personal" {
        personal_setting_shown(&mut all["personal"], name, value);
    } else if let Some(whole) = Whole::of(kind, name) {
        // (Kept with the rest of the calling settings, as Teams does.)
        let now = whole.shown(&all).cloned().unwrap_or_default();
        if let Some(next) = changed(name, &now, value, voicemail_allowed(&all)) {
            whole.put(&mut all, next);
        }
    } else if kind == "mt" {
        all["mt"][name] = value.clone();
    } else if value.is_object() {
        let base = all["props"].get(name).cloned().unwrap_or_else(|| json!({}));
        all["props"][name] = api::preferences::merged(base, value);
    } else {
        all["props"][name] = value.clone();
    }
    all
}

/// A change to the account's settings, as change_setting was given it.
#[derive(Debug, Clone)]
struct SettingChange {
    kind: String,
    name: String,
    value: Value,
}

impl SettingChange {
    /// `all` with this change in it.
    fn over(&self, all: &Value) -> Value {
        settings_shown(&all.to_string(), &self.kind, &self.name, &self.value)
    }

    /// `all` with `now` as what this change is part of: a calling setting
    /// (with the rest it's saved with), or a user property.
    fn whole_over(&self, all: &Value, now: &Value) -> Value {
        let mut all = all.clone();
        match Whole::of(&self.kind, &self.name) {
            Some(whole) => whole.put(&mut all, now.clone()),
            None => all["props"][&self.name] = now.clone(),
        }
        all
    }
}

/// Something the service has since a load was asked for.
#[derive(Debug, Clone)]
enum Since {
    /// What a change changed.
    Change(SettingChange),
    /// What the change is part of, whole, as its answer gave it.
    Whole(SettingChange, Value),
}

impl Since {
    /// `all` with this in it.
    fn over(&self, all: &Value) -> Value {
        match self {
            Since::Change(change) => change.over(all),
            Since::Whole(change, now) => change.whole_over(all, now),
        }
    }
}

/// The account's settings as they're shown (settings_json): what the
/// service has, as far as it said, and over it the changes on their way.
/// A load's answer is older than a change saved while it was on its way
/// (it takes up to 20 s), so what was saved since goes over it; a change
/// that isn't saved takes only itself back; and of two changes to one
/// setting the later one shows, whichever is answered first.
///
/// All one account's: a sign-in as another one restarts OST before
/// anything of it loads (account_restart::load_begins, after_sign_in).
#[derive(Debug, Default)]
pub(crate) struct ShownSettings {
    /// As loaded, with what was saved since (null: nothing yet).
    service: Value,
    /// The changes over it, in the order they were made, each with whether
    /// it was saved: those on their way, and the ones made after them.
    changes: Vec<(u64, SettingChange, bool)>,
    /// The loads on their way, the oldest first, each with what the service
    /// has since it was asked for.
    loads: Vec<(u64, Vec<Since>)>,
    /// The last number given to a change or a load.
    begun: u64,
}

impl ShownSettings {
    /// The settings to show ("" until something was loaded or changed).
    pub(crate) fn json(&self) -> String {
        if self.service.is_null() && self.changes.is_empty() {
            return String::new();
        }
        self.changes
            .iter()
            .fold(self.service(), |all, (_, change, _)| change.over(&all))
            .to_string()
    }

    fn service(&self) -> Value {
        if self.service.is_null() {
            json!({ "props": {}, "mt": {} })
        } else {
            self.service.clone()
        }
    }

    /// The service has `new`: also in what a load on its way answers.
    fn has(&mut self, new: Since) {
        self.service = new.over(&self.service());
        for (_, since) in &mut self.loads {
            since.push(new.clone());
        }
    }

    /// The saved changes no earlier one is on its way of: the service's.
    fn settle(&mut self) {
        while let Some((_, _, true)) = self.changes.first() {
            let (_, change, _) = self.changes.remove(0);
            self.has(Since::Change(change));
        }
    }

    /// A change shown, its request on its way (`kind`, `name` and `value`
    /// as [`settings_shown`] takes them): its number.
    pub(crate) fn change(&mut self, kind: &str, name: &str, value: &Value) -> u64 {
        self.begun += 1;
        let change = SettingChange {
            kind: kind.to_string(),
            name: name.to_string(),
            value: value.clone(),
        };
        self.changes.push((self.begun, change, false));
        self.begun
    }

    /// Change `n` was saved. `whole`: the user property or the calling
    /// settings it's part of as the service has them now, when that's known.
    pub(crate) fn saved(&mut self, n: u64, whole: Option<Value>) {
        let Some((_, change, saved)) = self.changes.iter_mut().find(|(m, _, _)| *m == n) else {
            return;
        };
        *saved = true;
        let change = change.clone();
        if let Some(whole) = whole {
            // The changes before it in its line are in `whole` already: over
            // it, two moves in the call group would each move someone again.
            if let Some(part) = Whole::in_line(&change.kind, &change.name) {
                self.changes
                    .retain(|(m, c, _)| *m > n || Whole::in_line(&c.kind, &c.name) != Some(part));
            }
            self.has(Since::Whole(change, whole));
        }
        self.settle();
    }

    /// Change `n` wasn't saved.
    pub(crate) fn failed(&mut self, n: u64) {
        self.changes.retain(|(m, _, _)| *m != n);
        self.settle();
    }

    /// The settings are asked for: this load's number.
    pub(crate) fn load(&mut self) -> u64 {
        self.begun += 1;
        self.loads.push((self.begun, Vec::new()));
        self.begun
    }

    /// Load `n` answered with `settings`. False when it's too late: one
    /// asked for after it has answered.
    pub(crate) fn loaded(&mut self, n: u64, settings: Value) -> bool {
        let Some(at) = self.loads.iter().position(|(m, _)| *m == n) else {
            return false;
        };
        let (_, since) = self.loads.remove(at);
        self.loads.retain(|(m, _)| *m > n);
        self.service = since.iter().fold(settings, |all, new| new.over(&all));
        true
    }

    /// Load `n` was of the delegates only: `delegation` as it answered.
    pub(crate) fn delegates_loaded(&mut self, n: u64, delegation: Value) {
        let Some(at) = self.loads.iter().position(|(m, _)| *m == n) else {
            return;
        };
        let (_, since) = self.loads.remove(at);
        let read = SettingChange {
            kind: "mt".into(),
            name: "delegate".into(),
            value: Value::Null,
        };
        self.has(Since::Whole(read, delegation));
        for new in since {
            self.has(new);
        }
    }

    /// Load `n` failed: the settings stay as they are.
    pub(crate) fn load_failed(&mut self, n: u64) {
        self.loads.retain(|(m, _)| *m != n);
    }
}

/// Your RSVP flags (api::rsvp_settings), each one `overrides` (JSON, for
/// the harness) names replaced: chatNotifications, rsvpDropdowns, v2,
/// v2Declined, v2FollowFallback.
pub(crate) fn rsvp_flags(overrides: &str) -> api::RsvpSettings {
    let mut s = api::rsvp_settings();
    let o: serde_json::Value = serde_json::from_str(overrides).unwrap_or_default();
    for (key, flag) in [
        ("chatNotifications", &mut s.chat_notifications),
        ("rsvpDropdowns", &mut s.rsvp_dropdowns),
        ("v2", &mut s.v2),
        ("v2Declined", &mut s.v2_declined),
        ("v2FollowFallback", &mut s.v2_follow_fallback),
    ] {
        if let Some(b) = o[key].as_bool() {
            *flag = b;
        }
    }
    s
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// Every flag the overrides name is theirs, whatever the account's
    /// configuration says; one that isn't yes or no names nothing.
    #[test]
    fn rsvp_flags_take_the_overrides() {
        let five = |s: api::RsvpSettings| {
            [
                s.chat_notifications,
                s.rsvp_dropdowns,
                s.v2,
                s.v2_declined,
                s.v2_follow_fallback,
            ]
        };
        const KEYS: [&str; 5] = [
            "chatNotifications",
            "rsvpDropdowns",
            "v2",
            "v2Declined",
            "v2FollowFallback",
        ];
        for on in 0..KEYS.len() {
            let mut o = json!({});
            for (i, k) in KEYS.iter().enumerate() {
                o[k] = json!(i == on);
            }
            let mut want = [false; 5];
            want[on] = true;
            assert_eq!(five(rsvp_flags(&o.to_string())), want, "{}", KEYS[on]);
        }
        let own = api::rsvp_settings();
        assert_eq!(rsvp_flags(r#"{"v2": "no", "rsvpDropdowns": 0}"#), own);
        assert_eq!(rsvp_flags("not JSON"), own);
    }

    fn shown(s: &ShownSettings) -> Value {
        serde_json::from_str(&s.json()).unwrap()
    }

    /// The settings asked for before a change answer after it: the change
    /// stays shown, as saved, and the rest is as loaded.
    #[test]
    fn a_late_load_keeps_what_was_saved_since() {
        let mut s = ShownSettings::default();
        assert_eq!(s.json(), "");
        let load = s.load();
        let previews = json!({ "toastSettings": { "ShowPreviewInToasts": "Off" } });
        let n = s.change("prop", "userPersonalSettings", &previews);
        assert_eq!(shown(&s)["props"]["userPersonalSettings"], previews);
        let voicemail = s.change("mt", "voicemail", &json!({ "b": 2 }));
        let away = s.change("mt", "oof", &json!({ "status": "Enabled" }));
        // (Saved beside what another device changed.)
        let whole = json!({
            "toastSettings": { "ShowPreviewInToasts": "Off" },
            "chatSettings": { "mruChatHeaderCallOption": "VIDEO_CALL" },
        });
        s.saved(n, Some(whole.clone()));
        assert_eq!(shown(&s)["props"]["userPersonalSettings"], whole);
        s.saved(voicemail, None);
        let old = json!({ "chatSettings": { "mruChatHeaderCallOption": "VOICE_CALL" } });
        assert!(s.loaded(
            load,
            json!({
                "props": { "userPersonalSettings": old, "messageDensity": "COMFY" },
                "mt": { "vm": { "a": 1 }, "oof": { "status": "Disabled" }, "voice": 5 },
                "loaded": true,
            }),
        ));
        let after = json!({
            "props": { "userPersonalSettings": whole, "messageDensity": "COMFY" },
            "mt": { "vm": { "a": 1, "b": 2 }, "oof": { "status": "Enabled" }, "voice": 5 },
            "loaded": true,
        });
        assert_eq!(shown(&s), after);
        s.saved(away, None);
        assert_eq!(shown(&s), after);
        // The next load was asked for after them: as it says.
        let load = s.load();
        let next = json!({ "props": { "a": "1" }, "mt": {}, "loaded": true });
        assert!(s.loaded(load, next.clone()));
        assert_eq!(shown(&s), next);
    }

    /// What another device changed is as the load says, in every setting
    /// not changed here: beside a change saved while it was on its way, and
    /// inside a setting whose change is still on its way.
    #[test]
    fn a_load_brings_what_another_device_changed() {
        let mut s = ShownSettings::default();
        let settings = |density: &str, call: &str, vm: u32| {
            json!({
                "props": {
                    "messageDensity": density,
                    "callViewMode": "normal",
                    "userPersonalSettings": { "call": call, "sounds": "On" },
                },
                "mt": { "vm": { "a": vm, "b": 1 }, "allowAutoDndSettings": vm == 1 },
                "loaded": true,
            })
        };
        let load = s.load();
        assert!(s.loaded(load, settings("COMFY", "voice", 1)));
        let load = s.load();
        let view = s.change("prop", "callViewMode", &json!("minimized"));
        s.saved(view, Some(json!("minimized")));
        s.change("prop", "userPersonalSettings", &json!({ "sounds": "Off" }));
        s.change("mt", "voicemail", &json!({ "b": 2 }));
        assert!(s.loaded(load, settings("COMPACT", "video", 7)));
        assert_eq!(
            shown(&s),
            json!({
                "props": {
                    "messageDensity": "COMPACT",
                    "callViewMode": "minimized",
                    "userPersonalSettings": { "call": "video", "sounds": "Off" },
                },
                "mt": { "vm": { "a": 7, "b": 2 }, "allowAutoDndSettings": false },
                "loaded": true,
            })
        );
    }

    /// A calling setting saved shows all the service has of it, what another
    /// device changed too (TASK-1383), under a change still on its way.
    #[test]
    fn a_saved_calling_setting_shows_the_whole() {
        let mut s = ShownSettings::default();
        let load = s.load();
        let read = json!({ "a": 1, "b": 1, "c": 1 });
        assert!(s.loaded(
            load,
            json!({ "props": {}, "mt": { "vm": read }, "loaded": true })
        ));
        let first = s.change("mt", "voicemail", &json!({ "a": 2 }));
        let second = s.change("mt", "voicemail", &json!({ "b": 2 }));
        let load = s.load();
        s.saved(first, Some(json!({ "a": 2, "b": 1, "c": 5 })));
        assert_eq!(shown(&s)["mt"]["vm"], json!({ "a": 2, "b": 2, "c": 5 }));
        assert!(s.loaded(
            load,
            json!({ "props": {}, "mt": { "vm": read }, "loaded": true })
        ));
        assert_eq!(shown(&s)["mt"]["vm"], json!({ "a": 2, "b": 2, "c": 5 }));
        s.failed(second);
        assert_eq!(shown(&s)["mt"]["vm"], json!({ "a": 2, "b": 1, "c": 5 }));
        // The booking page only read, not there yet: still not there.
        s.change("mt", "bookings", &json!({ "op": "load" }));
        assert_eq!(shown(&s)["mt"].get("bookings"), None);
    }

    /// Two moves in the call group, saved while another setting's change is
    /// still on its way: each moves someone once, also over a load asked for
    /// before them.
    #[test]
    fn a_saved_move_isnt_made_again() {
        let settings = |targets: Value| {
            let group = json!({ "callGroupDetails": { "targets": targets } });
            json!({ "props": {}, "mt": { "voice": { "callRedirectionSettings": group } }, "loaded": true })
        };
        let whole = |targets| settings(targets)["mt"]["voice"]["callRedirectionSettings"].clone();
        let group = |s: &ShownSettings| {
            shown(s)["mt"]["voice"]["callRedirectionSettings"]["callGroupDetails"]["targets"]
                .clone()
        };
        let mut s = ShownSettings::default();
        let load = s.load();
        assert!(s.loaded(load, settings(json!(["a", "b", "c", "d"]))));
        let other = s.change("prop", "messageDensity", &json!("COMPACT"));
        let mv = |member: &str, to: u32| json!({ "op": "move", "member": member, "to": to });
        let first = s.change("mt", "callGroup", &mv("a", 1));
        let second = s.change("mt", "callGroup", &mv("b", 2));
        let both = json!(["a", "c", "b", "d"]);
        assert_eq!(group(&s), both);
        let load = s.load();
        s.saved(first, Some(whole(json!(["b", "a", "c", "d"]))));
        assert_eq!(group(&s), both, "the first saved");
        s.saved(second, Some(whole(both.clone())));
        assert_eq!(group(&s), both, "both saved");
        s.saved(other, Some(json!("COMPACT")));
        assert_eq!(group(&s), both, "the other one saved too");
        assert!(s.loaded(load, settings(json!(["a", "b", "c", "d"]))));
        assert_eq!(group(&s), both, "the older load");
    }

    /// Delegates are changed one by one: a delegate being added stays shown
    /// when another one's permission is saved first.
    #[test]
    fn a_delegate_being_added_stays_when_another_ones_permission_is_saved() {
        let mut s = ShownSettings::default();
        let mris = |s: &ShownSettings| {
            let all = shown(s)["mt"]["delegation"]["userDelegates"]["delegates"].clone();
            let all = all.as_array().unwrap().iter();
            all.map(|d| d["userMri"].clone()).collect::<Vec<_>>()
        };
        let b = json!({ "userDelegates": { "delegates": [{ "userMri": "8:orgid:b" }] } });
        let load = s.load();
        assert!(s.loaded(
            load,
            json!({ "props": {}, "mt": { "delegation": b }, "loaded": true })
        ));
        let add = s.change(
            "mt",
            "delegate",
            &json!({ "op": "add", "mri": "8:orgid:a" }),
        );
        let action =
            json!({ "op": "action", "mri": "8:orgid:b", "action": "makeCalls", "on": true });
        let action = s.change("mt", "delegate", &action);
        s.saved(action, Some(b));
        assert_eq!(mris(&s), ["8:orgid:b", "8:orgid:a"]);
        s.failed(add);
        assert_eq!(mris(&s), ["8:orgid:b"]);
    }

    /// Manage delegates read again, on their own: what they are now, with a
    /// delegate change saved meanwhile, and the rest as it was.
    #[test]
    fn delegates_read_again_on_their_own() {
        let mut s = ShownSettings::default();
        let load = s.load();
        let gone = json!({ "userDelegates": { "delegates": [{ "userMri": "8:orgid:a" }] } });
        let settings =
            json!({ "props": { "a": "1" }, "mt": { "delegation": gone }, "loaded": true });
        assert!(s.loaded(load, settings));
        let again = s.load();
        let tone = s.change("mt", "delegate", &json!({ "op": "tone", "on": true }));
        s.saved(tone, None);
        s.delegates_loaded(again, json!({ "userDelegates": { "delegates": [] } }));
        assert_eq!(
            shown(&s),
            json!({
                "props": { "a": "1" },
                "mt": { "delegation": { "userDelegates": { "delegates": [] }, "playWarningTone": true } },
                "loaded": true,
            })
        );
        // One asked for before a later whole load is too late.
        let (late, load) = (s.load(), s.load());
        assert!(s.loaded(load, json!({ "props": {}, "mt": {}, "loaded": true })));
        s.delegates_loaded(late, gone);
        assert_eq!(shown(&s)["mt"], json!({}));
    }

    /// A change that isn't saved takes only itself back: not one made after
    /// it, nor the settings loaded meanwhile.
    #[test]
    fn a_failed_change_takes_only_itself_back() {
        let mut s = ShownSettings::default();
        let first = s.change("prop", "messageDensity", &json!("COMPACT"));
        s.failed(first);
        assert_eq!(s.json(), "");
        let load = s.load();
        let first = s.change("prop", "messageDensity", &json!("COMPACT"));
        let away = s.change("mt", "oof", &json!({ "status": "Enabled" }));
        let second = s.change("prop", "callViewMode", &json!("minimized"));
        let settings = json!({
            "props": { "messageDensity": "COMFY" },
            "mt": { "oof": { "status": "Disabled" }, "vm": { "a": 1 } },
            "loaded": true,
        });
        assert!(s.loaded(load, settings));
        s.failed(first);
        let props = json!({ "messageDensity": "COMFY", "callViewMode": "minimized" });
        assert_eq!(shown(&s)["props"], props);
        assert_eq!(shown(&s)["mt"]["oof"]["status"], "Enabled");
        s.saved(second, Some(json!("minimized")));
        s.failed(away);
        let after = json!({
            "props": props,
            "mt": { "oof": { "status": "Disabled" }, "vm": { "a": 1 } },
            "loaded": true,
        });
        assert_eq!(shown(&s), after);
        // (Answered already: nothing more to save or to take back.)
        s.saved(first, Some(json!("COMPACT")));
        s.failed(second);
        assert_eq!(shown(&s), after);
    }

    /// One setting changed twice, the second change answered first: the
    /// second one shows, before and after the first one's answer and over a
    /// load asked for before them.
    #[test]
    fn the_later_of_two_changes_shows_whichever_is_answered_first() {
        let sounds = |v: &str| json!({ "sounds": v });
        for (kind, name, section, key, whole) in [
            (
                "prop",
                "userPersonalSettings",
                "props",
                "userPersonalSettings",
                true,
            ),
            ("mt", "voicemail", "mt", "vm", false),
        ] {
            for first_saved in [true, false] {
                let mut s = ShownSettings::default();
                let load = s.load();
                let first = s.change(kind, name, &sounds("Off"));
                let second = s.change(kind, name, &sounds("Some"));
                s.saved(second, whole.then(|| sounds("Some")));
                assert_eq!(shown(&s)[section][key], sounds("Some"), "{name}");
                if first_saved {
                    s.saved(first, whole.then(|| sounds("Off")));
                } else {
                    s.failed(first);
                }
                assert_eq!(shown(&s)[section][key], sounds("Some"), "{name}");
                let mut old = json!({ "props": {}, "mt": {}, "loaded": true });
                old[section][key] = json!({ "sounds": "On", "other": 1 });
                assert!(s.loaded(load, old));
                assert_eq!(shown(&s)[section][key]["sounds"], "Some", "{name}");
            }
        }
    }

    /// Of two loads the one asked for last shows, whichever answers first;
    /// a failed one leaves the settings as they are.
    #[test]
    fn an_older_load_doesnt_replace_a_newer_one() {
        let settings = |v: &str| json!({ "props": { "a": v }, "mt": {}, "loaded": true });
        let mut s = ShownSettings::default();
        let (old, new) = (s.load(), s.load());
        assert!(s.loaded(new, settings("new")));
        assert!(!s.loaded(old, settings("old")));
        assert_eq!(shown(&s), settings("new"));
        let (first, second, third) = (s.load(), s.load(), s.load());
        assert!(s.loaded(first, settings("first")));
        s.load_failed(second);
        assert_eq!(shown(&s), settings("first"));
        assert!(s.loaded(third, settings("third")));
        assert_eq!(shown(&s), settings("third"));
    }

    /// Manage delegates as a change's answer has it stays over a load asked
    /// for before it, and a change still on its way stays over the answer.
    #[test]
    fn delegates_read_for_a_change_stay_under_the_next_one() {
        let of = |calls: bool, joins: bool| {
            json!({ "userDelegates": { "delegates": [{
                "userMri": "8:orgid:b",
                "allowedActions": { "makeCalls": calls, "joinActiveCalls": joins },
            }] } })
        };
        let click = |action: &str, on: bool| json!({ "op": "action", "mri": "8:orgid:b", "action": action, "on": on });
        let mut s = ShownSettings::default();
        let load = s.load();
        let calls = s.change("mt", "delegate", &click("makeCalls", true));
        let joins = s.change("mt", "delegate", &click("joinActiveCalls", true));
        // (Turned off elsewhere since: the change's own read says so.)
        s.saved(calls, Some(of(true, false)));
        assert_eq!(shown(&s)["mt"]["delegation"], of(true, true));
        s.failed(joins);
        assert_eq!(shown(&s)["mt"]["delegation"], of(true, false));
        assert!(s.loaded(
            load,
            json!({ "props": {}, "mt": { "delegation": of(false, true) }, "loaded": true })
        ));
        assert_eq!(shown(&s)["mt"]["delegation"], of(true, false));
    }

    /// The follow-up booking page, read when its card opens, stays over a
    /// load asked for before it.
    #[test]
    fn the_booking_page_read_meanwhile_stays() {
        let mut s = ShownSettings::default();
        let load = s.load();
        let read = s.change("mt", "bookings", &json!({ "op": "load" }));
        assert_eq!(shown(&s), json!({ "props": {}, "mt": {} }));
        s.saved(read, Some(json!({ "p": 1 })));
        assert_eq!(shown(&s)["mt"], json!({ "bookings": { "p": 1 } }));
        assert!(s.loaded(
            load,
            json!({ "props": {}, "mt": { "x": 1 }, "loaded": true })
        ));
        assert_eq!(shown(&s)["mt"], json!({ "x": 1, "bookings": { "p": 1 } }));
    }

    #[test]
    fn effects_by_setting() {
        assert_eq!(setting_effects("somethingElse"), SettingEffects::default());
        assert!(setting_effects("theme").theme);
        let s = setting_effects("speakerDevice");
        assert!(s.audio_devices && s.unmixed_audio && !s.video_effects);
        let s = setting_effects("spatialAudio");
        assert!(s.audio_devices && s.unmixed_audio);
        let s = setting_effects("micDevice");
        assert!(s.audio_devices && !s.unmixed_audio);
        for n in ["videoBackground", "videoBlur", "greenScreenColor"] {
            assert!(setting_effects(n).video_effects, "{n}");
        }
        assert!(setting_effects("editorAutoCorrect").editor);
        assert!(setting_effects("translationKnown").translation);
        assert!(setting_effects("autoStart").autostart);
        assert!(!setting_effects("autoStartMinimized").autostart);
    }

    #[test]
    fn props_shown_merged_or_replaced() {
        let before = json!({ "props": { "a": { "x": 1, "y": 2 } }, "mt": {} }).to_string();
        let v = settings_shown(&before, "prop", "a", &json!({ "y": 3 }));
        assert_eq!(v["props"]["a"]["x"], json!(1));
        assert_eq!(v["props"]["a"]["y"], json!(3));
        let v = settings_shown(&before, "prop", "b", &json!("on"));
        assert_eq!(v["props"]["b"], json!("on"));
        // Unreadable settings start from empty sections.
        let v = settings_shown("", "prop", "c", &json!(true));
        assert_eq!(v, json!({ "props": { "c": true }, "mt": {} }));
    }

    #[test]
    fn middle_tier_shown() {
        let before =
            json!({ "props": {}, "mt": { "vm": { "a": 1 }, "bookings": { "p": 1 } } }).to_string();
        let v = settings_shown(&before, "mt", "voicemail", &json!({ "b": 2 }));
        assert_eq!(v["mt"]["vm"]["a"], json!(1));
        assert_eq!(v["mt"]["vm"]["b"], json!(2));
        let v = settings_shown(&before, "mt", "bookings", &json!({ "q": 2 }));
        assert_eq!(v["mt"]["bookings"], json!({ "p": 1, "q": 2 }));
        // Loading the booking page changes nothing shown.
        let v = settings_shown(&before, "mt", "bookings", &json!({ "op": "load" }));
        assert_eq!(v["mt"]["bookings"], json!({ "p": 1 }));
        let v = settings_shown(&before, "mt", "attendant", &json!({ "on": true }));
        assert_eq!(v["mt"]["attendant"], json!({ "on": true }));
        let v = settings_shown(&before, "mt", "other", &json!(5));
        assert_eq!(v["mt"]["other"], json!(5));
    }

    /// The calling settings Teams edits as a whole (ringtones, call
    /// forwarding, the call group, delegates) and a personal account's own
    /// settings are shown changed at once, each through its own rule.
    #[test]
    fn calling_and_personal_settings_shown() {
        use teams_cli::api::call_forwarding as cf;
        let rules = json!({"callForwardingSettings": {"isEnabled": false}});
        let before = json!({
            "props": {},
            "mt": {
                "voice": {
                    "ringtoneSettings": {"assignments": {"ringToneAssignments": [
                        {"type": "Regular", "value": "Pluck", "associatedEntityId": ""}]}},
                    "callRedirectionSettings": rules,
                },
                "callingPolicy": {"allowVoicemail": "AlwaysDisabled"},
            },
            "personal": {"me": {"searchableByProfile": false}},
        })
        .to_string();
        let v = settings_shown(
            &before,
            "mt",
            "ringtone",
            &json!({"type": "Delegate", "name": "Chime"}),
        );
        assert_eq!(
            v["mt"]["voice"]["ringtoneSettings"]["assignments"]["ringToneAssignments"],
            json!([
                {"type": "Delegate", "value": "Chime", "associatedEntityId": ""},
                {"type": "Regular", "value": "Pluck", "associatedEntityId": ""},
            ])
        );
        let change = json!({"op": "unansweredDelay", "seconds": 30});
        let v = settings_shown(&before, "mt", "forwarding", &change);
        assert_eq!(
            v["mt"]["voice"]["callRedirectionSettings"],
            cf::unanswered_delay(&rules, 30)
        );
        let add = json!({"op": "add", "member": "8:orgid:a"});
        let v = settings_shown(&before, "mt", "callGroup", &add);
        assert_eq!(
            Some(v["mt"]["voice"]["callRedirectionSettings"].clone()),
            cf::call_group_add(&rules, "8:orgid:a").or(Some(rules.clone()))
        );
        // An unknown call group edit leaves the rules as they were.
        let v = settings_shown(&before, "mt", "callGroup", &json!({"op": "x"}));
        assert_eq!(v["mt"]["voice"]["callRedirectionSettings"], rules);
        let v = settings_shown(
            &before,
            "mt",
            "delegate",
            &json!({"op": "add", "mri": "8:orgid:d"}),
        );
        assert_eq!(
            v["mt"]["delegation"]["userDelegates"]["delegates"][0]["userMri"],
            "8:orgid:d"
        );
        let v = settings_shown(&before, "personal", "nameSearchable", &json!({"on": true}));
        assert_eq!(v["personal"]["me"]["searchableByProfile"], true);
    }
}
