// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Drafts by keyboard (DraftsView.qml, TASK-0857): the filters are one Tab
// stop, the drafts one, Up and Down along them, also from the view itself as
// it opens; a draft opens by Enter or Space alone; the list made anew keeps
// the keyboard's draft, or the one in its place. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: { Backends.core = backend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 370; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        width: 900; height: 360
        sourceComponent: Ost.DraftsView { onOpenDraft: (id, name) => t.opened.push(id) }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 370; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "DraftsViewKeys"
        scene: top
        readonly property Ost.DraftsView v: made.item as Ost.DraftsView
        property var opened: []

        function draft(id, name) { return { id: id, name: name, peerMri: "", text: "text", time: 0 } }
        function init() {
            failOnWarning(faults)
            opened = []
            made.active = false
            made.active = true
            v.drafts = [draft("a", "Ann"), draft("b", "Bob"), draft("c@thread.tacv2", "Channel"), draft("d", "Dee"), draft("e", "Eve"), draft("f", "Fay")]
            waitForRendering(v)
            before.forceActiveFocus()
        }

        function test_two_stops() {
            tabs(["Channels", "Draft to Ann"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Draft to Ann")
            keyClick(Qt.Key_Backtab)
            on("Channels")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_along_the_drafts() {
            tabs(["Channels", "Draft to Ann"])
            keyClick(Qt.Key_Down)
            on("Draft to Bob")
            keyClick(Qt.Key_End)
            on("Draft to Fay")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y + focused().height <= v.height, "scrolled along: " + y)
            keyClick(Qt.Key_Down)
            on("Draft to Fay", "no round")
            keyClick(Qt.Key_Up)
            on("Draft to Eve")
            compare(opened, [], "the arrows open nothing")
            keyClick(Qt.Key_Return)
            compare(opened, ["e"])
            keyClick(Qt.Key_Space)
            compare(opened, ["e", "e"])
            keyClick(Qt.Key_Home)
            on("Draft to Ann")
        }

        function test_from_the_view_as_it_opens() {
            v.visible = false
            v.visible = true
            verify(v.activeFocus)
            keyClick(Qt.Key_Down)
            on("Draft to Ann")
            v.forceActiveFocus()
            keyClick(Qt.Key_Up)
            on("Draft to Fay")
            v.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            on("Channels")
        }

        function test_the_filters() {
            tabs(["Channels"])
            keyClick(Qt.Key_Right)
            on("Chats")
            keyClick(Qt.Key_Space)
            compare(v.chip, "chats")
            compare(focused().Accessible.checked, true)
            on("Chats")
            keyClick(Qt.Key_Return)
            compare(v.chip, "")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Return)
            compare(v.chip, "channels")
            tabs(["Draft to Channel"])
        }

        function test_the_list_made_anew() {
            tabs(["Channels", "Draft to Ann"])
            keyClick(Qt.Key_Down)
            on("Draft to Bob")
            v.drafts = [draft("n", "New")].concat(v.drafts)
            on("Draft to Bob", "its draft, a place further")
            keyClick(Qt.Key_Down)
            on("Draft to Channel")
            v.drafts = v.drafts.filter(d => d.name !== "Channel")
            on("Draft to Dee", "gone: the one in its place")
            v.drafts = []
            on("Channels", "none left: the filters")
            keyClick(Qt.Key_Tab)
            onStop("after", "no drafts, no stop")
        }

        function test_the_mouse_opens_once() {
            mouseClick(named(v, "Draft to Bob")[0], 100, 30)
            compare(opened, ["b"])
            compare(named(v, "Draft to Bob").length, 1, "said once")
        }
    }
}
