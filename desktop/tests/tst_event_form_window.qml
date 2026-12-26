// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import QtQuick.Controls
import com.ost.desktop
import "../qml" as Ost

// The calendar's New ▸ Webinar and New ▸ Town hall open Teams' form in a
// window of its own (EventFormWindow, TASK-0831): its size and title, its
// header, navigation, bar and sections; what is typed kept over a failed
// save and asked about on closing; two windows apart; another account's
// sign-in. The events service is this file's: `asked` holds the requests,
// `answer` answers one. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1225
    height: 712

    property var asked: []
    Ost.Theme { id: theme }
    Backend {
        id: backend
        userName: "Olga Organizer"
        mockReturns: ({
            regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }),
            tenantId: "t1",
            eventsRequest: (kind, id, payload) => { top.asked = top.asked.concat([{ kind: kind, id: id, payload: JSON.parse(payload) }]) }
        })
    }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    // (What EventsView reads from Main.qml's context.)
    QtObject { id: webAppsProfile }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend }

    TestCase {
        name: "EventFormWindow"
        when: windowShown

        property var opener: null

        function init() {
            failOnWarning(/TypeError|ReferenceError|is not a function|Unable to assign/)
            top.asked = []
            const c = Qt.createComponent("../qml/EventFormWindows.qml")
            compare(c.status, Component.Ready, "New ▸ Webinar has a window of its own " + c.errorString())
            opener = createTemporaryObject(c, top, { th: theme })
        }
        function cleanup() {
            if (!opener) return
            for (const k of Object.keys(opener.windows)) opener.windows[k].leave()
        }

        function openForm(key) {
            const w = opener.open(key)
            verify(waitForRendering(w.contentItem), "shown")
            return w
        }
        function find(it, ok) {
            if (!it) return null
            if (ok(it)) return it
            const kids = it.children || []
            for (let i = 0; i < kids.length; i++) { const r = find(kids[i], ok); if (r) return r }
            return null
        }
        function all(it, ok, out) {
            const l = out || []
            if (!it || it.visible === false) return l
            if (ok(it)) l.push(it)
            const kids = it.children || []
            for (let i = 0; i < kids.length; i++) all(kids[i], ok, l)
            return l
        }
        function named(w, name) { return find(w.contentItem, it => it.objectName === name) }
        function field(w, name) {
            const f = all(w.contentItem, it => String(it.Accessible.name) === name && it.selectByMouse !== undefined)[0]
            verify(f, "the field " + name)
            return f
        }
        function shownTexts(w) { return all(w.contentItem, it => typeof it.text === "string" && it.text !== "").map(it => it.text) }
        function request(kind) { return top.asked.filter(r => r.kind === kind) }
        function answer(r, v) { backend.eventsReply(r.id, JSON.stringify(v)) }
        function press(w, name) { const b = named(w, name); verify(b && b.visible, name); verify(b.usable, name + " can be used"); b.clicked() }
        // The window's page in the test's own window, for real key events.
        function here(w) { const page = w.contentItem.children[0]; page.parent = top; page.width = 1225; page.height = 712
            top.Window.window.requestActivate(); tryVerify(() => top.Window.active, 1000, "the test's window has the keyboard"); return page }
        function nav(w, label) {
            const r = all(w.contentItem, it => it.modelData !== undefined && it.modelData.part !== undefined && it.modelData.label === label)[0]
            verify(r, "the navigation's " + label)
            return r
        }
        function test_the_window_is_teams_size_and_title_data() {
            return [{ tag: "webinar", title: "New webinar", type: "Webinar" }, { tag: "townhall", title: "New town hall", type: "Town hall" }]
        }
        function test_the_window_is_teams_size_and_title(d) {
            const w = openForm(d.tag)
            compare(w.title, d.title)
            compare([w.width, w.height], [1225, 712], "Channel meeting's window's size")
            compare(field(w, "Title").text, d.type, "the title filled with the event's type")
            // Asked for again: that window, what is typed in it kept.
            field(w, "Title").text = "Mine"
            compare(opener.open(d.tag), w)
            compare(field(w, "Title").text, "Mine")
        }

        function test_header_navigation_and_bar_data() {
            return [{ tag: "webinar", publish: "Publish site", draft: true, apps: true,
                      nav: ["Setup", "Details", "Presenter bios", "Theming", "Registration", "Configuration", "Attendee status", "Emails", "Reports", "Connect apps"],
                      sections: ["Basic info", "Event group", "Event access"], access: ["Your organization", "Public"],
                      has: ["Organizer", "Co-organizers", "Presenters from your org", "Add external presenters", "Enable attendee emails", "Allow sharing to social media"],
                      not: ["Invite attendees", "Attendee experience", "People and groups", "Location", "Turn on registration?"] },
                    { tag: "townhall", publish: "Publish", draft: false, apps: false,
                      nav: ["Details", "Theming", "Emails", "Reports"],
                      sections: ["Basic info", "Event group", "Event access", "Attendee experience"], access: ["Public", "Your organization", "People and groups"],
                      has: ["Organizer", "Co-organizers", "Presenters from your org", "Add external presenters", "Invite attendees", "Enable attendee emails", "Max event capacity", "3,000 attendees", "In meeting only"],
                      not: ["Allow sharing to social media", "Location", "Optimize for large audience", "Enable green room"] }]
        }
        function test_header_navigation_and_bar(d) {
            const w = openForm(d.tag)
            verify(named(w, "shareEvent").visible); verify(!named(w, "shareEvent").usable, "nothing to share yet")
            compare(named(w, "viewDraft").visible, d.draft)
            compare(named(w, "publishEvent").text, d.publish); verify(!named(w, "publishEvent").usable, "not before it is saved")
            verify(named(w, "saveEvent").usable)
            compare(named(w, "manageApps").visible, d.apps)
            verify(named(w, "meetingOptions").usable)
            compare(all(w.contentItem, it => it.modelData !== undefined && (it.modelData.part !== undefined || it.modelData.heading !== undefined)).map(it => String(it.Accessible.name)), d.nav)
            const texts = shownTexts(w)
            for (const t of ["Create a more powerful event", "Equal editing access to co-organizers", "Interactive event page", "Scale to 100k", "Save events as templates", "Try new experience"].concat(d.has))
                verify(texts.indexOf(t) >= 0, "shows " + t)
            for (const t of d.not) verify(texts.indexOf(t) < 0, "doesn't show " + t)
            compare(all(w.contentItem, it => it.Accessible.role === Accessible.Heading && d.sections.concat(["Attendee experience"]).indexOf(String(it.Accessible.name)) >= 0).map(it => String(it.Accessible.name)), d.sections)
            compare(all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton).map(it => String(it.Accessible.name)), d.access)
            compare(named(w, "eventDuration").text, "30m")
            // Nothing is asked of the Events app's lists for a window.
            compare(request("discover").length + request("manage").length, 0)
        }

        function test_a_failed_save_keeps_the_form_and_a_save_keeps_the_window() {
            const w = openForm("webinar")
            field(w, "Title").text = "Quarterly"
            press(w, "saveEvent")
            const first = request("create")
            compare(first.length, 1)
            compare(first[0].payload.title, "Quarterly")
            compare(first[0].payload.eventType, "Webinar")
            compare(first[0].payload.attendeeEmails, true)
            compare(first[0].payload.socialShare, false)
            verify(!named(w, "saveEvent").usable, "not twice")
            answer(first[0], { error: "The service said no" })
            compare(field(w, "Title").text, "Quarterly", "what was typed is still there")
            verify(named(w, "eventNotice").text.indexOf("The service said no") >= 0, "and the window says why")
            verify(w.view.formChanged(), "still not saved")

            press(w, "saveEvent")
            const again = request("create")
            compare(again.length, 2)
            // Typed while it is saved: not saved with it.
            field(w, "Title").text = "Quarterly review"
            w.view.scrollFormForTest(300)
            answer(again[1], { id: "e1", state: "Draft", card: { id: "e1", title: "Quarterly", state: "Draft", event_type: "Webinar" } })
            verify(w.visible, "the window stays on the draft")
            compare(field(w, "Title").text, "Quarterly review")
            compare(w.view.formScrolled, 300, "nor does the form jump")
            verify(w.view.formChanged(), "what was typed meanwhile isn't saved")
            verify(named(w, "publishEvent").usable && named(w, "viewDraft").usable)

            // The same event from now on.
            press(w, "saveEvent")
            compare(request("create").length, 2)
            const up = request("update")
            compare(up.length, 1)
            compare([up[0].payload.id, up[0].payload.title, up[0].payload.changedAccess], ["e1", "Quarterly review", false])
            answer(up[0], { ok: true })
            verify(!w.view.formChanged())
            w.close()
            tryCompare(opener, "windows", {}, 1000, "saved: it closes without asking")
        }

        // A draft's changed access, capacity and switches go with its Save;
        // the event's other communication properties with the switches.
        function test_what_a_drafts_save_sends() {
            const w = openForm("townhall")
            press(w, "saveEvent")
            answer(request("create")[0], { id: "t1", card: { id: "t1", title: "Town hall", state: "Draft" } })
            const toggle = all(w.contentItem, it => it.accessibleName === "Enable attendee emails" && it.stateLabel !== undefined)[0]
            all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton && String(it.Accessible.name) === "Public")[0].Accessible.pressAction()
            toggle.toggled(false)
            press(w, "saveEvent")
            compare(request("update").length, 0, "the event's own properties first")
            const read = request("event")
            answer(read[read.length - 1], { sessionId: "s1", communication: { isReminderEmailEnabled: true, disableAttendeeEmails: false } })
            const p = request("update")[0].payload
            compare([p.access, p.changedAccess, p.changedCapacity, p.sessionId], ["Public", true, false, "s1"])
            compare(p.communication, { isReminderEmailEnabled: true, disableAttendeeEmails: true })
            answer(request("update")[0], { ok: true })
            press(w, "saveEvent")
            const q = request("update")[1].payload
            compare([q.changedAccess, q.communication], [false, null], "sent once")
        }

        function test_closing_with_changes_asks() {
            const w = openForm("townhall")
            field(w, "Title").text = "All staff"
            w.close()
            verify(w.visible, "still open")
            tryCompare(w.question, "opened", true)
            w.question.close()
            tryCompare(w.question, "opened", false)
            verify(w.visible); compare(field(w, "Title").text, "All staff", "Cancel keeps it")
            w.close()
            tryCompare(w.question, "opened", true)
            w.question.ok()
            tryCompare(opener, "windows", {}, 1000, "OK closes it")
        }

        function test_an_untouched_form_closes_at_once() {
            const w = openForm("webinar")
            w.close()
            compare(Object.keys(opener.windows), [], "nothing typed, nothing asked")
        }

        // Every kind of field counts as a change.
        function test_every_choice_is_a_change_data() {
            return [{ tag: "access", go: w => all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton && !it.Accessible.checked)[0].Accessible.pressAction() },
                    { tag: "a name not picked yet", go: w => { field(w, "Add external presenters").text = "Pat" } },
                    { tag: "attendee emails", go: w => all(w.contentItem, it => it.accessibleName === "Enable attendee emails" && it.stateLabel !== undefined)[0].toggled(false) }]
        }
        function test_every_choice_is_a_change(d) {
            const w = openForm("townhall")
            verify(!w.view.formChanged())
            d.go(w)
            verify(w.view.formChanged(), d.tag)
        }

        function test_two_windows_keep_their_data_apart() {
            const a = openForm("webinar"), b = openForm("townhall")
            verify(a !== b)
            field(a, "Title").text = "Webinar A"; field(b, "Title").text = "Town hall B"
            // The same search in both: each takes its own answer.
            const pa = all(a.contentItem, it => it.kind === "team" && it.typeForTest)[0], pb = all(b.contentItem, it => it.kind === "team" && it.typeForTest)[0]
            pa.typeForTest("pat"); pb.typeForTest("pat")
            const s = request("searchPeople")
            compare(s.length, 2)
            verify(s[0].id !== s[1].id, "each search has an id of its own")
            answer(s[0], { people: [{ name: "Pat A", email: "a@x.test", objectId: "a", tenantId: "t1" }] })
            compare(pa.results.length, 1); compare(pb.results.length, 0, "not the other window's")
            pa.pickFirstForTest()
            press(a, "saveEvent"); press(b, "saveEvent")
            const c = request("create")
            compare(c.map(r => [r.payload.title, r.payload.team.length]), [["Webinar A", 1], ["Town hall B", 0]])
            answer(c[1], { id: "b1", card: { id: "b1", title: "Town hall B", state: "Draft" } })
            verify(b.view.formSaved); verify(!a.view.formSaved, "the other window's save isn't this one's")
        }

        // One field for your organization's presenters, one for the others;
        // both are sent as the event's presenters.
        function test_the_two_presenter_fields() {
            const w = openForm("webinar")
            const p = all(w.contentItem, it => it.kind === "presenters" && it.typeForTest)
            compare(p.map(x => x.from), ["org", "outside"])
            const found = { people: [{ name: "In", email: "in@x.test", objectId: "i", tenantId: "t1", userType: "ADUser" }, { name: "Guest", email: "g@y.test", objectId: "g", tenantId: "t1", userType: "Guest" }] }
            for (const x of p) { x.typeForTest("n"); answer(top.asked[top.asked.length - 1], found) }
            compare(p.map(x => x.results.map(r => r.name)), [["In"], ["Guest"]])
            for (const x of p) x.pickFirstForTest()
            compare(p.map(x => x.picked.map(r => r.name)), [["In"], ["Guest"]])
            press(w, "saveEvent")
            compare(request("create")[0].payload.presenters.map(r => r.name).sort(), ["Guest", "In"])
        }

        function test_publishing_saves_what_changed_first() {
            const w = openForm("webinar")
            press(w, "saveEvent")
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft" } })
            field(w, "Title").text = "Final"
            const publish = named(w, "publishEvent")
            publish.clicked()
            compare(request("publish").length, 0)
            answer(request("update")[0], { ok: true })
            const seen = request("overview")
            answer(seen[seen.length - 1], { card: { id: "e1", title: "Final", state: "Draft" }, access: "Public" })
            tryVerify(() => request("people").length === 3, 1000, "the publish dialog reads who is invited")
            tryVerify(() => all(w.contentItem.Overlay.overlay, it => it.text === "Ready to publish your event?").length === 1, 1000, "then it asks")
            compare(request("publish").length, 0, "nothing published before it is confirmed")
        }

        // The navigation is one Tab stop, the arrows go through its pages (its
        // groups' titles skipped), Enter opens one.
        function test_the_navigation_by_keyboard() {
            const w = openForm("webinar"), page = here(w), at = () => String(top.Window.activeFocusItem.Accessible.name)
            const shows = t => all(page, it => it.text === t).length > 0
            const go = l => all(page, it => it.modelData !== undefined && it.modelData.label === l)[0]
            verify(go("Details").Accessible.selected)
            go("Details").parent.forceActiveFocus(Qt.TabFocusReason)
            tryVerify(() => at() === "Details", 1000, "Tab lands on the open page")
            keyClick(Qt.Key_Down); compare(at(), "Presenter bios")
            keyClick(Qt.Key_Return); verify(go("Presenter bios").Accessible.selected)
            verify(shows("No presenters added yet"))
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); compare(at(), "Configuration", "past Registration's title")
            keyClick(Qt.Key_Space); verify(shows("Turn on registration?"))
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); compare(at(), "Emails")
            keyClick(Qt.Key_Return); verify(shows("Available after you save."), "needs the event")
            keyClick(Qt.Key_Home); keyClick(Qt.Key_Return)
            compare(all(page, it => it.selectByMouse !== undefined && String(it.Accessible.name) === "Title")[0].text, "Webinar", "the form as it was left")
        }

        // Tab reaches every control, each with a name.
        function test_tab_reaches_every_control_data() {
            return [{ tag: "webinar", reach: ["Save", "Meeting options", "Details", "Try new experience", "Title", "Description", "Your organization", "Public", "Enable attendee emails", "Allow sharing to social media"] },
                    { tag: "townhall", reach: ["Save", "Meeting options", "Details", "Try new experience", "Title", "Description", "Public", "Your organization", "People and groups", "Enable attendee emails", "Max event capacity", "Meeting chat"] }]
        }
        function test_tab_reaches_every_control(d) {
            const w = openForm(d.tag), page = here(w)
            all(page, it => it.selectByMouse !== undefined && String(it.Accessible.name) === "Title")[0].forceActiveFocus()
            const seen = []
            const first = top.Window.activeFocusItem
            for (let i = 0; i < 80; i++) {
                const it = top.Window.activeFocusItem, name = String(it.Accessible.name || it.accessibleName || "")
                verify(name !== "", "a Tab stop with no name: " + it)
                seen.push(name)
                keyClick(Qt.Key_Tab)
                if (top.Window.activeFocusItem === first) break
            }
            verify(seen.length < 80, "Tab comes round")
            for (const n of d.reach.concat(["Start date", "Start time", "End date", "End time", "Time zone", "Add people to help organize the event", "Add people to speak at the event", "Add external presenters"]))
                verify(seen.some(s => s === n || s.indexOf(n + ", ") === 0), "Tab reaches " + n + ": " + seen.join(" | "))
        }

        // The access choices by keyboard, and a dropdown's pick.
        function test_choices_by_keyboard() {
            const w = openForm("townhall"), page = here(w)
            const choice = n => all(page, it => it.Accessible.role === Accessible.RadioButton && String(it.Accessible.name) === n)[0]
            verify(choice("Your organization").Accessible.checked)
            choice("Public").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            verify(choice("Public").Accessible.checked)
            const chat = all(page, it => it.name === "Meeting chat" && it.choices)[0]
            compare(chat.label, "In meeting only")
            chat.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); keyClick(Qt.Key_Return)
            tryCompare(chat, "label", "Off")
            w.view.saveForm()
            const p = request("create")[0].payload
            compare([p.access, p.capacity, p.meetingOptions], ["Public", 3000, { allowMeetingChat: "Disabled" }])
        }

        function test_another_account_closes_it_without_asking() {
            const w = openForm("webinar")
            field(w, "Title").text = "A's words"
            press(w, "saveEvent")
            const r = request("create")[0]
            chatBackend.accountGone()
            compare(Object.keys(opener.windows), [], "gone with the account")
            answer(r, { id: "e1" })
            wait(0)
            compare(field(openForm("webinar"), "Title").text, "Webinar", "a new one has nothing of it")
        }
    }
}
