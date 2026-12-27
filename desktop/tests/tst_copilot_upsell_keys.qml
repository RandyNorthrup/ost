// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Copilot upsell page by keyboard (CopilotUpsellView.qml, TASK-0857): the
// carousel's buttons are one Tab stop with Left / Right, Home and End, then
// View all benefits, Explore plans now and Start using Copilot; Enter or Space
// acts once, and what has the focus is scrolled into view. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 800

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    // A Tab stop, the page, a Tab stop.
    Component {
        id: hostC
        Item {
            property alias before: beforeStop
            property alias page: upsell
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.CopilotUpsellView {
                id: upsell
                property var log: []
                width: 800; height: 800
                onExplorePlans: log = log.concat(["plans"])
                onViewBenefits: log = log.concat(["benefits"])
                onRefreshRequested: log = log.concat(["refresh"])
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "CopilotUpsellKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        function make(height) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.page.height = height || 800
            waitForRendering(h.page)
            h.before.forceActiveFocus()
            return h.page
        }

        function test_the_carousel_is_one_stop() {
            const p = make()
            const names = ["Pause", "Previous image", "Go to image 1", "Go to image 2", "Go to image 3", "Next image"]
            keyClick(Qt.Key_Tab)
            on(names[0])
            for (const n of names.slice(1)) { keyClick(Qt.Key_Right); on(n) }
            keyClick(Qt.Key_Right)
            on("Next image", "stops at the end")
            keyClick(Qt.Key_Return)
            compare(p.shown, 1)
            keyClick(Qt.Key_Left)
            on("Go to image 3")
            keyClick(Qt.Key_Space)
            compare(p.shown, 2)
            keyClick(Qt.Key_Tab)
            on("View all benefits")
            keyClick(Qt.Key_Backtab)
            on("Go to image 3", "back on the button left")
            keyClick(Qt.Key_Home)
            on("Pause")
            keyClick(Qt.Key_Space)
            verify(!p.playing)
            on("Autoplay")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(p.shown, 1, "Previous image")
        }
        function test_the_links_and_the_button() {
            const p = make()
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("View all benefits")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Tab)
            on("Explore plans now")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Tab)
            on("Start using Copilot")
            keyClick(Qt.Key_Enter)
            compare(p.log, ["benefits", "plans", "refresh"])
            keyClick(Qt.Key_Tab)
            on("after")
        }
        function test_a_low_page_scrolls_to_the_focus() {
            const p = make(300)
            for (let i = 0; i < 4; i++) keyClick(Qt.Key_Tab)
            on("Start using Copilot")
            const y = focused().mapToItem(p, 0, 0).y
            verify(y >= 0 && y + focused().height <= p.height, "in view, at " + y)
            keyClick(Qt.Key_Home)
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Backtab)
            on("Pause")
            const y2 = focused().mapToItem(p, 0, 0).y
            verify(y2 >= 0 && y2 + focused().height <= p.height, "in view, at " + y2)
        }
    }
}
