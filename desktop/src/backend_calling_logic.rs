//! The Calling domain's decisions, apart from its Qt glue
//! (backend_calling.rs), so they're unit-tested.

use serde_json::Value;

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

/// Teams' code for a transfer's completion link: the transferred call
/// connected.
pub(crate) const TRANSFER_CONNECTED: u64 = 0;
/// Teams' code for a transfer's completion link: placing the call failed.
pub(crate) const TRANSFER_FAILED: u64 = 500;

/// The call a transfer to us places (Teams' transfer request, a call event
/// naming the target): in our 1:1 chat with the target (`my_oid` ours), with
/// the transferor and its transfer context, which the new call's invitation
/// carries back.
pub(crate) fn transfer_call(
    my_oid: &str,
    request: &teams_cli::calling::incoming::TransferRequest,
) -> (String, teams_cli::calling::signaling::CallExtras) {
    let target_oid = teams_cli::identity::work_object_id(&request.target_mri).unwrap_or_default();
    let chat =
        teams_cli::calling::outgoing::one_to_one_chat_id(my_oid, target_oid).unwrap_or_default();
    let extras = teams_cli::calling::signaling::CallExtras {
        transferor: Some(request.transferor.clone()),
        transfer_context: request.transfer_context.clone(),
        unpark_code: None,
        voicemail: None,
        personal_attendant: false,
    };
    (chat, extras)
}

/// Who the window names for the call we were transferred into: the target
/// the request names, else (Teams' request may not name it) who answered,
/// else nobody.
pub(crate) fn transferred_peer(target_name: &str, answered_by: Option<&str>) -> String {
    Some(target_name)
        .filter(|n| !n.trim().is_empty())
        .or(answered_by)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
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

    fn request(target: &str, name: &str) -> teams_cli::calling::incoming::TransferRequest {
        teams_cli::calling::incoming::TransferRequest {
            target_mri: target.into(),
            target_name: name.into(),
            transferor: json!({"details": {"id": "8:orgid:t"}, "authorizationToken": "tok"}),
            transfer_context: Some(json!({"replaces": "call-1"})),
            park_type: None,
            acceptance_link: None,
            completion_link: None,
        }
    }

    #[test]
    fn a_transfer_calls_the_target_in_our_chat_with_the_transferor() {
        let me = "11111111-2222-3333-4444-555555555555";
        let target = "66666666-7777-8888-9999-000000000000";
        let (chat, extras) = transfer_call(me, &request(&format!("8:orgid:{target}"), "Ann"));
        assert_eq!(
            chat,
            teams_cli::calling::outgoing::one_to_one_chat_id(me, target).unwrap()
        );
        assert_eq!(
            extras.transferor,
            Some(json!({"details": {"id": "8:orgid:t"}, "authorizationToken": "tok"}))
        );
        assert_eq!(extras.transfer_context, Some(json!({"replaces": "call-1"})));
        assert!(extras.unpark_code.is_none() && extras.voicemail.is_none());
        assert!(!extras.personal_attendant);
        // A target that isn't a work account (a phone number): no chat.
        let (chat, _) = transfer_call(me, &request("4:+15551234567", ""));
        assert_eq!(chat, "");
    }

    #[test]
    fn the_transferred_call_is_named_for_its_target_else_who_answered() {
        assert_eq!(transferred_peer("Ann Lee", Some("Bob")), "Ann Lee");
        assert_eq!(transferred_peer("  ", Some("Bob")), "Bob");
        assert_eq!(transferred_peer("", None), "");
        assert_eq!((TRANSFER_CONNECTED, TRANSFER_FAILED), (0, 500));
    }
}
