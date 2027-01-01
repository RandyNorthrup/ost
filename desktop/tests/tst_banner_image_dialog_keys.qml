// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Add a background image by keyboard (BannerImageDialog.qml, TASK-0857): the
// open dialog has the focus, Tab goes through its buttons and stays in it,
// Enter or Space presses once, Upload an image keeps the focus when a picture
// is picked, Esc closes it and the focus is back where it was. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 700

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    Item { id: opener; objectName: "opener"; activeFocusOnTab: true }
    Component { id: dialogC; Ost.BannerImageDialog { property int asked: 0; onPathWanted: asked++ } }

    TestCase {
        name: "BannerImageDialogKeys"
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

        function make() {
            opener.forceActiveFocus()
            const d = createTemporaryObject(dialogC, top)
            verify(d)
            d.start()
            tryCompare(d, "opened", true)
            return d
        }
        /// The app's logo as the picture.
        function pick(d) { d.setSourceForTest(Qt.resolvedUrl("../assets/logo.png")); tryCompare(d, "hasPicture", true) }

        function test_no_picture_yet() {
            const d = make()
            verify(!ringed(d.contentItem), "no outline before a key")
            for (const n of ["Cancel", "Upload an image", "Cancel", "Cancel", "Upload an image"]) { keyClick(Qt.Key_Tab); on(n) }
            keyClick(Qt.Key_Backtab)
            on("Cancel")
            keyClick(Qt.Key_Escape)
            tryCompare(d, "visible", false)
            on("opener")
        }
        function test_with_a_picture() {
            const d = make()
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("Upload an image")
            pick(d)
            on("Upload an image", "it keeps the focus")
            verify(focused().visible)
            keyClick(Qt.Key_Tab)
            verify(nameOf(focused()).startsWith("Image Crop slider"))
            keyClick(Qt.Key_Right)
            fuzzyCompare(d.zoom, 1.05, 0.001)
            keyClick(Qt.Key_Tab)
            on("Cancel")
            keyClick(Qt.Key_Tab)
            on("Done")
            keyClick(Qt.Key_Return)
            compare(d.asked, 1, "Enter on Done crops once")
            keyClick(Qt.Key_Space)
            compare(d.asked, 2)
        }
        function test_cancel_and_close_data() { return [{ tag: "the cross", tabs: 1, key: Qt.Key_Return }, { tag: "Cancel", tabs: 3, key: Qt.Key_Space }] }
        function test_cancel_and_close(row) {
            const d = make()
            for (let i = 0; i < row.tabs; i++) keyClick(Qt.Key_Tab)
            on("Cancel")
            keyClick(row.key)
            tryCompare(d, "visible", false)
            on("opener")
        }
    }
}
