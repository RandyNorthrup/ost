// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A channel meeting's card by keyboard (ScheduledMeetingCard.qml, TASK-0857):
// the banner, More options and Join are a Tab stop each and act on their own;
// More options' menu opens on its row and gives the focus back; cancelled
// under the keyboard, the banner keeps it and nothing acts. Real key events,
// offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 300

    Ost.Theme { id: theme }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: before; objectName: "before"; y: 200; width: 20; height: 20; activeFocusOnTab: true }
    Ost.ScheduledMeetingCard {
        id: card
        width: 600; height: implicitHeight
        onJoin: t.asked.push("join")
        onOpenDetails: t.asked.push("details")
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 200; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ScheduledMeetingCardKeys"
        scene: top
        property var asked: []

        function meeting(cancelled) { return { title: "Planning", start: "2026-11-19T06:00:00Z", cancelled: cancelled } }
        function onCard(why) {
            tryVerify(() => card.activeFocus, 1000, why)
            verify(outline(card).visible, "the card shows the focus outline")
            verify(focusName().indexOf("Planning") >= 0, focusName())
        }
        function init() {
            failOnWarning(faults)
            before.forceActiveFocus()
            card.meeting = meeting(false)
            asked = []
        }

        function test_three_stops_each_its_own_action() {
            keyClick(Qt.Key_Tab)
            onCard()
            compare(card.Accessible.role, Accessible.Button)
            keyClick(Qt.Key_Return)
            compare(asked, ["details"])
            keyClick(Qt.Key_Space)
            compare(asked, ["details", "details"])
            tabs(["More options", "Join meeting"])
            asked = []
            keyClick(Qt.Key_Space)
            compare(asked, ["join"], "Join alone, not the card under it")
            keyClick(Qt.Key_Enter)
            compare(asked, ["join", "join"])
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_more_options() {
            keyClick(Qt.Key_Tab)
            tabs(["More options"])
            keyClick(Qt.Key_Return)
            onStop("View meeting details", "the menu, on its row")
            keyClick(Qt.Key_Escape)
            on("More options")
            compare(asked, [])
            keyClick(Qt.Key_Space)
            onStop("View meeting details")
            keyClick(Qt.Key_Return)
            compare(asked, ["details"], "once")
            on("More options")
        }

        function test_cancelled() {
            card.meeting = meeting(true)
            keyClick(Qt.Key_Tab)
            onStop("after", "nothing to press, no stop")
        }

        function test_cancelled_under_the_keyboard() {
            keyClick(Qt.Key_Tab)
            tabs(["More options", "Join meeting"])
            card.meeting = meeting(true)
            onCard("its button went")
            keyClick(Qt.Key_Return)
            compare(asked, [])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            onStop("before", "left, it is no stop any more")
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(card, "Join meeting")[0])
            compare(asked, ["join"])
            mouseClick(card, 100, 30)
            compare(asked, ["join", "details"])
            verify(before.activeFocus)
        }
    }
}
