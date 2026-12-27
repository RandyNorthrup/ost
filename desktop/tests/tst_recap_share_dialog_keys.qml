// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Share recap access by keyboard (RecapShareDialog.qml, TASK-0857): the
// search box keeps the focus while Up and Down go through the people found,
// Enter adding one, Esc closing them; the people picked are one Tab stop;
// then the check box, Give access (once somebody is picked) and Close. Real
// key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.RecapShareDialog { id: dlg }

    KeyTestCase {
        name: "RecapShareDialogKeys"
        readonly property var ann: ({ object_id: "o1", name: "Person One", email: "one@example.com" })
        readonly property var bob: ({ object_id: "o2", name: "Person Two", email: "two@example.com" })
        readonly property var cat: ({ object_id: "o3", name: "Person Three", email: "three@example.com" })

        function start() {
            opener.forceActiveFocus()
            dlg.openFor({ id: "r", start_ms: 0, end_ms: 3600000 })
            tryVerify(() => dlg.opened)
            onStop("Share access with", "it opens on the search box")
            backend.mockCalls = []
        }
        function cleanup() { guarded(); dlg.close(); tryVerify(() => !dlg.visible) }
        function found(people) { backend.eventsReply(dlg.tag + "people", JSON.stringify(people)) }
        function search(people) { for (const c of "per") keyClick(c); found(people) }
        function rows() { return named(dlg.contentItem, "Person One").concat(named(dlg.contentItem, "Person Two"), named(dlg.contentItem, "Person Three")).filter(r => r.Accessible.role === Accessible.ListItem) }
        /// This many people found are shown (the list makes its rows as it is laid out).
        function shown(n, why) { tryVerify(() => rows().length === n, 1000, (why || "") + " " + n + " rows") }
        /// The row Up and Down are on, with its outline ("": none).
        function marked(name, why) {
            tryVerify(() => rows().filter(r => r.Accessible.selected).map(r => r.Accessible.name).join() === name, 1000, "marked: " + name + " " + (why || ""))
            for (const r of rows()) compare(outline(r).visible, r.Accessible.selected)
        }
        function names() { return dlg.picked.map(p => p.name) }
        function shares() { return backend.mockCalls.filter(c => c[0] === "eventsRequest" && c[1] === "recapShare") }
        function pickAll() {
            for (const p of [ann, bob, cat]) { search([p]); keyClick(Qt.Key_Down); keyClick(Qt.Key_Return) }
            compare(names(), ["Person One", "Person Two", "Person Three"])
        }

        function test_tab_order() {
            start()
            tabs(["Notify them in chat", "Close"])
            keyClick(Qt.Key_Tab)
            onStop("Share access with", "nobody picked: no other stop")
            pickAll()
            tabs(["Notify them in chat", "Give access", "Close", "Remove"])
            compare(focused().Accessible.description, "Person One")
            keyClick(Qt.Key_Tab)
            onStop("Share access with")
            keyClick(Qt.Key_Backtab)
            on("Remove")
        }
        function test_the_people_found() {
            start()
            search([ann, bob, cat])
            shown(3)
            marked("")
            keyClick(Qt.Key_Return)
            compare(names(), [], "Enter adds nobody that isn't marked")
            keyClick(Qt.Key_Down)
            marked("Person One")
            keyClick(Qt.Key_Down)
            marked("Person Two")
            onStop("Share access with", "the box keeps the focus")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            marked("Person Three", "round")
            keyClick(Qt.Key_Return)
            compare(names(), ["Person Three"])
            onStop("Share access with")
            compare(focused().text, "")
        }
        // Others come in: the mark stays with its person, and goes with them;
        // then Enter marks the first, announced, and only a second Enter adds
        // them (mark_key.mjs, TASK-1272).
        function test_the_mark_follows_its_person() {
            start()
            search([ann, bob])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            marked("Person Two")
            found([bob, cat])
            marked("Person Two")
            found([ann, cat])
            marked("")
            keyClick(Qt.Key_Return)
            compare(names(), [], "not whoever took their row")
            marked("Person One", "Enter marks the first")
            found([cat, ann])
            marked("Person One", "and the mark follows them too")
            keyClick(Qt.Key_Return)
            compare(names(), ["Person One"])
        }
        function test_escape_closes_the_people_found_first() {
            start()
            search([ann, bob])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Escape)
            shown(0)
            compare(dlg.opened, true)
            keyClick(Qt.Key_Return)
            compare(names(), [], "nor does Enter add one unseen")
            keyClick(Qt.Key_Down)
            shown(2, "Down shows them again")
            tabs(["Notify them in chat"])
            shown(0, "Tab closes them: they lie over the check box")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dlg.visible)
            onStop("opener", "the focus back where it was")
        }
        function test_taking_people_out() {
            start()
            pickAll()
            keyClick(Qt.Key_Backtab)
            on("Remove")
            compare(focused().Accessible.description, "Person One")
            keyClick(Qt.Key_Right)
            compare(focused().Accessible.description, "Person Two")
            keyClick(Qt.Key_Return)
            compare(names(), ["Person One", "Person Three"])
            on("Remove", "on to the next one")
            compare(focused().Accessible.description, "Person Three")
            keyClick(Qt.Key_Space)
            compare(names(), ["Person One"])
            on("Remove", "the last one gone: the one before it")
            keyClick(Qt.Key_Space)
            compare(names(), [])
            onStop("Share access with", "nobody left: the box")
        }
        function test_give_access_once() {
            start()
            search([ann])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tabs(["Notify them in chat", "Give access"])
            keyClick(Qt.Key_Return)
            compare(shares().length, 1)
            keyClick(Qt.Key_Space)
            compare(shares().length, 1, "not while it is sent")
            on("Give access", "it keeps the focus")
            backend.eventsReply(dlg.tag + "share", JSON.stringify({ error: "Not now" }))
            keyClick(Qt.Key_Space)
            compare(shares().length, 2)
            const sent = JSON.parse(shares()[1][3])
            compare(sent.people, ["o1"])
            compare(sent.notify, true)
            backend.eventsReply(dlg.tag + "share", JSON.stringify({ given: ["o1"] }))
            tryVerify(() => !dlg.visible)
            onStop("opener")
        }
        function test_notify_shows_what_is_sent_when_opened_anew() {
            start()
            tabs(["Notify them in chat"])
            keyClick(Qt.Key_Space)
            compare(dlg.notify, false)
            compare(focused().checked, false)
            tabs(["Close"])
            keyClick(Qt.Key_Return)
            tryVerify(() => !dlg.visible)
            start()
            compare(dlg.notify, true)
            compare(named(dlg.contentItem, "Notify them in chat")[0].checked, true)
        }
        function test_the_mouse_still_picks() {
            start()
            search([ann, bob])
            shown(2)
            mouseClick(rows()[1])
            compare(names(), ["Person Two"])
            shown(0)
            waitForRendering(dlg.contentItem)
            mouseClick(named(dlg.contentItem, "Remove")[0])
            compare(names(), [])
            mouseClick(named(dlg.contentItem, "Close")[0])
            tryVerify(() => !dlg.visible)
        }
    }
}
