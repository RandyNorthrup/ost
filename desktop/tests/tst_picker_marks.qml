// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Enter takes the one Up and Down marked, not whoever took its row when a new
// answer came in (TASK-1272): the voicemail and forwarding picker saves its
// choice at once. Gone from the answer, the first Enter only marks the first.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend
    Ost.VoicemailTransferPicker {
        id: vm
        onPicked: (mri, oid, name) => t.saved.push(name)
    }

    TestCase {
        id: t
        name: "PickerMarks"
        when: windowShown
        property var saved: []
        function init() {
            failOnWarning(/TypeError|ReferenceError|is not a function/)
            saved = []
            vm.forceActiveFocus()
        }
        function answer(names) {
            vm.people = names.map((n, i) => ({ id: n.toLowerCase(), name: n }))
            vm.peopleQuery = "de"
        }
        function typeDe() {
            const field = vm.children[0].children.find(c => c.Accessible.role === Accessible.EditableText)
            field.forceActiveFocus()
            keyClick("d"); keyClick("e")
        }
        function marked() { return vm.current >= 0 ? vm.rows[vm.current].name : "" }

        function test_the_mark_stays_on_its_person() {
            typeDe()
            answer(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            compare(marked(), "Dev")
            // (More come in for what was typed, in another order.)
            answer(["Dan", "Dot", "Dev"])
            compare(marked(), "Dev", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(saved, ["Dev"], "the one marked is saved")
        }

        function test_gone_enter_only_marks_the_first() {
            typeDe()
            answer(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            compare(marked(), "Dev")
            answer(["Dan", "Dee"])
            compare(marked(), "", "gone: nothing marked")
            keyClick(Qt.Key_Return)
            compare(saved, [], "Enter saves nobody")
            compare(marked(), "Dan", "it marks the first")
            keyClick(Qt.Key_Return)
            compare(saved, ["Dan"], "a second Enter saves it")
        }
    }
}
