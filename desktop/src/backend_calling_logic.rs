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

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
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
}
