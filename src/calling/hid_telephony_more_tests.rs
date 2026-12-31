// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More tests of the headset logic that runs without a device: report
//! descriptors Teams' test rig doesn't use, the Flash and absolute mute
//! buttons, ASP edge cases and the service's state before it starts.

use super::*;

/// A descriptor without report ids: a signed relative mute (2 bits), the
/// LED page's Off-Hook..Mute+1 as a usage range inside Push/Pop, a long
/// item, the hook switch named by a four-byte (page:usage) usage, a
/// constant pad bit, two Flash bits sharing one usage, and a truncated
/// item at the end.
const PLAIN: &[u8] = &[
    0x05, 0x0B, // Usage Page (Telephony)
    0x15, 0xFF, // Logical Minimum (-1)
    0x25, 0x01, // Logical Maximum (1)
    0x75, 0x02, // Report Size (2)
    0x95, 0x01, // Report Count (1)
    0x09, 0x2F, // Usage (Phone Mute)
    0x81, 0x06, // Input (Data, Var, Rel)
    0xA4, // Push
    0x05, 0x08, // Usage Page (LEDs)
    0x15, 0x00, // Logical Minimum (0)
    0x75, 0x01, // Report Size (1)
    0x95, 0x03, // Report Count (3)
    0x19, 0x17, // Usage Minimum (Off-Hook)
    0x29, 0x19, // Usage Maximum (0x19)
    0x91, 0x02, // Output (Data, Var, Abs)
    0xB4, // Pop
    0xFE, 0x02, 0x00, 0xAA, 0xBB, // a long item
    0x0B, 0x20, 0x00, 0x0B, 0x00, // Usage (Telephony: Hook Switch), 4 bytes
    0x75, 0x01, // Report Size (1)
    0x95, 0x01, // Report Count (1)
    0x15, 0x00, // Logical Minimum (0)
    0x81, 0x02, // Input (Data, Var, Abs)
    0x81, 0x01, // Input (Const): one pad bit
    0x95, 0x02, // Report Count (2)
    0x09, 0x21, // Usage (Flash)
    0x81, 0x02, // Input (Data, Var, Abs)
    0x26, 0xFF, // Logical Maximum, cut short
];

#[test]
fn descriptors_without_ids_ranges_and_long_items_parse() {
    let d = Descriptor::parse(PLAIN);
    assert!(!d.uses_ids);
    assert!(d.is_telephony());
    assert!(!d.has_asp());
    assert_eq!(d.fields.len(), 7);

    let mute = d.field(Kind::Input, PAGE_TELEPHONY, PHONE_MUTE).unwrap();
    assert_eq!(
        (mute.bit, mute.size, mute.relative, mute.logical_min),
        (0, 2, true, -1)
    );
    // The usage range gives each LED its own bit, on the pushed page.
    for (n, usage) in [LED_OFF_HOOK, LED_RING, 0x19].into_iter().enumerate() {
        let led = d.field(Kind::Output, PAGE_LEDS, usage).unwrap();
        assert_eq!((led.bit, led.size), (n as u32, 1), "LED {usage:#x}");
    }
    // Pop restored the Telephony page; the four-byte usage names its own.
    let hook = d.field(Kind::Input, PAGE_TELEPHONY, HOOK_SWITCH).unwrap();
    assert_eq!((hook.bit, hook.relative, hook.logical_min), (2, false, 0));
    // The constant bit only moves the offset; both Flash bits take the
    // one usage given.
    let flashes: Vec<u32> = d
        .fields
        .iter()
        .filter(|f| f.usage == FLASH)
        .map(|f| f.bit)
        .collect();
    assert_eq!(flashes, vec![4, 5]);
    assert_eq!(d.report_len(Kind::Input, 0), 1);
    assert_eq!(d.report_len(Kind::Output, 0), 1);
    assert_eq!(d.report_len(Kind::Feature, 0), 0);
    assert_eq!(d.field(Kind::Feature, PAGE_TEAMS, ASP_FEATURE), None);
}

