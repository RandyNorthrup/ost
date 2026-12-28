// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Room mode's home by keyboard (RoomHome.qml, TASK-0857): the cast icon, the
// calendar's Join buttons as one Tab stop with Up / Down, and the ringing
// invitation's Decline and Accept; the focus stays on a meeting's Join
// while the clock ticks and while other meetings come and go. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1280
    height: 720

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    Component.onCompleted: Backends.core = backend
    // A Tab stop, the page, a Tab stop.
    Component {
        id: hostC
        Item {
            property alias before: beforeStop
            property alias home: room
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.RoomHome {
                id: room
                property var log: []
                width: 1280; height: 700
                roomName: "Room A"
                onAccept: log = log.concat(["accept"])
                onDecline: log = log.concat(["decline"])
                onJoin: (url, title) => log = log.concat(["join " + title])
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "RoomHomeKeys"
        when: windowShown

        function init() { failOnWarning(/Error|undefined|Cannot/) }
        /// Meetings that all run now, an hour apart in their end.
        function meeting(title, hours, url) {
            const now = Date.now()
            return { subject: title, organizer: "Someone", join_url: url === undefined ? "https://example.com/" + title : url,
                     start_utc: new Date(now - 3600000 + hours * 1000).toISOString(), end_utc: new Date(now + hours * 3600000).toISOString() }
        }
        function make(events) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.home.events = events
            waitForRendering(h.home)
            h.before.forceActiveFocus()
            return h.home
        }
        function focused() { return top.Window.activeFocusItem }
        function on(name, about) {
            const a = focused()
            compare(String(a.Accessible.name) || a.objectName, name)
            if (about !== undefined) compare(a.Accessible.description, about)
            if (a.Accessible.name) verify(ringOf(a), "its outline shows")
        }
        function ringOf(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// Tab from the stop before the page to its first Join.
        function toJoins() {
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
        }

        function test_tab_through_and_arrows_join_once() {
            const h = make([meeting("One", 1), meeting("NoLink", 2, ""), meeting("Three", 3)])
            keyClick(Qt.Key_Tab)
            on("Cast to this room with: Teams Cast")
            const tip = findChild(h, "meeting-room-cast-tooltip")
            keyClick(Qt.Key_Return)
            verify(tip.visible, "Enter shows the cast tooltip")
            keyClick(Qt.Key_Escape)
            verify(!tip.visible, "Esc hides it")
            keyClick(Qt.Key_Space)
            verify(tip.visible, "Space shows it")
            keyClick(Qt.Key_Space)
            verify(!tip.visible)
            keyClick(Qt.Key_Tab)
            on("Join", "One")
            keyClick(Qt.Key_Down)
            on("Join", "Three")
            keyClick(Qt.Key_Down)
            on("Join", "Three")
            keyClick(Qt.Key_Return)
            compare(h.log, ["join Three"])
            keyClick(Qt.Key_Home)
            on("Join", "One")
            keyClick(Qt.Key_Space)
            compare(h.log, ["join Three", "join One"])
            keyClick(Qt.Key_End)
            on("Join", "Three")
            keyClick(Qt.Key_Tab)
            on("after")
            keyClick(Qt.Key_Backtab)
            on("Join", "Three")
            keyClick(Qt.Key_Backtab)
            on("Cast to this room with: Teams Cast")
        }

        // The clock's tick makes `today` anew: the focus stays, and the
        // cards aren't made again.
        function test_the_clock_keeps_the_focus() {
            const h = make([meeting("One", 1), meeting("Two", 2)])
            toJoins()
            keyClick(Qt.Key_Down)
            const was = focused()
            on("Join", "Two")
            h.now = new Date(h.now.getTime() + 1000)
            verify(focused() === was, "the same button")
            on("Join", "Two")
        }

        // Another meeting goes: the focus stays on the same meeting; its own
        // goes: the cast icon, never another meeting's Join.
        function test_a_meeting_that_goes_hands_the_focus_on() {
            const one = meeting("One", 1), two = meeting("Two", 2), three = meeting("Three", 3)
            const h = make([one, two, three])
            toJoins()
            keyClick(Qt.Key_Down)
            on("Join", "Two")
            h.events = [two, three]
            on("Join", "Two")
            h.events = [three]
            on("Cast to this room with: Teams Cast")
            keyClick(Qt.Key_Return)
            compare(h.log, [], "Enter joins no other meeting")
            keyClick(Qt.Key_Escape)
            keyClick(Qt.Key_Tab)
            on("Join", "Three")
            keyClick(Qt.Key_Return)
            compare(h.log, ["join Three"])
            h.events = []
            on("Cast to this room with: Teams Cast")
        }
        function test_no_join_is_no_tab_stop() {
            make([meeting("NoLink", 1, "")])
            toJoins()
            on("after")
        }

        function test_the_invitation_by_keys_and_the_focus_back() {
            const h = make([meeting("One", 1)])
            toJoins()
            on("Join", "One")
            h.ringing = true
            on("Join", "One")
            keyClick(Qt.Key_Tab)
            on("Decline")
            keyClick(Qt.Key_Tab)
            on("Accept")
            keyClick(Qt.Key_Return)
            compare(h.log, ["accept"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Space)
            compare(h.log, ["accept", "decline"])
            h.ringing = false
            on("Join", "One")
        }
    }
}
