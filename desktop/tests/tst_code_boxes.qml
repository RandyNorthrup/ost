// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Inline code boxes (CodeBoxes.qml, TASK-0782) with component behaviour bound
// and a typed Flickable ancestor lookup: finds the enclosing Flickable and
// draws split inline-code boxes with no unresolved names or warnings.
Item {
    id: top
    width: 500
    height: 300

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend

    Flickable {
        id: scroller
        width: 400; height: 200
        contentWidth: 400; contentHeight: 600
        TextEdit {
            id: editor
            width: 360; height: 100
            text: "inline code"
        }
    }

    TestCase {
        name: "CodeBoxesBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function test_finds_flickable_and_renders_boxes_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CodeBoxes.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const cb = createTemporaryObject(c, editor, { edit: editor })
            verify(cb)
            compare(cb.flick, scroller)
            cb.boxes = [
                { x: 4, y: 2, w: 40, h: 18, open_start: false, open_end: true },
                { x: 0, y: 22, w: 30, h: 18, open_start: true, open_end: false }
            ]
            scroller.contentY = 12.5
            // Verify both box delegates were instantiated.
            let pieces = 0
            for (let i = 0; i < cb.children.length; i++) {
                const ch = cb.children[i]
                if (ch && ch.modelData !== undefined) pieces++
            }
            compare(pieces, 2)
        }
    }
}
