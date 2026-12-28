// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// "Save as a template" by keyboard (RecapTemplateNameDialog.qml, TASK-0857):
// it opens on the name; Cancel, Save (while there is a name to save) and
// Close are a Tab stop each, Enter or Space pressing once; Esc closes, the
// focus back where it was. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.RecapTemplateNameDialog { id: dlg; onConfirmed: name => top.saved = top.saved.concat([name]) }
    property var saved: []

    KeyTestCase {
        name: "RecapTemplateNameKeys"

        function start(name) {
            top.saved = []
            opener.forceActiveFocus()
            dlg.openFor(name || "", [{ id: "T1", name: "Taken" }])
            tryVerify(() => dlg.opened)
            onStop("Template name", "it opens on the name")
        }
        function cleanup() { guarded(); dlg.close(); tryVerify(() => !dlg.visible) }
        function closed(why) {
            tryVerify(() => !dlg.visible, 1000, why)
            onStop("opener", "the focus back where it was")
        }

        function test_tab_order() {
            start("Notes")
            tabs(["Cancel", "Save", "Close"])
            keyClick(Qt.Key_Tab)
            onStop("Template name", "round")
            keyClick(Qt.Key_Backtab)
            on("Close")
            keyClick(Qt.Key_Backtab)
            on("Save")
        }
        function test_save_is_a_stop_only_while_on() {
            start("")
            tabs(["Cancel", "Close"])
            keyClick(Qt.Key_Tab)
            for (const c of "Taken") keyClick(c)
            verify(dlg.stateForTest().error !== "")
            tabs(["Cancel", "Close"])
            keyClick(Qt.Key_Tab)
            keyClick("2")
            compare(dlg.stateForTest().error, "")
            tabs(["Cancel", "Save"])
            keyClick(Qt.Key_Return)
            closed("saved")
            compare(top.saved, ["Taken2"])
        }
        function test_space_saves_once() {
            start("Notes")
            tabs(["Cancel", "Save"])
            keyClick(Qt.Key_Space)
            closed("saved")
            compare(top.saved, ["Notes"])
        }
        function test_cancel_close_and_escape() {
            for (const go of [["Cancel"], ["Cancel", "Save", "Close"]]) {
                for (const key of [Qt.Key_Return, Qt.Key_Space]) {
                    start("Notes")
                    tabs(go)
                    keyClick(key)
                    closed(go[go.length - 1])
                }
            }
            start("Notes")
            tabs(["Cancel"])
            keyClick(Qt.Key_Escape)
            closed("Esc")
            compare(top.saved, [])
        }
    }
}
