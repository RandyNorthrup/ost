// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The compact profile card by keyboard (HoverCard.qml, TASK-0857): hovering a
// person opens it and moves no focus. From its quick message, clicked, Tab goes
// round the card: its actions and its direct reports are one stop each, with
// the arrows along them, the rest one apiece. It stays open while the keyboard
// goes through it, and closed gives the focus back to where it was. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Rectangle { id: face; objectName: "face"; x: 40; y: 40; width: 32; height: 32 }
    // The full card, as far as the compact one uses it.
    QtObject {
        id: bigCard
        property string tab: ""
        property var shown: []
        function show(who) { shown = shown.concat([who]) }
        function availabilityLine() { return "Available" }
        function presenceLine() { return "Available" }
        function workHoursOf() { return "" }
        function localTimeOf() { return "" }
    }
    Loader {
        id: made
        active: false
        sourceComponent: Ost.HoverCard { fullCard: bigCard }
    }

    KeyTestCase {
        id: t
        name: "HoverCardKeys"
        scene: top
        readonly property var v: made.item
        property var asked: []
        Connections {
            target: t.v
            function onStartChat(mri) { t.asked = t.asked.concat([["chat", mri]]) }
            function onStartCall(mri, name, video) { t.asked = t.asked.concat([[video ? "video" : "call", mri]]) }
            function onQuickMessage(mri, name, text) { t.asked = t.asked.concat([["message", text]]) }
        }
        readonly property string ann: "8:orgid:ann"
        function person(directs) {
            return { id: "ann", displayName: "Ann", mail: "ann@example.com", presence: { availability: "Available" },
                     org: { managers: [], directs: directs || [{ name: "Bo", mri: "8:orgid:bo" }, { name: "Cy", mri: "8:orgid:cy" }] } }
        }
        function init() {
            // (Presence.qml is a singleton only in the app's own module.)
            guard(new RegExp("^(?![\\s\\S]*Presence)[\\s\\S]*(" + faults.source + ")"))
            made.active = false
            made.active = true
            mouseMove(top, 700, 650)
            before.forceActiveFocus()
            backend.mockCalls = []
            bigCard.shown = []
            bigCard.tab = ""
            asked = []
            v.showCardForTest(person(), face)
            tryVerify(() => v.opened)
        }
        function cleanup() { v.close(); guarded() }
        readonly property string chat: "Start a chat with Ann"
        readonly property string org: "Navigate to Ann's org chart"
        function calls(name) { return backend.mockCalls.filter(c => c[0] === name).map(c => c[1]) }
        function closed() { tryVerify(() => !v.opened) }
        /// Into the card: a click in its message box, then Tab.
        function enter() {
            mouseMove(v.contentItem, 80, 180)
            tryVerify(() => v.hovered)
            mouseClick(v.contentItem, 80, 180)
            onStop("Send a quick message")
        }
        readonly property var stops: ["Send", "Profile", "ann@example.com", "Copy email", "Show more", "Direct reports (2)", "Bo", "Show organization"]

        function test_order() {
            compare(focusName(), "before", "opening moves no focus")
            enter()
            tabs(stops.concat([chat]))
            keyClick(Qt.Key_Tab)
            onStop("Send a quick message")
            keyClick(Qt.Key_Backtab)
            on(chat)
            keyClick(Qt.Key_Backtab)
            on("Show organization")
            keyClick(Qt.Key_Backtab)
            on("Bo")
            keyClick(Qt.Key_Right)
            on("Cy")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Backtab)
            on("Cy", "the one left")
        }

        function test_actions() {
            enter()
            keyClick(Qt.Key_Backtab)
            on(chat)
            keyClick(Qt.Key_Right)
            on(org)
            keyClick(Qt.Key_End)
            on("Find LinkedIn profile for Ann")
            keyClick(Qt.Key_Right)
            on("Find LinkedIn profile for Ann", "stops at the end")
            keyClick(Qt.Key_Left)
            on("Start an audio call with Ann")
            compare(asked, [], "the arrows press nothing")
            keyClick(Qt.Key_Return)
            compare(asked, [["call", ann]])
            closed()
            onStop("before", "back where it was")
        }

        function test_quick_message_and_send() {
            enter()
            tabs(["Send"])
            keyClick(Qt.Key_Return)
            compare(asked, [], "nothing to send")
            verify(v.opened)
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_H)
            keyClick(Qt.Key_I)
            keyClick(Qt.Key_Tab)
            on("Send")
            keyClick(Qt.Key_Space)
            compare(asked, [["message", "hi"]])
            closed()
            onStop("before")
        }

        function test_links_once_each() {
            enter()
            tabs(["Send", "Profile", "ann@example.com"])
            keyClick(Qt.Key_Return)
            compare(calls("openExternal"), ["mailto:ann@example.com"])
            tabs(["Copy email"])
            keyClick(Qt.Key_Space)
            compare(calls("copyText"), ["ann@example.com"])
            compare(calls("openExternal").length, 1, "Copy isn't the address's too")
            tabs(["Show more"])
            keyClick(Qt.Key_Return)
            compare(bigCard.shown, [ann])
            compare(bigCard.tab, "profile")
            closed()
        }

        function test_direct_reports() {
            enter()
            tabs(stops.slice(0, 7))
            keyClick(Qt.Key_Right)
            on("Cy")
            v.cardForTest = person([{ name: "Bo", mri: "8:orgid:bo" }, { name: "Cy", mri: "8:orgid:cy" }, { name: "Di", mri: "8:orgid:di" }])
            on("Cy", "their data came in again")
            keyClick(Qt.Key_Space)
            compare(bigCard.shown, ["8:orgid:cy"])
        }

        function test_escape_gives_the_focus_back() {
            enter()
            tabs(["Send"])
            keyClick(Qt.Key_Escape)
            closed()
            onStop("before")
        }

        /// The pointer leaves the card.
        function leave() {
            mouseMove(top, 700, 650)
            tryVerify(() => !v.hovered)
        }

        function test_stays_open_for_the_keyboard() {
            enter()
            tabs(["Send"])
            leave()
            tryVerify(() => !v.closingForTest)
            verify(v.opened, "the keyboard goes through it")
            keyClick(Qt.Key_Backtab)
            onStop("Send a quick message")
            mouseMove(v.contentItem, 80, 180)
            tryVerify(() => v.hovered)
            leave()
            tryVerify(() => !v.closingForTest)
            verify(v.opened, "in the message box too, by now")
            before.forceActiveFocus()
            closed()
        }

        function test_closes_for_the_mouse_as_before() {
            enter()
            leave()
            closed()
            compare(focusName(), "before")
        }

        function test_scrolls_to_the_focus() {
            v.height = 220
            enter()
            tabs(stops)
            const y = focused().mapToItem(v.contentItem, 0, 0).y
            verify(y >= 0 && y + focused().height <= v.contentItem.height, "in sight")
        }
    }
}
