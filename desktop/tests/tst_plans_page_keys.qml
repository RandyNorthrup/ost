// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Plans and upgrades by keyboard (PlansPage.qml, TASK-0857): Upgrade and
// Verify subscription are a Tab stop each, pressed once by Enter or Space.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: { Backends.core = backend; made.active = true }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 20; width: 962
        sourceComponent: Ost.PlansPage {
            onUpgrade: t.asked.push("upgrade")
            onVerify: t.asked.push("verify")
        }
    }
    Rectangle { id: after; objectName: "after"; x: 40; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "PlansPageKeys"
        scene: top
        property var asked: []

        function init() {
            failOnWarning(faults)
            asked = []
            before.forceActiveFocus()
        }

        function test_two_stops_each_pressed_once() {
            tabs(["Upgrade"])
            keyClick(Qt.Key_Return)
            compare(asked, ["upgrade"])
            keyClick(Qt.Key_Space)
            compare(asked, ["upgrade", "upgrade"])
            tabs(["Verify subscription"])
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Enter)
            compare(asked, ["upgrade", "upgrade", "verify", "verify"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Verify subscription")
            keyClick(Qt.Key_Backtab)
            on("Upgrade")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_the_mouse_takes_no_focus() {
            const b = named(made.item, "Upgrade")
            compare(b.length, 1, "said once")
            mouseClick(b[0])
            compare(asked, ["upgrade"])
            verify(before.activeFocus)
        }
    }
}
