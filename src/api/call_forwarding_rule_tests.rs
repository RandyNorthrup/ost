// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' forwarding rules (settings-app module 30072) for the cases the
//! captures don't cover: delegates, call groups, defaults and delays.

use super::*;

fn fwd(on: bool, kind: &str, target_type: &str) -> Value {
    json!({ "callForwardingSettings": { "isEnabled": on, "forwardingType": kind, "targetType": target_type, "target": null, "delaySeconds": 0 } })
}

#[test]
fn without_a_choice_unanswered_calls_keep_what_they_did() {
    // On by default: voicemail.
    let o = unanswered(&json!({}), None, true, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "Voicemail");
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], true);
    // Off: nothing.
    let off = json!({ "unansweredCallSettings": { "isEnabled": false, "delaySeconds": 0 } });
    let o = unanswered(&off, Some(""), true, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "DoNothing");
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], false);
    // A zero delay becomes Teams' 20 seconds.
    assert_eq!(o["unansweredCallSettings"]["delaySeconds"], 20);
    // A number without a target: nothing.
    let o = unanswered(&json!({}), Some("SingleTarget"), true, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "DoNothing");
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], false);
}

#[test]
fn delegates_get_calls_safely() {
    let o = unanswered(&json!({}), Some("MyDelegates"), true, None);
    assert_eq!(o["unansweredCallSettings"]["safeForward"], true);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "MyDelegates");

    // Already ringing delegates: unanswered calls can't go to them too.
    let ringing = fwd(true, "Simultaneous", "MyDelegates");
    let o = unanswered(&ringing, Some("MyDelegates"), true, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "Voicemail");
    assert_eq!(o["unansweredCallSettings"]["safeForward"], true);
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], true);
    let o = unanswered(&ringing, Some("MyDelegates"), false, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "DoNothing");
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], false);
    assert_eq!(o["unansweredCallSettings"]["safeForward"], false);
    // Anything else unanswered is forwarded safely.
    let o = unanswered(&ringing, Some("Voicemail"), true, None);
    assert_eq!(o["unansweredCallSettings"]["safeForward"], true);
    let o = unanswered(&ringing, Some("DoNothing"), true, None);
    assert_eq!(o["unansweredCallSettings"]["safeForward"], false);
}

#[test]
fn a_ringing_call_group_doesnt_also_get_unanswered_calls() {
    let group = fwd(true, "Simultaneous", "Group");
    let o = unanswered(&group, Some("Group"), true, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "Voicemail");
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], true);
    let o = unanswered(&group, Some("Group"), false, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "DoNothing");
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], false);
    // Forwarded in order (not simultaneously): the group may take them.
    let o = unanswered(&fwd(true, "Sequential", "Group"), Some("Group"), true, None);
    assert_eq!(o["unansweredCallSettings"]["targetType"], "Group");
}

#[test]
fn forwarding_everything_turns_unanswered_off() {
    let o = unanswered(
        &fwd(true, "Immediate", "Voicemail"),
        Some("Voicemail"),
        true,
        None,
    );
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], false);
    // Unless it forwards to delegates.
    let o = unanswered(
        &fwd(true, "Immediate", "MyDelegates"),
        Some("Voicemail"),
        true,
        None,
    );
    assert_eq!(o["unansweredCallSettings"]["isEnabled"], true);

    // Forward all to the call group: no single target is kept.
    let o = forward_all(&json!({}), "Group", true, Some("8:orgid:x"));
    assert_eq!(o["callForwardingSettings"]["target"], Value::Null);
    assert_eq!(o["callForwardingSettings"]["targetType"], "Group");
    assert_eq!(o["favoriteTargets"]["targets"], json!(["8:orgid:x"]));
    // To a number without one: voicemail.
    let o = forward_all(&json!({}), "SingleTarget", true, None);
    assert_eq!(o["callForwardingSettings"]["targetType"], "Voicemail");
    let o = forward_all(&json!({}), "SingleTarget", true, Some("4:+1"));
    assert_eq!(o["callForwardingSettings"]["target"], "4:+1");

    // Turning it off rings nobody else.
    let off = forward_all_off(&o, true);
    assert_eq!(off["callForwardingSettings"]["isEnabled"], false);
    assert_eq!(off["callForwardingSettings"]["targetType"], "DoNothing");
    assert_eq!(
        off["callForwardingSettings"]["forwardingType"],
        "Simultaneous"
    );
}

#[test]
fn also_ringing_defaults_and_groups() {
    let o = also_ring(&json!({}), None, true, None);
    assert_eq!(o["callForwardingSettings"]["targetType"], "DoNothing");
    assert_eq!(o["callForwardingSettings"]["isEnabled"], false);
    let o = also_ring(&json!({}), Some("Group"), true, Some("8:orgid:g"));
    assert_eq!(o["callForwardingSettings"]["isEnabled"], true);
    assert_eq!(o["callForwardingSettings"]["target"], Value::Null);
}

#[test]
fn delays_stay_under_the_unanswered_delay() {
    // An unanswered delay Teams doesn't list: the shortest also-ring delay.
    let o = unanswered_delay(&also_ring_delay(&json!({}), 30), 25);
    assert_eq!(o["callForwardingSettings"]["delaySeconds"], 0);
    // No unanswered delay: nothing to stay under.
    let o = unanswered_delay(&also_ring_delay(&json!({}), 30), 0);
    assert_eq!(o["callForwardingSettings"]["delaySeconds"], 30);
    // Already under it.
    let o = unanswered_delay(&also_ring_delay(&json!({}), 10), 20);
    assert_eq!(o["callForwardingSettings"]["delaySeconds"], 10);
}

#[test]
fn odd_settings_are_normalized() {
    let o = normalized(&json!("not settings"));
    for k in [
        "callForwardingSettings",
        "unansweredCallSettings",
        "callGroupDetails",
        "favoriteTargets",
    ] {
        assert!(o[k].is_object(), "{k}");
    }
    // Favourites that aren't a list start over.
    let o = also_ring(
        &json!({ "favoriteTargets": { "targets": "x" } }),
        Some("SingleTarget"),
        true,
        Some("4:9"),
    );
    assert_eq!(o["favoriteTargets"]["targets"], json!(["4:9"]));
    // A favourite already there isn't added twice.
    let again = also_ring(&o, Some("SingleTarget"), true, Some("4:9"));
    assert_eq!(again["favoriteTargets"]["targets"], json!(["4:9"]));
    // The call group is full at 25.
    let mut g = json!({});
    for i in 0..CALL_GROUP_MAX_MEMBERS {
        g = call_group_add(&g, &format!("m{i}")).unwrap();
    }
    assert!(call_group_add(&g, "one more").is_none());
    // Moving someone who isn't there changes nothing; past the end is last.
    let moved = call_group_move(&g, "nobody", 0);
    assert_eq!(
        moved["callGroupDetails"]["targets"],
        g["callGroupDetails"]["targets"]
    );
    let moved = call_group_move(&g, "m0", 99);
    assert_eq!(moved["callGroupDetails"]["targets"][24], "m0");
}
