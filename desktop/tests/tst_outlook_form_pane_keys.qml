// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The event form's side pane by keyboard (OutlookFormPane.qml, TASK-0857): its
// tabs, the emoji's categories and what's found are a Tab stop each, the
// pictures' arrows by row; a new answer leaves the keyboard on its picture, or
// in the search box when that is gone; opened from a button by keyboard the pane has it, and gives it back. The
// checker's buttons and its Alt text dialog. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 640

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: { Backends.core = backend; made.active = true }

    Item {
        id: host
        property var asked: []
        property var typed: []
        property int escapes: 0
        property string body: ""
        function calendarCall(op, a) { asked.push([op, a]) }
        function insertEmoji(e) { typed.push(e) }
        function bodyHtml() { return body }
        function setBody(h) { body = h }
        function markDirty() {}
        anchors.fill: parent
        Keys.onEscapePressed: escapes++

        Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true; Accessible.role: Accessible.Button }
        Loader {
            id: made
            active: false
            x: 100
            sourceComponent: Ost.OutlookFormPane { form: host; editor: before; onClosed: visible = false }
        }
        Rectangle { id: after; objectName: "after"; x: 600; width: 20; height: 20; activeFocusOnTab: true }
    }

    KeyTestCase {
        id: t
        name: "OutlookFormPaneKeys"
        scene: top
        readonly property Ost.OutlookFormPane v: made.item as Ost.OutlookFormPane

        function init() {
            guard()
            made.active = false
            made.active = true
            host.asked = []; host.typed = []; host.escapes = 0; host.body = ""
            waitForRendering(v)
            before.forceActiveFocus()
        }
        function images(q, ids) { v.answer({ key: v.keyOf("Stock Images", q, ""), items: ids.map(i => ({ url: "https://example.com/" + i, thumb: "", description: i })) }) ; waitForRendering(v) }
        /// The pictures put in the body.
        function put() { return host.asked.filter(a => a[0] === "graphicsFile").map(a => a[1].alt) }

        function test_tab_order() {
            tabs(["Close", "All"])
            keyClick(Qt.Key_Tab)
            onStop("Find something fun")
            tabs(["View more", "Slightly smiling face", "View more"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("View more")
            keyClick(Qt.Key_Backtab)
            on("Slightly smiling face")
            images("", ["sea", "sky"])
            keyClick(Qt.Key_Tab)
            tabs(["sea"])
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_emoji_by_row() {
            tabs(["Close", "All"])
            keyClick(Qt.Key_Tab)
            tabs(["View more", "Slightly smiling face"])
            keyClick(Qt.Key_Right)
            on("Face with tears of joy")
            keyClick(Qt.Key_Down)
            on("Open hands", "seven a row")
            keyClick(Qt.Key_Down)
            on("Open hands", "no row further")
            compare(host.typed, [])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(host.typed, ["👐", "👐"], "each once")
            keyClick(Qt.Key_End)
            on("Pizza")
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Backtab)
            on("Pizza", "back on the one left")
        }

        function test_tabs_and_categories() {
            tabs(["Close", "All"])
            keyClick(Qt.Key_Right)
            on("Emoji")
            compare(v.tab, 0, "the arrows only move")
            keyClick(Qt.Key_Return)
            compare(v.tab, 1)
            on("Emoji")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Backtab)
            on("Close")
            tabs(["Stock images"])
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Tab)
            onStop("Find something fun")
            tabs(["Smilies"])
            keyClick(Qt.Key_Right)
            on("Hand gestures")
            compare(v.category, "Smilies")
            keyClick(Qt.Key_Space)
            compare(v.category, "Hand gestures")
            keyClick(Qt.Key_End)
            on("more options")
            keyClick(Qt.Key_Return)
            on("Activities")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.category, "Symbols")
            on("more options")
            keyClick(Qt.Key_Tab)
            onStop("after", "nothing found yet, no stop")
        }

        function test_view_more() {
            tabs(["Close", "All"])
            keyClick(Qt.Key_Tab)
            tabs(["View more"])
            keyClick(Qt.Key_Return)
            compare(v.tab, 1)
            on("Emoji", "on the tab it opened")
        }

        function test_pictures_come_in() {
            v.tab = 2
            v.query = "sea"
            images("sea", ["a", "b", "c", "d", "e", "f", "g", "h", "i"])
            tabs(["Close", "Stock images"])
            keyClick(Qt.Key_Tab)
            tabs(["a"])
            keyClick(Qt.Key_Down)
            on("c", "two a row")
            keyClick(Qt.Key_Right)
            on("d")
            keyClick(Qt.Key_End)
            on("i")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 172 && y + focused().height <= v.height, "scrolled into sight")
            keyClick(Qt.Key_Up); keyClick(Qt.Key_Up); keyClick(Qt.Key_Up)
            on("c")
            images("sea", ["new", "a", "b", "c", "d"])
            on("c", "the same picture")
            keyClick(Qt.Key_Return)
            compare(put(), ["c"])
            images("sea", ["a", "b"])
            onStop("Find something fun", "gone: not on another one, which Enter would put in the body")
            tabs(["a"])
            images("sea", [])
            onStop("Find something fun")
            before.forceActiveFocus()
            images("sea", ["a"])
            verify(before.activeFocus, "no focus taken from elsewhere")
        }

        function test_a_stock_category_and_stickers() {
            v.tab = 2
            v.themesAnswer({ themes: [{ id: "1", name: "Nature", thumb: "" }, { id: "2", name: "Work", thumb: "" }] })
            waitForRendering(v)
            tabs(["Close", "Stock images"])
            keyClick(Qt.Key_Tab)
            tabs(["Nature"])
            keyClick(Qt.Key_Right)
            on("Work")
            keyClick(Qt.Key_Return)
            compare(v.query, "Work")
            onStop("Find something fun")
            v.query = ""
            v.tab = 3
            v.answer({ key: v.keyOf("Stickers", "", ""), items: ["s1", "s2", "s3", "s4"].map(i => ({ url: i, thumb: "", description: i })) })
            waitForRendering(v)
            tabs(["s1"])
            keyClick(Qt.Key_Down)
            on("s4", "three a row")
            keyClick(Qt.Key_Space)
            compare(put(), ["s4"])
        }

        function test_opened_by_keyboard_and_closed() {
            v.visible = false
            v.visible = true
            on("All", "from a button with the keyboard")
            keyClick(Qt.Key_Escape)
            verify(!v.visible)
            compare(host.escapes, 0, "not the form's Esc")
            onStop("before", "back on its button")
            v.visible = true
            on("All")
            keyClick(Qt.Key_Backtab)
            on("Close")
            keyClick(Qt.Key_Space)
            onStop("before")
            before.Accessible.role = Accessible.EditableText
            v.visible = true
            wait(0)
            verify(before.activeFocus, "typing goes on where it was")
            before.Accessible.role = Accessible.Button
        }

        function test_the_checker() {
            host.body = "<img src=\"a\"><table><tr><td>1</td></tr></table>"
            v.check()
            v.mode = "accessibility"
            on("Check again", "opened from a button")
            keyClick(Qt.Key_Backtab)
            on("Add header row")
            keyClick(Qt.Key_Return)
            verify(host.body.indexOf("<th>1</th>") > 0)
            on("Check again", "fixed: its button is gone")
            keyClick(Qt.Key_Backtab)
            on("Add alt text")
            keyClick(Qt.Key_Space)
            onStop("Alt text")
            tabs(["Save", "Cancel"])
            keyClick(Qt.Key_Return)
            on("Add alt text", "cancelled")
            keyClick(Qt.Key_Return)
            onStop("Alt text")
            keyClick("x")
            keyClick(Qt.Key_Escape)
            on("Add alt text", "Esc")
            compare(host.body.indexOf("alt="), -1)
            keyClick(Qt.Key_Return)
            onStop("Alt text")
            keyClick("x")
            tabs(["Save"])
            keyClick(Qt.Key_Space)
            verify(host.body.indexOf("alt=\"x\"") > 0)
            compare(v.errors, [])
            on("Check again", "fixed too")
            v.errors = [2]
            keyClick(Qt.Key_Return)
            compare(v.errors, [], "checked again")
            keyClick(Qt.Key_Backtab)
            on("Close")
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(v, "Pizza")[0])
            compare(host.typed, ["🍕"])
            mouseClick(named(v, "Emoji")[0])
            compare(v.tab, 1)
            mouseClick(named(v, "Food")[0])
            compare(v.category, "Food")
            compare(focused(), before)
        }
    }
}
