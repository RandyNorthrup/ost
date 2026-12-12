//! The Calling domain's decisions, apart from its Qt glue
//! (backend_calling.rs), so they're unit-tested.

use serde_json::Value;
use teams_cli::calling::webrtc_audio::Reoffer;

/// What the answer to a re-offer of ours does (`reoffer_reply`), from what
/// it changed, whether the call took it and the share that waited for it
/// (`S`: its capture, kept whole to start it).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ReofferStep<S> {
    /// Our screen: start the share that waited; sharing shows on.
    StartShare(S),
    /// Our camera: start it; camera shows on (one that doesn't start counts
    /// as Teams counts a busy camera: `camera_start_failed`).
    StartCamera,
    /// Nothing to start; what the window shows now: (camera, sharing).
    Show(Option<bool>, Option<bool>),
    /// The call didn't take what we asked for: the window says so.
    Refused(&'static str),
    /// Spatial audio's renegotiation (each speaker's own audio asked for or
    /// given up): logged, nothing shown.
    Unmixed { asked: bool, taken: bool },
}

/// [`ReofferStep`] for an answer: `taken` whether the call took the change,
/// `share` the share waiting for it, if any.
pub(crate) fn reoffer_step<S>(reoffer: Reoffer, taken: bool, share: Option<S>) -> ReofferStep<S> {
    match (reoffer, taken, share) {
        (Reoffer::Share(true), true, Some(share)) => ReofferStep::StartShare(share),
        (Reoffer::Share(true), _, _) => ReofferStep::Refused("The call didn't take your screen"),
        (Reoffer::Share(false), _, _) => ReofferStep::Show(None, Some(false)),
        (Reoffer::Camera(true), true, _) => ReofferStep::StartCamera,
        (Reoffer::Camera(true), false, _) => {
            ReofferStep::Refused("The call didn't take your camera")
        }
        (Reoffer::Camera(false), _, _) => ReofferStep::Show(Some(false), None),
        (Reoffer::Unmixed(asked), taken, _) => ReofferStep::Unmixed { asked, taken },
    }
}

/// Spatial audio's placements: each tile QML placed ([{id, x, y}]) as
/// (its audio source, x, y), for the people whose source `source_of`
/// knows; tiles without one, or without both coordinates, are left out.
pub(crate) fn spatial_placements(
    tiles: &[Value],
    source_of: impl Fn(&str) -> Option<u32>,
) -> Vec<(u32, f32, f32)> {
    tiles
        .iter()
        .filter_map(|p| {
            let id = p.get("id")?.as_str()?;
            let source = source_of(id)?;
            let num = |k: &str| p.get(k).and_then(Value::as_f64).map(|v| v as f32);
            Some((source, num("x")?, num("y")?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reoffers_answer_starts_what_the_call_took_and_shows_the_rest() {
        use ReofferStep::*;
        // Our screen: the share that waited starts only when the call took
        // it; without one waiting, or not taken, it's refused.
        assert_eq!(
            reoffer_step(Reoffer::Share(true), true, Some(7)),
            StartShare(7)
        );
        let screen = Refused("The call didn't take your screen");
        assert_eq!(reoffer_step(Reoffer::Share(true), true, None::<u8>), screen);
        assert_eq!(reoffer_step(Reoffer::Share(true), false, Some(7)), screen);
        // Sharing off shows off, taken or not (a share waiting is let go).
        assert_eq!(
            reoffer_step(Reoffer::Share(false), false, Some(7)),
            Show(None, Some(false))
        );
        assert_eq!(
            reoffer_step(Reoffer::Share(false), true, None::<u8>),
            Show(None, Some(false))
        );
        // Our camera: started only when taken; off shows off.
        assert_eq!(
            reoffer_step(Reoffer::Camera(true), true, Some(7)),
            StartCamera
        );
        assert_eq!(
            reoffer_step(Reoffer::Camera(true), false, None::<u8>),
            Refused("The call didn't take your camera")
        );
        assert_eq!(
            reoffer_step(Reoffer::Camera(false), false, None::<u8>),
            Show(Some(false), None)
        );
        // Spatial audio: as asked and taken, nothing started.
        assert_eq!(
            reoffer_step(Reoffer::Unmixed(true), false, Some(7)),
            Unmixed {
                asked: true,
                taken: false
            }
        );
        assert_eq!(
            reoffer_step(Reoffer::Unmixed(false), true, None::<u8>),
            Unmixed {
                asked: false,
                taken: true
            }
        );
    }
    use serde_json::json;

    #[test]
    fn placements_need_a_source_and_both_coordinates() {
        let tiles = [
            json!({"id": "8:orgid:a", "x": -0.5, "y": 0.25}),
            json!({"id": "8:orgid:b", "x": 0.5}),
            json!({"id": "8:orgid:c", "x": 0.0, "y": 0.0}),
            json!({"x": 1.0, "y": 1.0}),
        ];
        let source = |id: &str| match id {
            "8:orgid:a" => Some(7),
            "8:orgid:b" => Some(8),
            _ => None,
        };
        assert_eq!(spatial_placements(&tiles, source), [(7, -0.5, 0.25)]);
        assert!(spatial_placements(&[], source).is_empty());
    }
}
