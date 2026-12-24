// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A new meeting's Options pane through CalendarView's onSubmit (TASK-1091):
// what the user picked in "Who can bypass the lobby?" and "Record and
// transcribe automatically" reaches calendarAction("schedule") as the
// meeting options to set, only what was picked; both lists open at
// "Organization default", which sends nothing, and every real value picked
// ("Off" too) is sent; a meeting without Teams offers none. The form
// closes as soon as the meeting exists; the options' own answer that came
// after ("newMeetingOptions") names those not set until the notice is
// closed, with Try again for exactly those picks on that meeting; a
// meeting gone or changed since says so; the options dialog says which
// are still being set. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    // (The form's bodies go through the backend's sanitizer: as given.)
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
        name: "NewMeetingOptions"
        when: windowShown

        function newForm() {
            view.newAgentMeeting(null, "Plan", "2027-01-11T09:00:00", 30, "")
            const form = view.form
            verify(form, "the form")
            // (A Teams meeting, whatever the organization's default for new
            // events: the pane is offered with one.)
            form.online = true
            return form
        }
        function drop(name) {
            const d = findChild(view, name)
            verify(d, name)
            return d
        }
        // The one schedule the save sent.
        function scheduled(form) {
            actions.clear()
            form.primaryAction()
            const sent = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "schedule")
                    sent.push(JSON.parse(actions.signalArguments[i][1]))
            compare(sent.length, 1, "one schedule")
            return sent[0]
        }

        function test_the_picks_reach_the_schedule() {
            const form = newForm()
            drop("lobbyBypassDropdown").chosen("Only organizers and co-organizers")
            drop("recordAutoDropdown").chosen("On")
            const a = scheduled(form)
            compare(a.options, { AutoAdmittedUsers: "OrganizerOnly", AutoRecordAndTranscribeMode: "AutoRecordingAndTranscription" })
            compare(a.form.subject, "Plan")
        }

        // Both lists open at "Organization default", which claims no value
        // and sends nothing; every real value is a pick and is sent, "Off"
        // too; going back to the default takes the pick away.
        function test_the_organizations_default_sends_nothing_and_off_is_sent() {
            let form = newForm()
            const rec = drop("recordAutoDropdown")
            const lobby = drop("lobbyBypassDropdown")
            compare(rec.value, "Organization default")
            compare(lobby.value, "Organization default")
            compare(scheduled(form).options, {}, "untouched: nothing sent")
            form = newForm()
            drop("recordAutoDropdown").chosen("Off")
            drop("lobbyBypassDropdown").chosen("People in my org and guests")
            compare(scheduled(form).options, { AutoRecordAndTranscribeMode: "Off", AutoAdmittedUsers: "EveryoneInCompany" }, "Off chosen: sent")
            form = newForm()
            drop("recordAutoDropdown").chosen("On")
            drop("recordAutoDropdown").chosen("Organization default")
            compare(drop("recordAutoDropdown").value, "Organization default")
            compare(scheduled(form).options, {}, "back to the default: nothing sent")
            // A new form forgets the last one's picks.
            form = newForm()
            drop("lobbyBypassDropdown").chosen("Everyone")
            form = newForm()
            compare(drop("lobbyBypassDropdown").value, "Organization default")
            compare(scheduled(form).options, {})
        }

        // A virtual appointment's recording starts at the default too.
        function test_a_virtual_appointment_claims_no_recording_value() {
            view.openVirtualAppointment()
            verify(view.form.virtualAppointment, "a virtual appointment")
            compare(drop("recordAutoDropdown").value, "Organization default")
            compare(view.form.optionPicks, {})
        }

        function test_an_event_without_teams_offers_no_options() {
            const form = newForm()
            drop("lobbyBypassDropdown").chosen("Everyone")
            form.online = false
            verify(!drop("lobbyBypassDropdown").visible, "no lobby option")
            verify(!drop("recordAutoDropdown").visible, "no record option")
            compare(scheduled(form).options, {})
        }

        // A new meeting's options answer (its join link names the meeting).
        function answer(subject, failed, extra) {
            const picks = { AutoAdmittedUsers: "OrganizerOnly", AutoRecordAndTranscribeMode: "AutoRecordingAndTranscription" }
            return JSON.stringify(Object.assign({ joinUrl: "https://teams.microsoft.com/l/meetup-join/" + subject, subject: subject, picks: picks,
                                                  set: Object.keys(picks).filter(n => failed.indexOf(n) < 0), failed: failed, error: failed.length ? "500" : "",
                                                  seen: { AutoAdmittedUsers: "EveryoneInCompany", AutoRecordAndTranscribeMode: "Off" }, gone: false, changed: false }, extra || {}))
        }
        function link(subject) { return "https://teams.microsoft.com/l/meetup-join/" + subject }
        function retries() {
            const sent = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "retryMeetingOptions") sent.push(JSON.parse(actions.signalArguments[i][1]))
            return sent
        }
        function tryAgainButton() {
            const b = findChild(view, "optionsTryAgain")
            verify(b, "Try again")
            return b
        }

        // The schedule answer: the form closes at once, the picks still
        // being set (nothing said yet).
        function test_the_form_closes_when_the_meeting_exists() {
            view.optionsNotSet = []
            const form = newForm()
            verify(form.visible)
            view.actionDone("schedule", JSON.stringify({ id: "E", meetingOptions: { pending: ["AutoAdmittedUsers"], joinUrl: link("Plan"), subject: "Plan" } }), "")
            verify(!form.visible, "closed before the options are set")
            compare(view.optionsNotSet, [], "nothing said while they're being set")
        }

        function test_options_not_set_are_said_until_closed() {
            const notice = findChild(view, "optionsNotSetNotice")
            verify(notice, "the notice")
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Plan", ["AutoAdmittedUsers"]), "")
            verify(notice.visible, "said")
            compare(view.optionsNotSet.length, 1)
            compare(view.optionsNotSet[0].subject, "Plan")
            compare(view.optionsNotSet[0].options, "\u201cWho can bypass the lobby?\u201d")
            wait(200)
            verify(notice.visible, "still said")
            // Another meeting's options all set: nothing more said, nothing taken back.
            view.actionDone("newMeetingOptions", answer("Other", []), "")
            compare(view.optionsNotSet.length, 1)
            verify(notice.visible)
            view.optionsNotSet = []
            verify(!notice.visible, "closed")
        }

        // "Only organizers" not set: the meeting stays open to more people,
        // so its line stays (no time limit) until Close.
        function test_the_lobby_not_set_stays_until_closed() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Board", ["AutoAdmittedUsers"]), "")
            wait(1500)
            compare(view.optionsNotSet.length, 1)
            compare(view.optionsNotSet[0].state, "failed")
            verify(tryAgainButton().visible)
            view.optionsNotSet = []
        }

        // Try again sends exactly the picks not set (the lobby's
        // OrganizerOnly), to that meeting's link, with the values read then.
        function test_try_again_sends_exactly_the_lobby_pick_to_that_meeting() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Other", ["AutoRecordAndTranscribeMode"]), "")
            view.actionDone("newMeetingOptions", answer("Board", ["AutoAdmittedUsers"]), "")
            actions.clear()
            view.retryMeetingOptions(view.optionsNotSet[1])
            compare(retries(), [{ joinUrl: link("Board"), subject: "Board", picks: { AutoAdmittedUsers: "OrganizerOnly" },
                                  seen: { AutoAdmittedUsers: "EveryoneInCompany", AutoRecordAndTranscribeMode: "Off" } }])
            compare(view.optionsNotSet.map(l => l.state), ["failed", "retrying"])
            // (Not twice while it's being tried.)
            view.retryMeetingOptions(view.optionsNotSet[1])
            compare(retries().length, 1)
            view.optionsNotSet = []
        }

        // Its button, as a click or the keyboard press it.
        function test_the_try_again_button_sends_it() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Board", ["AutoAdmittedUsers"]), "")
            actions.clear()
            const b = tryAgainButton()
            b.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(retries().length, 1)
            compare(retries()[0].picks, { AutoAdmittedUsers: "OrganizerOnly" })
            verify(!b.enabled, "waiting for the answer")
            view.optionsNotSet = []
        }

        // A second failure keeps the line (one, the same), ready again.
        function test_a_second_failure_keeps_the_notice() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Board", ["AutoAdmittedUsers"]), "")
            view.retryMeetingOptions(view.optionsNotSet[0])
            view.actionDone("retryMeetingOptions", answer("Board", ["AutoAdmittedUsers"], { retry: true }), "")
            compare(view.optionsNotSet.length, 1)
            compare(view.optionsNotSet[0].state, "failed")
            verify(tryAgainButton().enabled)
            // Refused outright (no meeting named): back to failed, not stuck.
            view.retryMeetingOptions(view.optionsNotSet[0])
            compare(view.optionsNotSet[0].state, "retrying")
            view.actionDone("retryMeetingOptions", "", "No meeting options to set")
            compare(view.optionsNotSet[0].state, "failed")
            // Set at last: the line goes.
            view.actionDone("retryMeetingOptions", answer("Board", [], { retry: true }), "")
            compare(view.optionsNotSet, [])
        }

        // The meeting deleted (or its Teams meeting removed), or its options
        // changed since: said, no Try again, and the line goes by itself.
        function test_a_meeting_gone_or_changed_says_so_and_goes() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Gone", ["AutoAdmittedUsers"]), "")
            view.actionDone("newMeetingOptions", answer("Moved", ["AutoAdmittedUsers"]), "")
            view.actionDone("retryMeetingOptions", answer("Gone", ["AutoAdmittedUsers"], { gone: true }), "")
            view.actionDone("retryMeetingOptions", answer("Moved", ["AutoAdmittedUsers"], { changed: true }), "")
            compare(view.optionsNotSet.map(l => l.state), ["gone", "changed"])
            verify(!tryAgainButton().visible, "nothing to try again")
            actions.clear()
            view.retryMeetingOptions(view.optionsNotSet[0])
            compare(retries().length, 0)
            const expiry = findChild(view, "optionsNoticeExpiry")
            verify(expiry && expiry.running, "going")
            expiry.triggered()
            compare(view.optionsNotSet, [])
        }

        // The options dialog opened while a new meeting's picks are being
        // set: the backend gives the picks (not the old values) and names
        // them; the dialog says so.
        function test_the_options_dialog_says_what_is_being_set() {
            const form = newForm()
            form.optionsWanted = true
            form.actionDone("eventOptions", { options: [{ name: "AutoAdmittedUsers", type: "List", currentValue: "OrganizerOnly" }],
                                              beingSet: ["AutoAdmittedUsers"], translations: { meetingsOptions_AutoAdmittedUsers: "Who can bypass the lobby?" } }, "")
            const said = findChild(view, "optionsBeingSet")
            verify(said, "the line")
            tryCompare(said, "visible", true)
            compare(said.text, "Still being set: Who can bypass the lobby?")
            form.actionDone("eventOptions", { options: [], beingSet: [] }, "")
            verify(!said.visible)
        }
    }
}
