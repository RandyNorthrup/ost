// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The quoted-reply card by keyboard (QuoteCard.qml, TASK-0857): in a message
// it is a Tab stop that goes to the quoted message; in the compose box its
// Remove Reference is one; the report dialog's does nothing and is none.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 300

    Ost.Theme { id: theme }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: before; objectName: "before"; y: 200; width: 20; height: 20; activeFocusOnTab: true }
    Ost.QuoteCard {
        id: card
        onActivated: t.asked.push("go")
        onDismissed: t.asked.push("remove")
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 200; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "QuoteCardKeys"
        scene: top
        property var asked: []

        function init() {
            failOnWarning(faults)
            asked = []
            card.quote = { message_id: "1700000000000", sender_name: "Ann", preview: "The quoted text" }
            before.forceActiveFocus()
        }

        function test_in_a_message() {
            card.inMessage = true
            card.dismissable = false
            keyClick(Qt.Key_Tab)
            verify(card.activeFocus)
            on(String(card.Accessible.name))
            verify(focusName().indexOf("Ann") >= 0 && focusName().indexOf("The quoted text") >= 0, focusName())
            compare(card.Accessible.role, Accessible.Button)
            keyClick(Qt.Key_Return)
            compare(asked, ["go"])
            keyClick(Qt.Key_Space)
            compare(asked, ["go", "go"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            verify(card.activeFocus)
        }

        function test_in_the_compose_box() {
            card.inMessage = false
            card.dismissable = true
            tabs(["Remove Reference"])
            keyClick(Qt.Key_Space)
            compare(asked, ["remove"])
            keyClick(Qt.Key_Enter)
            compare(asked, ["remove", "remove"])
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_in_the_report_dialog() {
            card.inMessage = false
            card.dismissable = false
            compare(card.Accessible.role, Accessible.Grouping)
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_the_mouse_takes_no_focus() {
            card.inMessage = false
            card.dismissable = true
            mouseClick(named(card, "Remove Reference")[0])
            compare(asked, ["remove"])
            verify(before.activeFocus)
        }
    }
}
