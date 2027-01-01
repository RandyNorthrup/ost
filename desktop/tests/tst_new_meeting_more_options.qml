// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A new Teams meeting's More options (TASK-1094): it makes the meeting, as
// Teams' own form does before its Save, and opens the whole Meeting options
// with that meeting's values; the pane shows those then, and Save books that
// meeting. The pane's picks are set on it before the dialog opens. A value
// nobody picked is never shown as the meeting's nor sent. Offscreen
// (tools/ci/qml-tests.sh).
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
    // (The view is made once the registry has its backends, as in the app.)
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.calendar = calendarBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
        viewMade.active = true
    }

    Loader {
        id: viewMade
        anchors.fill: parent
        active: false
        sourceComponent: Ost.CalendarView {}
    }
    readonly property Ost.CalendarView view: viewMade.item as Ost.CalendarView

    SignalSpy {
        id: actions
        target: view
        signalName: "calendarAction"
    }

    TestCase {
        name: "NewMeetingMoreOptions"
        when: windowShown

        readonly property string madeLink: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_NEW%40thread.v2/0"
        readonly property var made: ({ id: "SSE", links: { join: madeLink } })

        function newForm() {
            shut()
            view.newAgentMeeting(null, "Plan", "2027-01-11T09:00:00", 30, "")
            const form = view.form
            verify(form, "the form")
            form.online = true
            // (The pane's rows in their places, after a form that hid some.)
            waitForPolish(part("moreOptionsLink").parent)
            actions.clear()
            backend.statusText = ""
            return form
        }
        function part(name) {
            const d = findChild(view, name)
            verify(d, name)
            return d
        }
        // The actions of that name sent (without the event's id, "" here).
        function sent(op) {
            const out = []
            for (let i = 0; i < actions.count; i++) {
                if (actions.signalArguments[i][0] !== op) continue
                const a = JSON.parse(actions.signalArguments[i][1])
                delete a.id; delete a._page
                out.push(a)
            }
            return out
        }
        // The one schedule Save sends.
        function scheduled(form) {
            actions.clear()
            form.primaryAction()
            compare(sent("schedule").length, 1, "one schedule")
            return sent("schedule")[0]
        }
        function values(lobby, record, more) {
            return Object.assign({ joinUrl: madeLink, translations: {}, options: [
                { name: "AutoAdmittedUsers", type: "List", currentValue: lobby },
                { name: "AutoRecordAndTranscribeMode", type: "List", currentValue: record },
                { name: "AllowMeetingChat", type: "List", currentValue: "Enabled" }].concat((more || {}).alsoOptions || []) }, more || {})
        }
        readonly property var ann: ({ mri: "8:orgid:ann", upn: "ann@example.test", objectId: "ann", tenantId: "t" })
        // An answer's `more` with people options too: no co-organizers, who has
        // control of the production tools, and these producers.
        function people(producers, who, more) {
            return Object.assign({ alsoOptions: [
                { name: "CoOrganizers", type: "PeopleSelection", category: "ROLES", selectedPeople: [] },
                { name: "ProducerOption", type: "List", category: "PRODUCTION_TOOLS", currentValue: who || "OrganizersAndPresentersOnly" },
                { name: "SpecifiedProducers", type: "PeopleSelection", category: "PRODUCTION_TOOLS", selectedPeople: producers }] }, more || {})
        }
        /// Its answer goes to the page that asked last, as Main.qml hands it on.
        function done(op, r, error) {
            let page
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === op) page = JSON.parse(actions.signalArguments[i][1])._page
            view.actionDone(op, JSON.stringify(r), error || "", page)
        }
        // More options pressed, the meeting made and read.
        function opened(lobby, record, more) {
            const form = newForm()
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            done("eventOptions", values(lobby, record, more))
            tryCompare(part("meetingOptionsDialog"), "visible", true)
            return form
        }
        function closeDialog() { const d = part("meetingOptionsDialog"); d.changes = ({}); d.close(); tryCompare(d, "visible", false) }
        function rows(name) { return part(name).options.map(o => o[0]) }
        // The form closed: one left with changes asks before the next opens.
        function shut() {
            if (!view.form) return
            if (part("meetingOptionsDialog").visible) closeDialog()
            view.form.closed()
        }
        function cleanup() { shut() }

        function test_it_makes_the_meeting_and_shows_its_values() {
            const form = newForm()
            const link = part("moreOptionsLink"), dialog = part("meetingOptionsDialog")
            verify(link.visible)
            compare(link.text, "More options")
            mouseClick(link)
            mouseClick(link)
            compare(sent("makeMeeting").length, 1, "one meeting, however often it's pressed")
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            compare(JSON.stringify(sent("eventOptions")), JSON.stringify([{ joinUrl: madeLink }]), "its options are read")
            compare(JSON.stringify(sent("setEventOptions")), JSON.stringify([]), "nothing picked, nothing set")
            verify(!dialog.visible, "not before its values are there")
            compare(part("lobbyBypassDropdown").value, "Organization default", "nor said in the pane")
            done("eventOptions", values("EveryoneInCompany", "Off"))
            tryCompare(dialog, "visible", true)
            compare(dialog.value("AutoAdmittedUsers"), "EveryoneInCompany")
            closeDialog()
            compare(part("lobbyBypassDropdown").value, "People in my org and guests", "the pane shows the meeting's")
            compare(part("recordAutoDropdown").value, "Off")
            verify(rows("lobbyBypassDropdown").indexOf("Organization default") < 0, "whose own values are known")
            verify(rows("recordAutoDropdown").indexOf("Organization default") < 0)
            const s = scheduled(form)
            compare(s.form.schedulingEvent, made, "Save books that meeting")
            compare(s.options, {}, "and sends no value nobody picked")
        }

        function test_opened_again_it_reads_the_same_meeting() {
            opened("Everyone", "Off")
            closeDialog()
            actions.clear()
            mouseClick(part("moreOptionsLink"))
            compare(sent("makeMeeting"), [], "no second meeting")
            compare(JSON.stringify(sent("eventOptions")), JSON.stringify([{ joinUrl: madeLink }]))
            done("eventOptions", values("OrganizerOnly", "Off"))
            tryCompare(part("meetingOptionsDialog"), "visible", true)
            compare(part("lobbyBypassDropdown").value, "Only organizers and co-organizers")
        }

        function test_the_panes_picks_are_set_first() {
            const form = newForm()
            part("lobbyBypassDropdown").chosen("Everyone")
            part("recordAutoDropdown").chosen("Record only")
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            const picks = { AutoAdmittedUsers: "Everyone", AutoRecordAndTranscribeMode: "AutoRecordingOnly" }
            compare(JSON.stringify(sent("setEventOptions")), JSON.stringify([{ joinUrl: madeLink, changes: picks }]))
            compare(JSON.stringify(sent("eventOptions")), JSON.stringify([]))
            // (The organization doesn't let it record: that one isn't taken.)
            done("setEventOptions", values("Everyone", "Off", { applied: Object.keys(picks), unconfirmed: ["AutoRecordAndTranscribeMode"] }))
            const dialog = part("meetingOptionsDialog")
            tryCompare(dialog, "visible", true)
            compare(dialog.value("AutoAdmittedUsers"), "Everyone")
            compare(dialog.value("AutoRecordAndTranscribeMode"), "Off", "what the meeting has, not what was picked")
            closeDialog()
            compare(part("lobbyBypassDropdown").value, "Everyone")
            compare(part("recordAutoDropdown").value, "Record only", "still a pick")
            const s = scheduled(form)
            compare(s.options, { AutoRecordAndTranscribeMode: "AutoRecordingOnly" }, "which Save tries again, and says if it isn't set")
            compare(s.form.schedulingEvent, made)
        }

        function test_apply_sets_it_on_the_meeting() {
            const form = opened("EveryoneInCompany", "Off")
            const dialog = part("meetingOptionsDialog")
            actions.clear()
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            compare(JSON.stringify(sent("setEventOptions")), JSON.stringify([{ joinUrl: madeLink, changes: { AutoAdmittedUsers: "OrganizerOnly", AllowMeetingChat: "Disabled" } }]))
            const r = values("OrganizerOnly", "Off", { applied: ["AutoAdmittedUsers", "AllowMeetingChat"], unconfirmed: [] })
            r.options[2].currentValue = "Disabled"
            done("setEventOptions", r)
            closeDialog()
            compare(part("lobbyBypassDropdown").value, "Only organizers and co-organizers")
            compare(scheduled(form).options, {}, "set already")
        }

        // A pick made while More options is on its way is newer than what
        // was asked: it is set before the dialog opens, never lost to the
        // earlier answer (Codex on #1281).
        function test_a_pick_made_on_the_way_is_set_too_data() {
            return [{ tag: "another being set", first: "Everyone" }, { tag: "the options being read", first: "" }]
        }
        function test_a_pick_made_on_the_way_is_set_too(d) {
            const form = newForm(), dialog = part("meetingOptionsDialog"), lobby = part("lobbyBypassDropdown")
            if (d.first) lobby.chosen(d.first)
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            actions.clear()
            lobby.chosen("Only organizers and co-organizers")
            if (d.first) done("setEventOptions", values("Everyone", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            else done("eventOptions", values("EveryoneInCompany", "Off"))
            compare(lobby.value, "Only organizers and co-organizers", "the newer pick stays")
            compare(JSON.stringify(sent("setEventOptions")), JSON.stringify([{ joinUrl: madeLink, changes: { AutoAdmittedUsers: "OrganizerOnly" } }]))
            verify(!dialog.visible, "not with the value before it")
            done("setEventOptions", values("OrganizerOnly", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            tryCompare(dialog, "visible", true)
            compare(sent("setEventOptions").length, 1, "once")
            compare(dialog.value("AutoAdmittedUsers"), "OrganizerOnly")
            closeDialog()
            compare(scheduled(form).options, {}, "set already")
        }
        // The same with a Save on the way: the Save, and the one after its
        // refusal, send the newer pick.
        function test_a_newer_pick_goes_with_the_save() {
            const form = newForm(), lobby = part("lobbyBypassDropdown")
            lobby.chosen("Everyone")
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            lobby.chosen("Only organizers and co-organizers")
            compare(scheduled(form).options, { AutoAdmittedUsers: "OrganizerOnly" })
            done("setEventOptions", values("Everyone", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            done("schedule", { createRefused: true }, "400")
            compare(lobby.value, "Only organizers and co-organizers")
            compare(scheduled(form).options, { AutoAdmittedUsers: "OrganizerOnly" })
        }
        // The dialog's Apply is newer than a pick the meeting refused, and
        // a pick made after it is newer than its answer.
        function test_the_last_choice_counts_over_an_apply() {
            const form = newForm(), dialog = part("meetingOptionsDialog"), record = part("recordAutoDropdown")
            record.chosen("Record only")
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            done("setEventOptions", values("Everyone", "Off", { applied: ["AutoRecordAndTranscribeMode"], unconfirmed: ["AutoRecordAndTranscribeMode"] }))
            tryCompare(dialog, "visible", true)
            dialog.change("AutoRecordAndTranscribeMode", "AutoTranscriptionOnly")
            dialog.tryApply()
            const answer = values("Everyone", "AutoTranscriptionOnly", { applied: ["AutoRecordAndTranscribeMode"], unconfirmed: [] })
            done("setEventOptions", answer)
            closeDialog()
            compare(record.value, "Transcribe only")
            compare(scheduled(form).options, {}, "the refused pick is not sent again")
            done("schedule", { createRefused: true }, "400")
            mouseClick(part("moreOptionsLink"))
            done("eventOptions", values("Everyone", "AutoTranscriptionOnly"))
            tryCompare(dialog, "visible", true)
            dialog.change("AutoRecordAndTranscribeMode", "Off")
            dialog.tryApply()
            closeDialog()
            record.chosen("Record and transcribe")
            done("setEventOptions", values("Everyone", "Off", { applied: ["AutoRecordAndTranscribeMode"], unconfirmed: [] }))
            compare(record.value, "Record and transcribe")
            compare(scheduled(form).options, { AutoRecordAndTranscribeMode: "AutoRecordingAndTranscription" })
        }

        // Another place for the meeting: its create makes a Teams meeting of
        // its own, so what was applied goes with the Save, and the values of
        // the meeting made here aren't said any more.
        function test_another_place_takes_what_was_applied_data() {
            return [{ tag: "a channel", set: f => f.channel = { teamId: "t", teamName: "T", channelId: "19:c@thread.tacv2", channelName: "General" } },
                    { tag: "another calendar", set: f => f.targetCalendar = "CAL2" }]
        }
        function test_another_place_takes_what_was_applied(d) {
            const form = opened("EveryoneInCompany", "Off")
            const dialog = part("meetingOptionsDialog")
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            const r = values("EveryoneInCompany", "Off", { applied: ["AllowMeetingChat"], unconfirmed: [] })
            r.options[2].currentValue = "Disabled"
            done("setEventOptions", r)
            closeDialog()
            d.set(form)
            verify(!part("moreOptionsLink").visible, "no options before that one is made")
            compare(part("lobbyBypassDropdown").value, "Organization default", "nobody picked one")
            compare(rows("lobbyBypassDropdown")[0], "Organization default")
            const s = scheduled(form)
            compare(s.form.schedulingEvent, null, "not the meeting made here")
            compare(s.options, { AllowMeetingChat: "Disabled" })
        }

        // Whom the dialog's people pickers name goes along as well: without
        // them "Specific people" would name nobody there (Codex on #1281).
        function test_another_place_takes_the_people_applied_data() { return test_another_place_takes_what_was_applied_data() }
        function test_another_place_takes_the_people_applied(d) {
            const form = opened("EveryoneInCompany", "Off", people([]))
            const dialog = part("meetingOptionsDialog")
            dialog.change("ProducerOption", "SpecifiedPeople")
            dialog.change("SpecifiedProducers", [ann])
            dialog.tryApply()
            done("setEventOptions", values("EveryoneInCompany", "Off", people([Object.assign({ displayName: "Ann" }, ann)], "SpecifiedPeople",
                { applied: ["ProducerOption", "SpecifiedProducers"], unconfirmed: [] })))
            closeDialog()
            compare(scheduled(form).options, {}, "that meeting has them")
            done("schedule", { createRefused: true }, "400")
            d.set(form)
            compare(scheduled(form).options, { ProducerOption: "SpecifiedPeople", SpecifiedProducers: [ann] })
        }

        // What Apply sends stays to be set until the meeting has it: a Save
        // before the answer, or after one that didn't take it, sends it
        // (Codex on #1281).
        function test_an_apply_not_confirmed_goes_with_the_save_data() {
            const both = { applied: ["AutoAdmittedUsers", "AllowMeetingChat"], unconfirmed: [] }
            return [{ tag: "no answer yet", options: { AutoAdmittedUsers: "OrganizerOnly", AllowMeetingChat: "Disabled" }, lobby: "Only organizers and co-organizers" },
                    { tag: "failed", error: "500", options: { AutoAdmittedUsers: "OrganizerOnly", AllowMeetingChat: "Disabled" }, lobby: "Only organizers and co-organizers" },
                    { tag: "one not taken", answer: Object.assign({}, both, { unconfirmed: ["AllowMeetingChat"] }), options: { AllowMeetingChat: "Disabled" }, lobby: "Only organizers and co-organizers" }]
        }
        function test_an_apply_not_confirmed_goes_with_the_save(d) {
            const form = opened("EveryoneInCompany", "Off"), dialog = part("meetingOptionsDialog")
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            if (d.error) done("setEventOptions", { joinUrl: madeLink }, d.error)
            if (d.answer) done("setEventOptions", values("OrganizerOnly", "Off", d.answer))
            closeDialog()
            compare(part("lobbyBypassDropdown").value, d.lobby)
            const s = scheduled(form)
            compare(s.form.schedulingEvent, made)
            compare(s.options, d.options)
        }
        // People the meeting took are set, in whatever order it names them.
        function test_people_the_meeting_has_are_not_sent_again() {
            const form = opened("EveryoneInCompany", "Off", people([])), dialog = part("meetingOptionsDialog")
            const bo = { mri: "8:orgid:bo", upn: "bo@example.test", objectId: "bo", tenantId: "t" }
            dialog.change("SpecifiedProducers", [ann, bo])
            dialog.tryApply()
            compare(scheduled(form).options, { SpecifiedProducers: [ann, bo] }, "not set yet")
            done("setEventOptions", values("EveryoneInCompany", "Off", people([bo, ann], "SpecifiedPeople", { applied: ["SpecifiedProducers"], unconfirmed: [] })))
            done("schedule", { createRefused: true }, "400")
            closeDialog()
            compare(scheduled(form).options, {}, "set already")
        }

        // Nobody is invited yet, so the people pickers offer whom the form
        // names (Codex on #1281): both calls say who that is.
        function test_the_pickers_offer_the_forms_attendees() {
            const form = newForm(), dialog = part("meetingOptionsDialog")
            form.required = [{ address: "ann@example.test", name: "Ann" }]
            form.optional = [{ address: "bo@example.test", name: "Bo" }]
            const both = ["ann@example.test", "bo@example.test"]
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            compare(sent("eventOptions"), [{ joinUrl: madeLink, attendees: both }])
            const invitees = [ann, { mri: "8:orgid:far", upn: "far@other.test", objectId: "far", isFederated: true }]
            const r = () => people([], "SpecifiedPeople", { invitees: invitees, tenantId: "t", people: { "8:orgid:ann": "Ann", "8:orgid:far": "Far" } })
            done("eventOptions", values("EveryoneInCompany", "Off", r()))
            tryCompare(dialog, "visible", true)
            compare(dialog.candidates("SpecifiedProducers").map(p => p.mri), ["8:orgid:ann", "8:orgid:far"])
            compare(dialog.candidates("CoOrganizers").map(p => p.mri), ["8:orgid:ann"], "nobody from another organization")
            dialog.change("SpecifiedProducers", [ann])
            dialog.tryApply()
            compare(sent("setEventOptions"), [{ joinUrl: madeLink, attendees: both, changes: { SpecifiedProducers: [ann] } }])
        }

        // There the organization's default is offered again, and picking it
        // takes the option applied before away (Codex on #1281).
        function test_the_default_takes_an_applied_option_away_data() {
            return [{ tag: "lobby", drop: "lobbyBypassDropdown", name: "AutoAdmittedUsers", value: "OrganizerOnly", label: "Only organizers and co-organizers" },
                    { tag: "recording", drop: "recordAutoDropdown", name: "AutoRecordAndTranscribeMode", value: "AutoRecordingOnly", label: "Record only" }]
        }
        function test_the_default_takes_an_applied_option_away(d) {
            const form = opened("EveryoneInCompany", "Off")
            const dialog = part("meetingOptionsDialog"), drop = part(d.drop), lobby = d.tag === "lobby"
            dialog.change(d.name, d.value)
            dialog.change("AllowMeetingChat", "Disabled")
            dialog.tryApply()
            const r = values(lobby ? d.value : "EveryoneInCompany", lobby ? "Off" : d.value, { applied: [d.name, "AllowMeetingChat"], unconfirmed: [] })
            r.options[2].currentValue = "Disabled"
            done("setEventOptions", r)
            closeDialog()
            form.targetCalendar = "CAL2"
            compare(drop.value, d.label, "what was applied goes along")
            drop.chosen("Organization default")
            compare(drop.value, "Organization default")
            compare(scheduled(form).options, { AllowMeetingChat: "Disabled" }, "the other one stays")
            done("schedule", { createRefused: true }, "400")
            form.targetCalendar = ""
            compare(drop.value, d.label, "the meeting made here has it")
            compare(scheduled(form).options, {})
        }

        // The default picked while that option's pick is still being set: the
        // late answer makes it no choice again. One applied in the dialog
        // after that is one (coordinator's question on #1281).
        function test_the_default_counts_over_a_pick_on_the_way_data() {
            return [{ tag: "nothing after it", after: "" }, { tag: "an apply after it", after: "OrganizerOnly" }]
        }
        function test_the_default_counts_over_a_pick_on_the_way(d) {
            const form = newForm(), dialog = part("meetingOptionsDialog"), lobby = part("lobbyBypassDropdown")
            lobby.chosen("Everyone")
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            form.targetCalendar = "CAL2"
            lobby.chosen("Organization default")
            done("setEventOptions", values("Everyone", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            tryCompare(dialog, "visible", true)
            compare(lobby.value, "Organization default")
            if (d.after) {
                dialog.change("AutoAdmittedUsers", d.after)
                dialog.tryApply()
                done("setEventOptions", values(d.after, "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            }
            closeDialog()
            compare(scheduled(form).options, d.after ? { AutoAdmittedUsers: d.after } : {})
        }

        // A Save with no clear answer may have made an event. More options
        // after it makes a meeting of its own, and the next Save is a new
        // create that books it, so what was set on it is that event's
        // (Codex on #1281; TASK-1213).
        function test_after_a_save_with_no_clear_answer_the_next_books_it() {
            const form = newForm(), dialog = part("meetingOptionsDialog")
            const first = scheduled(form)
            compare(first.form.schedulingEvent, null)
            done("schedule", { renewTransactionId: true }, "This meeting may already have been scheduled.")
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            done("eventOptions", values("EveryoneInCompany", "Off"))
            tryCompare(dialog, "visible", true)
            dialog.change("AutoAdmittedUsers", "OrganizerOnly")
            dialog.tryApply()
            done("setEventOptions", values("OrganizerOnly", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            closeDialog()
            const next = scheduled(form)
            verify(first.form.transactionId.length > 0)
            verify(next.form.transactionId.length > 0 && next.form.transactionId !== first.form.transactionId, "never the first one's event found again")
            compare(next.form.schedulingEvent, made)
            compare(next.options, {}, "set on that meeting already")
        }

        function test_an_event_without_teams_books_none() {
            const form = opened("Everyone", "Off")
            closeDialog()
            form.online = false
            verify(!part("moreOptionsLink").visible)
            const s = scheduled(form)
            compare(s.form.schedulingEvent, null)
            compare(s.options, {})
        }

        // Each step's failure is said, opens nothing, and leaves the link to
        // press again; what was picked stays picked.
        function test_a_failure_is_said_and_can_be_tried_again() {
            const form = newForm()
            const link = part("moreOptionsLink"), dialog = part("meetingOptionsDialog")
            const words = "We ran into a problem. Try again later."
            part("lobbyBypassDropdown").chosen("Everyone")
            mouseClick(link)
            done("makeMeeting", { draft: sent("makeMeeting")[0].draft }, "503")
            compare(backend.statusText, words)
            verify(!form.madeMeeting)
            backend.statusText = ""
            mouseClick(link)
            compare(sent("makeMeeting").length, 2, "tried again")
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[1].draft })
            done("setEventOptions", { joinUrl: madeLink }, "500")
            compare(backend.statusText, words)
            compare(part("lobbyBypassDropdown").value, "Everyone", "still picked")
            backend.statusText = ""
            mouseClick(link)
            compare(sent("makeMeeting").length, 2, "the meeting is there")
            compare(sent("setEventOptions").length, 2)
            done("setEventOptions", values("Everyone", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            tryCompare(dialog, "visible", true)
            compare(backend.statusText, "")
        }
        function test_a_read_that_fails_is_said() {
            const form = newForm()
            mouseClick(part("moreOptionsLink"))
            done("makeMeeting", { meeting: made, draft: sent("makeMeeting")[0].draft })
            done("eventOptions", { joinUrl: madeLink }, "500")
            compare(backend.statusText, "We ran into a problem. Try again later.")
            done("eventOptions", values("Everyone", "Off"))
            verify(!part("meetingOptionsDialog").visible, "a later answer opens nothing")
            compare(scheduled(form).form.schedulingEvent, made, "Save books it all the same")
        }

        // Save, or the form's closing, while the meeting is still being made
        // or its options are being read: nothing opens over it any more. The
        // meeting made too late isn't this form's: the Save made its own.
        function test_a_save_or_a_close_on_the_way_ends_it_data() {
            const out = []
            for (const how of ["save", "ctrl+enter", "close"])
                for (const at of ["making", "reading", "setting"]) out.push({ tag: how + ", " + at, how: how, at: at })
            return out
        }
        function test_a_save_or_a_close_on_the_way_ends_it(d) {
            const form = newForm(), dialog = part("meetingOptionsDialog")
            const setting = d.at === "setting", picks = setting ? { AutoAdmittedUsers: "Everyone" } : {}
            if (d.how === "ctrl+enter") form.addAttendeeForTest("ann@example.org", "Ann")
            if (setting) part("lobbyBypassDropdown").chosen("Everyone")
            mouseClick(part("moreOptionsLink"))
            const draft = sent("makeMeeting")[0].draft
            if (d.at !== "making") done("makeMeeting", { meeting: made, draft: draft })
            actions.clear()
            if (d.how === "close") form.closed()
            else if (d.how === "save") form.primaryAction()
            else keyClick(Qt.Key_Return, Qt.ControlModifier)
            const saves = sent("schedule")
            compare(saves.length, d.how === "close" ? 0 : 1)
            if (saves.length) {
                compare(saves[0].form.schedulingEvent, d.at === "making" ? null : made)
                compare(saves[0].options, picks, "the pick goes with the Save")
            }
            actions.clear()
            if (d.at === "making") done("makeMeeting", { meeting: made, draft: draft })
            else if (setting) done("setEventOptions", values("Everyone", "Off", { applied: ["AutoAdmittedUsers"], unconfirmed: [] }))
            else done("eventOptions", values("Everyone", "Off"))
            compare(actions.count, 0, "nothing is asked or set for it")
            compare(!!form.madeMeeting, d.at !== "making")
            verify(!dialog.visible, "nothing opens")
            compare(backend.statusText, "")
            // (A Save refused: the form is there, and so is More options.)
            if (d.how !== "close") {
                done("schedule", { createRefused: true }, "400")
                mouseClick(part("moreOptionsLink"))
                compare(sent(d.at === "making" ? "makeMeeting" : "eventOptions").length, 1, "pressed again, it goes")
            }
        }

        // The same for a form in a window of its own, closed by the window.
        function test_its_windows_close_on_the_way_ends_it() {
            const form = newForm()
            view.popOutForm("New meeting", 0, 0)
            form.openMoreOptions()
            const draft = sent("makeMeeting")[0].draft
            view.formPopout.close()
            verify(!form.poppedOut)
            actions.clear()
            done("makeMeeting", { meeting: made, draft: draft })
            compare(actions.count, 0, "nothing is asked for it")
            verify(!part("meetingOptionsDialog").visible, "nothing opens")
        }

        // A form closed before its answer came: the next form has nothing of it.
        function test_the_form_befores_answers_are_left_alone() {
            newForm()
            mouseClick(part("moreOptionsLink"))
            const draft = sent("makeMeeting")[0].draft
            const form = newForm()
            done("makeMeeting", { meeting: made, draft: draft })
            verify(!form.madeMeeting)
            compare(JSON.stringify(sent("eventOptions")), JSON.stringify([]))
            compare(scheduled(form).form.schedulingEvent, null)
            opened("Everyone", "Off")
            closeDialog()
            const next = newForm()
            compare(part("lobbyBypassDropdown").value, "Organization default")
            done("eventOptions", values("OrganizerOnly", "Off"))
            compare(part("lobbyBypassDropdown").value, "Organization default")
            const s = scheduled(next)
            compare(s.form.schedulingEvent, null)
            compare(s.options, {})
        }

        function test_a_value_the_lists_dont_have_is_said_as_it_is() {
            opened("SomeNewValue", "Off")
            closeDialog()
            compare(part("lobbyBypassDropdown").value, "SomeNewValue", "not as the organization's default")
        }

        function test_by_keyboard() {
            newForm()
            const link = part("moreOptionsLink")
            link.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(sent("makeMeeting").length, 1)
        }

        function test_only_a_plain_new_teams_meeting_offers_it() {
            view.openVirtualAppointment()
            verify(view.form.virtualAppointment)
            verify(!part("moreOptionsLink").visible, "a virtual appointment's options are its template's")
        }
    }
}