#[test]
fn reports_without_ids_decode_signed_relative_values() {
    let d = Descriptor::parse(PLAIN);
    let mut last = HashMap::new();
    // Mute's two bits read 0b11: -1 with a negative logical minimum. The
    // hook switch's first report (0) only sets its baseline.
    let e = decode_input(&d, &[0b0000_0011], &mut last);
    assert_eq!(
        e,
        vec![Element {
            page: PAGE_TELEPHONY,
            usage: PHONE_MUTE,
            value: -1,
            relative: true,
        }]
    );
    assert_eq!(last.get(&(PAGE_TELEPHONY, HOOK_SWITCH)), Some(&0));
    // Off hook; the relative mute back at 0 reports nothing.
    let e = decode_input(&d, &[0b0000_0100], &mut last);
    assert_eq!(
        e,
        vec![Element {
            page: PAGE_TELEPHONY,
            usage: HOOK_SWITCH,
            value: 1,
            relative: false,
        }]
    );
    // The same report again: nothing changed.
    assert!(decode_input(&d, &[0b0000_0100], &mut last).is_empty());
    // A short report reads missing bits as 0: on hook.
    let e = decode_input(&d, &[], &mut last);
    assert_eq!(e.len(), 1);
    assert_eq!((e[0].usage, e[0].value), (HOOK_SWITCH, 0));
}

#[test]
fn a_first_report_with_something_pressed_counts() {
    let d = Descriptor::parse(PLAIN);
    let mut last = HashMap::new();
    // Both Flash bits share one usage: the second, equal, adds nothing.
    let e = decode_input(&d, &[0b0011_0100], &mut last);
    let got: Vec<(u16, i32)> = e.iter().map(|e| (e.usage, e.value)).collect();
    assert_eq!(got, vec![(HOOK_SWITCH, 1), (FLASH, 1)]);
}

#[test]
fn numbered_reports_need_their_id() {
    let d = Descriptor::parse(super::tests::HEADSET);
    let mut last = HashMap::new();
    assert!(decode_input(&d, &[], &mut last).is_empty());
    // Another report id than the buttons': nothing of theirs.
    assert!(decode_input(&d, &[7, 0xFF], &mut last).is_empty());
    assert!(last.is_empty());
}

#[test]
fn leds_encode_without_ids_and_skip_unknown_ones() {
    let d = Descriptor::parse(PLAIN);
    let mut cur = HashMap::new();
    cur.insert(LED_OFF_HOOK, true);
    cur.insert(LED_RING, true);
    // Ring off now, Off-Hook kept from before, bit 2 never set.
    assert_eq!(
        encode_leds(&d, &[(LED_RING, false)], &cur),
        vec![vec![0b001]]
    );
    assert_eq!(
        encode_leds(&d, &[(LED_RING, true), (0x19, true)], &HashMap::new()),
        vec![vec![0b110]]
    );
    // The device has no Hold LED: no report at all.
    assert!(encode_leds(&d, &[(LED_HOLD, true)], &cur).is_empty());
}

#[test]
fn bits_outside_the_report_are_left_alone() {
    let data = [0b1010_0000u8];
    assert_eq!(get_bits(&data, 5, 3), 0b101);
    assert_eq!(get_bits(&data, 6, 4), 0b10);
    assert_eq!(get_bits(&data, 9, 4), 0);
    let mut data = [0xFFu8, 0x00];
    set_bits(&mut data, 4, 8, 0x0F);
    assert_eq!(data, [0xFF, 0x00]);
    set_bits(&mut data, 14, 4, 0b11);
    assert_eq!(data, [0xFF, 0b1100_0000]);
}

#[test]
fn asp_events_and_odd_messages() {
    let events: Vec<AspEvent> = (0..=9).map(AspEvent::from_u8).collect();
    assert_eq!(events[1], AspEvent::MissedCall);
    assert_eq!(events[2], AspEvent::Meeting);
    assert_eq!(events[4], AspEvent::Voicemail);
    assert_eq!(events[8], AspEvent::Dialer);
    for n in [0, 3, 5, 6, 7, 9] {
        assert_eq!(events[n], AspEvent::None, "{n}");
    }
    assert_eq!(AspEvent::from_u8(255), AspEvent::None);

    // Too short for a header, or a payload longer than what was read.
    assert_eq!(AspMessage::parse(&[ASP_REPORT_ID, 0x10, 0]), None);
    assert_eq!(AspMessage::parse(&[ASP_REPORT_ID, 0x10, 0, 3, 1, 2]), None);
    // Metadata flagged but not there: none.
    let m = AspMessage::parse(&[ASP_REPORT_ID, 0x31, 0, 1, 8]).unwrap();
    assert_eq!(
        m,
        AspMessage {
            id: msg::EVENT,
            payload: vec![8],
            metadata: None,
        }
    );
    // Metadata longer than the report: empty.
    let m = AspMessage::parse(&[ASP_REPORT_ID, 0x41, 0, 0, 0, 9, 1]).unwrap();
    assert_eq!((m.id, m.metadata), (msg::CONTEXT, Some(vec![])));
    // A feature report read back has zero padding after the message.
    let mut padded = AspMessage::new(msg::FEATURE, vec![1, 2]).serialize();
    padded.resize(63, 0);
    assert_eq!(
        AspMessage::parse(&padded).unwrap(),
        AspMessage::new(msg::FEATURE, vec![1, 2])
    );
    // Long payloads carry a two-byte length.
    let long = AspMessage::new(msg::LOCALE, vec![7; 300]).serialize();
    assert_eq!(&long[..4], &[ASP_REPORT_ID, 0x20, 1, 44]);
    assert_eq!(long.len(), 304);
}

