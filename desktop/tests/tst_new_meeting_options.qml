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
    Backend {
        id: backend
        mockReturns: ({ safeRichHtml: h => h,
                        regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (Both views are made once the registry has its backends, as in the
    // app, where each backend is in it from its construction on.)
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.calendar = calendarBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
        viewMade.active = true
        personalMade.active = true
    }

    Loader {
        id: viewMade
        anchors.fill: parent
        active: false
        sourceComponent: Ost.CalendarView {}
    }
    readonly property Ost.CalendarView view: viewMade.item as Ost.CalendarView

    // (A personal account's event page, on its own: its options answers.)
    Loader {
        id: personalMade
        active: false
        sourceComponent: Ost.PersonalEventPage { visible: false; width: 600; height: 400 }
    }
    readonly property Ost.PersonalEventPage personal: personalMade.item as Ost.PersonalEventPage

    // (A made meeting's options: its words for the same values.)
    Ost.MeetingOptionsDialog { id: optionsDialog }

    SignalSpy {
        id: actions
        target: view
        signalName: "calendarAction"
    }

    TestCase {
        name: "NewMeetingOptions"
        when: windowShown

        // (The form before closed first: over one with changes a new one
        // asks "Discard event".)
        function newForm() {
            view.closeForm()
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
        // The Save's answer, for the page that sent it (TASK-1358).
        function answerSave(result, error) { view.actionDone("schedule", result, error, view.form.page) }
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
            drop("recordAutoDropdown").chosen("Record and transcribe")
            const a = scheduled(form)
            compare(a.options, { AutoAdmittedUsers: "OrganizerOnly", AutoRecordAndTranscribeMode: "AutoRecordingAndTranscription" })
            compare(a.form.subject, "Plan")
        }

        // Every row the two lists show is one of Teams' values, each once,
        // and is what the meeting gets (TASK-1094).
        function test_every_row_of_the_lists_is_a_value_teams_has_data() {
            return [
                { tag: "lobby", list: "lobbyBypassDropdown", option: "AutoAdmittedUsers",
                  values: ["OrganizerOnly", "InvitedUsers", "EveryoneInCompanyExcludingGuests", "EveryoneInCompany", "EveryoneInSameAndFederatedCompany", "Everyone"] },
                { tag: "recording", list: "recordAutoDropdown", option: "AutoRecordAndTranscribeMode",
                  values: ["AutoRecordingAndTranscription", "AutoTranscriptionOnly", "AutoRecordingOnly", "Off"] }
            ]
        }
        function test_every_row_of_the_lists_is_a_value_teams_has(data) {
            newForm()
            const rows = drop(data.list).options.map(o => o[0])
            compare(rows[0], "Organization default")
            const sent = []
            for (let i = 1; i < rows.length; i++) {
                const form = newForm()
                drop(data.list).chosen(rows[i])
                compare(drop(data.list).value, rows[i], "shown as picked")
                const o = scheduled(form).options
                compare(Object.keys(o), [data.option])
                sent.push(o[data.option])
            }
            compare(sent, data.values)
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
            drop("recordAutoDropdown").chosen("Record and transcribe")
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

        // Teams' six lobby values and four recording values, each sent as
        // its own; and a made meeting's options dialog has the same words
        // for them, so none shows as Teams' name for it.
        function test_the_lists_offer_every_value_teams_has() {
            const lists = { lobbyBypassDropdown: "AutoAdmittedUsers", recordAutoDropdown: "AutoRecordAndTranscribeMode" }
            const teams = {
                AutoAdmittedUsers: ["OrganizerOnly", "InvitedUsers", "EveryoneInCompanyExcludingGuests", "EveryoneInCompany", "EveryoneInSameAndFederatedCompany", "Everyone"],
                AutoRecordAndTranscribeMode: ["AutoRecordingAndTranscription", "AutoTranscriptionOnly", "AutoRecordingOnly", "Off"]
            }
            for (const name in lists) {
                const option = lists[name]
                newForm()
                const offered = drop(name).options.filter(o => o[0] !== "Organization default")
                const sent = []
                for (const [value, words] of offered) {
                    const form = newForm()
                    drop(name).chosen(value)
                    const options = scheduled(form).options
                    compare(Object.keys(options), [option], value)
                    sent.push(options[option])
                    compare(optionsDialog.valueName(option, options[option]), words, "the options dialog's words")
                }
                compare(sent, teams[option], option)
            }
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

        // No control in the Options pane does nothing (AC #4): every control
        // shown in it, in a meeting's form and in a virtual appointment's,
        // changes what Save sends to the schedule with each value it offers;
        // one that wouldn't is hidden (a virtual appointment's Who can present
        // and Meeting chat, which nothing sets yet). More options makes the
        // meeting and opens its options. The pane is walked, not listed, so a control added to it
        // later is checked too; one the test can't drive (no value list) fails
        // here until the test learns it.
        function paneControls(form) {
            const col = findChild(form, "lobbyBypassDropdown").parent
            const found = []
            const tappable = it => (it.data || []).some(d => /^QQuick(TapHandler|MouseArea)/.test(String(d)))
                || /^QQuickMouseArea/.test(String(it)) || typeof it.clicked === "function"
                // (A link in a text, as Teams' More options is: no handler of its own; every
                // Text has linkActivated, so the link itself is the sign.)
                || (typeof it.text === "string" && /<a\s/i.test(it.text))
            const walk = it => {
                for (const c of it.children || []) {
                    if (typeof c.chosen === "function" && Array.isArray(c.options)) found.push({ item: c, drop: true })
                    else if (tappable(c)) found.push({ item: c, drop: false })
                    else walk(c)
                }
            }
            walk(col)
            return found
        }
        function openKind(kind) {
            if (kind === "meeting") return newForm()
            view.closeForm()
            view.openVirtualAppointment()
            const form = view.form
            verify(form.virtualAppointment, "a virtual appointment")
            form.setTimesForTest(new Date("2027-01-11T09:00:00"), new Date("2027-01-11T09:30:00"))
            form.setSubject("Plan")
            form.guests = [{ name: "Guest", email: "guest@example.com" }]
            verify(form.primaryEnabled, "the virtual appointment can be sent")
            return form
        }
        // What the save sends but the form's own TransactionId (TASK-1213;
        // in the form and in its firstTry) and its page's number
        // (TASK-1358): each form has another, so with them no two saves
        // were ever the same and the test below couldn't fail.
        function sentBy(form) {
            return JSON.stringify(scheduled(form), (key, value) => key === "transactionId" || key === "_page" ? undefined : value)
        }
        function test_no_control_in_the_options_pane_does_nothing() {
            for (const kind of ["meeting", "virtual appointment"]) {
                const base = sentBy(openKind(kind))
                compare(sentBy(openKind(kind)), base, kind + ": nothing picked sends the same each time")
                const shown = paneControls(openKind(kind)).filter(c => c.item.visible)
                verify(shown.length > 0, kind + ": the pane's controls")
                for (let i = 0; i < shown.length; i++) {
                    const c = shown[i]
                    const name = c.item.accessible || c.item.objectName || String(c.item)
                    if (name === "moreOptionsLink") {
                        // (tst_new_meeting_more_options.qml goes on from here.)
                        openKind(kind)
                        actions.clear()
                        drop("moreOptionsLink").clicked()
                        compare(actions.signalArguments.map(a => a[0]), ["makeMeeting"], kind)
                        continue
                    }
                    verify(c.drop, kind + ": a control the test can't drive, shown in the pane: " + name)
                    for (const [value] of c.item.options) {
                        if (value === c.item.value) continue
                        const form = openKind(kind)
                        const again = paneControls(form).filter(x => x.item.visible)[i].item
                        again.chosen(value)
                        verify(sentBy(form) !== base, kind + ": " + name + " = " + value + " changes nothing the save sends")
                    }
                }
            }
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
        function findIn(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < (item.children || []).length; i++) {
                const f = findIn(item.children[i], pred)
                if (f) return f
            }
            return null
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
            answerSave(JSON.stringify({ id: "E", meetingOptions: { pending: ["AutoAdmittedUsers"], joinUrl: link("Plan"), subject: "Plan" } }), "")
            verify(!form.visible, "closed before the options are set")
            compare(view.optionsNotSet, [], "nothing said while they're being set")
        }

        // A create refused with the picks in it (they go in the create, as
        // Teams' do): the form stays open, the picks still picked, nothing
        // said about options; a Save sends them again with the meeting.
        function test_a_refused_create_keeps_the_form_and_its_picks() {
            view.optionsNotSet = []
            const form = newForm()
            drop("lobbyBypassDropdown").chosen("Only organizers and co-organizers")
            compare(scheduled(form).options, { AutoAdmittedUsers: "OrganizerOnly" })
            answerSave("", "400 Bad Request: refused")
            verify(form.visible, "still open")
            compare(form.optionPicks, { AutoAdmittedUsers: "OrganizerOnly" }, "still picked")
            compare(view.optionsNotSet, [], "nothing said about options")
            compare(scheduled(form).options, { AutoAdmittedUsers: "OrganizerOnly" }, "saved again: with the picks")
        }

        // TASK-1174 #2: a save the server refuses (its words, as the status
        // line shows them) keeps the form open with everything typed in it:
        // the next Save sends the same meeting again.
        function test_a_refused_save_keeps_what_was_typed() {
            const form = newForm()
            form.location = "Room 1"
            form.required = [{ address: "ann@example.com", name: "Ann" }]
            form.optional = [{ address: "bo@example.com", name: "Bo" }]
            const first = scheduled(form)
            const sent = JSON.stringify(first)
            verify(["Plan", "Room 1", "ann@example.com", "bo@example.com"].every(t => sent.indexOf(t) >= 0), "the save sends what was typed: " + sent)
            answerSave("", "We could not schedule this meeting. Please try again.")
            verify(form.visible, "still open")
            compare(form.location, "Room 1", "the place kept")
            compare(form.required.map(p => p.address), ["ann@example.com"], "the attendees kept")
            compare(form.optional.map(p => p.address), ["bo@example.com"], "the optional ones kept")
            compare(JSON.stringify(scheduled(form)), JSON.stringify(first), "saved again: the same meeting")
        }

        // The lobby pick among those not set: until it is, the
        // organization's lobby setting applies, and the line says so.
        function test_a_lobby_pick_not_set_says_what_applies_until_then() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Plan", ["AutoAdmittedUsers", "AutoRecordAndTranscribeMode"]), "")
            const line = findChild(view, "optionsNotSetLine")
            verify(line, "the line")
            verify(line.text.endsWith(" Until then, your organization's lobby setting applies."), line.text)
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Plan", ["AutoRecordAndTranscribeMode"]), "")
            tryCompare(findChild(view, "optionsNotSetLine"), "text", "\u201cPlan\u201d was created, but these options weren't set: \u201cRecord and transcribe automatically\u201d.")
            view.optionsNotSet = []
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

        // Try again names that meeting only (its link): the backend sets
        // the picks still kept for it, none from the notice.
        function test_try_again_names_only_that_meeting() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Other", ["AutoRecordAndTranscribeMode"]), "")
            view.actionDone("newMeetingOptions", answer("Board", ["AutoAdmittedUsers"]), "")
            actions.clear()
            view.retryMeetingOptions(view.optionsNotSet[1])
            compare(retries(), [{ joinUrl: link("Board"), subject: "Board" }])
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
            compare(retries()[0].joinUrl, link("Board"))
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

        // The event made without a Teams meeting (Codex on #954): the
        // picks can't be set anywhere. Said why, with no Try again (it
        // would send nothing), and the line goes by itself.
        function test_an_event_without_a_teams_meeting_says_why_with_no_try_again() {
            view.optionsNotSet = []
            view.actionDone("newMeetingOptions", answer("Lunch", ["AutoAdmittedUsers"], { joinUrl: "", error: "The new event has no Teams meeting" }), "")
            compare(view.optionsNotSet.map(l => l.state), ["noTeams"])
            const notice = findChild(view, "optionsNotSetNotice")
            tryCompare(notice, "visible", true)
            verify(!tryAgainButton().visible, "no Try again")
            const said = findIn(notice, i => i.text !== undefined && String(i.text).indexOf("Lunch") >= 0)
            verify(said, "the line")
            compare(said.text, "\u201cLunch\u201d was created without a Teams meeting, so its options weren't set.")
            const expiry = findChild(view, "optionsNoticeExpiry")
            verify(expiry && expiry.running, "going")
            expiry.triggered()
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

        // A Try again that finds nothing kept (set since, or never kept:
        // the file couldn't be written): said as no more than that, with
        // no Try again, and the line stays until closed.
        function test_nothing_left_at_try_again_says_only_that() {
            view.optionsNotSet = []
            findChild(view, "optionsNoticeExpiry").stop()
            view.actionDone("newMeetingOptions", answer("Board", ["AutoAdmittedUsers"]), "")
            view.retryMeetingOptions(view.optionsNotSet[0])
            view.actionDone("retryMeetingOptions", JSON.stringify({ joinUrl: link("Board"), nothingLeft: true, failed: [], retry: true }), "")
            compare(view.optionsNotSet.map(l => l.state), ["nothingLeft"])
            const notice = findChild(view, "optionsNotSetNotice")
            tryCompare(notice, "visible", true)
            verify(!tryAgainButton().visible, "no Try again")
            const said = findIn(notice, i => i.text !== undefined && String(i.text).indexOf("Board") >= 0)
            verify(said, "the line")
            compare(said.text, "OST has nothing left to set for \u201cBoard\u201d. Check its options in the meeting's Meeting options.")
            const expiry = findChild(view, "optionsNoticeExpiry")
            verify(!expiry.running, "stays")
            view.optionsNotSet = []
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

        // The dialog and a new meeting's picks answered (TASK-1091): the
        // answer is kept for the form's meeting, so every read of it after
        // the answer, in whatever order the reads come, shows nothing as
        // still being set and says what wasn't set, as picked while a read
        // lays the picks over. An open dialog (or one on its way) reads the
        // meeting again. What the person changed and hasn't applied stays;
        // another meeting's answers touch nothing.
        readonly property string dlgLink: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_DLG%40thread.v2/0"
        readonly property string otherLink: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_OTHER%40thread.v2/0"
        readonly property var lobbyName: ({ meetingsOptions_AutoAdmittedUsers: "Who can bypass the lobby?" })
        readonly property var lobbyPick: ({ AutoAdmittedUsers: "OrganizerOnly" })
        function lobbyOption(v) { return [{ name: "AutoAdmittedUsers", type: "List", currentValue: v }, { name: "AllowMeetingChat", type: "List", currentValue: "Enabled" }] }
        // A read of the meeting: `v` the lobby shown, `being` laid over.
        function read(v, being, link) { return { options: lobbyOption(v), beingSet: being || [], translations: lobbyName, joinUrl: link === undefined ? dlgLink : link } }
        function saved(failed) { return JSON.stringify({ joinUrl: dlgLink, subject: "Plan", picks: lobbyPick, failed: failed }) }
        function dlgForm() {
            const form = newForm()
            form.event = Object.assign({}, form.event, { join_url: dlgLink })
            return form
        }
        function parts() { return [findChild(view, "meetingOptionsDialog"), findChild(view, "optionsBeingSet")] }
        function openBeingSet() {
            const form = dlgForm()
            const [dialog, said] = parts()
            verify(dialog, "the dialog")
            form.optionsWanted = true
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"]), "")
            tryCompare(dialog, "visible", true)
            compare(said.text, "Still being set: Who can bypass the lobby?")
            return [form, dialog, said]
        }
        function asked(op) {
            const out = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === (op || "eventOptions")) out.push(JSON.parse(actions.signalArguments[i][1]))
            return out
        }
        readonly property string notSetLine: "Not set: \u201cWho can bypass the lobby?\u201d. Try again is in the calendar's notice."
        readonly property string pickedLine: "Not set (shown as picked): \u201cWho can bypass the lobby?\u201d. Try again is in the calendar's notice."
        function closeDialog(dialog) { dialog.changes = ({}); dialog.close(); tryCompare(dialog, "visible", false) }
        // (Each test starts with the dialog closed, also after one failed
        // halfway: none sees another's unsaved changes.)
        function cleanup() {
            const dialog = view.form ? findChild(view, "meetingOptionsDialog") : null
            if (dialog && dialog.visible) closeDialog(dialog)
            if (view.form) { view.form.optionsWanted = false; view.form.optionsSaved = null }
            view.closeForm()
        }

        function test_an_open_options_dialog_shows_the_set_picks() {
            const [form, dialog, said] = openBeingSet()
            actions.clear()
            view.actionDone("newMeetingOptions", saved([]), "")
            compare(asked().map(a => a.joinUrl), [dlgLink], "read again")
            verify(!said.visible, "nothing being set once answered")
            form.actionDone("eventOptions", read("OrganizerOnly"), "")
            verify(!said.visible, "nothing being set, nothing not set")
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
            verify(dialog.visible)
        }

        function test_an_open_options_dialog_says_the_picks_not_set() {
            const [form, dialog, said] = openBeingSet()
            actions.clear()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            compare(asked().map(a => a.joinUrl), [dlgLink])
            form.actionDone("eventOptions", read("Everyone"), "")
            compare(dialog.value("AutoAdmittedUsers"), "Everyone", "the meeting's value, not the pick")
            compare(said.text, notSetLine)
            verify(dialog.visible)
        }

        // The answer an error and the read again failing too: the dialog
        // still shows the picks, and says so.
        function test_a_failed_read_after_a_failed_save_says_shown_as_picked() {
            const [form, dialog, said] = openBeingSet()
            view.actionDone("newMeetingOptions", JSON.stringify({ joinUrl: dlgLink, picks: lobbyPick }), "Meeting options: 503")
            form.actionDone("eventOptions", { joinUrl: dlgLink }, "Meeting options: 500")
            compare(said.text, pickedLine)
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
        }

        function test_an_open_options_dialog_keeps_its_unsaved_change() {
            const [form, dialog, said] = openBeingSet()
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.change("AutoAdmittedUsers", "EveryoneInCompany")
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.actionDone("eventOptions", read("Everyone"), "")
            compare(dialog.value("AllowMeetingChat"), "Disabled", "unsaved, kept")
            compare(dialog.value("AutoAdmittedUsers"), "EveryoneInCompany", "unsaved, kept over the meeting's value")
            compare(dialog.options.AutoAdmittedUsers.currentValue, "Everyone", "the meeting's value under it")
            compare(said.text, notSetLine)
        }

        function test_another_meeting_or_a_closed_dialog_is_left_alone() {
            const [form, dialog, said] = openBeingSet()
            actions.clear()
            view.actionDone("newMeetingOptions", JSON.stringify({ joinUrl: otherLink, picks: lobbyPick, failed: ["AutoAdmittedUsers"] }), "")
            compare(asked(), [], "another meeting's: nothing read")
            compare(said.text, "Still being set: Who can bypass the lobby?")
            closeDialog(dialog)
            view.actionDone("newMeetingOptions", saved([]), "")
            compare(asked(), [], "closed: nothing read")
            wait(50)
            verify(!dialog.visible, "not opened again")
        }

        // Options clicked just before the save ends: the save's answer comes
        // before the opening read's, which still lays the picks over.
        function test_the_saves_answer_before_the_opening_read_set() {
            const form = dlgForm()
            const [dialog, said] = parts()
            form.optionsWanted = true
            actions.clear()
            view.actionDone("newMeetingOptions", saved([]), "")
            compare(asked().map(a => a.joinUrl), [dlgLink], "read again: the dialog is on its way")
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"]), "")
            tryCompare(dialog, "visible", true)
            verify(!said.visible, "set: nothing still being set")
            form.actionDone("eventOptions", read("OrganizerOnly"), "")
            verify(!said.visible)
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
        }
        function test_the_saves_answer_before_the_opening_read_not_set() {
            const form = dlgForm()
            const [dialog, said] = parts()
            form.optionsWanted = true
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"]), "")
            tryCompare(dialog, "visible", true)
            compare(said.text, pickedLine, "the old read: shown as picked, not being set")
            form.actionDone("eventOptions", read("Everyone"), "")
            compare(said.text, notSetLine)
            compare(dialog.value("AutoAdmittedUsers"), "Everyone")
        }

        // The event page's own read (CalendarView's openEvent) answered
        // between the save's answer and the read again: both are shown.
        function test_the_pages_own_read_between_the_answer_and_the_read_again() {
            const [form, dialog, said] = openBeingSet()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"]), "")
            compare(said.text, pickedLine)
            form.actionDone("eventOptions", read("Everyone"), "")
            compare(dialog.options.AutoAdmittedUsers.currentValue, "Everyone", "the read again still shown")
            compare(said.text, notSetLine)
        }

        // Apply of the option not set, there in the dialog: set, it's no
        // longer said; a failed Apply leaves it said.
        function test_applying_the_option_not_set() {
            const [form, dialog, said] = openBeingSet()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.actionDone("eventOptions", read("Everyone"), "")
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            actions.clear()
            dialog.tryApply()
            compare(asked("setEventOptions").map(a => [a.joinUrl, Object.keys(a.changes)]), [[dlgLink, ["AutoAdmittedUsers"]]])
            form.actionDone("setEventOptions", {}, "Meeting options: 500")
            compare(said.text, notSetLine, "a failed Apply: still said")
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            dialog.tryApply()
            form.actionDone("setEventOptions", Object.assign(read("OrganizerOnly"), { applied: ["AutoAdmittedUsers"] }), "")
            verify(!said.visible, "applied: no longer said")
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
        }
        // (Another option applied: the one not set is still said.)
        function test_applying_another_option_keeps_the_one_not_set() {
            const [form, dialog, said] = openBeingSet()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.actionDone("eventOptions", read("Everyone"), "")
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            form.actionDone("setEventOptions", Object.assign(read("Everyone"), { applied: ["AllowMeetingChat"] }), "")
            compare(said.text, notSetLine)
        }

        // Codex on #954: a second Apply sent before the first answers; the
        // first's answer (the chat) is read with its own names, so the lobby
        // not set is still said, and stays said when the second (the lobby)
        // fails.
        function test_an_apply_answered_after_a_second_one_went_reads_its_own_names() {
            const [form, dialog, said] = openBeingSet()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.actionDone("eventOptions", read("Everyone"), "")
            actions.clear()
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            dialog.tryApply()
            compare(asked("setEventOptions").map(a => Object.keys(a.changes)), [["AllowMeetingChat"], ["AutoAdmittedUsers"]])
            form.actionDone("setEventOptions", Object.assign(read("Everyone"), { applied: ["AllowMeetingChat"] }), "")
            compare(said.text, notSetLine, "the chat's answer took the lobby as applied")
            form.actionDone("setEventOptions", {}, "Meeting options: 500")
            compare(said.text, notSetLine, "the lobby, never set, no longer said")
        }

        // (An Apply the service answers with success but refuses one option
        // of: that one is still said, the other isn't.)
        function test_an_apply_that_refuses_one_option_keeps_it_said() {
            const [form, dialog, said] = openBeingSet()
            const names = Object.assign({}, lobbyName, { meetingsOptions_AllowMeetingChat: "Allow meeting chat" })
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers", "AllowMeetingChat"]), "")
            form.actionDone("eventOptions", Object.assign(read("Everyone"), { translations: names }), "")
            verify(said.text.indexOf("Allow meeting chat") >= 0, said.text)
            verify(said.text.indexOf("Who can bypass the lobby?") >= 0, said.text)
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            form.actionDone("setEventOptions", Object.assign(read("OrganizerOnly"), { translations: names, unconfirmed: ["AllowMeetingChat"], applied: ["AutoAdmittedUsers", "AllowMeetingChat"] }), "")
            verify(said.visible, "the refused one still said")
            verify(said.text.indexOf("Allow meeting chat") >= 0, said.text)
            verify(said.text.indexOf("Who can bypass the lobby?") < 0, said.text)
        }

        // Try again started, then Options opened: being set again, and said so.
        function test_try_again_started_then_options_opened() {
            const form = dlgForm()
            const [dialog, said] = parts()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            const line = view.optionsNotSet.find(l => l.joinUrl === dlgLink)
            verify(line, "the notice's line")
            view.retryMeetingOptions(line)
            form.optionsWanted = true
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"]), "")
            tryCompare(dialog, "visible", true)
            compare(said.text, "Still being set: Who can bypass the lobby?")
            view.actionDone("retryMeetingOptions", saved([]), "")
            form.actionDone("eventOptions", read("OrganizerOnly"), "")
            verify(!said.visible)
        }

        // The answer is kept for its meeting only: another meeting opened
        // in the form shows its own state; the first one, opened again, still
        // says what wasn't set.
        function test_the_answer_is_kept_for_its_meeting_only() {
            const form = dlgForm()
            const [dialog, said] = parts()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.event = Object.assign({}, form.event, { join_url: otherLink })
            form.optionsWanted = true
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"], otherLink), "")
            tryCompare(dialog, "visible", true)
            compare(said.text, "Still being set: Who can bypass the lobby?", "the other meeting's own")
            closeDialog(dialog)
            form.event = Object.assign({}, form.event, { join_url: dlgLink })
            form.optionsWanted = true
            form.actionDone("eventOptions", read("Everyone"), "")
            tryCompare(dialog, "visible", true)
            compare(said.text, notSetLine)
        }

        // Three long names at the dialog's width: the line is cut off, and
        // its whole text is the tooltip and the accessible name.
        function test_a_long_not_set_line_is_whole_in_its_tooltip() {
            const [form, dialog, said] = openBeingSet()
            view.actionDone("newMeetingOptions", JSON.stringify({ joinUrl: dlgLink, picks: { AutoAdmittedUsers: "OrganizerOnly", AutoRecordAndTranscribeMode: "AutoRecordingAndTranscription", AllowedPresenters: "OrganizerOnly" },
                                                                failed: ["AutoAdmittedUsers", "AutoRecordAndTranscribeMode", "AllowedPresenters"] }), "")
            form.actionDone("eventOptions", Object.assign(read("Everyone"), { translations: Object.assign({ meetingsOptions_AutoRecordAndTranscribeMode: "Record and transcribe automatically",
                                                                                                       meetingsOptions_AllowedPresenters: "Who can present?" }, lobbyName) }), "")
            const whole = "Not set: \u201cWho can bypass the lobby?\u201d, \u201cRecord and transcribe automatically\u201d, \u201cWho can present?\u201d. Try again is in the calendar's notice."
            compare(said.text, whole)
            verify(said.truncated, "cut off at " + said.width + " (" + said.implicitWidth + " wide)")
            const tip = findChild(view, "optionsBeingSetTip")
            verify(tip, "the tooltip")
            compare(tip.text, whole)
            compare(said.Accessible.name, whole)
        }

        // Two meetings: A's kept answer is A's. Applying the lobby in B
        // leaves A's "Not set"; an Apply in B keeps B's own "being set".
        function test_another_meetings_apply_leaves_the_kept_answer() {
            const form = dlgForm()
            const [dialog, said] = parts()
            view.actionDone("newMeetingOptions", saved(["AutoAdmittedUsers"]), "")
            form.event = Object.assign({}, form.event, { join_url: otherLink })
            form.optionsWanted = true
            form.actionDone("eventOptions", read("OrganizerOnly", ["AutoAdmittedUsers"], otherLink), "")
            tryCompare(dialog, "visible", true)
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            form.actionDone("setEventOptions", read("OrganizerOnly", [], otherLink), "")
            compare(said.text, "Still being set: Who can bypass the lobby?", "B's own, kept")
            dialog.change("AutoAdmittedUsers", "Everyone")
            dialog.tryApply()
            form.actionDone("setEventOptions", read("Everyone", [], otherLink), "")
            closeDialog(dialog)
            form.event = Object.assign({}, form.event, { join_url: dlgLink })
            form.optionsWanted = true
            form.actionDone("eventOptions", read("Everyone"), "")
            tryCompare(dialog, "visible", true)
            compare(said.text, notSetLine, "A's still said")
        }

        // Options asked for and then not wanted any more: another meeting
        // opened (its page's own read), or the read failed. A later read
        // opens nothing.
        function test_options_asked_for_then_another_meeting_opened() {
            const form = dlgForm()
            const [dialog, said] = parts()
            form.optionsWanted = true
            view.closeForm()
            view.openPage({ id: "B", subject: "B", join_url: otherLink, is_organizer: true, start: "2027-01-11T09:00:00", end: "2027-01-11T09:30:00" }, "")
            verify(view.form === form, "the same form")
            compare(form.event.join_url, otherLink, "B open")
            form.actionDone("eventOptions", read("OrganizerOnly", [], otherLink), "")
            wait(50)
            verify(!dialog.visible, "B's page read opens nothing")
        }
        function test_options_asked_for_then_the_read_failed() {
            const form = dlgForm()
            const [dialog, said] = parts()
            form.optionsWanted = true
            form.actionDone("eventOptions", { joinUrl: dlgLink }, "Meeting options: 500")
            form.actionDone("eventOptions", read("OrganizerOnly"), "")
            wait(50)
            verify(!dialog.visible, "a later read opens nothing")
        }

        // Another meeting's answer while Options is on its way here: not
        // opened with its values (nor its Apply sent here).
        function test_another_meetings_answer_while_options_is_wanted() {
            const form = dlgForm()
            const [dialog, said] = parts()
            const before = form.facilitatorOn
            form.optionsWanted = true
            form.actionDone("eventOptions", Object.assign(read("Everyone", [], otherLink), { facilitator: true }), "")
            wait(50)
            verify(!dialog.visible, "not opened with another meeting's values")
            compare(form.facilitatorOn, before, "nor its Facilitator taken")
            form.actionDone("eventOptions", read("OrganizerOnly"), "")
            tryCompare(dialog, "visible", true)
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
        }

        // (Third review of #954.) A read for meeting A still running when
        // Options is asked for meeting B: A's late failure leaves B's ask,
        // and B's answer opens the dialog.
        function test_another_meetings_late_failure_leaves_options_wanted() {
            const form = dlgForm()
            const [dialog, said] = parts()
            form.optionsWanted = true
            form.actionDone("eventOptions", { joinUrl: otherLink }, "Meeting options: 500")
            verify(form.optionsWanted, "still wanted here")
            form.actionDone("eventOptions", read("OrganizerOnly"), "")
            tryCompare(dialog, "visible", true)
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
        }

        // Another meeting's Facilitator answer: not taken as this one's.
        function test_another_meetings_facilitator_answer_is_left_alone() {
            const form = dlgForm()
            form.facilitatorOn = false
            form.actionDone("eventFacilitator", { facilitator: true, joinUrl: otherLink }, "")
            verify(!form.facilitatorOn, "another meeting's")
            form.actionDone("eventFacilitator", { facilitator: true, joinUrl: dlgLink }, "")
            verify(form.facilitatorOn, "its own")
        }

        // A personal account's event page: another event's late failure
        // leaves its Options asked for, its own answer opens it.
        function test_another_personal_meetings_late_failure_leaves_options_wanted() {
            const mine = "https://teams.live.com/meet/9311111111111"
            personal.event = ({ id: "p1", join_url: mine })
            personal.openOptions()
            verify(personal.optionsWanted)
            personal.actionDone("personalMeetingOptions", { draft: null, meeting: { links: { join: "https://teams.live.com/meet/9322222222222" } } }, "Meeting options: 500")
            verify(personal.optionsWanted, "another meeting's failure")
            personal.actionDone("personalMeetingOptions", { meeting: { links: { join: mine } }, options: [], translations: {} }, "")
            verify(!personal.optionsWanted, "its own answer opened it")
            personal.actionDone("personalMeetingOptions", { draft: null, meeting: { links: { join: mine } } }, "Meeting options: 500")
            verify(!personal.optionsWanted)
        }
    }
}
