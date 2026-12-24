// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The in-app toast's time (ToastTimer.qml, TASK-1022): until the window is
// first shown (OST started in the tray), a toast keeps its whole time; one
// shown with the window up, or hidden again later, runs at once.
Item {
    id: top
    width: 100
    height: 100

    Ost.ToastTimer {
        id: clock
        shown: false
        property int fired: 0
        onTriggered: fired++
    }

    TestCase {
        name: "ToastTimer"

        function init() {
            clock.stop()
            clock.pending = false
            clock.fired = 0
            // As at start: the window not shown yet in this run.
            clock.shown = false
            clock.everShown = false
        }

        function test_a_hidden_windows_toast_waits_for_the_window() {
            verify(!clock.everShown)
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

        function test_once_shown_a_hidden_windows_toast_runs_at_once() {
            clock.shown = true
            clock.shown = false
            verify(clock.everShown)
            clock.begin(100)
            verify(clock.running, "hidden again later, its time runs")
            verify(!clock.pending)
            tryCompare(clock, "fired", 1, 2000)
        }
    }
}
