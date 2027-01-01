// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What Tab does in the compose box (TASK-1110), with the real ComposeBox in
// a Conversation, offscreen (tools/ci/qml-tests.sh). Since TASK-0857 (Teams'
// walk 4: "Tab to the message box, Shift+Tab from the box back to the
// list"):
// - Tab outside a table leaves the message for the box's toolbar and types
//   nothing, wherever the cursor is (an empty box, in the middle or at the
//   end of text); Escape doesn't change that.
// - With the mention picker open, Tab picks (closes it) and types nothing.
// - Shift+Tab goes back to the message list and types nothing, so the box
//   is no trap; F6 leaves it too (the window's sections, Main.qml).
// - Ctrl+Tab and Ctrl+Shift+Tab do nothing, as in Teams' box (measured
//   empty; with text the same until measured).
// - A list item: Tab leaves as elsewhere (Teams nests the item; OST's
//   editor has no nested lists yet), so it is no trap; F6 leaves it too.
// (A table's Tab goes to the next cell, adding a row after the last, and
// Shift+Tab back, out of the box from the first; the rich editor behind
// them is the Rust backend's, so those are read from ComposeBox.qml's key
// handlers, not run here.)
Item {
    id: root
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.files = filesBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
    }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend }
    FilesBackend { id: filesBackend }

    // The window's section key (Main.qml's F6), counted.
    Shortcut { id: f6; property int count: 0; sequence: "F6"; onActivated: count++ }

    TestCase {
        name: "ComposeTab"
        when: windowShown

        function box(text, at) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, root, { width: 900, height: 700, chatId: "19:group@thread.v2", chatName: "Project night", messages: [] })
            if (text) conv.composeForTest().setPlain(text)
            conv.input.forceActiveFocus()
            conv.input.cursorPosition = at === undefined ? conv.input.length : at
            verify(conv.input.activeFocus)
            return conv
        }
        function text(conv) { return conv.input.getText(0, conv.input.length) }

        // Whether `item` is the box's own (its toolbar), not the editor.
        function inTheBox(conv, item) {
            for (let p = item; p; p = p.parent)
                if (p === conv.composeForTest()) return item !== conv.input
            return false
        }
        function cursorAt_data() {
            return [{ tag: "empty", text: "", at: 0 }, { tag: "middle of text", text: "hello world", at: 5 }, { tag: "end of text", text: "hello world", at: 11 }]
        }

        function test_tab_leaves_the_message_for_the_toolbar_data() { return cursorAt_data() }
        function test_tab_leaves_the_message_for_the_toolbar(d) {
            const conv = box(d.text, d.at)
            keyClick(Qt.Key_Tab)
            const f = root.Window.activeFocusItem
            verify(inTheBox(conv, f) && f.visible, "the box's toolbar: " + f)
            compare(text(conv), d.text, "nothing typed")
            conv.input.forceActiveFocus()
            keyClick(Qt.Key_Escape)
            verify(conv.input.activeFocus, "Escape keeps the message")
            keyClick(Qt.Key_Tab)
            verify(inTheBox(conv, root.Window.activeFocusItem), "Escape then Tab: the toolbar too")
            compare(text(conv), d.text, "nothing typed")
        }

        function test_shift_tab_goes_back_to_the_message_list_data() { return cursorAt_data() }
        function test_shift_tab_goes_back_to_the_message_list(d) {
            const conv = box(d.text, d.at)
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            compare(root.Window.activeFocusItem, conv.listForTest(), "the message list")
            compare(text(conv), d.text, "nothing typed")
        }

        // Teams' box: Ctrl+Tab and Ctrl+Shift+Tab do nothing (measured empty,
        // testpc1 2026-12-25: focus, view and box unchanged); with text the
        // same here, until measured.
        function test_ctrl_tab_does_nothing_data() { return cursorAt_data() }
        function test_ctrl_tab_does_nothing(d) {
            let conv = box(d.text, d.at)
            keyClick(Qt.Key_Tab, Qt.ControlModifier)
            verify(conv.input.activeFocus, "Ctrl+Tab: still in the message")
            compare(text(conv), d.text, "nothing typed")
            keyClick(Qt.Key_Backtab, Qt.ControlModifier | Qt.ShiftModifier)
            verify(conv.input.activeFocus, "Ctrl+Shift+Tab: still in the message")
            compare(text(conv), d.text, "nothing typed")
        }

        // The editor's state as the rich editor gives it (RichText's mock).
        function inAList(conv) {
            const rich = find(conv.composeForTest(), i => i.mockReturns !== undefined && typeof i.state === "function" && typeof i.apply === "function")
            verify(rich, "the box's rich editor")
            rich.mockReturns = { state: JSON.stringify({ list: "ul", table: false, nextCell: -1, prevCell: -1 }) }
            conv.composeForTest().refreshRichState()
            compare(conv.composeForTest().richState.list, "ul")
        }
        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            for (const k of ["contentItem", "background"]) if (item[k] && item[k] !== item) { const f = find(item[k], test); if (f) return f }
            return null
        }

        // A list item is no trap (Teams nests it with Tab; OST's editor has
        // no nested lists yet): Tab leaves for the toolbar, Escape then Tab
        // too, and the window's F6 still reaches its sections.
        function test_a_list_item_is_no_trap() {
            let conv = box("item one", 8)
            inAList(conv)
            keyClick(Qt.Key_Tab)
            verify(inTheBox(conv, root.Window.activeFocusItem), "Tab: the toolbar")
            compare(text(conv), "item one")
            conv = box("item one", 8)
            inAList(conv)
            keyClick(Qt.Key_Escape)
            keyClick(Qt.Key_Tab)
            verify(inTheBox(conv, root.Window.activeFocusItem), "Escape, Tab: the toolbar")
            conv = box("item one", 8)
            inAList(conv)
            const before = f6.count
            keyClick(Qt.Key_F6)
            compare(f6.count, before + 1, "F6 reaches the window's sections")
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
