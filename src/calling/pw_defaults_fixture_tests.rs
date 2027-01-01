// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! PipeWire's default audio devices against a real PipeWire server: the
//! device fixtures' (tools/coverage/fixtures.sh) speakers and microphone,
//! the speaker and the microphone WirePlumber's defaults. Ignored unless
//! built for the Coverage workflow (`--cfg ost_coverage`), which starts the
//! fixtures first; elsewhere, start them and run with `--include-ignored`.

use super::*;

fn fixtures() {
    std::env::var("OST_FIXTURE_SPEAKER_NODE")
        .expect("OST_FIXTURE_SPEAKER_NODE (start tools/coverage/fixtures.sh first)");
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn the_defaults_are_named_as_the_device_list_names_them() {
    fixtures();
    let want = (
        Some("OST fixture microphone".to_string()),
        Some("OST fixture speaker".to_string()),
    );
    assert_eq!(default_endpoints(), want);
    // cpal's own defaults are placeholders there: calls are told PipeWire's.
    assert_eq!(super::super::audio::default_devices(), want);
    // The settings' list says the same, and has the defaults among its
    // devices; a microphone goes by its node's name, which is unique.
    let listed = super::super::audio::query_device_picture().expect("PipeWire answers");
    assert_eq!((listed.default_input, listed.default_output), want);
    assert!(
        listed.inputs.contains(&(
            "ost-fixture-mic".to_string(),
            "OST fixture microphone".to_string()
        )),
        "{:?}",
        listed.inputs
    );
    for speaker in ["OST fixture speaker", "OST fixture ringer"] {
        assert!(
            listed.outputs.iter().any(|o| o == speaker),
            "{speaker} isn't in {:?}",
            listed.outputs
        );
    }
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn endpoints_of_no_card_make_no_device_group() {
    fixtures();
    // The fixtures' speakers and microphone are PipeWire's own nodes, on no
    // sound card: the query has them, the defaults by their nodes' names,
    // and ends, answered.
    let answer = query_graph();
    let GraphAnswer::Whole(graph) = answer else {
        panic!("PipeWire didn't answer everything: {answer:?}");
    };
    assert_eq!(graph.default_source.as_deref(), Some("ost-fixture-mic"));
    assert_eq!(graph.default_sink.as_deref(), Some("ost-fixture-speaker"));
    for (name, class) in [
        ("ost-fixture-mic", "Audio/Source"),
        ("ost-fixture-speaker", "Audio/Sink"),
        ("ost-fixture-ringer", "Audio/Sink"),
    ] {
        let node = graph.nodes.iter().find(|n| n.name == name);
        let node = node.unwrap_or_else(|| panic!("{name} isn't in {:?}", graph.nodes));
        assert_eq!((node.class.as_str(), node.device.as_str()), (class, ""));
    }
    assert!(graph.cards.is_empty(), "{:?}", graph.cards);
    // So Teams' device menu has no card of them to offer.
    let listed = super::super::audio::query_device_picture().expect("PipeWire answers");
    assert_eq!(listed.groups, Vec::new());
}
