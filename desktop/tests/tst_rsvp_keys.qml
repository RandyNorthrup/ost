// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The RSVP popover by keyboard as by mouse (TASK-0857.01 #1, Teams 26334's
// components-calendar-rsvp-popover): it opens from RSVP by Enter; the focus
// starts on the email box, or on Accept when the organizer hasn't requested
// responses; Tab goes round inside it (Close, Notify organizer, the box,
// Accept, Tentative, Decline); Enter and Space act; Esc closes it with the
// focus back on RSVP. Offscreen (tools/ci/qml-tests.sh).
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

    SignalSpy {
        id: answers
        target: form
        signalName: "respond"
    }

    // (Notify organizer's kind of switch, on its own.)
    Ost.MeetingForm.OutlookSwitch { id: loneSwitch; accessible: "Switch" }
    SignalSpy { id: loneSpy; target: loneSwitch; signalName: "toggled" }

    TestCase {
        name: "RsvpKeys"
        when: windowShown

        function invite(requested) {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "rsvp-keys-" + requested, subject: "OST-TEST rsvp keys", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: false, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "notResponded", response_requested: requested, is_cancelled: false, attendees: []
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

        function named(name) {
            return find(root.Window.contentItem, it => String(it.Accessible.name) === name
                        && [Accessible.Button, Accessible.CheckBox, Accessible.EditableText].indexOf(it.Accessible.role) >= 0)
        }

        function focused() {
            return root.Window.activeFocusItem
        }

        function label(it) {
            return it ? String(it.Accessible.name) : "(none)"
        }

        function openByKey(requested) {
            form.openEvent(invite(requested), false)
            // (The page settles first: it takes the focus when it has loaded.)
            wait(200)
            const rsvp = named("RSVP")
            verify(rsvp, "RSVP is shown on the invitation")
            rsvp.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            tryVerify(() => form.rsvpPopOpenForTest, 2000, "Enter on RSVP opens the popover")
            return rsvp
        }

        function init() {
            answers.clear()
        }

        function cleanup() {
            form.rsvpForTest(false)
            form.closeRsvpNoteForTest()
        }

        // A switch turned off while it has the focus: the keys do nothing,
        // and once the focus moves on it is no stop.
        function test_a_switch_turned_off_with_the_focus() {
            loneSwitch.enabledState = true
            loneSwitch.forceActiveFocus(Qt.TabFocusReason)
            loneSpy.clear()
            loneSwitch.enabledState = false
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(loneSpy.count, 0)
            form.forceActiveFocus(Qt.TabFocusReason)
            compare(loneSwitch.activeFocusOnTab, false, "no stop once the focus left")
        }

        function test_not_requested_starts_on_accept_and_esc_goes_back_to_rsvp() {
            const rsvp = openByKey(false)
            compare(label(focused()), "Accept", "the focus starts on Accept")
            verify(find(root.Window.contentItem, it => it.text === "Organizer hasn't requested responses."), "Teams' line instead of the switch")
            verify(!named("Notify organizer"), "no Notify organizer")
            const order = []
            for (let i = 0; i < 4; i++) {
                keyClick(Qt.Key_Tab)
                order.push(label(focused()))
            }
            compare(order, ["Tentative", "Decline", "Close", "Accept"], "Tab goes round inside the popover")
            keyClick(Qt.Key_Backtab)
            compare(label(focused()), "Close", "Shift+Tab goes back")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !form.rsvpPopOpenForTest, 2000, "Esc closes it")
            verify(rsvp.activeFocus, "the focus is back on RSVP")
            compare(answers.count, 0, "nothing answered")
        }

        function test_requested_starts_in_the_email_box_and_tabs_round() {
            openByKey(true)
            compare(label(focused()), "Write an email (optional)", "the focus starts in the email box")
            const order = []
            for (let i = 0; i < 6; i++) {
                keyClick(Qt.Key_Tab)
                order.push(label(focused()))
            }
            compare(order, ["Accept", "Tentative", "Decline", "Close", "Notify organizer", "Write an email (optional)"],
                    "Tab: the box, Accept, Tentative, Decline, Close, Notify organizer, round")
        }

        function test_space_switches_notify_and_the_box_goes_with_it() {
            openByKey(true)
            const sw = named("Notify organizer")
            sw.forceActiveFocus(Qt.TabFocusReason)
            verify(sw.Accessible.checked, "on to start with")
            keyClick(Qt.Key_Space)
            verify(!sw.Accessible.checked, "Space turns it off")
            keyClick(Qt.Key_Tab)
            compare(label(focused()), "Accept", "the hidden box is no stop")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            verify(sw.Accessible.checked, "Enter turns it on again")
        }

        function test_enter_and_space_answer() {
            openByKey(true)
            keyClick(Qt.Key_T)
            keyClick(Qt.Key_Tab)
            compare(label(focused()), "Accept")
            keyClick(Qt.Key_Return)
            compare(answers.count, 1, "Enter on Accept answers")
            compare(Array.prototype.slice.call(answers.signalArguments[0], 0, 3), ["Accept", true, "t"], "Accept, sent, with what was typed")
            openByKey(true)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            compare(label(focused()), "Tentative")
            keyClick(Qt.Key_Space)
            compare(answers.count, 2, "Space on Tentative answers")
            compare(answers.signalArguments[1][0], "Tentative")
            openByKey(false)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            compare(label(focused()), "Decline")
            keyClick(Qt.Key_Enter)
            compare(answers.count, 3, "Enter (keypad) on Decline answers")
            compare(Array.prototype.slice.call(answers.signalArguments[2], 0, 2), ["Decline", false], "not requested: no email")
        }

        // (A ring: the stop's 2 px outline child.)
        function ringShown(it) {
            for (let i = 0; i < it.children.length; i++) {
                const c = it.children[i]
                if (c.border && c.border.width === 2 && c.anchors.margins === -2)
                    return c.visible
            }
            return null
        }

        function test_opened_by_mouse_no_ring_until_a_key_moves_the_focus() {
            form.openEvent(invite(false), false)
            wait(200)
            form.rsvpForTest(true)
            tryVerify(() => form.rsvpPopOpenForTest, 2000, "open")
            compare(label(focused()), "Accept", "the focus on Accept")
            compare(ringShown(focused()), false, "no ring on Accept: opened by mouse")
            keyClick(Qt.Key_Tab)
            compare(label(focused()), "Tentative")
            compare(ringShown(focused()), true, "Tab: the ring shows")
        }

        function test_opened_by_keyboard_the_ring_shows_at_once() {
            openByKey(false)
            compare(ringShown(focused()), true, "the ring on Accept")
        }

        // (#5: every answer from the form, the Outlook page's RSVP with note
        // too, goes without an email when no responses were requested.)
        function test_an_answer_sends_an_email_only_when_responses_were_requested() {
            form.openEvent(invite(true), false)
            form.confirmRsvpNoteForTest("Decline", "m")
            compare(answers.count, 1)
            compare(Array.prototype.slice.call(answers.signalArguments[0], 0, 3), ["Decline", true, "m"], "requested: sendResponse true, with the note")
            form.openEvent(invite(false), false)
            wait(100)
            const rsvp = named("RSVP")
            verify(rsvp, "RSVP is shown")
            mouseClick(rsvp)
            tryVerify(() => form.rsvpPopOpenForTest, 2000, "the popover opens")
            form.rsvpAnswerForTest("Accept")
            compare(answers.count, 2)
            compare(Array.prototype.slice.call(answers.signalArguments[1], 0, 3), ["Accept", false, ""], "not requested: sendResponse false, no note")
            // (The page bar's and the answer menu's answers ask for an email;
            // with no responses requested none goes.)
            form.answerInvite("Tentative", true, "", false)
            compare(answers.count, 3)
            compare(Array.prototype.slice.call(answers.signalArguments[2], 0, 2), ["Tentative", false], "not requested: sendResponse false")
        }

        // No path takes a note it would drop: with no responses requested an
        // answer goes without an email, so RSVP with note isn't offered
        // (neither the answer menu's entry nor the page bar's button, and
        // the dialog doesn't open), and the popover has no box; through the
        // series question a note goes as typed when responses were
        // requested, and none goes when they weren't.
        function test_no_path_drops_a_typed_note() {
            form.openEvent(invite(false), false)
            wait(100)
            verify(form.rsvpItemsForTest.indexOf("RSVP with note") < 0, "not in the answer menu: " + JSON.stringify(form.rsvpItemsForTest))
            verify(!find(root.Window.contentItem, it => String(it.Accessible.name) === "RSVP with note" && it.width > 0), "no RSVP with note button")
            form.openRsvpNoteForTest()
            wait(50)
            verify(!form.rsvpNoteOpen, "the dialog doesn't open")
            form.confirmRsvpNoteForTest("Accept", "lost")
            compare(answers.count, 0, "nothing sent with a note that would be dropped")
            form.openEvent(invite(true), false)
            wait(100)
            verify(form.rsvpItemsForTest.indexOf("RSVP with note") >= 0, "requested: offered")
            form.openRsvpNoteForTest()
            tryVerify(() => form.rsvpNoteOpen, 2000, "requested: the dialog opens")
            form.closeRsvpNoteForTest()
            for (const requested of [true, false]) {
                const ev = invite(requested)
                ev.id = "rsvp-keys-series-" + requested; ev.event_type = "occurrence"; ev.series_master_id = "rsvp-keys-master"
                form.openEvent(ev, false)
                wait(200)
                verify(form.isSeries, "a series' occurrence")
                const rsvp = named("RSVP")
                verify(rsvp, "RSVP is shown on the occurrence")
                rsvp.forceActiveFocus(Qt.TabFocusReason)
                keyClick(Qt.Key_Return)
                tryVerify(() => form.rsvpPopOpenForTest, 2000, "Enter on RSVP opens the popover")
                if (requested) {
                    keyClick(Qt.Key_T)
                } else {
                    verify(!named("Write an email (optional)"), "not requested: no box to type in")
                }
                const before = answers.count
                verify(form.rsvpAnswerForTest("Accept"), "Accept pressed")
                // (The series question: This event, by keyboard.)
                wait(100)
                keyClick(Qt.Key_Return)
                tryCompare(answers, "count", before + 1, 2000, "the series question answered")
                compare(Array.prototype.slice.call(answers.signalArguments[before], 0, 4), requested ? ["Accept", true, "t", false] : ["Accept", false, "", false],
                        requested ? "requested: the note goes with the email" : "not requested: no email, no note")
            }
        }
    }
}
