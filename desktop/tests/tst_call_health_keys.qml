// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "../qml" as Ost

// Call health by keyboard (CallHealthPane.qml, TASK-0857): Back, Close, a
// card's help and its button are a Tab stop each; a page's metrics are one,
// Up and Down along their help, which shows while it has the focus; a page
// opened puts the keyboard on Back, and Back on the button that opened it.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 420
    height: 700

    Ost.Theme { id: theme }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 670; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        width: 360; height: 600
        sourceComponent: Ost.CallHealthPane { onClosed: t.asked.push("closed"); onRefresh: t.asked.push("refresh") }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 670; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "CallHealthPaneKeys"
        scene: top
        readonly property Ost.CallHealthPane v: made.item as Ost.CallHealthPane
        property var asked: []

        function more(what) { return "View more " + what + " data" }
        /// The microphone off (its card has a help button), the rest on.
        function health(rtt) { return { values: { "network-send-rtt-avg": { value: rtt, enabled: true }, "audio-send-bps": { value: "", enabled: false } } } }
        function init() {
            failOnWarning(faults)
            made.active = false
            made.active = true
            v.health = health("20 ms")
            waitForRendering(v)
            asked = []
            before.forceActiveFocus()
        }

        function test_the_first_page() {
            tabs(["Close call health pane", more("network"), v.micOff, more("audio"), more("video"), more("screen sharing")])
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 61 && y + focused().height <= v.height, "scrolled along: " + y)
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_a_page_and_back() {
            tabs(["Close call health pane", more("network"), v.micOff, more("audio")])
            asked = []
            keyClick(Qt.Key_Return)
            compare(v.page, "Audio")
            compare(asked, ["refresh"], "opened once")
            on("Go back to call health root panel")
            tabs(["Close call health pane"])
            keyClick(Qt.Key_Tab)
            compare(String(focused().Accessible.description), "Sent bitrate: --")
            verify(outline(focused()).visible)
            tryVerify(() => focused().ToolTip.visible, 1000, "its help shows")
            keyClick(Qt.Key_Down)
            compare(String(focused().Accessible.description), "Sent packets: --")
            keyClick(Qt.Key_End)
            compare(String(focused().Accessible.description), "Received codec: --")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 61 && y + focused().height <= v.height, "scrolled along: " + y)
            v.health = health("30 ms")
            compare(String(focused().Accessible.description), "Received codec: --", "new values, the same metric")
            keyClick(Qt.Key_Tab)
            onStop("after", "the metrics are one stop")
            keyClick(Qt.Key_Backtab)
            compare(String(focused().Accessible.description), "Received codec: --", "the one left")
            keyClick(Qt.Key_Backtab)
            on("Close call health pane")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Space)
            compare(v.page, "")
            on(more("audio"), "the button that opened it")
        }

        function test_close() {
            tabs(["Close call health pane"])
            keyClick(Qt.Key_Space)
            compare(asked, ["closed"])
            v.visible = false
            onStop("after", "the pane went: on after it")
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(v, more("network"))[0])
            compare(v.page, "Network")
            wait(0)
            verify(before.activeFocus)
        }
    }
}
