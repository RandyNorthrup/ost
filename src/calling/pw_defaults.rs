// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The system's default audio endpoints from PipeWire's "default" metadata
//! (`default.audio.source` / `default.audio.sink`), by their descriptions:
//! the names cpal's PipeWire host lists, so the in-call device picker can
//! show which device is in use when none was chosen (Teams marks the
//! system default).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use pipewire as pw;
use pw::metadata::Metadata;
use pw::types::ObjectType;

/// (microphone, speaker) descriptions, or `None` where PipeWire has no
/// default (or isn't running).
pub fn default_endpoints() -> (Option<String>, Option<String>) {
    query().unwrap_or((None, None))
}

/// How long a query of PipeWire's graph may take; a stuck or dying
/// daemon gives up then, as if PipeWire weren't running.
pub(crate) const QUERY_LIMIT: Duration = Duration::from_secs(3);

/// Run `mainloop` until a callback quits it, at most `limit`, or until
/// the core reports an error (the daemon went away, or refused us).
/// Whether it ended by a callback's quit: `false` means the answer is
/// incomplete.
pub(crate) fn run_bounded(
    mainloop: &pw::main_loop::MainLoopRc,
    core: &pw::core::CoreRc,
    limit: Duration,
) -> bool {
    let ok = Rc::new(Cell::new(true));
    let _errors = core
        .add_listener_local()
        .error({
            let (mainloop, ok) = (mainloop.clone(), ok.clone());
            move |id, _seq, res, message| {
                if id == pw::core::PW_ID_CORE {
                    tracing::debug!(res, msg = message, "PipeWire query failed");
                    ok.set(false);
                    mainloop.quit();
                }
            }
        })
        .register();
    let timer = mainloop.loop_().add_timer({
        let (mainloop, ok) = (mainloop.clone(), ok.clone());
        move |_| {
            tracing::debug!("PipeWire query timed out");
            ok.set(false);
            mainloop.quit();
        }
    });
    if timer.update_timer(Some(limit), None).into_result().is_err() {
        // Without its timer the loop could wait forever: don't run it.
        return false;
    }
    mainloop.run();
    ok.get()
}

fn query() -> Option<(Option<String>, Option<String>)> {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).ok()?;
    let context = pw::context::ContextRc::new(&mainloop, None).ok()?;
    let core = context.connect_rc(None).ok()?;
    let registry = core.get_registry_rc().ok()?;

    // node.name -> node.description for sinks and sources.
    let names: Rc<RefCell<HashMap<String, String>>> = Rc::default();
    // The default sink's and source's node.name.
    let defaults: Rc<RefCell<(Option<String>, Option<String>)>> = Rc::default();
    // Bound metadata and its listener stay alive until the loop ends.
    let keep: Rc<RefCell<Vec<(Metadata, pw::metadata::MetadataListener)>>> = Rc::default();
    let pending: Rc<RefCell<Vec<pw::spa::utils::result::AsyncSeq>>> = Rc::default();
    pending.borrow_mut().push(core.sync(0).ok()?);

    let _core_listener = core
        .add_listener_local()
        .done({
            let pending = pending.clone();
            let mainloop = mainloop.clone();
            move |id, seq| {
                if id != pw::core::PW_ID_CORE {
                    return;
                }
                let mut p = pending.borrow_mut();
                if let Some(i) = p.iter().position(|s| *s == seq) {
                    p.remove(i);
                }
                if p.is_empty() {
                    mainloop.quit();
                }
            }
        })
        .register();

    let _registry_listener = registry
        .add_listener_local()
        .global({
            let names = names.clone();
            let defaults = defaults.clone();
            let keep = keep.clone();
            let pending = pending.clone();
            let registry = registry.clone();
            let core = core.clone();
            move |global| {
                let Some(props) = global.props else { return };
                match global.type_ {
                    ObjectType::Node => {
                        let class = props.get(*pw::keys::MEDIA_CLASS).unwrap_or_default();
                        if (class == "Audio/Sink" || class == "Audio/Source")
                            && let (Some(name), Some(desc)) = (
                                props.get(*pw::keys::NODE_NAME),
                                props.get(*pw::keys::NODE_DESCRIPTION),
                            )
                        {
                            names
                                .borrow_mut()
                                .insert(name.to_string(), desc.to_string());
                        }
                    }
                    ObjectType::Metadata => {
                        if props.get("metadata.name") != Some("default") {
                            return;
                        }
                        let Ok(metadata) = registry.bind::<Metadata, _>(global) else {
                            return;
                        };
                        let defaults = defaults.clone();
                        let listener = metadata
                            .add_listener_local()
                            .property(move |_subject, key, _type, value| {
                                let slot = match key {
                                    Some("default.audio.source") => 0,
                                    Some("default.audio.sink") => 1,
                                    _ => return 0,
                                };
                                let name = value.and_then(node_name_of);
                                let mut d = defaults.borrow_mut();
                                if slot == 0 {
                                    d.0 = name
                                } else {
                                    d.1 = name
                                }
                                0
                            })
                            .register();
                        keep.borrow_mut().push((metadata, listener));
                        // Another round trip delivers the metadata's properties.
                        if let Ok(seq) = core.sync(0) {
                            pending.borrow_mut().push(seq);
                        }
                    }
                    _ => {}
                }
            }
        })
        .register();

    if !run_bounded(&mainloop, &core, QUERY_LIMIT) {
        return None;
    }
    let names = names.borrow();
    let d = defaults.borrow();
    let describe = |n: &Option<String>| n.as_ref().and_then(|n| names.get(n).cloned());
    Some((describe(&d.0), describe(&d.1)))
}

