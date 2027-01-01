// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// By keyboard as by mouse (TASK-0857.01 #4): an invitation's "Try again"
// (its notes' page made but not given to the meeting) takes Enter as well
// as Return and Space; the forward and cancel dialogs' Close
// is a Tab stop that Enter, Return or Space press, and their own button is
// a stop too. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: true
    }

    // The notes' requests, recorded.
    QtObject {
        id: fakeNotes
        property var sent: []
        function callNotesRequest(kind, id, payload) { sent = sent.concat([kind]) }
        function tenantId() { return "" }
    }

    TestCase {
        name: "DialogCloseKeys"
        when: windowShown

        function invite() {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "close-keys", subject: "OST-TEST close keys", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: false, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "notResponded", response_requested: true, is_cancelled: false, attendees: []
            }
        }

        function find(item, test) {
            if (!item || item.visible === false)
                return null
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }

        function named(name, scope) {
            return find(scope || root.Window.contentItem, it => it.width > 0 && it.Accessible && String(it.Accessible.name) === name)
        }

        function focused() {
            return root.Window.activeFocusItem
        }

        function label(it) {
            for (let p = it; p; p = p.parent)
                if (p.Accessible && String(p.Accessible.name))
                    return String(p.Accessible.name)
            return "(none)"
        }

        function init() {
            fakeNotes.sent = []
        }

        // (A dialog a failed function left open doesn't spill into the next.)
        function cleanup() {
            for (let i = 0; i < 3 && (form.cancelOpenForTest || form.forwardForTest.open); i++) {
                keyClick(Qt.Key_Escape)
                wait(50)
            }
            verify(!form.cancelOpenForTest && !form.forwardForTest.open, "no dialog left open")
        }

        function test_try_again_takes_enter_return_and_space() {
            form.openEvent(invite(), false)
            wait(200)
            form.notesCommitFailedForTest(fakeNotes)
            const retry = named("Try again")
            verify(retry, "Try again is shown")
            retry.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Enter)
            compare(fakeNotes.sent, ["meetingNotesMade"], "Enter (keypad) tries again")
            form.notesCommitFailedForTest(fakeNotes)
            retry.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            form.notesCommitFailedForTest(fakeNotes)
            retry.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            compare(fakeNotes.sent.length, 3, "Return and Space too")
        }

        function test_forward_close_is_a_tab_stop_and_enter_closes() {
            form.openEvent(invite(), false)
            wait(200)
            form.openForwardForTest()
            tryVerify(() => form.forwardForTest.open, 2000, "Forward opens")
            // (The dialog's own tree: the focus is in its field.)
            let top = focused()
            while (top && top.parent)
                top = top.parent
            const close = named("Close", top)
            verify(close, "its Close is shown")
            const order = []
            close.forceActiveFocus(Qt.TabFocusReason)
            for (let i = 0; i < 12; i++) {
                keyClick(Qt.Key_Tab)
                if (focused() === close)
                    break
                order.push(label(focused()))
            }
            compare(focused(), close, "Tab comes round to Close: " + JSON.stringify(order))
            verify(order.indexOf("Forward") >= 0, "Forward is a stop: " + JSON.stringify(order))
            keyClick(Qt.Key_Enter)
            tryVerify(() => !form.forwardForTest.open, 2000, "Enter on Close closes the dialog")
            form.openForwardForTest()
            tryVerify(() => form.forwardForTest.open, 2000, "open again")
            close.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            tryVerify(() => !form.forwardForTest.open, 2000, "Space on Close closes it")
        }

        function test_cancel_close_is_a_tab_stop_and_return_closes() {
            const ev = invite()
            ev.id = "close-keys-own"; ev.is_organizer = true
            form.openEvent(ev, true)
            form.channel = { teamId: "t", teamName: "OST-TEST team", channelId: "c", channelName: "General" }
            try {
                wait(200)
                form.openCancelForTest("")
                tryVerify(() => form.cancelOpenForTest, 2000, "Cancel meeting? opens")
                const note = named("Add a cancellation note (optional)")
                verify(note, "its note box is shown")
                let top = note
                while (top && top.parent)
                    top = top.parent
                const close = named("Close", top)
                verify(close, "its Close is shown")
                const order = []
                close.forceActiveFocus(Qt.TabFocusReason)
                for (let i = 0; i < 8; i++) {
                    keyClick(Qt.Key_Tab)
                    if (focused() === close)
                        break
                    order.push(label(focused()))
                }
                compare(focused(), close, "Tab comes round to Close: " + JSON.stringify(order))
                compare(order, ["Add a cancellation note (optional)", "Cancel meeting"], "the note, then Cancel meeting")
                keyClick(Qt.Key_Return)
                tryVerify(() => !form.cancelOpenForTest, 2000, "Return on Close closes it")
            } finally {
                form.channel = null
            }
        }
    }
}
