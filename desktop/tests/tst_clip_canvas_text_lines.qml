// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The clip canvas lays a text's lines out by the widest one. Its items are
// named components read by type (TASK-0782): none without its number.
Item {
    id: top
    width: 900
    height: 900

    // What it reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ picture: "" }) }
    Component.onCompleted: Backends.core = backend

    QtObject {
        id: clipFx
        property real k: 0.5
        property var items: []
        function textStyle(name) { return { family: theme.font, px: 10, py: 4, radius: 6 } }
    }
    Component { id: canvas; Ost.ClipCanvasItems { width: 600; height: 400; fx: clipFx } }

    TestCase {
        name: "ClipCanvasTextLines"
        when: windowShown
        readonly property var bad: /TypeError|ReferenceError|is not defined|Required property|Unable to assign|Cannot assign/

        /// The lines of the text at `i`: items with a line's own width.
        function linesOf(layer, i) {
            const out = []
            const walk = x => { if (x.lineW !== undefined) out.push(x); for (let k = 0; k < x.children.length; k++) walk(x.children[k]) }
            walk(layer.itemAt(i))
            return out
        }
        function test_a_text_is_as_wide_as_its_widest_line() {
            failOnWarning(bad)
            clipFx.items = [{ kind: "text", text: "The longer line\nshort", style: "a", align: "right", fill: "#111111", bg: "#ffffff", cx: 300, cy: 200, s: 1, sx: 1, a: 0 }]
            const layer = createTemporaryObject(canvas, top)
            verify(layer)
            tryVerify(() => linesOf(layer, 0).length === 2)
            const [long_, short_] = linesOf(layer, 0)
            verify(long_.lineW > short_.lineW && short_.lineW > 0)
            tryVerify(() => Math.abs(layer.itemAt(0).boxW - long_.lineW) < 0.01, 2000, "the text's box is its widest line")
            compare(long_.y, 0)
            fuzzyCompare(short_.y, 68 * 0.5 * 1.13, 0.01)
            fuzzyCompare(short_.lx, long_.lineW - short_.lineW, 0.01)
            // Its text changed in place: measured again.
            clipFx.items = [Object.assign({}, clipFx.items[0], { text: "ab" })]
            tryVerify(() => linesOf(layer, 0).length === 1 && Math.abs(layer.itemAt(0).boxW - linesOf(layer, 0)[0].lineW) < 0.01)
        }
    }
}
