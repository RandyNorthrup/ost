// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Clip recorder edit overlay (ClipEditOverlay.qml, TASK-0782) with its
// component behaviour bound: selection frame, Handle and cutout Repeaters,
// text entry and DockButton actions resolve cleanly with no warnings.
Item {
    id: top
    width: 820
    height: 480

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), picture: "" }) }
    Component.onCompleted: Backends.core = backend

    TestCase {
        name: "ClipEditOverlayBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function test_selection_handles_cutout_and_dock_bound() {
            failOnWarning(bad)
            const fxComp = Qt.createComponent(Qt.resolvedUrl("../qml/ClipEffectsState.qml"))
            compare(fxComp.status, Component.Ready, fxComp.errorString())
            const fx = createTemporaryObject(fxComp, top, {})
            verify(fx)

            const canvasComp = Qt.createComponent(Qt.resolvedUrl("../qml/ClipCanvasItems.qml"))
            compare(canvasComp.status, Component.Ready, canvasComp.errorString())
            const canvas = createTemporaryObject(canvasComp, top, {
                width: fx.pictureWidth,
                height: fx.pictureHeight,
                fx: fx
            })
            verify(canvas)

            const ovComp = Qt.createComponent(Qt.resolvedUrl("../qml/ClipEditOverlay.qml"))
            compare(ovComp.status, Component.Ready, ovComp.errorString())
            const ov = createTemporaryObject(ovComp, top, {
                width: fx.pictureWidth,
                height: fx.pictureHeight,
                fx: fx,
                canvasItems: canvas,
                cutout: true
            })
            verify(ov)

            // Exercise text entry, selection frame handles and dock menu.
            ov.typeForTest("Hi")
            compare(fx.items.length, 1)
            compare(fx.items[0].text, "Hi")
            ov.endText()
            compare(fx.editing, -1)
            compare(fx.selected, 0)
            verify(!!ov.sel)
            verify(!!ov.selItem)

            // Exercise cutout presenter frame (selected === -2).
            fx.selected = -2
            compare(ov.sel, null)

            // Exercise non-text item dock (drawings/stickers).
            fx.add({ kind: "ink", d: "M 0 0 L 10 10", color: "#ff0000", width: 4, cx: 100, cy: 100, w: 20, h: 20 })
            compare(fx.selected, 1)
            verify(!!ov.sel)
            verify(!!ov.selItem)
        }
    }
}
