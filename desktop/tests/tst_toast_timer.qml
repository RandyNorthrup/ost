// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The in-app toast's time (ToastTimer.qml, TASK-1022): a toast shown while
// the window is hidden (OST started in the tray) keeps its whole time until
// the window is shown; one shown with the window up runs at once.
Item {
    id: top
    width: 100
    height: 100

    Ost.ToastTimer {
        id: clock
        property int fired: 0
        onTriggered: fired++
    }

    TestCase {
        name: "ToastTimer"

        function init() {
            clock.stop()
            clock.pending = false
            clock.fired = 0
        }

        function test_a_hidden_windows_toast_waits_for_the_window() {
            clock.shown = false
            clock.begin(100)
            wait(400)
            compare(clock.fired, 0, "no time ran while the window was hidden")
            verify(clock.pending)
            clock.shown = true
            const shownAt = Date.now()
            tryCompare(clock, "fired", 1, 2000)
            verify(Date.now() - shownAt >= 90, "its whole time ran after the window was shown")
        }

        function test_a_shown_windows_toast_runs_at_once() {
            clock.shown = true
            clock.begin(100)
            verify(clock.running)
            tryCompare(clock, "fired", 1, 2000)
            compare(clock.interval, 100)
        }
    }
}
