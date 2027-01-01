// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// TASK-1171: a numbered list that starts at 3 is drawn from "3.", as Teams
// numbers it. That the message's HTML has the number is the engine's test
// (a_numbered_list_keeps_the_number_it_starts_at); this one looks at the
// picture: the first item of a list from 3 is drawn as the third item of a
// list from 1, number and all.
Item {
    id: top
    width: 200
    height: 200

    Ost.Theme { id: theme }

    // (A message's text as Conversation.qml's `body` draws it.)
    component Body: TextEdit {
        property string html: ""
        width: 200; height: 200
        readOnly: true
        text: "<style>p, div, li, body { line-height: 20px; -qt-line-height-type: fixed; }</style>" + theme.messageHtml(html)
        textFormat: TextEdit.RichText
        wrapMode: TextEdit.Wrap
        font.family: theme.font; font.pixelSize: theme.base
        color: "black"
        Rectangle { z: -1; anchors.fill: parent; color: "white" }
    }

    TestCase {
        name: "ListStart"
        when: windowShown

        Component { id: bodyOf; Body {} }

        // The line of `html`'s n-th item (0 first), its number and text, as
        // drawn: every pixel's darkness.
        function line(html, n) {
            const b = createTemporaryObject(bodyOf, top, { html: html })
            verify(b)
            const at = b.positionToRectangle(n * 2)
            compare(b.getText(n * 2, n * 2 + 1), "x")
            const img = grabImage(b)
            const out = []
            for (let y = Math.round(at.y); y < Math.round(at.y) + 20; y++)
                for (let x = 0; x < 80; x++) out.push(Math.round(img.pixel(x, y).r * 255))
            verify(out.some(v => v < 128), "nothing drawn")
            return out.join()
        }

        function test_a_list_from_3_is_drawn_from_3_data() {
            return [
                { tag: "alone", before: "", skip: 0 },
                // (A message with a heading has its tags rewritten first.)
                { tag: "after a heading", before: "<h2>x</h2>", skip: 1 },
            ]
        }
        function test_a_list_from_3_is_drawn_from_3(d) {
            const from1 = d.before + "<ol><li>x</li><li>x</li><li>x</li><li>x</li></ol>"
            const from3 = d.before + "<ol start=\"3\"><li>x</li><li>x</li></ol>"
            compare(line(from3, d.skip) === line(from1, d.skip + 2), true, "the first item is number 3")
            compare(line(from3, d.skip + 1) === line(from1, d.skip + 3), true, "the next one is number 4")
            compare(line(from3, d.skip) === line(from1, d.skip), false, "not number 1")
        }

        // (Teams' editor writes a start of 0 too.)
        function test_a_list_from_0_is_drawn_from_0() {
            const from1 = "<ol><li>x</li><li>x</li></ol>"
            const from0 = "<ol start=\"0\"><li>x</li><li>x</li></ol>"
            compare(line(from0, 1) === line(from1, 0), true, "the second item is number 1")
            compare(line(from0, 0) === line(from1, 0), false, "the first one isn't")
            compare(line(from0, 0) === line("<ul><li>x</li></ul>", 0), false, "nor a bullet")
        }
    }
}
