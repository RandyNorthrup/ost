//! A status note from editor HTML or plain text.

use super::*;

#[test]
fn a_plain_note_is_escaped_into_a_paragraph() {
    assert_eq!(
        note_html_any("Back at 3 & <then> lunch"),
        "<p>Back at 3 &amp; &lt;then&gt; lunch</p>"
    );
    assert_eq!(note_html_any(""), "<p></p>");
    // Editor HTML goes the editor's way.
    assert_eq!(note_html_any("  <p>Out</p>"), note_html("  <p>Out</p>"));
}
