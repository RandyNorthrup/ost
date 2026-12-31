// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The small call window opens in the corner of the call window's monitor,
// also where Qt gives each monitor the whole desktop's size (X11 with
// several), and it's brought back there when it lies on none. Outside all
// monitors, OST could crash with Qt 6.10 when one was unplugged. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ shareGate: JSON.stringify({ enabled: true, tip: "" }), ubarArrange: JSON.stringify({ bar: ["MicrophoneButton"], end: [], overflowed: [], more: [], disabled: {}, movable: [] }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    Component { id: calls; Ost.CallWindow {} }

    TestCase {
        name: "CompactCallMonitor"
        when: windowShown

        /// 1600x900 on the left, 1920x1080 on the right, as Qt gives them.
        readonly property var leftOne: ({ virtualX: 0, virtualY: 0, width: 1600, height: 900, desktopAvailableWidth: 3520, desktopAvailableHeight: 1080 })
        readonly property var rightOne: ({ virtualX: 1600, virtualY: 0, width: 1920, height: 1080, desktopAvailableWidth: 3520, desktopAvailableHeight: 1080 })
        /// The left one alone, 40 px of it a panel's.
        readonly property var alone: ({ virtualX: 0, virtualY: 0, width: 1600, height: 900, desktopAvailableWidth: 1600, desktopAvailableHeight: 860 })

        function call() {
            const w = createTemporaryObject(calls, top, { state: "connected" })
            verify(w)
            return w
        }
        function place(cw) { return [cw.x, cw.y] }

        function test_the_monitor_is_the_call_windows() {
            const w = call(), monitor = w.compactViewForTest().monitor
            verify(monitor, "a monitor")
            compare([monitor.name, monitor.width], [w.screen.name, w.screen.width])
        }
        function test_in_that_monitors_corner() {
            const cw = call().compactViewForTest()
            cw.monitor = rightOne
            compare(place(cw), [2992, 797])
            cw.monitor = leftOne
            compare(place(cw), [1072, 617])
            cw.monitor = alone
            compare(place(cw), [1072, 577])
        }
        function test_brought_back_when_it_lies_on_none() {
            const cw = call().compactViewForTest()
            cw.monitor = rightOne
            cw.x = 100; cw.y = 120
            cw.bringBack()
            compare(place(cw), [100, 120], "on a monitor: it stays")
            cw.x = 9000
            cw.bringBack()
            compare(place(cw), [2992, 797], "on none")
        }
    }
}
