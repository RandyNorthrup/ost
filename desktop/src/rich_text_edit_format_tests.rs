// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message edited and not changed goes out as it came: its headings,
//! code and lines, and all the edit box kept before (TASK-1437). The cases
//! are shared with html_text.test.mjs, which has their other half: `box` is
//! what the edit box gives Qt for the edit form `edit`; `sent` is the
//! message on Teams' service. Called from rich_text's one Qt test (one
//! thread).

use super::tests::{edit_steps, received};

/// `html` without the paragraph that marks a code block for Teams and
/// without the block's id, which is new each time.
fn without_code_ids(html: &str) -> String {
    let mut out = html.to_owned();
    while let Some(at) = out.find("<p itemtype=\"http://schema.skype.com/CodeBlockEditor\"") {
        let end = at + out[at..].find("</p>").unwrap() + "</p>".len();
        out.replace_range(at..end, "");
        let id = at + out[at..].find(" itemid=\"").unwrap();
        let end = id + out[id..].find('>').unwrap();
        out.replace_range(id..end, "");
    }
    out
}

/// (Every case is checked before the test fails, so a drill names each.)
pub(super) fn an_edited_message_keeps_its_formatting() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../tests/edit_format_cases.json")).unwrap();
    let mut wrong = Vec::new();
    for c in cases.as_array().unwrap() {
        let text = |k: &str| c[k].as_str().unwrap();
        let mut check = |what: &str, got: &str, want: &str| {
            if got != want {
                wrong.push(format!(
                    "{}, {what}: {got:?}\n   not {want:?}",
                    text("name")
                ));
            }
        };
        let out = edit_steps(text("box"), "").0;
        check("edited", &without_code_ids(&out), text("out"));
        // One undo takes the whole import back, and a redo brings it back.
        check(
            "undo and redo",
            &without_code_ids(&edit_steps(text("box"), "undo;redo").0),
            text("out"),
        );
        check(
            "undo",
            &format!("empty {}", edit_steps(text("box"), "undo").1),
            "empty true",
        );
        if let Some(sent) = c["sent"].as_str() {
            check(
                "its edit form",
                received(sent, &[]).edit_html.trim(),
                text("edit").trim(),
            );
            // (Teams puts a line break between two blocks, and one of its
            // own at a code line's end.)
            let again = teams_cli::api::messages::teams_html_with_media(&out, &[]).0;
            let want = sent.replace("\r\n", "").replace("<br />", "\n");
            check(
                "sent again",
                &without_code_ids(&again),
                &without_code_ids(&want),
            );
        }
    }
    // What is typed at the end of an edited code block is code too.
    let code = "<pre><span style=\"font-family:'ost-code-rust'\">a</span></pre>";
    let typed = without_code_ids(&edit_steps(code, "end;type:b").0);
    if typed != "<pre class=\"language-rust\"><code>ab</code></pre>" {
        wrong.push(format!("typed in code: {typed}"));
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