#[test]
fn ucq_strings_name_the_device_kind() {
    let ucq = |ones: &[usize]| {
        let mut s = b"UCQ00000000000000000".to_vec();
        for &i in ones {
            s[i] = b'1';
        }
        String::from_utf8(s).unwrap()
    };
    assert_eq!(ucq_kind(&ucq(&[4, 11])), "wireless speakerphone");
    assert_eq!(ucq_kind(&ucq(&[4])), "speakerphone");
    assert_eq!(ucq_kind(&ucq(&[11, 6])), "wireless");
    assert_eq!(ucq_kind(&ucq(&[6, 5])), "headset");
    assert_eq!(ucq_kind(&ucq(&[5])), "handset");
    assert_eq!(ucq_kind(&ucq(&[])), "other");
    assert_eq!(ucq_kind("UCQ"), "other");
    // Every hook vendor gets hook protection; HP's Slice by product.
    for v in HOOK_VENDORS {
        assert_eq!(driver_for(v, 1, None), Driver::HookProtect, "{v}");
    }
    assert_eq!(driver_for(1008, 3430, None), Driver::HookProtect);
    assert_eq!(driver_for(1008, 3431, None), Driver::MuteOnly);
    assert_eq!(driver_for(0x291A, 0x3523, None), Driver::Unsupported);
}

fn el(page: u16, usage: u16, value: i32, relative: bool) -> Element {
    Element {
        page,
        usage,
        value,
        relative,
    }
}

#[test]
fn flash_answers_a_ringing_call_and_holds_one_in_progress() {
    let now = Instant::now();
    let mut b = Buttons::new(Driver::HookProtect);
    let flash = el(PAGE_TELEPHONY, FLASH, 1, true);
    let ringing = AppState {
        hooked: true,
        ringing: true,
        ..AppState::default()
    };
    assert_eq!(b.on_input(flash, &ringing, now).0, vec![Action::Answer]);
    let in_call = AppState::default();
    assert_eq!(b.on_input(flash, &in_call, now).0, vec![Action::ToggleHold]);
    // No call: nothing, but the hook is protected, so an on-hook report
    // right after (a call that just came up) is ignored.
    let idle = AppState {
        hooked: true,
        ..AppState::default()
    };
    let mut b = Buttons::new(Driver::HookProtect);
    assert!(b.on_input(flash, &idle, now).0.is_empty());
    let hook_down = el(PAGE_TELEPHONY, HOOK_SWITCH, 0, false);
    assert!(
        b.on_input(hook_down, &in_call, now + Duration::from_millis(1000))
            .0
            .is_empty()
    );
    assert_eq!(
        b.on_input(hook_down, &in_call, now + HOOK_PROTECT).0,
        vec![Action::HangUp]
    );
    // A relative Flash released: nothing.
    assert!(
        b.on_input(el(PAGE_TELEPHONY, FLASH, 0, true), &ringing, now)
            .0
            .is_empty()
    );
    // The mute-only driver ignores Flash and Reject.
    let mut m = Buttons::new(Driver::MuteOnly);
    assert!(m.on_input(flash, &ringing, now).0.is_empty());
    assert!(
        m.on_input(el(PAGE_BUTTON, BUTTON_REJECT, 1, false), &ringing, now)
            .0
            .is_empty()
    );
}

