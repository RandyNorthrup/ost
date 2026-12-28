// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The title bar's search box and the results page (TASK-0945), as Teams
// 26334: on the page the box holds the query and its clear button; leaving
// the page empties it, with the keyboard in it too, and Back to the page
// leaves it empty; clearing it leaves the page alone. In a narrow window,
// where the box folds into a button, a box with words stays unfolded.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1600
    height: 900

    // What TitleBar reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
    }
    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:me" }

    // The app shown and what Main.qml does as it changes: its rail's
    // onCurrentChanged and its results page's onShownChanged
    // (search_box_results.test.mjs holds Main.qml to both).
    property string current: "chat"
    onCurrentChanged: if (current !== "search") bar.leaveResults(false)
    readonly property bool resultsShown: current === "search"
    onResultsShownChanged: if (!resultsShown) bar.leaveResults(true)

    Ost.TitleBar {
        id: bar
        width: root.width
        quickSender: sender
        onSearchSubmitted: root.current = "search"
        onSearchPerson: root.current = "search"
        onOpenMessage: (thread, messageId, parentId, channel, terms) => { root.terms = terms; root.current = "chat" }
    }
    property var terms: []

    TestCase {
        name: "TitleBarSearchBox"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) {
                const f = find(kids[i], pred)
                if (f) return f
            }
            return null
        }
        readonly property Item field: bar.searchFieldItem
        readonly property Item box: field.parent
        property Item clear: null

        function initTestCase() {
            clear = find(box, it => it.Accessible.name === "Clear query")
            verify(clear, "the clear button")
        }
        function init() {
            failOnWarning(/ReferenceError|TypeError|Binding loop/)
            theme.dark = false; theme.highContrast = false
            bar.width = 1600
            field.focus = false
            root.current = "search"; root.current = "chat"
            compare(field.text, "")
            compare(field.activeFocus, false)
        }
        // Ctrl+E, the words, Enter: the results page.
        function searchFor(words) {
            bar.focusSearch()
            verify(field.activeFocus, "the box has the keyboard")
            for (const c of words) keyClick(c)
            keyClick(Qt.Key_Return)
            compare(root.current, "search")
        }
        function popupShown() { return bar.searchGeoForTest().popup !== null }

        function test_the_results_page_shows_the_query_and_its_clear_button_data() {
            return [
                { tag: "light", dark: false, hc: false },
                { tag: "dark", dark: true, hc: false },
                { tag: "high contrast", dark: true, hc: true },
            ]
        }
        function test_the_results_page_shows_the_query_and_its_clear_button(d) {
            theme.dark = d.dark; theme.highContrast = d.hc
            compare(clear.visible, false, "nothing to clear in an empty box")
            searchFor("ost")
            compare(field.text, "ost")
            compare(field.activeFocus, false)
            verify(clear.visible)
            verify(bar.searchGeoForTest().clear)
            verify(String(field.color) !== String(box.color), "the query is seen on the box")
            const glyph = find(clear, it => it.name === "dismiss-16")
            verify(String(glyph.color) !== String(box.color), "the glyph is seen on the box")
            mouseMove(clear, clear.width / 2, clear.height / 2)
            // (High contrast's hover is a light fill: the glyph turns black.)
            if (d.hc) {
                compare(String(clear.color), "#1aebff")
                compare(String(glyph.color), "#000000")
            }
            verify(String(glyph.color) !== String(clear.color), "the glyph is seen on the button's hover")
            mouseMove(root, 1, 890)
        }

        function test_leaving_the_page_empties_the_box_and_back_leaves_it_empty_data() {
            return [{ tag: "keyboard elsewhere", focus: false }, { tag: "keyboard in the box", focus: true }]
        }
        function test_leaving_the_page_empties_the_box_and_back_leaves_it_empty(d) {
            searchFor("ost")
            if (d.focus) { bar.focusSearch(); verify(popupShown()) }
            root.current = "chat"
            compare(field.text, "")
            compare(clear.visible, false)
            compare(field.activeFocus, false)
            compare(popupShown(), false)
            root.current = "search"
            compare(field.text, "")
            compare(clear.visible, false)
        }

        // A picked message opens its chat with the words that found it.
        function test_a_message_picked_on_the_page_keeps_its_words() {
            searchFor("ost")
            bar.focusSearch()
            bar.pick({ kind: "message", thread: "19:c@thread.v2", id: "1", parent: "", channel: false })
            compare(root.current, "chat")
            compare(root.terms, ["ost"])
            compare(field.text, "")
        }

        // Between other apps, a box you're typing in keeps its words.
        function test_another_apps_switch_leaves_a_box_you_type_in_alone() {
            bar.focusSearch()
            keyClick("o")
            root.current = "calendar"
            compare(field.text, "o")
            verify(field.activeFocus)
        }

        function test_clearing_the_box_stays_on_the_page_data() {
            return [{ tag: "button" }, { tag: "by hand" }, { tag: "Escape" }]
        }
        function test_clearing_the_box_stays_on_the_page(d) {
            searchFor("ost")
            if (d.tag === "button") mouseClick(clear)
            else {
                bar.focusSearch()
                if (d.tag === "Escape") keyClick(Qt.Key_Escape)
                else for (let i = 0; i < 3; i++) keyClick(Qt.Key_Backspace)
            }
            compare(field.text, "")
            compare(clear.visible, false)
            compare(field.activeFocus, d.tag !== "Escape")
            compare(root.current, "search")
            // Chat from there: its own page, no suggestions over it.
            root.current = "chat"
            compare(popupShown(), false)
        }

        // Below 720 px the box folds into a button until it's used.
        function test_a_narrow_window_unfolds_the_box_for_ctrl_e_and_the_query() {
            bar.width = 640
            compare(box.visible, false)
            bar.focusSearch()
            verify(box.visible, "Ctrl+E unfolds the box")
            searchFor("ost")
            verify(box.visible, "the query shows on the page")
            verify(clear.visible)
            // Emptied by its button it stays, for the next words.
            mouseClick(clear)
            verify(box.visible)
            verify(field.activeFocus)
            root.current = "chat"
            compare(box.visible, false)
            // "<person> in all results" puts the name in the box.
            bar.focusSearch()
            bar.rowAction({ kind: "person", plain_name: "Ada Lovelace", mail: "ada@example.com", mri: "8:orgid:ada" }, "pcs")
            compare(root.current, "search")
            compare(field.text, "Ada Lovelace")
            verify(box.visible, "the name shows on the page")
        }
    }
}
