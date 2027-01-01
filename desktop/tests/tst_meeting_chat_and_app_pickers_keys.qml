// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Picking whom a private chat in a meeting is with (MeetingChatPicker) and an
// app's commands and results over the compose box (ComposeAppPanel), by
// keyboard alone (TASK-1419). Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Backend { id: backend }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHostBackend }
    Ost.Theme { id: theme }

    Rectangle { objectName: "opener"; id: opener; width: 20; height: 20; activeFocusOnTab: true }
    Item {
        y: 40; width: 330; height: 40
        Rectangle { id: headerButton; width: 20; height: 20 }
    }
    Ost.MeetingChatPicker {
        id: chatPicker
        property var got: []
        onSubmitted: people => got = got.concat([people.map(p => p.name).join(", ")])
    }
    Item { id: plus; x: 600; y: 650; width: 32; height: 32 }
    Ost.ComposeAppPanel {
        id: panel
        property var got: []
        onCommandPicked: c => got = got.concat(["command " + c.id])
        onResultPicked: a => got = got.concat(["result " + a.n])
    }

    KeyTestCase {
        id: t
        name: "MeetingChatAndAppPickersKeys"

        readonly property string whom: "Select a participant"
        readonly property var ada: ({ id: "a", name: "Ada Lima" })
        readonly property var bo: ({ id: "b", name: "Bo Diaz" })
        readonly property var cy: ({ id: "c", name: "Cy Novak" })

        function type(text) { for (const c of text) keyClick(c) }
        function init() {
            guard()
            opener.forceActiveFocus()
            chatPicker.got = []; panel.got = []
            appHostBackend.mockCalls = []
        }
        function cleanup() {
            guarded()
            chatPicker.cancelled = true
            chatPicker.close(); panel.close()
            tryVerify(() => !chatPicker.visible && !panel.visible)
        }
        function pickFrom(people) {
            chatPicker.people = people
            chatPicker.openFor(headerButton)
            tryVerify(() => chatPicker.opened)
            onStop(whom)
        }
        function picked() { return chatPicker.selected.map(p => p.name) }
        /// The person marked in the list: the only row that says so.
        function marked() {
            const out = []
            const go = it => { if (it.Accessible.role === Accessible.ListItem && it.Accessible.selected) out.push(it); for (const c of it.children) go(c) }
            go(chatPicker.contentItem)
            for (const r of out) verify(outline(r).visible, "the mark shows")
            return out.map(r => r.Accessible.name)
        }

        function marks(names, why) { tryVerify(() => JSON.stringify(marked()) === JSON.stringify(names), 1000, (why ? why + ": " : "") + "marked " + names) }

        function test_the_arrows_pick_people() {
            pickFrom([ada, bo, cy])
            marks([])
            keyClick(Qt.Key_Down); marks(["Add Ada Lima"])
            keyClick(Qt.Key_Down); marks(["Add Bo Diaz"])
            // (Someone joins above: the mark stays on its person.)
            chatPicker.people = [cy, ada, bo]
            marks(["Add Bo Diaz"])
            keyClick(Qt.Key_Return)
            compare(picked(), ["Bo Diaz"]); verify(chatPicker.opened); compare(chatPicker.got, [])
            onStop(whom); marks([])
            // Another one, by Tab; then Tab opens the chat.
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); keyClick(Qt.Key_Up)
            marks(["Add Cy Novak"])
            keyClick(Qt.Key_Tab)
            compare(picked(), ["Bo Diaz", "Cy Novak"]); compare(chatPicker.got, [])
            keyClick(Qt.Key_Tab)
            tryCompare(chatPicker, "got", ["Bo Diaz, Cy Novak"])
        }

        function test_the_one_marked_left_the_meeting() {
            pickFrom([ada, bo, cy])
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            chatPicker.people = [ada, cy]
            // Enter adds nobody unsaid: it goes to the first, a second one adds.
            keyClick(Qt.Key_Return)
            compare(picked(), []); marks(["Add Ada Lima"])
            keyClick(Qt.Key_Return)
            compare(picked(), ["Ada Lima"])
        }

        function test_typed_and_entered() {
            pickFrom([ada, bo, cy])
            keyClick(Qt.Key_Down)
            type("cy")
            marks([], "other words: no mark")
            keyClick(Qt.Key_Return)
            tryCompare(chatPicker, "got", ["Cy Novak"])
        }

        function test_nobody_to_pick() {
            pickFrom([])
            // (Tab isn't held; with nothing else here it comes round to the field.)
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Return)
            verify(chatPicker.opened)
            compare(chatPicker.confirm(), false, "Tab goes on")
            compare(chatPicker.got, [])
        }

        function test_the_people_picked() {
            pickFrom([ada, bo, cy])
            for (let i = 0; i < 3; i++) { keyClick(Qt.Key_Down); keyClick(Qt.Key_Return) }
            compare(picked(), ["Ada Lima", "Bo Diaz", "Cy Novak"])
            keyClick(Qt.Key_Backtab); on("Remove Ada Lima", "Shift+Tab")
            keyClick(Qt.Key_Right); on("Remove Bo Diaz")
            keyClick(Qt.Key_Space)
            compare(picked(), ["Ada Lima", "Cy Novak"])
            on("Remove Cy Novak", "the next one")
            keyClick(Qt.Key_Return); on("Remove Ada Lima", "the last one")
            keyClick(Qt.Key_Return); compare(picked(), [])
            onStop(whom, "none left")
        }

        /// The request that went last, answered.
        function answer(what) {
            const c = appHostBackend.mockCalls.filter(c => c[0] === "composeAppRequest").pop()
            appHostBackend.composeAppReply(c[2], JSON.stringify(what))
        }
        function card(n, title) { return { n: n, preview: { content: { title: title, text: "About " + title } } } }

        function test_an_apps_results() {
            panel.openFor({ id: "app", botId: "bot", name: "Search app" }, { id: "find", parameters: [{ name: "q" }] }, plus)
            onStop("Search here", "the search opens in its field")
            type("plan"); keyClick(Qt.Key_Return)
            const asked = JSON.parse(appHostBackend.mockCalls.filter(c => c[0] === "composeAppRequest").pop()[3])
            compare(asked.args.text, "plan")
            // (No results yet: no stop there.)
            keyClick(Qt.Key_Tab); onStop("Search here")
            const many = []
            for (let i = 1; i <= 12; i++) many.push(card(i, "Page " + i))
            answer({ composeExtension: { type: "result", attachments: many } })
            tabs(["Page 1"])
            keyClick(Qt.Key_Down); on("Page 2")
            keyClick(Qt.Key_End); on("Page 12")
            // (Scrolled to: the row lies in the panel.)
            const row = focused(), panelItem = panel.contentItem
            tryVerify(() => row.mapToItem(panelItem, 0, row.height).y <= panelItem.height + 1, 1000, "the last row is in view")
            keyClick(Qt.Key_Backtab); onStop("Search here", "one stop")
            keyClick(Qt.Key_Tab); on("Page 12", "back where it was")
            keyClick(Qt.Key_Home); keyClick(Qt.Key_Space)
            compare(panel.got, ["result 1"])
            tryVerify(() => !panel.visible)
            onStop("opener", "the focus goes back")
        }

        function test_an_apps_commands() {
            panel.openFor({ id: "app", botId: "bot", name: "Search app", commands: [{ id: "one", title: "First" }, { id: "two", title: "Second" }] }, null, plus)
            tryVerify(() => panel.opened)
            tabs(["First"])
            keyClick(Qt.Key_Down); on("Second")
            keyClick(Qt.Key_Return)
            compare(panel.got, ["command two"])
            tryVerify(() => !panel.visible)
            onStop("opener", "the focus goes back")
        }
    }
}
