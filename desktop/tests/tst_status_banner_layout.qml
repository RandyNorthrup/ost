// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import "../qml" as Ost

// TASK-0854: OST's status line takes layout space under the top banners,
// as Teams' app-level banners do, so a page scrolled to its end shows its
// last line whole and nothing runs under the line (at the window's bottom
// it sliced Settings' and Calendar's last lines: the NeoDesk field agent's
// find on Randy's OST 0.6.0). The scene is Main.qml's frame: a title bar,
// the app banner, the status line, and a page anchored below them, as
// every view in Main.qml is (desktop/tests/status_banner_anchors.test.mjs
// keeps them so). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800
    height: 500

    Ost.Theme { id: theme }
    // The backend's dismissStatus (issue #671), counted.
    QtObject {
        id: backend
        property int dismissed: 0
        function dismissStatus() { dismissed++ }
    }

    Rectangle { id: titleBar; width: parent.width; height: 48; color: "#EBEBEB" }
    Rectangle {
        id: appBanner
        anchors { top: titleBar.bottom; left: parent.left; right: parent.right }
        height: 36; color: "#F5F5F5"
    }
    // Wired as Main.qml's is (status_banner_anchors.test.mjs checks Main's).
    Ost.StatusBanner {
        id: statusBar
        anchors { top: appBanner.bottom; left: parent.left; right: parent.right }
        text: "Couldn't save your settings."
        th: theme
        kind: "error"
        dismissible: true
        onDismissRequested: backend.dismissStatus()
    }
    // A Settings-like page: a scrolling column of lines.
    ScrollView {
        id: page
        anchors { top: statusBar.bottom; bottom: parent.bottom; left: parent.left; right: parent.right }
        clip: true
        Column {
            id: lines
            width: page.width
            Repeater {
                model: 60
                Text { required property int index; width: lines.width; height: 24; text: "Line " + index; font.pixelSize: 14 }
            }
        }
    }

    TestCase {
        name: "StatusBannerLayout"
        when: windowShown

        function rectOf(item) { const p = item.mapToItem(root, 0, 0); return Qt.rect(p.x, p.y, item.width, item.height) }
        function intersects(a, b) { return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height }

        function test_the_status_line_takes_space_and_covers_nothing() {
            compare(statusBar.height, 24)
            verify(statusBar.visible)
            // at the top, under the app banner, the page below it
            compare(rectOf(statusBar).y, titleBar.height + appBanner.height)
            compare(rectOf(page).y, titleBar.height + appBanner.height + 24)
            // scrolled to its end: the last line whole, inside the window
            const flick = page.contentItem
            flick.contentY = flick.contentHeight - flick.height
            waitForRendering(page)
            const last = lines.children[lines.children.length - 2]   // (the Repeater is the last child)
            compare(last.text, "Line 59")
            const r = rectOf(last)
            verify(r.y >= rectOf(page).y - 0.5 && r.y + r.height <= root.height + 0.5, JSON.stringify(r))
            // what the page draws is clipped to its viewport, which starts
            // below the status line: no line shows under it
            verify(page.clip)
            verify(!intersects(rectOf(page), rectOf(statusBar)))
            // and the line covers no part of the page
            verify(rectOf(statusBar).y + rectOf(statusBar).height <= rectOf(page).y)
        }

        // The dismiss button (Accessible "Dismiss", as #694's was).
        function dismissButton(item) {
            for (let i = 0; i < item.children.length; i++) {
                const c = item.children[i]
                if (c.objectName === "dismissButton") return c
                const d = dismissButton(c)
                if (d) return d
            }
            return null
        }

        // Kind: the error tint by default, neutral for info.
        function test_kind() {
            compare(statusBar.kind, "error")
            verify(Qt.colorEqual(statusBar.color, theme.unreadTint))
            statusBar.kind = "info"
            verify(!Qt.colorEqual(statusBar.color, theme.unreadTint))
            statusBar.kind = "error"
        }

        // Issue #671's dismiss, on the line at the top: clicking it, or its
        // accessible press, clears the line through the backend.
        function test_dismissing_calls_the_backend() {
            const b = dismissButton(statusBar)
            verify(b)
            verify(b.visible)
            compare(b.Accessible.name, "Dismiss")
            const before = backend.dismissed
            waitForRendering(statusBar)
            mouseClick(statusBar, statusBar.width - 14, 12)
            compare(backend.dismissed, before + 1)
            // not dismissible: no button, no call
            statusBar.dismissible = false
            verify(!b.visible)
            mouseClick(statusBar, statusBar.width - 14, 12)
            compare(backend.dismissed, before + 1)
            statusBar.dismissible = true
        }

        // The dismiss button by the keyboard: Tab reaches it, its focus ring
        // shows (for the keyboard only), and Space dismisses through the
        // backend, as does Enter.
        function ring(b) {
            const bg = b.background
            for (let i = 0; i < bg.children.length; i++) if (bg.children[i].objectName === "focusRing") return bg.children[i]
            return null
        }
        function test_tab_to_dismiss_and_press_space() {
            const b = dismissButton(statusBar)
            verify(b)
            compare(b.focusPolicy, Qt.TabFocus)
            compare(b.Accessible.role, Accessible.Button)
            compare(b.Accessible.name, "Dismiss")
            root.forceActiveFocus()
            for (let i = 0; i < 6 && !b.activeFocus; i++) keyClick(Qt.Key_Tab)
            verify(b.activeFocus, "Tab reaches the dismiss button")
            verify(ring(b).visible, "the focus ring shows on keyboard focus")
            const before = backend.dismissed
            keyClick(Qt.Key_Space)
            compare(backend.dismissed, before + 1)
            keyClick(Qt.Key_Return)
            compare(backend.dismissed, before + 2)
            // a click presses it without taking the focus: no ring
            root.forceActiveFocus()
            mouseClick(statusBar, statusBar.width - 14, 12)
            compare(backend.dismissed, before + 3)
            verify(!b.activeFocus)
            verify(!ring(b).visible, "no focus ring after a click")
            // and focus given by a click's reason shows none either
            b.forceActiveFocus(Qt.MouseFocusReason)
            verify(!ring(b).visible, "no focus ring for a mouse focus")
            root.forceActiveFocus()
        }

        // TASK-1214: Teams' title for the error (its dialog's: "Limited
        // storage"), semibold, before the text; none, the text from 12.
        function test_a_title_goes_before_the_text() {
            const title = findChild(statusBar, "statusTitle")
            const text = findChild(statusBar, "statusText")
            verify(title && text)
            verify(!title.visible, "no title by default")
            compare(text.x, 12)
            statusBar.title = "Limited storage"
            verify(title.visible)
            compare(title.text, "Limited storage")
            compare(title.font.weight, Font.DemiBold)
            compare(title.x, 12)
            compare(text.x, title.x + title.implicitWidth + 6)
            verify(text.x + text.width <= findChild(statusBar, "dismissButton").x, "the text stops before the dismiss button")
            statusBar.title = ""
            compare(text.x, 12)
        }

        // Read out as Teams' message bar is: the line itself is an alert
        // named "title. text" (not only its Dismiss), said once per change,
        // and again when the same words come back after the line was cleared.
        function test_the_line_is_read_out_as_an_alert() {
            compare(statusBar.Accessible.role, Accessible.AlertMessage)
            compare(statusBar.Accessible.name, "Couldn't save your settings.")
            statusBar.title = "Limited storage"
            statusBar.text = "Your mailbox is full."
            tryCompare(statusBar, "lastAnnounce", "Limited storage. Your mailbox is full.")
            compare(statusBar.Accessible.name, "Limited storage. Your mailbox is full.")
            statusBar.text = ""
            tryCompare(statusBar, "lastAnnounce", "")
            statusBar.text = "Your mailbox is full."
            tryCompare(statusBar, "lastAnnounce", "Limited storage. Your mailbox is full.")
            statusBar.title = ""
            statusBar.text = "Couldn't save your settings."
            tryCompare(statusBar, "lastAnnounce", "Couldn't save your settings.")
        }

        function test_no_text_no_line() {
            statusBar.text = ""
            compare(statusBar.height, 0)
            verify(!statusBar.visible)
            compare(rectOf(page).y, titleBar.height + appBanner.height)
            statusBar.text = "Couldn't save your settings."
        }
    }
}
