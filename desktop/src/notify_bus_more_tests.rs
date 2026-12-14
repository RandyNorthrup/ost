// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

/// A new toast has the server's defaults; actions keep their order.
#[test]
fn toasts_are_built_with_their_actions() {
    let t = Toast::new("OST Test 2", "Hello")
        .action("default", "")
        .action("reply", "Reply");
    assert_eq!(t.summary, "OST Test 2");
    assert_eq!(t.body, "Hello");
    assert_eq!(
        t.actions,
        [
            ("default".to_string(), String::new()),
            ("reply".to_string(), "Reply".to_string())
        ]
    );
    assert_eq!(t.category, None);
    assert_eq!(t.suppress_sound, None);
    assert_eq!(t.timeout_ms, -1);
}