#[test]
fn absolute_mute_sets_the_state_it_reports() {
    let now = Instant::now();
    let mut b = Buttons::new(Driver::HookProtect);
    let in_call = AppState::default();
    let muted = AppState {
        muted: true,
        ..AppState::default()
    };
    let on = el(PAGE_TELEPHONY, PHONE_MUTE, 1, false);
    let off = el(PAGE_TELEPHONY, PHONE_MUTE, 0, false);
    // An absolute switch sets the mute (no LED first, unlike a toggle).
    assert_eq!(
        b.on_input(on, &in_call, now),
        (vec![Action::SetMuted(true)], vec![])
    );
    assert_eq!(
        b.on_input(off, &muted, now),
        (vec![Action::SetMuted(false)], vec![])
    );
    // A mute is told also when the call is muted already: its mic may be
    // about to open by itself (TASK-1258).
    assert_eq!(
        b.on_input(on, &muted, now),
        (vec![Action::SetMuted(true)], vec![])
    );
    // Unmuted already: nothing.
    assert_eq!(b.on_input(off, &in_call, now), (vec![], vec![]));
    // A toggle's release: nothing.
    let release = el(PAGE_TELEPHONY, PHONE_MUTE, 0, true);
    assert_eq!(b.on_input(release, &in_call, now), (vec![], vec![]));
    // A toggle unmutes a muted call and turns the LED off first.
    let toggle = el(PAGE_TELEPHONY, PHONE_MUTE, 1, true);
    assert_eq!(
        b.on_input(toggle, &muted, now),
        (vec![Action::SetMuted(false)], vec![(LED_MUTE, false)])
    );
    // Other pages and usages do nothing.
    assert_eq!(
        b.on_input(el(PAGE_TEAMS, TEAMS_BUTTON, 1, false), &in_call, now),
        (vec![], vec![])
    );
}

#[test]
fn reject_only_counts_while_ringing_and_unprotected() {
    let now = Instant::now();
    let mut b = Buttons::new(Driver::HookProtect);
    let reject = el(PAGE_BUTTON, BUTTON_REJECT, 1, false);
    let ringing = AppState {
        hooked: true,
        ringing: true,
        ..AppState::default()
    };
    b.hook_protect(now);
    assert!(b.on_input(reject, &ringing, now).0.is_empty());
    let later = now + HOOK_PROTECT + Duration::from_millis(1);
    assert!(b.on_input(reject, &AppState::default(), later).0.is_empty());
    assert!(
        b.on_input(el(PAGE_BUTTON, BUTTON_REJECT, 0, false), &ringing, later)
            .0
            .is_empty()
    );
    assert_eq!(b.on_input(reject, &ringing, later).0, vec![Action::Reject]);
}

#[test]
fn hold_and_prejoin_mute_leds() {
    let now = Instant::now();
    let mut b = Buttons::new(Driver::HookProtect);
    let held = AppState {
        held: true,
        ..AppState::default()
    };
    let ch = b.leds_for(&held, now);
    assert!(ch.contains(&(LED_HOLD, true)) && ch.contains(&(LED_OFF_HOOK, true)));
    // Going off hook protects the hook switch from the device's answer.
    assert!(
        b.on_input(
            el(PAGE_TELEPHONY, HOOK_SWITCH, 0, false),
            &held,
            now + Duration::from_millis(10)
        )
        .0
        .is_empty()
    );
    for (u, v) in ch {
        b.leds.insert(u, v);
    }
    // Nothing changed: nothing to send.
    assert!(b.leds_for(&held, now).is_empty());
    // The pre-join screen with its mic off lights Mute with no call.
    let prejoin = AppState {
        hooked: true,
        in_prejoin: true,
        prejoin_muted: true,
        held: true,
        ..AppState::default()
    };
    let ch = b.leds_for(&prejoin, now);
    assert!(ch.contains(&(LED_MUTE, true)));
    assert!(ch.contains(&(LED_OFF_HOOK, false)));
    // Hold only shows in a call.
    assert!(ch.contains(&(LED_HOLD, false)));
}

#[test]
fn the_service_before_it_starts() {
    // Nothing is running in the tests: commands go nowhere, and the status
    // is the default one with "Sync device buttons" on.
    set_app_state(AppState::default());
    take_control();
    push_notification(AspEvent::MissedCall);
    let s = status();
    assert!(s.sync_enabled && !s.has_control && !s.asp);
    assert_eq!(s.device, None);
    set_status(|s| s.asp = true);
    assert!(!status().asp);
}
