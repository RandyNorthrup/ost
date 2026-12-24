// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What Tab does in the compose box today (TASK-1110), written down before
// anything changes it; the real ComposeBox in a Conversation, offscreen
// (tools/ci/qml-tests.sh). Teams' behaviour is still to be measured (the
// 22:40 UTC walk); until then this is what OST does:
// - Tab types a tab character, wherever the cursor is (an empty box, in
//   the middle or at the end of text); Escape doesn't change that.
// - With the mention picker open, Tab picks (closes it) and types nothing.
// - Shift+Tab always leaves the box (the previous stop), so the box is no
//   trap; F6 leaves it too (the window's sections, Main.qml).
// - Ctrl+Tab and Ctrl+Shift+Tab do nothing here.
// This is main's box (2026-12-24). TASK-0857 (1bfc95438, its own branch)
// makes Tab outside a table leave the box (to the Format button), as the
// Tab walk on a build with it showed: whichever of the two lands second
// turns the first test's expectation round, once Teams' own Tab in the
// box is measured.
// (A table's Tab goes to the next cell, adding a row after the last, and
// Shift+Tab back, out of the box from the first; lists and code blocks
// take Tab as text. The rich editor behind them is the Rust backend's, so
// those are read from ComposeBox.qml's key handlers, not run here.)
Item {
    id: root
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }

    // The stop Shift+Tab reaches (the tab chain wraps round to it).
    Rectangle { id: other; objectName: "other"; y: 740; width: 20; height: 20; z: 1; activeFocusOnTab: true }

    TestCase {
        name: "ComposeTab"
        when: windowShown

        function box(text, at) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, root, { width: 900, height: 700, chatId: "19:group@thread.v2", chatName: "Project night", messages: [] })
            other.parent = null
            other.parent = root
            if (text) conv.composeForTest().setPlain(text)
            conv.input.forceActiveFocus()
            conv.input.cursorPosition = at === undefined ? conv.input.length : at
            verify(conv.input.activeFocus)
            return conv
        }
        function text(conv) { return conv.input.getText(0, conv.input.length) }

        function test_tab_types_a_tab_character_wherever_the_cursor_is_data() {
            return [{ tag: "empty", text: "", at: 0, want: "\t" },
                    { tag: "middle of text", text: "hello world", at: 5, want: "hello\t world" },
                    { tag: "end of text", text: "hello world", at: 11, want: "hello world\t" }]
        }
        function test_tab_types_a_tab_character_wherever_the_cursor_is(d) {
            const conv = box(d.text, d.at)
            keyClick(Qt.Key_Tab)
            verify(conv.input.activeFocus, "the box keeps the keyboard")
            compare(text(conv), d.want)
            keyClick(Qt.Key_Escape)
            keyClick(Qt.Key_Tab)
            verify(conv.input.activeFocus, "Escape then Tab: still in the box")
            compare(text(conv).split("\t").length - 1, 2)
        }

        function test_shift_tab_leaves_the_box_data() {
            return [{ tag: "empty", text: "", at: 0 }, { tag: "middle of text", text: "hello world", at: 5 }, { tag: "end of text", text: "hello world", at: 11 }]
        }
        function test_shift_tab_leaves_the_box(d) {
            const conv = box(d.text, d.at)
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            compare(root.Window.activeFocusItem, other, "the previous stop")
            compare(text(conv), d.text, "nothing typed")
        }

        function test_ctrl_tab_does_nothing_in_the_box() {
            const conv = box("hello", 5)
            keyClick(Qt.Key_Tab, Qt.ControlModifier)
            verify(conv.input.activeFocus)
            keyClick(Qt.Key_Backtab, Qt.ControlModifier | Qt.ShiftModifier)
            verify(conv.input.activeFocus)
            compare(text(conv), "hello")
        }

        function test_tab_with_the_mention_picker_open_picks_and_types_nothing() {
            const conv = box("", 0)
            const picker = conv.composeForTest().mentionPickerForTest()
            picker.open()
            verify(picker.opened)
            keyClick(Qt.Key_Tab)
            verify(!picker.opened, "Tab picks: the picker closes")
            verify(conv.input.activeFocus)
            compare(text(conv), "")
        }
    }
}
