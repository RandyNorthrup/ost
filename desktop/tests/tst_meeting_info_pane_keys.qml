// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Meeting info pane by keyboard (MeetingInfoPane.qml, TASK-0857): Hide,
// the two numbers, Get local numbers and Copy join info are Tab stops in
// reading order, pressed once by Enter or Space, with Fluent's outline, and
// scrolled into view. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    Component.onCompleted: Backends.core = backend
    // A Tab stop, the pane, a Tab stop.
    Component {
        id: hostC
        Item {
            property alias before: beforeStop
            property alias pane: infoPane
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.MeetingInfoPane {
                id: infoPane
                property var log: []
                width: 360; height: 600
                onClosed: log = log.concat(["closed"])
                onCopyJoinInfo: log = log.concat(["copy"])
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "MeetingInfoPaneKeys"
        when: windowShown

        readonly property var info: ({ title: "Planning", hours: "3:00 PM - 3:30 PM", schedule: "", location: "", body: "", canCopy: true,
            dial: { toll: "+1 555-0100", tollAria: "Toll number", tollFree: "+1 555-0101", tollFreeAria: "Toll-free number", localNumbersUrl: "https://example.com/numbers", conferenceText: "Conference ID: 000" } })
        function init() { failOnWarning(/Error|undefined|Cannot/); backend.mockCalls = [] }
        function make(props) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            for (const k in props) h.pane[k] = props[k]
            waitForRendering(h.pane)
            // (Opened while the stop before it has the focus.)
            h.pane.visible = false
            h.before.forceActiveFocus()
            h.pane.visible = true
            return h.pane
        }
        // Closed by keys: back on what had the focus as the pane opened, not
        // on the stop that comes before the pane (in a call that may be one
        // to leave with).
        function test_closed_the_focus_is_back_on_the_opener() {
            const p = make({ info: info })
            const opener = Array.from(p.parent.children).find(c => c.objectName === "after")
            p.visible = false
            opener.forceActiveFocus()
            p.visible = true
            p.parent.before.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(focusedIn(p), "in the pane")
            p.visible = false
            on("after")
        }
        function focusedIn(p) { let i = top.Window.activeFocusItem; while (i && i !== p) i = i.parent; return i === p }
        function on(name) {
            const a = top.Window.activeFocusItem
            compare(String(a.Accessible.name) || a.objectName, name)
            if (a.Accessible.name) verify(a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0), "its outline shows")
        }
        function opened() { return backend.mockRec.calls.filter(c => c[0] === "openExternal").map(c => c[1]) }

        function test_every_stop_in_reading_order_and_back() {
            make({ info: info })
            const names = ["Hide meeting info pane", "Toll number", "Toll-free number", "Get local numbers", "Copy join info", "after"]
            for (const n of names) { keyClick(Qt.Key_Tab); on(n) }
            for (const n of names.slice(0, -1).reverse()) { keyClick(Qt.Key_Backtab); on(n) }
            keyClick(Qt.Key_Backtab)
            on("before")
        }
        function test_enter_and_space_act_once() {
            const p = make({ info: info })
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(p.log, ["closed"])
            keyClick(Qt.Key_Space)
            compare(p.log, ["closed", "closed"])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(opened(), ["tel:+1 555-0100"])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Space)
            compare(opened(), ["tel:+1 555-0100", "tel:+1 555-0101"])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Enter)
            compare(opened().length, 3)
            compare(opened()[2], "https://example.com/numbers")
            keyClick(Qt.Key_Tab)
            on("Copy join info")
            keyClick(Qt.Key_Space)
            compare(p.log, ["closed", "closed", "copy"])
            on("Copied to clipboard")
            // The pane goes: the focus is back on what had it.
            p.visible = false
            on("before")
        }
        // What isn't there is no stop.
        function test_without_a_dial_in_block() {
            make({ info: Object.assign({}, info, { dial: null }) })
            keyClick(Qt.Key_Tab)
            on("Hide meeting info pane")
            keyClick(Qt.Key_Tab)
            on("Copy join info")
        }
        function test_a_low_pane_scrolls_to_the_focus() {
            const p = make({ info: info, height: 180 })
            for (let i = 0; i < 5; i++) keyClick(Qt.Key_Tab)
            on("Copy join info")
            const a = top.Window.activeFocusItem, y = a.mapToItem(p, 0, 0).y
            verify(y >= 77 && y + a.height <= p.height, "Copy join info is in view, at " + y)
        }
    }
}