/// One of Teams' audio devices (the Calls app's device menu): a card with
/// both a microphone and a speaker, used together.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DeviceGroup {
    /// PipeWire's device id.
    pub id: String,
    /// The card's name; empty for the computer's own audio, which Teams
    /// calls "PC Mic and Speakers".
    pub label: String,
    /// The computer's built-in audio.
    pub internal: bool,
    /// The microphone's and the speaker's names (as `audio::DevicePicture`).
    pub mic: String,
    pub speaker: String,
}

/// An endpoint PipeWire lists: its device id, whether it's a speaker, and
/// its description.
#[derive(Debug, Clone)]
pub struct Endpoint {
    pub device: String,
    pub sink: bool,
    pub description: String,
}

/// A card PipeWire lists: its id, its name (`device.name`, such as
/// `alsa_card.pci-0000_00_1f.3`) and its description.
#[derive(Debug, Clone, Default)]
pub struct Card {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// Pair each card's first microphone with its first speaker, in the order
/// PipeWire lists the cards.
pub fn group_devices(endpoints: &[Endpoint], cards: &[Card]) -> Vec<DeviceGroup> {
    cards
        .iter()
        .filter_map(|c| {
            let first = |sink: bool| {
                endpoints
                    .iter()
                    .find(|e| e.device == c.id && e.sink == sink)
                    .map(|e| e.description.clone())
            };
            let (mic, speaker) = (first(false)?, first(true)?);
            // The computer's own audio: a card on its PCI bus or its
            // system-on-chip (USB and Bluetooth cards are add-ons).
            let internal =
                c.name.starts_with("alsa_card.pci-") || c.name.starts_with("alsa_card.platform-");
            Some(DeviceGroup {
                id: c.id.clone(),
                label: if internal {
                    String::new()
                } else {
                    c.description.clone()
                },
                internal,
                mic,
                speaker,
            })
        })
        .collect()
}

/// What one query of PipeWire's graph found ([`query_graph`]).
#[derive(Debug, Clone, Default)]
pub struct Graph {
    pub nodes: Vec<AudioNode>,
    pub cards: Vec<Card>,
    /// The default source's and sink's `node.name`.
    pub default_source: Option<String>,
    pub default_sink: Option<String>,
}

/// An audio node, a device's or an application's stream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioNode {
    /// `node.name`: unique, as cpal's PipeWire host identifies a device.
    pub name: String,
    pub description: String,
    /// `media.class`, such as `Audio/Sink`.
    pub class: String,
    /// `factory.name`: empty where the node names none, `client-node` for
    /// another application's.
    pub factory: String,
    /// The id of the card it belongs to; empty without one.
    pub device: String,
}

/// The `media.class` of every node cpal's PipeWire host lists (cpal 0.18.2,
/// host/pipewire/utils.rs), and calls open their devices from its list: a
/// node of another class, such as an `Audio/Source/Virtual`, can't be used,
/// so nobody may pick it.
const LISTED: [&str; 8] = [
    "Audio/Sink",
    "Audio/Source",
    "Audio/Duplex",
    "Audio/Sink/Internal",
    "Audio/Source/Internal",
    "Audio/Duplex/Internal",
    "Stream/Output/Audio",
    "Stream/Input/Audio",
];

