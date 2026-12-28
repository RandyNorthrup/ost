// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The links inside a Text by keyboard (TextLinks.qml, TASK-1359): a stop for
// each, on its words also where it wraps, and the mouse as before. Real key and
// mouse events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 400

    Ost.Theme { id: theme }
    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Text {
        id: words
        property var opened: []
        // (Wide enough for one line in any font, or in none.)
        x: 40; y: 40; width: 1100
        wrapMode: Text.Wrap; textFormat: Text.StyledText
        property string firstHref: "one"
        text: "Before you go on, read <a href=\"" + firstHref + "\">the first &amp; longest of all pages</a> and then <a href=\"two\">the <b>second</b></a>."
        font.pixelSize: 14
        onLinkActivated: link => opened = opened.concat([link])
        Ost.TextLinks { id: links; th: theme }
    }
    Rectangle { id: after; objectName: "after"; y: 380; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "TextLinks"

        readonly property string first: "the first & longest of all pages"
        readonly property string second: "the second"
        function init() { guard(); words.opened = []; words.width = 1100; words.firstHref = "one"; before.forceActiveFocus() }
        function cleanup() { guarded() }

        function test_each_link_is_a_stop() {
            tabs([first, second])
            keyClick(Qt.Key_Tab); onStop("after")
            keyClick(Qt.Key_Backtab); on(second)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Backtab); on(first)
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Enter)
            compare(words.opened, ["two", "one", "one"])
        }

        // (On its own: before Qt 6.12, compiled JavaScript can crash in a for
        // loop whose own variable a closure uses, when the round ends with a
        // property set and the garbage collector comes: QTBUG-151325.)
        function outlineAt(at, x, y) { return at.find(r => x >= r.left && x <= r.right && y >= r.top && y <= r.bottom) }
        // Every point where the Text has the link is in the stop and in one of
        // its outlines, and an outline goes no further than 3 px beyond it.
        function onItsWords(href) {
            const it = focused(), rings = it.children.filter(c => c.border && c.visible)
            const at = rings.map(r => ({ left: it.x + r.x, right: it.x + r.x + r.width, top: it.y + r.y, bottom: it.y + r.y + r.height, from: 1e9, to: -1 }))
            const line = words.contentHeight / words.lineCount
            for (let i = 0; i < words.lineCount; i++)
                for (let x = 0; x < words.width; x++) {
                    const y = (i + 0.5) * line
                    if (words.linkAt(x, y) !== href) continue
                    verify(x >= it.x && x <= it.x + it.width && y >= it.y && y <= it.y + it.height, href + " at " + x + ", line " + i + ": in its stop")
                    const ring = outlineAt(at, x, y)
                    verify(ring, href + " at " + x + ", line " + i + ": in an outline")
                    ring.from = Math.min(ring.from, x); ring.to = Math.max(ring.to, x)
                }
            for (const r of at) verify(r.from - r.left <= 3 && r.right - r.to <= 4, "the outline ends with the words: " + JSON.stringify(r))
            return rings.length
        }
        function test_the_outline_is_on_the_words() {
            compare(words.lineCount, 1)
            keyClick(Qt.Key_Tab); on(first)
            compare(onItsWords("one"), 1)
            keyClick(Qt.Key_Tab); on(second)
            compare(onItsWords("two"), 1)
        }
        function test_a_wrapped_link_has_one_on_each_line() {
            // (Narrow enough for the first link to need more than one line,
            // whatever fonts the machine has.)
            keyClick(Qt.Key_Tab); on(first)
            words.width = Math.round(focused().width * 0.7)
            verify(words.lineCount > 2)
            on(first, "still")
            verify(onItsWords("one") >= 2, "an outline on each line")
            keyClick(Qt.Key_Tab); on(second)
            onItsWords("two")
        }

        // The same words, but the link goes elsewhere (another language's page).
        function test_a_changed_address_keeps_its_place() {
            keyClick(Qt.Key_Tab); on(first)
            const it = focused(), was = [it.x, it.y, it.width, it.height]
            words.firstHref = "other"
            before.forceActiveFocus()
            keyClick(Qt.Key_Tab); on(first)
            compare([focused().x, focused().y, focused().width, focused().height], was, "on its words still")
            compare(onItsWords("other"), 1)
            keyClick(Qt.Key_Return)
            compare(words.opened, ["other"])
        }

        function test_the_mouse_goes_through() {
            keyClick(Qt.Key_Tab); on(first)
            const it = focused()
            mouseClick(words, it.x + it.width / 2, it.y + it.height / 2)
            compare(words.opened, ["one"])
            on(first, "a click doesn't move the focus")
        }
    }
}
