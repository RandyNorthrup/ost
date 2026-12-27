// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "../qml" as Ost

// Find in chat's pane by keyboard (FindPane.qml, TASK-0857): the filters are
// one Tab stop and the results another; a pill turned on or off is made anew in
// another place, the keyboard with it; its lists and fields; more results
// coming in under the keyboard; the From filter's mark stays on its person.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 620

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), englishText: x => x }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        x: 300; width: 360; height: 600
        sourceComponent: Item {
            property alias pane: pane
            Ost.FindPane {
                id: pane
                anchors.fill: parent
                chatId: "19:c"
                members: t.people
                onClosed: visible = false
                onJumpTo: hit => { t.jumps.push(hit.id); if (t.over) visible = false }
            }
        }
    }
    Rectangle { id: after; objectName: "after"; x: 700; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "FindPaneKeys"
        scene: top
        readonly property Ost.FindPane v: made.item ? made.item.pane : null
        readonly property var people: [{ mri: "8:orgid:ann", name: "Ann", mail: "ann@example.com" }, { mri: "8:orgid:bob", name: "Bob", mail: "bob@example.com" }, { mri: "8:orgid:bea", name: "Bea", mail: "bea@example.com" }]
        property var jumps: []
        /// The message opens over the pane, as in a window of its own.
        property bool over: false

        function message(id, days) { return { id: id, sender_name: "Ann", sender_mri: "8:orgid:ann", text: "plan " + id, time: new Date(2020, 5, 30 - (days || 0), 9, 0).toISOString() } }
        function file(id) { return Object.assign(message(id), { file_name: id + ".docx", file_type: "docx", url: "https://example.com/" + id }) }
        function answer(hits) {
            chatBackend.findJson = JSON.stringify({ key: v.key, hits: hits, total: hits.length, terms: ["plan"], loading: false, more: false })
            waitForRendering(v)
        }
        readonly property var some: ["a", "b", "c", "d", "e", "f", "g", "h"].map((id, i) => message(id, i))
        function search(hits) {
            v.runForTest("plan")
            answer(hits)
            v.focusField()
            onStop("Find in chat")
        }
        function init() {
            guard()
            over = false
            made.active = false
            made.active = true
            waitForRendering(v)
            chatBackend.mockCalls = []
            backend.mockCalls = []
            jumps = []
            before.forceActiveFocus()
        }
        /// On `name` of the result `id`, in sight ("" its own row).
        function onHit(id, name, why) {
            if (name) on(name, why)
            else tryVerify(() => { let p = focused(); while (p && !(p.modelData && p.modelData.id)) p = p.parent; return !!p && p.modelData.id === id }, 1000, (why ? why + ": " : "") + "on " + id)
            verify(outline(focused()).visible)
            if (!name) compare(focused().Accessible.role, Accessible.ListItem)
            let p = focused()
            while (p && !(p.modelData && p.modelData.id)) p = p.parent
            compare(p.modelData.id, id, why)
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 153 && y + focused().height <= 600 - 35, id + " in sight: " + y)
        }
        function toFilters() { tabs(["Close Find in chat"]); keyClick(Qt.Key_Tab); tabs(["Messages"]) }

        function test_tab_order() {
            toFilters()
            tabs(["This was helpful"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            search(some)
            tabs(["Clear", "Messages"])
            keyClick(Qt.Key_Tab)
            onHit("a")
            tabs(["This was helpful"])
            keyClick(Qt.Key_Right)
            on("Didn't help")
            keyClick(Qt.Key_Space)
            compare(backend.mockCalls.filter(c => c[0] === "requestFeedback").map(c => c[1]), ["problem"])
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_close_and_clear() {
            search(some)
            tabs(["Clear"])
            keyClick(Qt.Key_Space)
            onStop("Find in chat")
            compare(v.query, "")
            keyClick(Qt.Key_Backtab)
            on("Close Find in chat")
            keyClick(Qt.Key_Return)
            verify(!v.visible)
            onStop("after", "on after the pane")
        }

        function test_through_the_results() {
            search(some)
            keyClick(Qt.Key_Down)
            onHit("a")
            keyClick(Qt.Key_Down)
            onHit("b")
            keyClick(Qt.Key_End)
            onHit("h")
            keyClick(Qt.Key_Down)
            onHit("h")
            compare(jumps, [])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(jumps, ["h", "h"], "each once")
            onHit("h")
            keyClick(Qt.Key_Home)
            onHit("a")
            keyClick(Qt.Key_Up)
            onStop("Find in chat", "up from the first")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Escape)
            onStop("Find in chat")
        }

        function test_back_from_a_message() {
            over = true
            search(some)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            verify(!v.visible)
            v.visible = true
            v.focusField()
            onHit("b", "", "back on the result")
            v.focusField()
            onStop("Find in chat")
        }

        function test_more_results_come_in() {
            search(some)
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            onHit("b")
            answer([message("new")].concat(some))
            onHit("b", "", "the same one")
            answer(some.filter(h => h.id !== "b"))
            onHit("d", "", "gone: the one in its place")
            answer([])
            onStop("Find in chat", "none left")
            after.forceActiveFocus()
            answer(some)
            verify(after.activeFocus, "no focus taken from elsewhere")
        }

        function test_a_files_menu() {
            v.files = true
            search([file("one"), file("two")])
            keyClick(Qt.Key_Down)
            onHit("one")
            keyClick(Qt.Key_Right)
            onHit("one", "More options")
            keyClick(Qt.Key_Down)
            onHit("two", "More options")
            keyClick(Qt.Key_Return)
            on("Open in Browser")
            keyClick(Qt.Key_Escape)
            onHit("two", "More options")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(chatBackend.mockCalls.filter(c => c[0] === "findFileAction"), [["findFileAction", "download", "https://example.com/two"]])
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").length, 0, "not its row's too")
            onHit("two", "More options")
        }

        function test_a_pill_keeps_the_keyboard_in_its_new_place() {
            toFilters()
            keyClick(Qt.Key_Right); keyClick(Qt.Key_Right); keyClick(Qt.Key_Right); keyClick(Qt.Key_Right)
            on("Mentions")
            keyClick(Qt.Key_Right)
            on("Mentions", "the last")
            keyClick(Qt.Key_Space)
            compare(v.mentions, true)
            compare(v.chipKeys[0], "mentions")
            on("Mentions")
            keyClick(Qt.Key_Right)
            on("Clear")
            keyClick(Qt.Key_Right)
            on("Date filter")
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Backtab)
            on("Date filter", "back on the one left")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Return)
            compare(v.mentions, false)
            on("Mentions", "cleared")
            keyClick(Qt.Key_Left)
            on("Attachment")
        }

        function test_messages_or_files() {
            toFilters()
            keyClick(Qt.Key_Return)
            on("Messages", "its list, on the choice made")
            compare(focused().Accessible.role, Accessible.RadioButton)
            keyClick(Qt.Key_Down)
            on("Files")
            compare(v.files, false, "the arrows only move")
            keyClick(Qt.Key_Escape)
            on("Messages")
            compare(focused().Accessible.role, Accessible.Button)
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Space)
            compare(v.files, true)
            on("Files")
            keyClick(Qt.Key_End)
            on("File Type filter")
            keyClick(Qt.Key_Return)
            on("Excel")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.fileType, "images")
            on("File type Images selected")
        }

        function test_tab_out_of_messages_or_files() {
            // (Round d's KeysRadioMenu: Tab leaves the open list for the stop
            // after its chip, Shift+Tab goes back to the chip, Left or Right
            // closes it.)
            toFilters()
            keyClick(Qt.Key_Return)
            on("Messages", "its list")
            compare(focused().Accessible.role, Accessible.RadioButton)
            keyClick(Qt.Key_Tab)
            on("This was helpful", "Tab: on past the chips")
            keyClick(Qt.Key_Backtab)
            on("Messages")
            compare(focused().Accessible.role, Accessible.Button)
            keyClick(Qt.Key_Return)
            compare(focused().Accessible.role, Accessible.RadioButton)
            keyClick(Qt.Key_Backtab)
            on("Messages", "Shift+Tab: back on the chip")
            compare(focused().Accessible.role, Accessible.Button)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            on("Messages", "Right closes it")
            compare(focused().Accessible.role, Accessible.Button)
            compare(v.files, false)
        }
        function test_date() {
            toFilters()
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Today")
            keyClick(Qt.Key_Down)
            on("Yesterday")
            compare(v.dateKey, "")
            keyClick(Qt.Key_Escape)
            on("Date filter")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Space)
            compare(v.dateKey, "yesterday")
            on("Date Yesterday.")
            keyClick(Qt.Key_Return)
            on("Yesterday", "on the one chosen")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return); keyClick(Qt.Key_Left); keyClick(Qt.Key_Return)
            tryVerify(() => focused() && focused().empty === false, 1000, "a day picked, back on From")
            keyClick(Qt.Key_Tab)
            tabs(["Clear the Selected Date Range", "Apply the Selected Date Range"])
            keyClick(Qt.Key_Return)
            compare(v.dateKey, "custom")
            on("Date " + v.dateLabel() + ".")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Tab)
            tabs(["Clear the Selected Date Range"])
            keyClick(Qt.Key_Space)
            compare(v.dateKey, "")
            on("Date filter")
        }

        function test_from() {
            toFilters()
            keyClick(Qt.Key_Right); keyClick(Qt.Key_Right)
            on("From filter")
            keyClick(Qt.Key_Return)
            onStop("Filter by person")
            keyClick(Qt.Key_Return)
            compare(v.person, null, "nobody marked, nothing typed")
            keyClick(Qt.Key_Tab)
            on("From filter")
            keyClick(Qt.Key_Space)
            onStop("Filter by person")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.person.name, "Bob")
            on("From Bob")
            keyClick(Qt.Key_Return)
            keyClick("b")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            v.members = [people[0], people[2], people[1]]
            keyClick(Qt.Key_Return)
            compare(v.person.name, "Bea", "the one marked, not whoever took the row")
            on("From Bea")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            v.members = [people[1]]
            keyClick(Qt.Key_Return)
            compare(v.person.name, "Bea", "gone: Enter only marks the first")
            keyClick(Qt.Key_Return)
            compare(v.person.name, "Bob")
        }

        function test_a_long_from_list_scrolls_to_the_one_marked() {
            v.members = Array.from({ length: 30 }, (_, i) => ({ mri: "8:orgid:p" + i, name: "Person " + i, mail: "p" + i + "@example.com" }))
            toFilters()
            keyClick(Qt.Key_Right); keyClick(Qt.Key_Right)
            on("From filter")
            keyClick(Qt.Key_Return)
            onStop("Filter by person")
            for (let i = 0; i < 25; i++) keyClick(Qt.Key_Down)
            // (The field keeps the keyboard; its box's parent is the list's popup.)
            const box = focused().parent.parent
            const marked = []
            const go = it => {
                if (!it || !it.visible) return
                if (it.Accessible.role === Accessible.ListItem && it.Accessible.selected) marked.push(it)
                for (const c of it.children) go(c)
            }
            go(box)
            compare(marked.length, 1, "one row marked")
            compare(marked[0].Accessible.name, "Person 24 p24@example.com")
            waitForRendering(box)
            const y = marked[0].mapToItem(v, 0, 0).y
            verify(y >= 0 && y + marked[0].height <= v.height, "the one marked in sight, inside the pane: " + y)
            const b = box.mapToItem(v, 0, box.height).y
            verify(b <= v.height, "the list ends inside the pane: " + b)
            keyClick(Qt.Key_Return)
            compare(v.person.name, "Person 24")
        }
        function test_the_mouse_takes_no_focus() {
            v.runForTest("plan")
            answer(some)
            mouseClick(named(v, "Date filter")[0])
            const inside = name => named(v.Overlay.overlay, name)
            tryVerify(() => inside("Today").length === 1, 1000, "the list is open")
            compare(focused(), before)
            mouseClick(inside("Today")[0])
            compare(v.dateKey, "today")
            waitForRendering(v)
            mouseClick(named(v, "Messages")[0])
            tryVerify(() => inside("Files").length === 1)
            compare(focused(), before)
            mouseClick(inside("Files")[0])
            compare(v.files, true)
            compare(focused(), before)
        }
    }
}
