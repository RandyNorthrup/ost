// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Files domain's decisions, apart from its Qt glue (backend_files.rs),
//! so they're unit-tested.

use std::path::PathBuf;

use serde_json::Value;

/// A drive action's kind: the last part of its op (`"<tag>:<kind>"`, the
/// tag naming the page that asked).
pub(crate) fn op_kind(op: &str) -> &str {
    op.rsplit(':').next().unwrap_or_default()
}

/// A zip download's file name: the one asked for, else the first item's
/// name with `.zip`.
pub(crate) fn zip_name(args: &Value, first_item: &str) -> String {
    args["name"]
        .as_str()
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{first_item}.zip"))
}

/// Where a Save as answer saves: (its folder, the file); None when the
/// path has no folder.
pub(crate) fn save_target(path: &str) -> Option<(PathBuf, PathBuf)> {
    let target = PathBuf::from(path);
    let dir = target.parent()?.to_path_buf();
    Some((dir, target))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn op_kind_is_the_last_part() {
        assert_eq!(op_kind("onedrive-1:zip"), "zip");
        assert_eq!(op_kind("a:b:rename_check"), "rename_check");
        assert_eq!(op_kind("delete"), "delete");
        assert_eq!(op_kind(""), "");
        assert_eq!(op_kind("tag:"), "");
    }

    #[test]
    fn zip_named_as_asked_or_after_the_first_item() {
        assert_eq!(zip_name(&json!({ "name": "All.zip" }), "Report"), "All.zip");
        assert_eq!(zip_name(&json!({ "name": "" }), "Report"), "Report.zip");
        assert_eq!(zip_name(&json!({}), "Report"), "Report.zip");
        assert_eq!(zip_name(&json!({ "name": 5 }), "R"), "R.zip");
    }

    #[test]
    fn save_target_is_the_folder_and_the_file() {
        assert_eq!(
            save_target("/home/u/Downloads/a.txt"),
            Some((
                PathBuf::from("/home/u/Downloads"),
                PathBuf::from("/home/u/Downloads/a.txt")
            ))
        );
        assert_eq!(save_target("/"), None);
        assert_eq!(save_target(""), None);
    }
}
