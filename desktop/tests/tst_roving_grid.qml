// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import "../qml" as Ost

// RovingGrid.qml (grid_keys.mjs, TASK-0857): a grid of choices is one Tab
// stop, the arrows through it; items made anew leave the keyboard on its own
// one. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300

    property var names: ["a", "b", "c", "d", "e"]
    property var pressed: []
    property var chosen: undefined
    property bool chooses: false

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.RovingGrid {
        id: grid
        y: 30
        cols: 3
        items: [rep]
        chosen: top.chosen
        chooses: top.chooses
        Grid {
            columns: 3
            Repeater {
                id: rep
                model: top.names
                Rectangle {
                    id: cell
                    required property string modelData
                    readonly property string stopKey: modelData
                    width: 40; height: 40
                    Rectangle { anchors.fill: parent; visible: parent.activeFocus; color: "transparent"; border.width: 2 }
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData
                    Accessible.onPressAction: top.pressed = top.pressed.concat([cell.modelData])
                }
            }
        }
    }
    Rectangle { id: after; objectName: "after"; y: 200; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        name: "RovingGrid"
        function init() {
            guard()
            top.names = ["a", "b", "c", "d", "e"]
            top.pressed = []
            top.chosen = undefined
            top.chooses = false
            grid.onward = null
            before.forceActiveFocus()
            grid.reset()
        }

        function test_one_stop() {
            tabs(["a"])
            keyClick(Qt.Key_Right); on("b")
            keyClick(Qt.Key_Down); on("e")
            keyClick(Qt.Key_Tab); onStop("after")
            keyClick(Qt.Key_Backtab); on("e", "back in on the one left")
            keyClick(Qt.Key_Backtab); onStop("before", "one stop backwards too")
            tabs(["e"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(top.pressed, ["e", "e"])
        }
        function test_made_anew() {
            tabs(["a"])
            keyClick(Qt.Key_Right); on("b")
            top.names = ["z", "a", "b", "c"]
            on("b")
            keyClick(Qt.Key_Right); on("c")
            keyClick(Qt.Key_Left)
            top.names = ["z", "a", "c"]
            on("c", "gone: the one in its place")
            grid.onward = after
            top.names = ["z", "a"]
            onStop("after", "or onward")
        }
        function test_the_chosen_one() {
            top.chosen = "d"
            top.chooses = true
            tabs(["d"])
            keyClick(Qt.Key_Up); on("a")
            compare(top.pressed, ["a"], "the arrows choose")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Backtab)
            on("d", "it is still the chosen one")
        }
        function test_nothing_in_it() {
            top.names = []
            keyClick(Qt.Key_Tab)
            verify(grid.activeFocus)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            top.names = ["a", "b"]
            keyClick(Qt.Key_Down)
            on("a")
            compare(top.pressed, [])
        }
    }
}