/// How [`query_graph`] ended.
#[derive(Debug)]
pub enum GraphAnswer {
    /// PipeWire answered everything asked.
    Whole(Graph),
    /// It took the connection, but its answer isn't complete: too late
    /// ([`QUERY_LIMIT`]), or it went away meanwhile.
    Unfinished,
    /// There is no PipeWire to connect to.
    Absent,
}

/// The audio nodes, the cards and the defaults, all of one query: one
/// picture, never the nodes of one moment with the defaults of another.
/// Waits up to [`QUERY_LIMIT`]: never on the main thread.
pub fn query_graph() -> GraphAnswer {
    match connected_graph() {
        Some(Some(graph)) => GraphAnswer::Whole(graph),
        Some(None) => GraphAnswer::Unfinished,
        None => GraphAnswer::Absent,
    }
}

/// `None`: no connection; `Some(None)`: the answer isn't complete.
fn connected_graph() -> Option<Option<Graph>> {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).ok()?;
    let context = pw::context::ContextRc::new(&mainloop, None).ok()?;
    let core = context.connect_rc(None).ok()?;
    Some(graph_of(&mainloop, &core))
}

fn graph_of(mainloop: &pw::main_loop::MainLoopRc, core: &pw::core::CoreRc) -> Option<Graph> {
    let registry = core.get_registry_rc().ok()?;
    let graph: Rc<RefCell<Graph>> = Rc::default();
    // Bound objects and their listeners stay alive until the loop ends.
    let keep: Rc<RefCell<Vec<Box<dyn std::any::Any>>>> = Rc::default();
    let pending: Rc<RefCell<Vec<pw::spa::utils::result::AsyncSeq>>> = Rc::default();
    pending.borrow_mut().push(core.sync(0).ok()?);

    let _core_listener = core
        .add_listener_local()
        .done({
            let pending = pending.clone();
            let mainloop = mainloop.clone();
            move |id, seq| {
                if id != pw::core::PW_ID_CORE {
                    return;
                }
                let mut p = pending.borrow_mut();
                p.retain(|s| *s != seq);
                if p.is_empty() {
                    mainloop.quit();
                }
            }
        })
        .register();
    let _registry_listener = registry
        .add_listener_local()
        .global({
            let graph = graph.clone();
            let keep = keep.clone();
            let pending = pending.clone();
            let registry = registry.clone();
            let core = core.clone();
            move |global| {
                let Some(props) = global.props else { return };
                let get = |k: &str| props.get(k).unwrap_or_default().to_string();
                let bound: Box<dyn std::any::Any> = match global.type_ {
                    // (A node's `factory.name` is in its own properties
                    // only, not in the registry's.)
                    ObjectType::Node if LISTED.contains(&get(*pw::keys::MEDIA_CLASS).as_str()) => {
                        let Ok(node) = registry.bind::<pw::node::Node, _>(global) else {
                            return;
                        };
                        let graph = graph.clone();
                        let listener = node
                            .add_listener_local()
                            .info(move |info| {
                                let Some(props) = info.props() else { return };
                                let get = |k: &str| props.get(k).unwrap_or_default().to_string();
                                graph.borrow_mut().note_node(AudioNode {
                                    name: get(*pw::keys::NODE_NAME),
                                    description: get(*pw::keys::NODE_DESCRIPTION),
                                    class: get(*pw::keys::MEDIA_CLASS),
                                    factory: get(*pw::keys::FACTORY_NAME),
                                    device: get("device.id"),
                                });
                            })
                            .register();
                        Box::new((node, listener))
                    }
                    ObjectType::Device if get(*pw::keys::MEDIA_CLASS) == "Audio/Device" => {
                        graph.borrow_mut().cards.push(Card {
                            id: global.id.to_string(),
                            name: get("device.name"),
                            description: get("device.description"),
                        });
                        return;
                    }
                    ObjectType::Metadata if get("metadata.name") == "default" => {
                        let Ok(metadata) = registry.bind::<Metadata, _>(global) else {
                            return;
                        };
                        let graph = graph.clone();
                        let listener = metadata
                            .add_listener_local()
                            .property(move |_subject, key, _type, value| {
                                let name = value.and_then(node_name_of);
                                match key {
                                    Some("default.audio.source") => {
                                        graph.borrow_mut().default_source = name;
                                    }
                                    Some("default.audio.sink") => {
                                        graph.borrow_mut().default_sink = name;
                                    }
                                    _ => {}
                                }
                                0
                            })
                            .register();
                        Box::new((metadata, listener))
                    }
                    _ => return,
                };
                keep.borrow_mut().push(bound);
                // Another round trip delivers the bound object's own data.
                if let Ok(seq) = core.sync(0) {
                    pending.borrow_mut().push(seq);
                }
            }
        })
        .register();
    if !run_bounded(mainloop, core, QUERY_LIMIT) {
        return None;
    }
    let graph = graph.borrow().clone();
    Some(graph)
}

