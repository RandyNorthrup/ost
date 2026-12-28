// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A menu that stays open after a switch (TASK-1224): Space on the
// calendar's real Filter menu switches the row and the keyboard focus stays
// on that row; Down then goes on to the next one. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "MenuSwitchKeepsFocus"
        when: windowShown

        function focused() { return root.Window.window ? root.Window.window.activeFocusItem : null }

        function test_space_on_a_filter_row_keeps_the_focus_on_it() {
            const menu = view.filterMenuForTest
            menu.open()
            tryVerify(() => menu.opened, 2000)
            const at = menu.items.findIndex(m => m.label === "Appointments")
            verify(at > 0, "the Appointments row")
            // Down to it from the top.
            tryVerify(() => menu.rowAt(0) !== null, 2000)
            let guard = 0
            while (menu.current !== at && guard++ < 10) keyClick(Qt.Key_Down)
            compare(menu.current, at)
            tryVerify(() => focused() === menu.rowAt(at).focusItem, 2000, "the row has the focus")
            const before = view.isExcluded("General", "Appointments")
            keyClick(Qt.Key_Space)
            tryVerify(() => view.isExcluded("General", "Appointments") !== before, 2000, "switched")
            verify(menu.opened, "still open")
            wait(50)
            const row = menu.rowAt(at)
            verify(row && focused() === row.focusItem, "the focus on the switched row: " + focused())
            keyClick(Qt.Key_Down)
            verify(menu.current > at, "the next row: " + menu.current)
            verify(focused() === menu.rowAt(menu.current).focusItem, "it has the focus")
            menu.close()
        }
    }
}
