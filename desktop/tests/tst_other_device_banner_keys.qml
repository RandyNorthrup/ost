// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The "on another device" banner by keyboard (OtherDeviceBanner.qml,
// TASK-0857): Join call and Close are a Tab stop each; Close shows the next
// call and keeps the focus, and with none left the keyboard goes on after the
// banner. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 200

    Ost.Theme { id: theme }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    Backend { id: backend; hasCredentials: true }
    CallBackend { id: callBackend }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 60; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        width: top.width
        sourceComponent: Ost.OtherDeviceBanner { onJoinCall: c => t.joined.push(c.id) }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 60; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "OtherDeviceBannerKeys"
        scene: top
        property var joined: []
        property var calls: []

        function show() { callBackend.otherDeviceCallJson = calls.length ? JSON.stringify(calls[0]) : "" }
        function init() {
            failOnWarning(faults)
            joined = []
            calls = [{ id: "c1", thread: "19:meeting_a@thread.v2", participants: [] }, { id: "c2", thread: "19:meeting_b@thread.v2", participants: [] }]
            callBackend.mockReturns = ({ dismissOtherDeviceCall: id => { t.calls = t.calls.filter(c => c.id !== id); t.show() } })
            show()
            verify(made.item.visible)
            before.forceActiveFocus()
        }

        function test_two_stops() {
            tabs(["Join call", "Close"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Close")
            keyClick(Qt.Key_Backtab)
            on("Join call")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_close_one_call_at_a_time() {
            tabs(["Join call", "Close"])
            keyClick(Qt.Key_Return)
            compare(calls.map(c => c.id), ["c2"], "once")
            on("Close", "the next call, the same button")
            keyClick(Qt.Key_Space)
            compare(calls.length, 0)
            compare(made.item.visible, false)
            onStop("after", "the banner went: on after it")
            compare(joined, [])
        }

        function test_join_goes_on_after_the_banner() {
            calls = calls.slice(0, 1)
            tabs(["Join call"])
            keyClick(Qt.Key_Space)
            compare(joined, ["c1"])
            onStop("after")
        }

        function test_a_banner_that_goes_leaves_a_focus_elsewhere() {
            calls = []
            show()
            wait(0)
            verify(before.activeFocus)
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(made.item, "Close")[0])
            compare(calls.map(c => c.id), ["c2"])
            verify(before.activeFocus)
        }
    }
}
