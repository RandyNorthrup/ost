// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A dialog over meeting A's page (Cancel meeting, Forward, an answer with a
// note, who gets the update, a series' change, its options, Discard) never
// acts on meeting B, whose page opened behind it (TASK-1358): it closes,
// and its button pressed all the same does nothing. What went out is named
// with its meeting's id. The real CalendarView. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 900

    Backend { id: backend; userMri: "8:live:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (The theme reads the regional formats once: after the backend.)
    property Ost.Theme theme: null
    Component { id: themeC; Ost.Theme {} }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.calendar = calendarBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
        theme = themeC.createObject(top)
    }
    Loader { id: made; anchors.fill: parent; active: false; sourceComponent: Ost.CalendarView {} }
    SignalSpy { id: actions; target: made.item; signalName: "calendarAction" }

    TestCase {
        name: "ADialogAnswersForItsMeeting"
        when: windowShown && top.theme !== null
        readonly property var view: made.item
        readonly property var form: view ? view.pageFormForTest() : null

        function init() {
            failOnWarning(/TypeError|ReferenceError/)
            made.active = false; made.active = true
            verify(form)
            backend.mockCalls = []; actions.clear()
        }
        function cleanup() { backend.personalAccount = false }
        // (Over changes the next meeting asks "Discard event" first,
        // TASK-1347: the tests say OK.)
        /// `id`'s meeting; `kind`: "mine", "channel" (mine, in a channel),
        /// "invited", "forwardable" (a channel's, not mine) or "series".
        function ev(id, kind) {
            const e = { id: id, subject: "Meeting " + id, event_type: kind === "series" ? "seriesMaster" : "singleInstance", is_organizer: kind !== "invited" && kind !== "forwardable", calendar_id: "", ical_uid: "U" + id,
                organizer_address: "org@example.test", start_utc: "2027-01-11T18:00:00Z", end_utc: "2027-01-11T18:30:00Z", join_url: "https://example.test/" + id, location: "", response: "none", response_requested: true,
                attendees: [{ address: "guest@example.test", name: "Guest", kind: "required", response: "none" }] }
            if (kind === "channel" || kind === "forwardable") { e.channel_id = "19:c@thread.tacv2"; e.team_id = "t1"; e.calendar_id = "group:g1" }
            return e
        }
        function openIt(id, kind) { view.openPage(ev(id, kind)); if (form.discardShownForTest()) form.discardOkForTest(); tryVerify(() => view.openPageForTest().open && form.event.id === id) }
        /// The items under `o`, `o` included.
        function under(o, out) {
            const l = out || []
            if (!o) return l
            l.push(o)
            for (let i = 0; o.children && i < o.children.length; i++) under(o.children[i], l)
            return l
        }
        /// The form's open dialog.
        function dialog() { for (let i = 0; i < form.resources.length; i++) { const p = form.resources[i]; if (p && p.closePolicy !== undefined && p.opened) return p } return null }
        /// The form's dialog with the heading `text`.
        function dialogWith(text) { for (let i = 0; i < form.resources.length; i++) { const p = form.resources[i]; if (p && p.closePolicy !== undefined && under(p.contentItem).some(o => o.text === text)) return p } return null }
        function press(d, label) {
            const b = under(d.contentItem).filter(i => i.label === label && typeof i.clicked === "function")[0]
            verify(b, label + " is there")
            b.clicked()
        }
        /// What changed a meeting: "op id".
        function went() {
            const out = []
            for (let i = 0; i < actions.count; i++) {
                const op = actions.signalArguments[i][0], a = JSON.parse(actions.signalArguments[i][1])
                if (["cancel", "forward", "respond", "update", "setEventOptions", "setPersonalMeetingOptions", "emailReminders", "newCategory", "uploadShare", "shareLink", "schedule"].indexOf(op) >= 0)
                    out.push(op + " " + (op === "schedule" ? a.form.subject + " to " + a.form.attendees.map(p => p.address).join(",") : a.event && op === "cancel" ? a.event.id : a.id))
            }
            return out
        }

        function test_the_other_meeting_data() {
            const l = [
                { tag: "Cancel meeting (Outlook's)", kind: "mine", ask: () => form.openCancelForTest(""), press: d => press(d, "Send"), does: ["cancel A"] },
                { tag: "Cancel meeting (a channel's)", kind: "channel", ask: () => form.openCancelForTest(""), press: d => press(d, "Cancel meeting"), does: ["cancel A"] },
                { tag: "Forward", kind: "forwardable", ask: () => { form.openForwardForTest(); form.addForwardForTest("ann@example.test", "Ann") }, press: d => press(d, "Forward"), does: ["forward A"] },
                { tag: "RSVP with note", kind: "invited", ask: () => { form.openRsvpNoteForTest(); dialog().response = "Decline" }, press: d => press(d, "Confirm"), does: ["respond A"] },
                { tag: "RSVP", kind: "invited", ask: () => { for (let i = 0; i < form.resources.length; i++) { const p = form.resources[i]; if (p && p.hourPx !== undefined) p.openFor(form) } }, press: d => d.answer("Accept", form), does: ["respond A"] },
                { tag: "who gets the update", kind: "mine", ask: () => { form.addPerson({ address: "new@example.test", name: "New" }, false); form.submitForTest() }, press: d => press(d, "All attendees"), does: ["update A"] },
                { tag: "Edit series", kind: "series", ask: () => dialogWith("Edit series").open(), press: d => press(d, "Save"), does: null },
                { tag: "Meeting options", kind: "mine", ask: () => { const o = form.meetingOptionsForTest; o.options = { AutoAdmittedUsers: { name: "AutoAdmittedUsers", currentValue: "Everyone" } }; o.people = {}; o.open(); o.change("AutoAdmittedUsers", "OrganizerOnly") }, press: d => d.tryApply(), does: ["setEventOptions A"] },
                { tag: "Email reminder", kind: "mine", ask: () => form.emailReminderDialogForTest().openFor([]), press: d => d.saved([{}]), does: ["emailReminders A"] },
                { tag: "New category", kind: "mine", ask: () => form.newCategoryDialogForTest().openNew(), press: d => d.created("Red", 0), does: ["newCategory A"] },
                { tag: "Upload to", kind: "mine", ask: () => form.uploadToForTest().openFor("/tmp/a.docx"), press: d => d.doUpload(), does: ["uploadShare A"] },
                { tag: "OneDrive", kind: "mine", ask: () => form.pickOneDrive(), press: d => d.attached([{ drive_id: "d", id: "i", name: "a.docx" }]), does: ["shareLink A"] }
            ]
            return l.map(d => Object.assign({}, d))
        }
        // B's page opened behind it.
        function test_the_other_meeting(d) {
            openIt("A", d.kind)
            d.ask()
            tryVerify(() => !!dialog())
            const p = dialog()
            openIt("B", d.kind)
            const open = p.opened
            actions.clear()
            d.press(p)
            compare(went().join(", "), "", "what went out")
            compare(open, false, "it closed")
        }
        // Nothing opened: it does what it says, for A.
        function test_its_own_meeting_data() { return test_the_other_meeting_data() }
        function test_its_own_meeting(d) {
            openIt("A", d.kind)
            d.ask()
            tryVerify(() => !!dialog())
            const p = dialog()
            actions.clear()
            d.press(p)
            if (d.does) compare(went(), d.does)
            else verify(went().indexOf("update A") >= 0 || form.audienceOpen, "goes on")
        }
        // ── how another meeting comes up behind it ──────────────────
        // In one window: "Meeting details" of a meeting further off waits
        // for its days to load, and opens its page once they have.
        function test_a_page_that_comes_late_data() { return test_the_other_meeting_data() }
        function test_a_page_that_comes_late(d) {
            const b = Object.assign(ev("B", d.kind), { start_utc: "2027-03-08T18:00:00Z", end_utc: "2027-03-08T18:30:00Z" })
            view.events = [ev("A", d.kind)]
            verify(view.showMeeting(b.join_url, "", b.start_utc, true))
            openIt("A", d.kind)
            d.ask()
            tryVerify(() => !!dialog())
            const p = dialog()
            view.events = [ev("A", d.kind), b]
            tryVerify(() => { if (form.discardShownForTest()) form.discardOkForTest(); return form.event.id === "B" })
            actions.clear()
            d.press(p)
            compare(went().join(", "), "", "what went out")
        }
        // In one window: a link to a new meeting followed in another app.
        function test_a_link_to_a_new_meeting_data() { return test_the_other_meeting_data() }
        function test_a_link_to_a_new_meeting(d) {
            openIt("A", d.kind)
            d.ask()
            tryVerify(() => !!dialog())
            const p = dialog()
            view.newMeetingFromLink({ attendees: ["link@example.test"], subject: "From a link", start: "2027-01-12T18:00:00Z", end: "2027-01-12T18:30:00Z" })
            if (form.discardShownForTest()) form.discardOkForTest()
            verify(!form.event.id)
            actions.clear()
            d.press(p)
            compare(went().join(", "), "", "what went out")
        }
        // The dialog keeps clicks and keys from the calendar behind it, with
        // the form in a window of its own too (it opens over the main one).
        function test_the_calendar_behind_it_data() { return [{ tag: "one window", out: false }, { tag: "the form in its own window", out: true }] }
        function test_the_calendar_behind_it(d) {
            const w = view.Window.window
            view.start = view.startFor(new Date("2027-01-11T18:00:00Z"))
            view.events = [ev("A", "mine"), Object.assign(ev("B", "mine"), { start_utc: "2027-01-12T18:00:00Z", end_utc: "2027-01-12T18:30:00Z" })]
            openIt("A", "mine")
            if (d.out) { view.popOutForm(); tryVerify(() => view.popoutForTest && view.popoutForTest.visible) }
            // (The page gives its title the focus a moment after it opens.)
            wait(300)
            form.openCancelForTest("")
            tryVerify(() => !!dialog())
            const p = dialog()
            compare(p.contentItem.Window.window, w)
            w.requestActivate()
            tryVerify(() => w.active && p.activeFocus)
            const tile = under(view).filter(i => i.ev && i.ev.id === "B" && i.modelData)[0]
            verify(tile, "B's tile")
            mouseClick(tile)
            for (let i = 0; i < 12; i++) { keyClick(Qt.Key_Tab); compare(tile.activeFocus, false) }
            compare(form.event.id, "A")
            actions.clear()
            press(p, "Send")
            compare(went(), ["cancel A"])
            if (d.out) view.popoutForTest.close()
        }
        // Discard event asked for A never closes B, nor loses what's typed.
        function test_discard() {
            openIt("A", "mine")
            form.typeTitleForTest("Changed")
            form.requestClose()
            const p = dialog()
            verify(p)
            openIt("B", "mine")
            form.typeTitleForTest("Mine")
            press(p, "OK")
            compare(view.openPageForTest().open, true)
        }
        // A save of A that ends once B is open leaves B's typing alone: B
        // stays, and saves what was typed.
        function test_a_save_that_ends_later() {
            openIt("A", "mine")
            form.addPerson({ address: "new@example.test", name: "New" }, false)
            form.submitForTest(); form.chooseAudienceForTest(1)
            compare(went(), ["update A"])
            openIt("B", "mine")
            form.typeTitleForTest("Mine")
            form.addPerson({ address: "new@example.test", name: "New" }, false)
            const from = JSON.parse(actions.signalArguments.filter(c => c[0] === "update")[0][1])._page
            view.actionDone("update", "{}", "", from)
            compare(view.openPageForTest().open, true, "B's page stays")
            actions.clear()
            form.submitForTest(); form.chooseAudienceForTest(1)
            compare(went(), ["update B"])
            compare(JSON.parse(actions.signalArguments.filter(c => c[0] === "update")[0][1]).form.subject, "Mine")
        }
        // A personal account's page: Cancel meeting.
        function test_a_personal_pages_cancel() {
            backend.personalAccount = true
            view.openPage(ev("A", "mine"))
            const p = view.personalPageForTest()
            p.cancelAskForTest().open()
            view.openPage(ev("B", "mine"))
            actions.clear()
            p.cancelAskForTest().confirm()
            compare(went().join(", "), "", "what went out")
            p.cancelAskForTest().open()
            p.cancelAskForTest().confirm()
            compare(went(), ["cancel B"], "asked for B")
        }
    }
}
