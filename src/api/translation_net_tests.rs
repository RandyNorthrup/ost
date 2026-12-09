// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More of the translation rule: the tuner's edge cases and each script's
//! shortest trusted text.

use super::*;
use serde_json::json;

fn tuner(min_confidence: i64) -> serde_json::Value {
    json!({"settingsData": [{"detector": "Bling", "minConfidence": min_confidence,
        "minCharMap": {"latin": 30, "arabic": 15, "han": 12, "others": 20},
        "minCharMapOverrides": {"ru": 35}}]})
}

#[test]
fn mode_names_are_teams() {
    for m in [Mode::Suggest, Mode::Always, Mode::Never] {
        assert_eq!(Mode::parse(m.name()), m);
    }
    assert_eq!(Mode::Suggest.name(), "SUGGEST_TRANSLATION");
    assert_eq!(Mode::default(), Mode::Suggest);
}

#[test]
fn the_tuner_decides_how_much_text_is_trusted() {
    let t = tuner(70);
    let high = |stamp: &str| source_language(stamp, "en", &t).unwrap().high;
    // Arabic needs 15, Chinese 12, Russian its own 35, an unlisted
    // script the "others" 20.
    assert!(high("languages=ar:100;length:15;&detector=Bling"));
    assert!(!high("languages=ar:100;length:14;&detector=Bling"));
    assert!(high("languages=zh-chs:100;length:12;&detector=Bling"));
    assert!(!high("languages=ru:100;length:34;&detector=Bling"));
    assert!(high("languages=ru:100;length:35;&detector=Bling"));
    assert!(!high("languages=xx:100;length:19;&detector=Bling"));
    assert!(high("languages=xx:100;length:20;&detector=Bling"));
    // The length as its own parameter.
    assert!(high("languages=de:100;&length=40&detector=Bling"));
    assert!(!high("languages=de:100;&length=4&detector=Bling"));
    // Without a script map entry for the language and no "others": 5.
    let bare = json!({"settingsData": [{"detector": "Bling", "minConfidence": 50}]});
    assert!(
        source_language("languages=de:100;length:5;&detector=Bling", "en", &bare)
            .unwrap()
            .high
    );
    assert!(
        !source_language("languages=de:100;length:4;&detector=Bling", "en", &bare)
            .unwrap()
            .high
    );
}

#[test]
fn without_a_usable_tuner_or_target_nothing_is_trusted() {
    let stamp = "languages=de:100;length:80;&detector=Bling";
    // A zero confidence is no setting.
    assert!(!source_language(stamp, "en", &tuner(0)).unwrap().high);
    // No settings at all.
    assert!(!source_language(stamp, "en", &json!({})).unwrap().high);
    // No language of yours to compare with.
    assert_eq!(
        source_language(stamp, "", &tuner(70)),
        Some(Source {
            code: "de".into(),
            high: false
        })
    );
    // A score with no number counts as 0.
    let s = source_language("languages=de;length:80;&detector=Bling", "en", &tuner(70)).unwrap();
    assert_eq!(s.code, "de");
    assert!(s.high);
    assert!(!auto_translate(&default_settings("en"), None));
    assert!(!suggest(&default_settings("en"), None, true));
}