impl Graph {
    /// A node as its info gives it: each once, by its name (an info can
    /// come again, with what changed).
    fn note_node(&mut self, node: AudioNode) {
        match self.nodes.iter_mut().find(|n| n.name == node.name) {
            Some(known) => *known = node,
            None => self.nodes.push(node),
        }
    }
}

/// The node name in a default-device value: `{"name":"alsa_output…"}`.
fn node_name_of(value: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(value)
        .ok()?
        .get("name")?
        .as_str()
        .map(str::to_string)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    /// A loop nothing quits ends on its timer, reported as incomplete
    /// (checked where a PipeWire daemon runs; elsewhere connecting fails
    /// first, as `query` does).
    #[test]
    fn a_query_nobody_answers_ends_on_its_timer() {
        use super::*;
        pw::init();
        let Ok(mainloop) = pw::main_loop::MainLoopRc::new(None) else {
            return;
        };
        let Ok(context) = pw::context::ContextRc::new(&mainloop, None) else {
            return;
        };
        let Ok(core) = context.connect_rc(None) else {
            return;
        };
        let started = std::time::Instant::now();
        assert!(!run_bounded(&mainloop, &core, Duration::from_millis(100)));
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn cards_with_a_mic_and_a_speaker_are_devices() {
        use super::{Card, Endpoint};
        let ep = |d: &str, sink: bool, n: &str| Endpoint {
            device: d.into(),
            sink,
            description: n.into(),
        };
        let card = |id: &str, name: &str, n: &str| Card {
            id: id.into(),
            name: name.into(),
            description: n.into(),
        };
        // linuxlt (2026-11-27): the laptop's audio, a capture card with
        // only a microphone, and a USB headset.
        let endpoints = [
            ep("60", true, "Built-in Audio Analog Stereo"),
            ep("60", false, "Built-in Audio Analog Stereo"),
            ep("90", false, "USB Video Analog Stereo"),
            ep("95", false, "Jabra Evolve2 65 Mono"),
            ep("95", true, "Jabra Evolve2 65 Analog Stereo"),
        ];
        let cards = [
            card("60", "alsa_card.pci-0000_00_1f.3", "Built-in Audio"),
            card("90", "alsa_card.usb-MACROSILICON_USB_Video-02", "USB Video"),
            card(
                "95",
                "alsa_card.usb-GN_Netcom_A_S_Jabra_EVOLVE2_65-00",
                "Jabra Evolve2 65",
            ),
        ];
        let g = super::group_devices(&endpoints, &cards);
        assert_eq!(g.len(), 2);
        assert!(g[0].internal && g[0].label.is_empty());
        assert_eq!(
            (g[0].mic.as_str(), g[0].speaker.as_str()),
            (
                "Built-in Audio Analog Stereo",
                "Built-in Audio Analog Stereo"
            )
        );
        assert_eq!(
            (g[1].label.as_str(), g[1].internal),
            ("Jabra Evolve2 65", false)
        );
        assert_eq!(g[1].mic, "Jabra Evolve2 65 Mono");
    }

    /// A node whose info comes again (it changed) is still one node, as it
    /// is now.
    #[test]
    fn a_nodes_later_info_replaces_the_first() {
        use super::{AudioNode, Graph};
        let node = |name: &str, description: &str| AudioNode {
            name: name.into(),
            description: description.into(),
            ..Default::default()
        };
        let mut graph = Graph::default();
        graph.note_node(node("alsa_output.usb-test", "Headset"));
        graph.note_node(node("alsa_input.usb-test", "Headset Mono"));
        graph.note_node(node("alsa_output.usb-test", "Headset Stereo"));
        assert_eq!(
            graph.nodes,
            [
                node("alsa_output.usb-test", "Headset Stereo"),
                node("alsa_input.usb-test", "Headset Mono"),
            ]
        );
    }

    #[test]
    fn default_values_name_the_node() {
        assert_eq!(
            super::node_name_of(r#"{"name":"alsa_output.pci-0000_00_1f.3.analog-stereo"}"#)
                .as_deref(),
            Some("alsa_output.pci-0000_00_1f.3.analog-stereo")
        );
        assert_eq!(super::node_name_of("not json"), None);
    }
}

#[cfg(test)]
#[path = "pw_defaults_fixture_tests.rs"]
mod fixture_tests;
