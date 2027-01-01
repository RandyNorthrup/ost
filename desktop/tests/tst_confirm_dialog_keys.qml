// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The app's confirmation dialogs by keyboard (ConfirmDialog.qml, TASK-0857):
// one opens with the focus in it but on no button, so an Enter typed as it
// comes up answers nothing, the second time too; Tab goes to Close, the
// checkbox or the leading button, Cancel and the primary action; Esc closes,
// the focus back where it was. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.ConfirmDialog { id: ask; title: "Remove Polls?"; body: "It goes."; confirmText: "Remove" }
    Ost.ConfirmDialog { id: full; closeButton: true; checkText: "Don't ask again" }
    Ost.ConfirmDialog { id: leads; leadingText: "Preview email"; confirmText: "Publish"; stacked: true }
    Ost.LeaveSelectionDialog { id: leave }

    KeyTestCase {
        id: t
        name: "ConfirmDialogKeys"
        /// What the dialogs said, in order.
        property var said: []
        Repeater {
            model: [ask, full, leads, leave]
            Item {
                id: ear
                required property var modelData
                Connections {
                    target: ear.modelData
                    function onConfirmed() { t.said.push("confirmed") }
                    function onCancelled() { t.said.push("cancelled") }
                    function onLeading() { t.said.push("leading") }
                }
            }
        }
        function start(d) {
            said = []
            opener.forceActiveFocus()
            d.open()
            tryVerify(() => d.opened)
        }
        function closed(d) {
            tryVerify(() => !d.visible)
            tryVerify(() => opener.activeFocus, 1000, "the focus is back where it was")
        }
        function says(d, words) {
            verify(d.contentItem.activeFocus)
            compare(d.contentItem.Accessible.role, Accessible.Dialog)
            compare(d.contentItem.Accessible.name, words)
        }
        function enters() { for (const k of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) keyClick(k) }
        function cleanup() { guarded(); theme.highContrast = false; for (const d of [ask, full, leads, leave]) d.close() }

        function test_enter_answers_nothing_as_it_opens() {
            start(ask)
            enters()
            verify(ask.opened)
            compare(said, [])
            tabs(["Cancel", "Remove"])
            keyClick(Qt.Key_Return)
            closed(ask)
            compare(said, ["confirmed"])
            // (Remove was the last to have the focus in it.)
            start(ask)
            enters()
            verify(ask.opened, "opened again")
            compare(said, [])
            tabs(["Cancel"])
        }

        // What has the focus as it comes up is what a screen reader says.
        function test_the_question_is_said_as_it_opens() {
            for (let i = 0; i < 2; i++) {
                start(ask)
                says(ask, "Remove Polls? It goes.")
                ask.close()
                closed(ask)
            }
            // (A text that changes while it is open; a question without one.)
            ask.body = "It went."
            start(ask)
            says(ask, "Remove Polls? It went.")
            ask.body = "It goes."
            says(ask, "Remove Polls? It goes.")
            ask.bodyless = true
            says(ask, "Remove Polls?")
            ask.bodyless = false
        }

        function test_cancel_and_esc() {
            start(ask)
            tabs(["Cancel", "Remove", "Cancel"])
            keyClick(Qt.Key_Backtab)
            on("Remove")
            keyClick(Qt.Key_Backtab)
            on("Cancel")
            keyClick(Qt.Key_Space)
            closed(ask)
            compare(said, ["cancelled"])
            start(ask)
            tabs(["Cancel", "Remove"])
            keyClick(Qt.Key_Escape)
            closed(ask)
            compare(said, [], "Esc is no Cancel")
        }

        function test_close_and_the_checkbox() {
            start(full)
            tabs(["Close", "Don't ask again"])
            keyClick(Qt.Key_Space)
            compare(full.checked, true)
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Return)
            compare(full.checked, false)
            keyClick(Qt.Key_Space)
            tabs(["Cancel", "End"])
            keyClick(Qt.Key_Enter)
            closed(full)
            compare(said, ["confirmed"])
            compare(full.checked, true)
            start(full)
            compare(full.checked, false)
            tabs(["Close"])
            keyClick(Qt.Key_Return)
            closed(full)
            compare(said, [])
        }

        function test_the_leading_button() {
            start(leads)
            tabs(["Preview email"])
            keyClick(Qt.Key_Return)
            compare(said, ["leading"])
            verify(leads.opened)
            tabs(["Cancel", "Publish", "Preview email"])
        }

        // One made from it (LeaveSelectionDialog.qml).
        function test_one_made_from_it() {
            start(leave)
            tabs(["Cancel", "Discard"])
            keyClick(Qt.Key_Space)
            closed(leave)
            compare(said, ["confirmed"])
        }

        function test_the_outline_in_high_contrast() {
            theme.highContrast = true
            start(ask)
            tabs(["Cancel"])
            ringSeenOn(focused().color)
            tabs(["Remove"])
            ringSeenOn(focused().color)
        }

        function test_the_mouse_takes_no_focus() {
            start(full)
            mouseClick(named(full.contentItem, "Don't ask again")[0])
            compare(full.checked, true)
            verify(focusName() !== "Don't ask again")
            mouseClick(named(full.contentItem, "Cancel")[0])
            closed(full)
            compare(said, ["cancelled"])
        }
    }
}
