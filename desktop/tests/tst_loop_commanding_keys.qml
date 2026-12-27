// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Loop's formatting toolbar by keyboard (LoopCommandingSurface.qml,
// TASK-0857): the button or row the arrows are on has the focus itself, said
// and outlined once; Left and Right along the top bar, Down into the rows;
// Enter, Space or Right open a row's own menu, Left or Esc back on it; a
// command runs once and the page has the focus back. Real key events,
// offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: page; objectName: "page"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.LoopCommandingSurface {
        id: surface
        parent: top
        view: page
        // (Its icons are read from the app's files, not needed here.)
        icons: ({ none: "" })
        onExec: (key, seq) => t.ran.push(key)
        onDismissed: seq => t.ran.push("dismissed")
    }

    KeyTestCase {
        id: t
        name: "LoopCommandingSurfaceKeys"
        scene: top
        property var ran: []

        function cmd(name, more) { return Object.assign({ id: name, key: name, name: name, icon: "", iconColor: "", iconBackground: "", shortcut: "", secondary: "", aria: "", title: "", toggle: false, checked: false, disabled: false }, more) }
        function open(focus, mini) {
            surface.show({ seq: 1, mini: mini, focus: focus, position: "", align: "",
                           top: [cmd("Bold", { toggle: true }), cmd("Link", { disabled: true }), { id: "divider" }, cmd("Style", { sub: [cmd("Heading 1"), cmd("Heading 2")] })],
                           main: [cmd("Copy"), cmd("Turn into", { sub: [cmd("List"), cmd("Table", { sub: [cmd("Small"), cmd("Large")] })] })]
                               .concat(Array.from({ length: 30 }, (_, i) => cmd("Row " + i))) }, 20, 20)
            tryVerify(() => surface.opened)
            // (Its buttons laid out, not all at the start yet.)
            waitForRendering(surface.contentItem)
        }
        /// The focus on this command, outlined, the only one that is.
        function at(name, why) {
            onStop(name, why)
            const rings = []
            const go = it => { for (const c of it.children) { if (c.visible && c.border && c.border.width === 2) rings.push(c); go(c) } }
            go(surface.contentItem.Window.contentItem)
            compare(rings.length, 1, "one outline")
            compare(rings[0].parent, focused(), "on " + name)
        }
        function init() {
            guard()
            ran = []
            page.forceActiveFocus()
        }
        function cleanup() {
            guarded()
            surface.hide()
            tryVerify(() => !surface.visible)
        }

        function test_the_top_bar() {
            open(true, true)
            at("Bold")
            keyClick(Qt.Key_Right)
            at("Link", "a button that is off is a stop")
            keyClick(Qt.Key_Return)
            compare(ran, [], "but does nothing")
            keyClick(Qt.Key_Right)
            at("Style", "past the divider")
            keyClick(Qt.Key_Right)
            at("More")
            keyClick(Qt.Key_Right)
            at("Bold", "round")
            keyClick(Qt.Key_Space)
            compare(ran, ["Bold"], "once")
            tryVerify(() => !surface.visible)
            onStop("page")
        }

        function test_more_and_the_rows() {
            open(true, true)
            keyClick(Qt.Key_Left)
            at("More")
            keyClick(Qt.Key_Return)
            compare(surface.mini, false, "opened once")
            at("More")
            keyClick(Qt.Key_Down)
            at("Copy")
            keyClick(Qt.Key_Up)
            at("Bold", "up from the first row: the top bar")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            at("Turn into")
            keyClick(Qt.Key_Down)
            at("Row 0")
            keyClick(Qt.Key_Return)
            compare(ran, ["Row 0"])
            onStop("page")
        }

        function test_long_rows_scroll_along() {
            top.height = 400
            open(true, false)
            keyClick(Qt.Key_Down)
            for (let i = 0; i < 31; i++) keyClick(Qt.Key_Down)
            at("Row 29")
            let list = focused()
            while (list.contentY === undefined) list = list.parent
            const y = focused().mapToItem(list, 0, 0).y
            verify(y >= 0 && y + focused().height <= list.height, "in sight: " + y)
            top.height = 700
        }

        function test_menus_in_menus() {
            open(true, false)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            at("Turn into")
            keyClick(Qt.Key_Right)
            onStop("List")
            keyClick(Qt.Key_Down)
            onStop("Table")
            keyClick(Qt.Key_Return)
            onStop("Small")
            keyClick(Qt.Key_Left)
            onStop("Table", "Left: back on its row")
            keyClick(Qt.Key_Escape)
            onStop("Turn into", "Esc: back on its row")
            verify(surface.opened)
            compare(ran, [])
            keyClick(Qt.Key_Space)
            onStop("List")
            keyClick(Qt.Key_Space)
            compare(ran, ["List"])
            tryVerify(() => !surface.visible)
            onStop("page")
        }

        function test_a_buttons_menu_and_esc() {
            open(true, true)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            at("Style")
            keyClick(Qt.Key_Return)
            onStop("Heading 1")
            keyClick(Qt.Key_Escape)
            at("Style")
            keyClick(Qt.Key_Escape)
            compare(ran, ["dismissed"])
            tryVerify(() => !surface.visible)
            onStop("page")
        }

        // Text selected: the bar shows, the focus stays in the page.
        function test_shown_without_the_focus() {
            open(false, true)
            wait(0)
            onStop("page")
            mouseClick(named(surface.contentItem, "Bold")[0])
            compare(ran, ["Bold"])
            onStop("page")
        }

        // The rows shut by the mouse with the keyboard in them.
        function test_the_rows_gone_under_the_keyboard() {
            open(true, false)
            keyClick(Qt.Key_Down)
            at("Copy")
            mouseClick(named(surface.contentItem, "More")[0])
            compare(surface.mini, true)
            at("More")
        }
    }
}
