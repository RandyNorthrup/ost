// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A new meeting's TransactionId (TASK-1213): made when the form opens, as
// Teams' form makes its clientOptimisticEventId, and sent unchanged by every
// Save of that form through calendarAction("schedule"), a Save after one
// that failed too; the next new form has its own; an event that exists
// sends none. Every Save also sends what the first one sent (firstTry), so a
// meeting that try made is compared with the form; when the service may
// have the meeting but it couldn't be read back, the form takes a new id
// and its next Save is a new create. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Backend { id: backend; mockReturns: ({ safeRichHtml: h => h, regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    SignalSpy {
        id: actions
        target: view
        signalName: "calendarAction"
    }

    TestCase {
        name: "MeetingFormTransactionId"
        when: windowShown

        // (The form before closed first: over one with changes a new one
        // asks "Discard event".)
        function newForm() {
            view.closeForm()
            view.newAgentMeeting(null, "Plan", "2027-01-11T09:00:00", 30, "")
            verify(view.form, "the form")
            return view.form
        }
        // The one schedule a Save sent: its form.
        function scheduled(form) { return sentWith(form).form }
        function sentWith(form) {
            actions.clear()
            form.primaryAction()
            const sent = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "schedule")
                    sent.push(JSON.parse(actions.signalArguments[i][1]))
            compare(sent.length, 1, "one schedule")
            return sent[0]
        }

        function test_every_save_of_a_form_sends_the_same_id() {
            const form = newForm()
            const first = scheduled(form).transactionId
            verify(/^\d+-\d+-\d+-\d+-\d+$/.test(first), "five numbers joined with -: " + first)
            // (A Save that got no answer, or was refused: the form stays.)
            view.actionDone("schedule", "", "We could not schedule this meeting. Please try again.")
            verify(form.visible, "still open")
            form.location = "Room 1"
            compare(scheduled(form).transactionId, first, "saved again: the same id")
            compare(scheduled(form).transactionId, first, "and again")
        }

        function test_each_new_form_has_its_own() {
            const a = scheduled(newForm()).transactionId
            const b = scheduled(newForm()).transactionId
            verify(a.length > 0 && b.length > 0, "both have one")
            verify(a !== b, "a new form, a new id: " + a + " / " + b)
        }

        function test_an_event_that_exists_sends_none() {
            const form = newForm()
            verify(form.transactionId.length > 0, "the new form's")
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            form.openEvent({ id: "tx-1", subject: "Kept", event_type: "singleInstance", start_utc: at.toISOString(),
                             end_utc: new Date(at.getTime() + 1800000).toISOString(), is_organizer: true,
                             organizer: "Test", organizer_address: "t@example.com", response: "organizer",
                             is_cancelled: false, attendees: [] }, true)
            compare(form.transactionId, "", "cleared when an event opens")
            compare(form.form(false, 0).transactionId, "", "an update sends none")
        }

        // Every Save sends the first Save's content: the form changed since
        // is compared with the meeting that try may have made.
        function test_every_save_sends_what_the_first_sent() {
            const form = newForm()
            const first = scheduled(form)
            compare(first.firstTry.subject, "Plan", "the first Save's own")
            verify(first.firstTry.firstTry === undefined, "not nested")
            view.actionDone("schedule", "", "The connection timed out")
            form.location = "Room 2"
            const second = scheduled(form)
            compare(second.location, "Room 2")
            compare(second.firstTry.location, "", "still the first Save's content")
            compare(second.firstTry.transactionId, first.transactionId)
        }

        // The meeting took a Save's update but not its patch (Codex on
        // #1080): the next Save compares body and repeat with what that Save
        // sent (A -> B taken, then back to A: A goes out as a change), the
        // first Save's other values staying; another failure moves nothing.
        function test_an_update_taken_moves_what_body_and_repeat_compare_with() {
            const form = newForm()
            form.setBody("<p>Agenda A</p>")
            const first = scheduled(form)
            verify(first.bodyHtml.indexOf("Agenda A") >= 0, first.bodyHtml)
            view.actionDone("schedule", "", "The connection timed out")
            form.setBody("<p>Agenda B</p>")
            form.location = "Room 3"
            const second = scheduled(form)
            verify(second.firstTry.bodyHtml.indexOf("Agenda A") >= 0, "still the first Save's body")
            view.actionDone("schedule", JSON.stringify({ updateTaken: true }),
                            "This meeting was scheduled, but your latest changes weren't saved. Save again to send them.")
            verify(form.visible, "still open")
            form.setBody("<p>Agenda A</p>")
            const third = scheduled(form)
            verify(third.firstTry.bodyHtml.indexOf("Agenda B") >= 0, "B, what the meeting has now: " + third.firstTry.bodyHtml)
            compare(third.firstTry.recurrence, second.recurrence, "the repeat as last sent")
            compare(third.firstTry.location, "", "the first Save's other values")
            compare(third.transactionId, first.transactionId, "the same id")
            // (A failure that took nothing moves nothing.)
            view.actionDone("schedule", "", "We could not schedule this meeting. Please try again.")
            verify(scheduled(form).firstTry.bodyHtml.indexOf("Agenda B") >= 0)
        }

        // A definite no to the first Save's create made nothing (Codex on
        // #1080): the next Save is the first try again, so A refused, then
        // B with no answer, compares a meeting B may have made with B. Any
        // other failure may have made it: the first try stays, also through
        // a definite no after it.
        function test_a_refused_save_is_no_first_try_unless_one_may_have_made_it() {
            const form = newForm()
            form.setBody("<p>Agenda A</p>")
            scheduled(form)
            view.actionDone("schedule", JSON.stringify({ createRefused: true }), "We could not schedule this meeting. Please try again.")
            verify(form.visible, "still open")
            form.setBody("<p>Agenda B</p>")
            const second = scheduled(form)
            verify(second.firstTry.bodyHtml.indexOf("Agenda B") >= 0, "B is the first try now: " + second.firstTry.bodyHtml)
            view.actionDone("schedule", "", "The connection timed out")
            form.setBody("<p>Agenda A</p>")
            const third = scheduled(form)
            verify(third.firstTry.bodyHtml.indexOf("Agenda B") >= 0, "B kept: it may have made the meeting")
            view.actionDone("schedule", JSON.stringify({ createRefused: true }), "We could not schedule this meeting. Please try again.")
            verify(scheduled(form).firstTry.bodyHtml.indexOf("Agenda B") >= 0, "kept through a later no")
            compare(third.transactionId, second.transactionId, "the same id throughout")
        }

        // A Save's update had no clear answer (TASK-1214): the meeting may
        // have its body and repeat or the first Save's, so the next Save
        // sends both what it sent and the first try's (A, B maybe taken,
        // then A again: A goes out, compared with B); an update taken since
        // leaves only what it sent.
        function test_an_update_maybe_taken_is_compared_with_too() {
            const form = newForm()
            form.setBody("<p>Agenda A</p>")
            const first = scheduled(form)
            verify(first.maybeSent === undefined, "none before")
            view.actionDone("schedule", "", "The connection timed out")
            form.setBody("<p>Agenda B</p>")
            const second = scheduled(form)
            view.actionDone("schedule", JSON.stringify({ updateMaybeTaken: true }),
                            "This meeting was scheduled, but your latest changes weren't saved. Save again to send them.")
            verify(form.visible, "still open")
            form.setBody("<p>Agenda A</p>")
            const third = scheduled(form)
            verify(third.firstTry.bodyHtml.indexOf("Agenda A") >= 0, "the first try's kept: " + third.firstTry.bodyHtml)
            compare(third.maybeSent.length, 1)
            verify(third.maybeSent[0].bodyHtml.indexOf("Agenda B") >= 0, "B, what the meeting may have: " + third.maybeSent[0].bodyHtml)
            compare(third.maybeSent[0].recurrence, second.recurrence, "the repeat as sent")
            compare(third.transactionId, first.transactionId, "the same id")
            // (Taken since: the meeting has that Save's, nothing maybe.)
            view.actionDone("schedule", JSON.stringify({ updateTaken: true }),
                            "This meeting was scheduled, but your latest changes weren't saved. Save again to send them.")
            verify(scheduled(form).maybeSent === undefined, "cleared")
        }

        // A recovery that found the meeting gives its id: the form's next
        // Saves send it (the meeting is read by it, never looked for by
        // time again: Codex on #1080); a new id clears it.
        function test_the_meeting_found_is_sent_by_its_id() {
            const form = newForm()
            const first = scheduled(form)
            verify(first.foundId === undefined, "none before")
            view.actionDone("schedule", JSON.stringify({ updateTaken: true, foundId: "IMM-1" }),
                            "This meeting was scheduled, but your latest changes weren't saved. Save again to send them.")
            compare(scheduled(form).foundId, "IMM-1")
            view.actionDone("schedule", "", "We could not schedule this meeting. Please try again.")
            compare(scheduled(form).foundId, "IMM-1", "kept through another failure")
            view.actionDone("schedule", JSON.stringify({ renewTransactionId: true }),
                            "This meeting may already have been scheduled. Check your calendar before you try again.")
            verify(scheduled(form).foundId === undefined, "a new id: none")
        }

        // "This meeting may already have been scheduled": the form stays
        // open and takes a new id; its next Save is a new create.
        function test_after_may_exist_the_next_save_is_a_new_create() {
            const form = newForm()
            const first = scheduled(form)
            view.actionDone("schedule", JSON.stringify({ renewTransactionId: true }),
                            "This meeting may already have been scheduled. Check your calendar before you try again.")
            verify(form.visible, "still open")
            const next = scheduled(form)
            verify(/^\d+-\d+-\d+-\d+-\d+$/.test(next.transactionId), next.transactionId)
            verify(next.transactionId !== first.transactionId, "a new id")
            compare(next.firstTry.transactionId, next.transactionId, "its own first try")
            // (Another failure keeps the id.)
            view.actionDone("schedule", "", "We could not schedule this meeting. Please try again.")
            compare(scheduled(form).transactionId, next.transactionId)
        }
    }
}
