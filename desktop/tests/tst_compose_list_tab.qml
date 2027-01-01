// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Tab and Shift+Tab in a list item (TASK-1173), as Teams' editor does them
// (compose2, testpc1, 2026-12-25: Tab nests the item under the one before,
// Shift+Tab takes it back; compose5, testpc1, 2026-12-26: Shift+Tab at depth
// 1 makes the item a paragraph and stays), with the real ComposeBox in a Conversation,
// offscreen (tools/ci/qml-tests.sh). The rich editor is the tests' stand-in:
// its state says where the caret is (list, listDepth, listPrev: whether the
// item has a previous sibling at its level), and its calls are read back.
// - #1: Tab in an item with a previous sibling nests it (the editor's
//   "indent", which acts on that item) and stays in the message; Shift+Tab
//   in a nested item takes it back a level ("outdent"); Shift+Tab at depth 1
//   takes the item out of the list ("outdent" there too: a paragraph) and
//   stays; Tab in a first item, of a list or a nested list, leaves as today.
// - #2: no keyboard trap at any depth: F6 / Ctrl+F6 and Shift+F6 /
//   Ctrl+Shift+F6 reach the window's sections; Ctrl+Tab and Escape do
//   nothing in the box (Teams' Escape asks to discard a draft; OST has no
//   such dialog until when Teams asks is read).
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

    // The window's section keys (Main.qml's), counted.
    Shortcut { id: f6; property int count: 0; sequences: ["Ctrl+F6", "F6"]; onActivated: count++ }
    Shortcut { id: shiftF6; property int count: 0; sequences: ["Ctrl+Shift+F6", "Shift+F6"]; onActivated: count++ }

    TestCase {
        name: "ComposeListTab"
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
        function inTheBox(conv, item) {
            for (let p = item; p; p = p.parent)
                if (p === conv.composeForTest()) return item !== conv.input
            return false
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
        // The caret in a list item: its depth (1 = top level) and whether
        // it has a previous sibling at that level (`more`: in a table's cell).
        // Returns the rich editor.
        function inItem(conv, depth, prev, more) {
            const rich = find(conv.composeForTest(), i => i.mockReturns !== undefined && typeof i.state === "function" && typeof i.apply === "function")
            verify(rich, "the box's rich editor")
            rich.mockReturns = { state: JSON.stringify(Object.assign({ list: "ul", listDepth: depth, listPrev: prev, table: false, nextCell: -1, prevCell: -1 }, more)) }
            rich.mockCalls = []
            conv.composeForTest().refreshRichState()
            compare(conv.composeForTest().richState.listDepth, depth)
            return rich
        }
        function ops(rich) { return rich.mockCalls.filter(c => c[0] === "apply").map(c => c[3]) }

        // #1
        function test_tab_nests_an_item_with_a_previous_sibling_data() {
            return [{ tag: "depth 1", depth: 1 }, { tag: "depth 2", depth: 2 }, { tag: "depth 3", depth: 3 }]
        }
        function test_tab_nests_an_item_with_a_previous_sibling(d) {
            const conv = box("item two", 8)
            const rich = inItem(conv, d.depth, true)
            keyClick(Qt.Key_Tab)
            verify(conv.input.activeFocus, "Tab nests: still in the message")
            compare(ops(rich), ["indent"], "the item is nested (indent on that item)")
            compare(text(conv), "item two", "nothing typed")
        }
        function test_tab_in_a_first_item_leaves_as_today_data() {
            return [{ tag: "of a list", depth: 1 }, { tag: "of a nested list", depth: 2 }]
        }
        function test_tab_in_a_first_item_leaves_as_today(d) {
            const conv = box("item one", 8)
            const rich = inItem(conv, d.depth, false)
            keyClick(Qt.Key_Tab)
            verify(inTheBox(conv, root.Window.activeFocusItem), "Tab: the toolbar")
            compare(ops(rich), [], "nothing nested")
            compare(text(conv), "item one")
        }
        function test_shift_tab_takes_a_nested_item_back_data() {
            return [{ tag: "depth 2", depth: 2 }, { tag: "depth 3", depth: 3 }]
        }
        function test_shift_tab_takes_a_nested_item_back(d) {
            for (const key of [[Qt.Key_Backtab, Qt.ShiftModifier], [Qt.Key_Tab, Qt.ShiftModifier]]) {
                const conv = box("item two", 8)
                const rich = inItem(conv, d.depth, true)
                keyClick(key[0], key[1])
                verify(conv.input.activeFocus, "Shift+Tab takes it back: still in the message")
                compare(ops(rich), ["outdent"], "back a level (outdent on that item)")
                compare(text(conv), "item two", "nothing typed")
            }
        }
        function test_shift_tab_at_depth_1_makes_a_paragraph_and_stays() {
            const conv = box("item two", 8)
            const rich = inItem(conv, 1, true)
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            verify(conv.input.activeFocus, "Shift+Tab at depth 1: still in the message")
            compare(ops(rich), ["outdent"], "the item leaves the list (a paragraph)")
            compare(text(conv), "item two", "nothing typed")
        }

        // A list in a table's cell: the list's keys come first, as in Teams
        // 26334 (measured 2026-12-28 in a first and a second cell): Tab nests
        // an item with one before it, Shift+Tab takes one out. Tab in a first
        // item goes to the next cell, and the last cell gets a row after it.
        function test_in_a_tables_cell_the_list_comes_first_data() {
            return [{ tag: "first cell, second item", first: false, next: 6, prev: -1 },
                { tag: "second cell, second item", first: false, next: 7, prev: 1 },
                { tag: "first cell, first item", first: true, next: 6, prev: -1 },
                { tag: "last cell, first item", first: true, next: -1, prev: 1 }]
        }
        function test_in_a_tables_cell_the_list_comes_first(d) {
            for (const key of [[Qt.Key_Tab, Qt.NoModifier], [Qt.Key_Backtab, Qt.ShiftModifier], [Qt.Key_Tab, Qt.ShiftModifier]]) {
                const conv = box("item two", 4), back = key[1] === Qt.ShiftModifier
                const rich = inItem(conv, 1, !d.first, { table: true, nextCell: d.next, prevCell: d.prev })
                keyClick(key[0], key[1])
                compare(ops(rich), back ? ["outdent"] : !d.first ? ["indent"] : d.next < 0 ? ["table-row-below"] : [])
                verify(conv.input.activeFocus, "still in the message")
                compare(conv.input.cursorPosition, !back && d.first && d.next >= 0 ? d.next : 4)
                compare(text(conv), "item two", "nothing typed")
            }
        }
        // No list there: the table's keys. Tab goes to the next cell,
        // Shift+Tab to the one before, out from the first one.
        function test_in_a_table_without_a_list_the_keys_are_the_tables_data() {
            return [{ tag: "first cell", next: 6, prev: -1 }, { tag: "second cell", next: 7, prev: 1 }]
        }
        function test_in_a_table_without_a_list_the_keys_are_the_tables(d) {
            for (const key of [[Qt.Key_Tab, Qt.NoModifier, d.next], [Qt.Key_Backtab, Qt.ShiftModifier, d.prev], [Qt.Key_Tab, Qt.ShiftModifier, d.prev]]) {
                const conv = box("item two", 4)
                const rich = inItem(conv, 0, false, { list: "", table: true, nextCell: d.next, prevCell: d.prev })
                keyClick(key[0], key[1])
                compare(ops(rich), [], "nothing nested or taken back")
                compare(conv.input.activeFocus, key[2] >= 0, key[2] >= 0 ? "still in the message" : "out of the message")
                compare(conv.input.cursorPosition, key[2] >= 0 ? key[2] : 4)
                compare(text(conv), "item two", "nothing typed")
            }
        }

        // Several items marked: the first of them decides, and all move.
        function test_tab_with_items_marked_goes_by_the_first_data() {
            return [{ tag: "one before the first", prev: true }, { tag: "none before the first", prev: false }]
        }
        function test_tab_with_items_marked_goes_by_the_first(d) {
            const conv = box("item two", 8)
            const rich = inItem(conv, 1, true)
            const at = first => JSON.stringify({ list: "ul", listDepth: 1, listPrev: first ? d.prev : true, table: false, nextCell: -1, prevCell: -1 })
            rich.mockReturns = { state: pos => at(pos === 2) }
            conv.input.select(2, 8)
            rich.mockCalls = []
            keyClick(Qt.Key_Tab)
            compare(conv.input.activeFocus, d.prev, d.prev ? "nested: still in the message" : "Tab: the toolbar")
            compare(rich.mockCalls.filter(c => c[0] === "apply").map(c => c.slice(1, 4)), d.prev ? [[2, 8, "indent"]] : [])
            compare(text(conv), "item two", "nothing typed")
        }

        // #2
        function test_escape_and_ctrl_tab_do_nothing_at_any_depth_data() {
            return [{ tag: "depth 1", depth: 1 }, { tag: "depth 2", depth: 2 }, { tag: "depth 3", depth: 3 }]
        }
        function test_escape_and_ctrl_tab_do_nothing_at_any_depth(d) {
            for (const key of [[Qt.Key_Escape, Qt.NoModifier], [Qt.Key_Tab, Qt.ControlModifier], [Qt.Key_Backtab, Qt.ControlModifier | Qt.ShiftModifier]]) {
                const conv = box("item two", 8)
                const rich = inItem(conv, d.depth, true)
                keyClick(key[0], key[1])
                verify(conv.input.activeFocus, "still in the message")
                compare(ops(rich), [], "nothing nested or taken back")
                compare(text(conv), "item two", "nothing typed")
            }
        }
        function test_section_keys_leave_at_any_depth_data() {
            return [{ tag: "depth 1", depth: 1 }, { tag: "depth 3", depth: 3 }]
        }
        function test_section_keys_leave_at_any_depth(d) {
            const conv = box("item two", 8)
            inItem(conv, d.depth, true)
            for (const k of [[Qt.Key_F6, Qt.NoModifier, f6], [Qt.Key_F6, Qt.ControlModifier, f6], [Qt.Key_F6, Qt.ShiftModifier, shiftF6], [Qt.Key_F6, Qt.ControlModifier | Qt.ShiftModifier, shiftF6]]) {
                const before = k[2].count
                conv.input.forceActiveFocus()
                keyClick(k[0], k[1])
                compare(k[2].count, before + 1, "the section keys reach the window's sections")
            }
        }
    }
}
