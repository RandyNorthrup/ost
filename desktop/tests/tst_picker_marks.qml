// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Enter takes the one Up and Down marked, not whoever took its row when a new
// answer came in (TASK-1272): the voicemail and forwarding picker saves its
// choice at once, the call's People pane rings the person into the call.
// Gone from the answer, the first Enter only marks the first.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }
    Ost.VoicemailTransferPicker {
        id: vm
        onPicked: (mri, oid, name) => t.saved.push(name)
    }

    Ost.PeopleTagPicker {
        id: tags
        x: 380; y: 0
    }
    Ost.PeoplePane {
        id: pane
        x: 0; y: 60; width: 360; height: 330
        canInvite: true
        onInvite: (mri, name) => t.rung.push(name)
    }

    TestCase {
        id: t
        name: "PickerMarks"
        when: windowShown
        property var saved: []
        property var rung: []
        function cleanup() { mouseMove(vmBox(), 1, 1) }
        function init() {
            failOnWarning(/TypeError|ReferenceError|is not a function/)
            saved = []
            rung = []
            pane.people = []
            tags.reset()
            // (Whatever a test left typed goes: a failed one leaves it.)
            vmBox().text = ""
            inviteBox().text = ""
            chatBackend.peopleJson = ""
            vm.forceActiveFocus()
        }
        function find(from, test) {
            if (!from) return null
            if (test(from)) return from
            for (const c of from.children) { const r = find(c, test); if (r) return r }
            return null
        }
        function answer(names) {
            vm.people = names.map((n, i) => ({ id: n.toLowerCase(), name: n }))
            vm.peopleQuery = "de"
        }
        function vmBox() { return vm.children[0].children.find(c => c.Accessible.role === Accessible.EditableText) }
        function typeDe() {
            const field = vmBox()
            field.forceActiveFocus()
            keyClick("d"); keyClick("e")
        }
        function marked() { const r = vm.rows[vm.current]; return r ? r.name : "" }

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

        // A new answer remakes the rows: the row that comes under a pointer
        // that didn't move doesn't take the mark (Qt sends it a hover).
        function vmRow(name) { return find(vm.Window.window.contentItem, it => it.modelData !== undefined && it.modelData !== null && it.modelData.name === name && it.modelData.kind === "person") }
        function test_a_still_pointer_takes_no_mark() {
            typeDe()
            answer(["Dee", "Dev", "Dot"])
            // (Laid out: each row in its place.)
            tryVerify(() => vmRow("Dot") && vmRow("Dot").mapToItem(null, 0, 0).y > vmRow("Dee").mapToItem(null, 0, 0).y, 2000)
            mouseMove(vmRow("Dee"), 30, 25); mouseMove(vmRow("Dee"), 32, 25)
            compare(marked(), "Dee", "a moved pointer marks")
            keyClick(Qt.Key_Down)
            compare(marked(), "Dev")
            answer(["Dot", "Dee", "Dev"])
            tryVerify(() => vmRow("Dee") && vmRow("Dee").mapToItem(null, 0, 0).y > vmRow("Dot").mapToItem(null, 0, 0).y, 2000)
            wait(100)
            compare(marked(), "Dev", "the still pointer took no mark")
            keyClick(Qt.Key_Return)
            compare(saved, ["Dev"])
        }
        // The list opens again under a pointer that lies on its first row.
        function test_a_list_opening_under_a_still_pointer_takes_no_mark() {
            typeDe()
            answer(["Dee", "Dev", "Dot"])
            tryVerify(() => vmRow("Dot") && vmRow("Dot").mapToItem(null, 0, 0).y > vmRow("Dee").mapToItem(null, 0, 0).y, 2000)
            mouseMove(vmRow("Dee"), 30, 25); mouseMove(vmRow("Dee"), 32, 25)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !vmRow("Dee") || !vmRow("Dee").visible, 2000)
            typeDe()
            tryVerify(() => vmRow("Dot") && vmRow("Dot").mapToItem(null, 0, 0).y > vmRow("Dee").mapToItem(null, 0, 0).y, 2000)
            wait(100)
            compare(vm.markedMri, "", "no arrows, no move: no mark")
            keyClick(Qt.Key_Down)
            compare(marked(), "Dev")
            keyClick(Qt.Key_Return)
            compare(saved, ["Dev"])
        }

        // The pointer moved while the list was shut: the list that opens
        // under it saw nothing of that move.
        function test_a_list_opening_under_a_pointer_moved_while_shut_takes_no_mark() {
            typeDe()
            answer(["Dee", "Dev", "Dot"])
            tryVerify(() => vmRow("Dot") && vmRow("Dot").mapToItem(null, 0, 0).y > vmRow("Dee").mapToItem(null, 0, 0).y, 2000)
            const first = vmRow("Dee").mapToItem(null, 30, 25)
            mouseMove(vmRow("Dev"), 30, 25); mouseMove(vmRow("Dev"), 32, 25)
            compare(marked(), "Dev", "a moved pointer marks")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !vmRow("Dee") || !vmRow("Dee").visible, 2000)
            mouseMove(vm.Window.window.contentItem, first.x, first.y)
            typeDe()
            tryVerify(() => vmRow("Dot") && vmRow("Dot").mapToItem(null, 0, 0).y > vmRow("Dee").mapToItem(null, 0, 0).y, 2000)
            wait(100)
            compare(vm.markedMri, "", "no move the list saw: no mark")
            keyClick(Qt.Key_Return)
            compare(saved, ["Dee"])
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

        // The call's People pane: its options come from a search answer, the
        // number's person, and leave out whoever is in the call.
        function inviteBox() { return find(pane, it => it.Accessible.role === Accessible.EditableText && it.Accessible.name === pane.invitePlaceholder) }
        function picker() { return find(pane, it => it.markedMri !== undefined && it.tag !== undefined) }
        function found(names) {
            backend.eventsReply(picker().tag, JSON.stringify({ q: "de", people: names.map(n => ({ mri: "8:orgid:" + n.toLowerCase(), name: n })) }))
        }
        function lit() { const p = picker(); const o = p.options[p.highlighted]; return o ? o.name : "" }
        function typeInvite() { inviteBox().forceActiveFocus(); keyClick("d"); keyClick("e") }

        function test_invite_rings_the_one_marked() {
            typeInvite()
            found(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            compare(lit(), "Dev")
            found(["Dan", "Dot", "Dev"])
            compare(lit(), "Dev", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(rung, ["Dev"])
        }

        function test_invite_after_someone_joined() {
            typeInvite()
            found(["Dee", "Dev", "Dot"])
            keyClick(Qt.Key_Down)
            compare(lit(), "Dev")
            // (Dee joins the call: the options leave her out.)
            pane.people = [{ id: "8:orgid:dee", name: "Dee" }]
            compare(lit(), "Dev", "the mark went along (Dee joined)")
            keyClick(Qt.Key_Return)
            compare(rung, ["Dev"], "the one marked, not who took the row")
        }

        function test_invite_gone_only_marks_the_first() {
            typeInvite()
            found(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            found(["Dan", "Dee"])
            compare(lit(), "", "gone: nothing marked")
            keyClick(Qt.Key_Return)
            compare(rung, [], "Enter rings nobody")
            compare(lit(), "Dan", "it marks the first")
            keyClick(Qt.Key_Return)
            compare(rung, ["Dan"])
        }

        // Add people and Share contact's picker: its matches are the people
        // search's last answer, whatever asked it.
        function tagBox() { return find(tags, it => it.Accessible.role === Accessible.EditableText || (it.cursorPosition !== undefined && it.selectByMouse !== undefined)) }
        function matches(names) { chatBackend.peopleJson = JSON.stringify(names.map(n => ({ id: n.toLowerCase(), name: n }))) }
        function tagLit() { const r = tags.results[tags.current]; return r ? r.name : "" }
        function typeTag() { tagBox().forceActiveFocus(); keyClick("d"); keyClick("e") }

        function test_tag_adds_the_one_marked() {
            typeTag()
            matches(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            compare(tagLit(), "Dev")
            matches(["Dan", "Dot", "Dev"])
            compare(tagLit(), "Dev", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(tags.picked.map(p => p.name), ["Dev"])
        }

        function test_tag_gone_only_marks_the_first() {
            typeTag()
            matches(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            matches(["Dan", "Dee"])
            compare(tagLit(), "", "gone: nothing marked")
            keyClick(Qt.Key_Return)
            compare(tags.picked.length, 0, "Enter adds nobody")
            compare(tagLit(), "Dan", "it marks the first")
            keyClick(Qt.Key_Return)
            compare(tags.picked.map(p => p.name), ["Dan"])
        }
    }
}
