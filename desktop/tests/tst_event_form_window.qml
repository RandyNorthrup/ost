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
// sign-in; who may see the event by the organization's policy, saving before
// the navigation goes on, and the form back after a refused sign-in
// (TASK-1245). The events service is this file's: `asked` holds the requests,
// `answer` answers one, `policy` answers the policy's at once (null: not
// yet). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1225
    height: 712

    property var asked: []
    property var policy: null
    /// What the backend keeps of the forms a refused sign-in closed.
    property var keptForms: ({})
    // The policy's rules as the engine gives them (api::event_access).
    function rules(webinar, townhall) {
        const r = (p, none) => ({ policy: p, refused: !p ? none : p === "Everyone" ? [] : p.indexOf("Invited") === 0 ? ["Public", "Organization"] : ["Public"] })
        return { access: { app: { webinar: r(webinar, []), townhall: r(townhall, []) }, classic: { webinar: r(webinar, ["Public"]), townhall: r(townhall, []) } } }
    }
    Ost.Theme { id: theme }
    Backend {
        id: backend
        userName: "Olga Organizer"
        mockReturns: ({
            regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }),
            tenantId: "t1",
            eventsRequest: (kind, id, payload) => {
                top.asked = top.asked.concat([{ kind: kind, id: id, payload: JSON.parse(payload) }])
                if (kind === "policy" && top.policy) backend.eventsReply(id, JSON.stringify(top.policy))
            },
            keepEventForm: (key, form) => { top.keptForms = Object.assign({}, top.keptForms, { [key]: form }) },
            takeEventForms: () => { const k = top.keptForms; top.keptForms = {}; return JSON.stringify(k) }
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
            top.policy = top.rules("Everyone", "Everyone")
            top.keptForms = {}
            backend.signedIn = true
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
        // Save again: the event as the service has it (`now`) is read first.
        function saveAgain(w, now) {
            const n = request("update").length, reads = request("event").length
            press(w, "saveEvent")
            compare([request("event").length, request("update").length], [reads + 1, n], "the event is read first")
            answer(request("event")[reads], now || { sessionId: "s1" })
            compare(request("update").length, n + 1, "then it is saved")
            return request("update")[n]
        }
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
                      has: ["Organizer", "Co-organizers", "Presenters from your org", "Add external presenters", "Enable attendee emails", "Allow sharing to social media from event site",
                            "Only people within your company can view the event page and register.", "Anyone on the internet can view the event page and register."],
                      not: ["Invite attendees", "Attendee experience", "People and groups", "Location", "Turn on registration?"] },
                    { tag: "townhall", publish: "Publish", draft: false, apps: false,
                      nav: ["Details", "Theming", "Emails", "Reports"],
                      sections: ["Basic info", "Event group", "Event access", "Attendee experience"], access: ["Public", "Your organization", "People and groups"],
                      has: ["Organizer", "Co-organizers", "Presenters from your org", "Add external presenters", "Invite attendees", "Enable attendee emails", "Max event capacity", "3,000 attendees", "In meeting only",
                            "Only invited people and groups in your organization can watch the event."],
                      not: ["Allow sharing to social media from event site", "Location", "Optimize for large audience", "Enable green room"] }]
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
            const up = saveAgain(w)
            compare(request("create").length, 2)
            compare([up.payload.id, up.payload.title, up.payload.changedAccess], ["e1", "Quarterly review", false])
            answer(up, { ok: true })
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
            const p = saveAgain(w, { sessionId: "s1", communication: { isReminderEmailEnabled: true, disableAttendeeEmails: false } }).payload
            compare([p.access, p.changedAccess, p.changedCapacity, p.sessionId], ["Public", true, false, "s1"])
            compare(p.communication, { isReminderEmailEnabled: true, disableAttendeeEmails: true, isSocialShareEnabled: true })
            answer(request("update")[0], { ok: true })
            const q = saveAgain(w).payload
            compare([q.changedAccess, q.communication], [false, null], "sent once")
        }

        // The chat a town hall shows is sent also when nobody picked it (left
        // out, the service decides); a webinar has no such choice.
        function test_a_town_halls_shown_chat_is_sent() {
            const w = openForm("townhall")
            verify(shownTexts(w).indexOf("In meeting only") >= 0)
            press(w, "saveEvent")
            compare(request("create")[0].payload.meetingOptions, { allowMeetingChat: "InMeeting" })
            answer(request("create")[0], { error: "no" })
            all(w.contentItem, it => it.name === "Meeting chat" && it.chosen)[0].chosen("Disabled")
            press(w, "saveEvent")
            compare(request("create")[1].payload.meetingOptions, { allowMeetingChat: "Disabled" })
            const b = openForm("webinar")
            press(b, "saveEvent")
            compare(request("create")[2].payload.meetingOptions, null)
        }

        // An event read into the form keeps its own chat until another is picked.
        function test_a_saved_town_halls_chat_stays() {
            const w = openForm("townhall")
            w.view.editEvent({ id: "t1", title: "Town hall" })
            answer(request("event")[0], { type: "Townhall", title: "Town hall", sessionId: "s1", meetingOptions: { allowMeetingChat: "Disabled" } })
            compare(saveAgain(w).payload.meetingOptions, { allowMeetingChat: "Disabled" })
            answer(request("update")[0], { ok: true })
            all(w.contentItem, it => it.name === "Meeting chat" && it.chosen)[0].chosen("Enabled")
            compare(saveAgain(w).payload.meetingOptions, { allowMeetingChat: "Enabled" })
        }

        // A Save sends back what the form doesn't show as the service has it
        // now, not as it was at the first Save: the session the presenters
        // are saved with, and whether the Events app shows the event
        // (publishing and the share dialog change that). When the event
        // can't be read, the window says so and nothing is sent.
        function test_a_save_starts_from_the_event_as_it_is() {
            const w = openForm("webinar")
            press(w, "saveEvent")
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft", discoverable: false } })
            field(w, "Title").text = "Quarterly"
            press(w, "saveEvent")
            const read = request("event")
            compare(read.map(r => r.payload.id), ["e1"])
            answer(read[0], { error: "The service said no" })
            compare(request("update").length, 0, "nothing without it")
            verify(named(w, "eventNotice").text.indexOf("The service said no") >= 0, "the window says why")
            verify(w.view.formChanged(), "still not saved")
            const sent = now => { const u = saveAgain(w, now); answer(u, { ok: true }); return [u.payload.sessionId, u.payload.discoverable] }
            compare(sent({ sessionId: "s1", discoverable: false }), ["s1", false])
            compare(sent({ sessionId: "s1", discoverable: true }), ["s1", true], "shown in the Events app since: it stays there")
            compare(sent({ sessionId: "s2", discoverable: false }), ["s2", false])
        }

        // The Emails page opened before the first Save fills once it is saved.
        function test_the_emails_page_that_waited_is_filled() {
            const w = openForm("webinar")
            nav(w, "Emails").Accessible.pressAction()
            compare(request("emailTemplates").length, 0, "no event yet")
            tryCompare(w.saveQuestion, "opened", true)
            find(w.saveQuestion.contentItem, it => it.objectName === "unsavedSave").clicked()
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft" } })
            tryVerify(() => request("emailTemplates").length > 0, 1000, "the page asked for opens")
            compare(request("emailTemplates").map(r => r.payload.id), ["e1"])
            answer(request("emailTemplates")[0], { emailTemplates: [{ templateType: "EventCancellation" }] })
            compare((w.view.emailTemplateList || []).length, 1)
        }

        // Only a public event's site can be shared: a webinar has the switch
        // while it is public, off again at each choice; a town hall none, its
        // public site always shareable.
        function test_sharing_goes_with_the_access() {
            const w = openForm("webinar"), t = openForm("townhall")
            const choose = (win, n) => all(win.contentItem, it => it.Accessible.role === Accessible.RadioButton && String(it.Accessible.name) === n)[0].Accessible.pressAction()
            const share = () => all(w.contentItem, it => it.accessibleName === "Allow sharing to social media from event site" && it.stateLabel !== undefined)[0]
            const sent = win => { win.view.saveForm(); const c = request("create"); answer(c[c.length - 1], { error: "no" }); return c[c.length - 1].payload.socialShare }
            compare(sent(w), false)
            share().toggled(true); compare(sent(w), true)
            choose(w, "Your organization"); verify(!share(), "no switch"); compare(sent(w), null)
            choose(w, "Public"); verify(share() && !share().on, "off again"); compare(sent(w), false)
            compare(sent(t), null)
            choose(t, "Public"); compare(sent(t), true)
            choose(t, "People and groups"); compare(sent(t), null)
        }

        // Invite attendees goes with the attendee emails, unless only invited
        // people get in.
        function test_who_is_invited_goes_with_the_emails() {
            const w = openForm("townhall")
            const field = () => shownTexts(w).indexOf("Invite attendees") >= 0
            const emails = all(w.contentItem, it => it.accessibleName === "Enable attendee emails" && it.stateLabel !== undefined)[0]
            verify(field())
            emails.toggled(false); verify(!field(), "no emails, nobody to invite")
            all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton && String(it.Accessible.name) === "People and groups")[0].Accessible.pressAction()
            verify(field(), "only invited people get in")
        }

        // What can't change once the event is published.
        function test_a_published_event_keeps_its_access_and_emails() {
            const w = openForm("webinar")
            const emails = () => all(w.contentItem, it => it.accessibleName === "Enable attendee emails" && it.stateLabel !== undefined)[0]
            const choice = () => all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton)[0]
            press(w, "saveEvent")
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft" } })
            verify(emails().usable && choice().enabled, "a draft's can")
            const seen = request("overview")
            answer(seen[seen.length - 1], { card: { id: "e1", title: "Webinar", state: "Published" }, access: "Public" })
            verify(!emails().usable, "the emails"); verify(!choice().enabled, "who can view it")
            w.view.showPart("registration")
            verify(!all(w.contentItem, it => it.accessibleName === "Turn on registration?" && it.stateLabel !== undefined)[0].usable, "the registration")
            verify(!named(w, "publishEvent").usable && named(w, "shareEvent").usable)
        }

        // "Unsaved changes": the X keeps the form, Save keeps the window once
        // it is saved and says so when it isn't, Discard changes closes it.
        function test_closing_with_changes_asks() {
            const w = openForm("townhall"), q = w.question
            const inside = name => find(q.contentItem, it => it.objectName === name)
            field(w, "Title").text = "All staff"
            w.close()
            verify(w.visible, "still open")
            tryCompare(q, "opened", true)
            const texts = all(q.contentItem, it => typeof it.text === "string" && it.text !== "" && it.objectName === "").map(it => it.text)
            compare(texts, ["Unsaved changes", "Do you want to save your changes?", "Discard changes", "Save"])
            inside("unsavedClose").clicked()
            tryCompare(q, "opened", false)
            verify(w.visible); compare(field(w, "Title").text, "All staff", "the X keeps it")

            w.close()
            tryCompare(q, "opened", true)
            inside("unsavedSave").clicked()
            verify(!inside("unsavedSave").usable, "not twice")
            answer(request("create")[0], { error: "no" })
            verify(q.opened, "not saved: it still asks")
            verify(inside("unsavedProblem").visible, "and says so")
            inside("unsavedClose").clicked()
            tryCompare(q, "opened", false)
            w.close()
            tryCompare(q, "opened", true)
            verify(!inside("unsavedProblem").visible, "asked anew")
            inside("unsavedSave").clicked()
            answer(request("create")[1], { id: "t1", card: { id: "t1", title: "All staff", state: "Draft" } })
            tryCompare(q, "opened", false)
            verify(w.visible, "saved, the window stays"); verify(!w.view.formChanged())

            field(w, "Title").text = "All hands"
            w.close()
            tryCompare(q, "opened", true)
            inside("unsavedDiscard").clicked()
            tryCompare(opener, "windows", {}, 1000, "Discard changes closes it")
            compare(request("update").length, 0, "with nothing saved")
        }

        // Its buttons by keyboard: Tab goes round them, Esc goes back.
        function test_the_question_by_keyboard() {
            const w = openForm("webinar"), q = w.question
            field(w, "Title").text = "Mine"
            w.close()
            tryCompare(q, "opened", true)
            w.requestActivate(); tryVerify(() => w.active, 1000)
            const at = () => String(w.activeFocusItem.Accessible.name)
            const seen = []
            for (let i = 0; i < 4; i++) { seen.push(at()); keyClick(Qt.Key_Tab) }
            compare(seen, ["Close", "Discard changes", "Save", "Close"])
            keyClick(Qt.Key_Escape)
            tryCompare(q, "opened", false)
            verify(w.visible)
        }

        // At its narrowest nothing is cut off: the time zone goes under the
        // dates, the access choices one below the other.
        function test_the_narrowest_window() {
            const w = openForm("townhall")
            const zone = () => all(w.contentItem, it => it.name === "Time zone" && it.choices)
            const row = () => all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton).map(it => it.mapToItem(null, 0, 0).y)
            compare(zone().length, 1); compare(new Set(row()).size, 1, "beside each other")
            w.width = w.minimumWidth
            tryVerify(() => new Set(row()).size === 3, 1000, "one below the other")
            // (Laid out by now: at the old width the zone is wide enough too.)
            compare(zone().length, 1); verify(zone()[0].width >= 160, "a time zone that can be read: " + zone()[0].width)
            const last = all(w.contentItem, it => it.text === "Save events as templates")[0]
            const banner = last.parent.parent.parent
            verify(last.mapToItem(banner, 0, last.height).y < banner.height, "the banner holds its lines")
            const right = w.width
            for (const it of all(w.contentItem, it => it.activeFocusOnTab === true && it.width > 0))
                verify(it.mapToItem(null, it.width, 0).x <= right, (it.Accessible.name || it.accessibleName) + " is inside the window")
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
            answer(request("event")[0], { sessionId: "s1" })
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
            const w = openForm("webinar")
            press(w, "saveEvent")
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft" } })
            const page = here(w), at = () => String(top.Window.activeFocusItem.Accessible.name)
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
            keyClick(Qt.Key_Return); verify(go("Emails").Accessible.selected)
            compare(request("emailTemplates").length, 1, "the event's emails")
            keyClick(Qt.Key_Home); keyClick(Qt.Key_Return)
            compare(all(page, it => it.selectByMouse !== undefined && String(it.Accessible.name) === "Title")[0].text, "Webinar", "the form as it was left")
        }

        // Tab reaches every control, each with a name.
        function test_tab_reaches_every_control_data() {
            return [{ tag: "webinar", reach: ["Save", "Meeting options", "Details", "Try new experience", "Title", "Description", "Your organization", "Public", "Enable attendee emails", "Allow sharing to social media from event site"] },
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
            compare(top.keptForms, {}, "nor is it kept")
        }

        function choice(w, n) { const c = all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton && String(it.Accessible.name) === n)[0]; verify(c, n); return c }
        function chosen(w) { return all(w.contentItem, it => it.Accessible.role === Accessible.RadioButton && it.Accessible.checked).map(it => String(it.Accessible.name)) }
        function sentAccess(w) { w.view.saveForm(); const c = request("create"); answer(c[c.length - 1], { error: "no" }); return c[c.length - 1].payload.access }

        // A webinar is Public, from the start, only where the policy lets
        // everyone in; else its two choices are fixed on Your organization,
        // also where the policy is for invited people only.
        // None of it is a change to ask about.
        function test_a_webinar_is_open_to_whom_the_policy_says_data() {
            return [{ tag: "Everyone", first: "Public", free: true }].concat(
                ["EveryoneInCompany", "EveryoneInCompanyExcludingGuests", "EveryoneInOrganizationAndGuests", "EveryoneInOrganization", "InvitedUsersInOrganizationAndGuests"]
                    .map(p => ({ tag: p, first: "Your organization", free: false })))
        }
        function test_a_webinar_is_open_to_whom_the_policy_says(d) {
            top.policy = null
            const w = openForm("webinar"), other = d.first === "Public" ? "Your organization" : "Public"
            compare(chosen(w), ["Your organization"], "not Public before the policy says so")
            choice(w, "Public").Accessible.pressAction()
            compare(chosen(w), ["Your organization"], "nor can it be picked")
            answer(request("policy")[0], top.rules(d.tag, "Everyone"))
            compare(chosen(w), [d.first], "the one that is sent shows")
            verify(!w.view.formChanged(), "not a change of yours")
            verify(!named(w, "accessNote").visible)
            compare(choice(w, "Public").usable, d.free)
            compare(String(choice(w, "Public").Accessible.description).indexOf("restricted by your organization's webinar policy") >= 0, !d.free)
            compare(sentAccess(w), d.free ? "Public" : "Organization", "sent as first chosen")
            choice(w, other).Accessible.pressAction()
            compare(chosen(w), [d.free ? other : d.first])
            compare(sentAccess(w), "Organization")
        }

        // The policy that comes late leaves what was picked, if it may be.
        function test_a_late_policy_keeps_what_was_picked_data() {
            return [{ tag: "allowed", policy: "Everyone", stays: "Public" }, { tag: "refused", policy: "EveryoneInOrganizationAndGuests", stays: "Your organization" }]
        }
        function test_a_late_policy_keeps_what_was_picked(d) {
            top.policy = null
            const w = openForm("townhall")
            choice(w, "Public").Accessible.pressAction()
            compare(chosen(w), ["Public"], "a town hall's policy isn't known yet")
            answer(request("policy")[0], top.rules("Everyone", d.policy))
            compare(chosen(w), [d.stays])
            compare(w.view.formChanged(), d.stays === "Public", "what stayed of it is a change")
        }

        // Teams' words for what a town hall's policy rules out.
        function test_a_town_halls_policy_is_told_data() {
            return [{ tag: "EveryoneInOrganizationAndGuests", says: "The \"Public\" option has not been enabled by your IT Admin.", free: [false, true, true], first: "Your organization" },
                    { tag: "EveryoneInOrganization", says: "The \"Public\" and \"guests of your organization\" options have not been enabled by your IT Admin.", free: [false, true, true], first: "Your organization" },
                    { tag: "InvitedUsersInOrganizationAndGuests", says: "The \"Public\" and \"Your organization\" options have not been enabled by your IT Admin.", free: [false, false, true], first: "People and groups" }]
        }
        function test_a_town_halls_policy_is_told(d) {
            top.policy = top.rules("Everyone", d.tag)
            const w = openForm("townhall")
            compare(["Public", "Your organization", "People and groups"].map(n => choice(w, n).usable), d.free)
            compare(chosen(w), [d.first])
            const note = named(w, "accessNote")
            verify(note.visible); compare(note.words, d.says)
            verify(!named(w, "policyAgain").visible, "nothing to try again")
            named(w, "accessNoteClose").clicked()
            verify(!note.visible)
        }

        // A policy that couldn't be read: said, and asked again.
        function test_an_unread_policy_is_said() {
            for (const unread of [{ error: "offline" }, top.rules("", "")]) {
                top.policy = unread
                const w = openForm("webinar"), t = openForm("townhall")
                verify(named(w, "accessNote").visible && named(t, "accessNote").visible)
                verify(named(w, "accessNote").words.indexOf("only be for your organization") >= 0)
                verify(named(t, "accessNote").words.indexOf("Saving may fail") >= 0)
                compare([chosen(w), choice(w, "Public").usable], [["Your organization"], false])
                compare(choice(t, "Public").usable, true, "offered, and said so")
                top.policy = top.rules("Everyone", "Everyone")
                press(w, "policyAgain")
                verify(!named(w, "accessNote").visible)
                compare(chosen(w), ["Public"])
                w.leave(); t.leave()
                wait(0)
            }
        }

        // Another page of the navigation before the first Save.
        function test_the_navigation_asks_to_save_first() {
            const w = openForm("webinar"), q = w.saveQuestion
            const inside = name => find(q.contentItem, it => it.objectName === name)
            nav(w, "Details").Accessible.pressAction()
            wait(0); verify(!q.visible, "the page that shows asks nothing")
            nav(w, "Presenter bios").Accessible.pressAction()
            tryCompare(q, "opened", true)
            compare(all(q.contentItem, it => typeof it.text === "string" && it.text !== "" && it.objectName === "").map(it => it.text),
                    ["Save your details first", "Please fill out and save your details before continuing.", "Cancel", "Save"])
            inside("unsavedDiscard").clicked()
            tryCompare(q, "opened", false)
            verify(w.visible, "Cancel only goes back"); compare(w.view.part, "details"); compare(request("create").length, 0)

            // A save that fails: it stays, with the reason, the page as it was.
            nav(w, "Presenter bios").Accessible.pressAction()
            tryCompare(q, "opened", true)
            inside("unsavedSave").clicked()
            answer(request("create")[0], { error: "The service said no" })
            verify(q.opened); compare(w.view.part, "details")
            verify(inside("unsavedProblem").visible && inside("unsavedProblem").text.indexOf("The service said no") >= 0, inside("unsavedProblem").text)

            // Closed while it saves: saved, and the page stays.
            inside("unsavedSave").clicked()
            q.close()
            tryCompare(q, "opened", false)
            answer(request("create")[1], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft" } })
            wait(20); compare(w.view.part, "details", "nobody waits for the page any more")

            nav(w, "Presenter bios").Accessible.pressAction()
            compare(w.view.part, "bios", "saved: it opens at once"); verify(!q.visible)
        }

        // A refused sign-in closes the window; what wasn't saved is back, as
        // it was, once the same account is signed in. (Another account finds
        // nothing: the backend's own tests.)
        function test_a_refused_sign_in_gives_the_form_back() {
            const w = openForm("webinar"), t = openForm("townhall")
            field(w, "Title").text = "Quarterly"
            w.view.descriptionForTest("What we did")
            // (The rich text's stand-in: what the description exports, and
            // what the new window's is given.)
            const rich = win => (field(win, "Description").data || []).find(c => typeof c.exportHtml === "function")
            rich(w).mockReturns = { exportHtml: () => "<p>What we did</p>" }
            choice(w, "Your organization").Accessible.pressAction()
            named(w, "saveEvent").forceActiveFocus()
            chatBackend.draftsDue()
            compare(Object.keys(top.keptForms), ["webinar"], "the town hall has nothing unsaved")
            chatBackend.accountGone()
            compare(Object.keys(opener.windows), [], "gone with the sign-in")
            backend.signedIn = false
            wait(0); compare(Object.keys(opener.windows), [])
            backend.signedIn = true
            tryVerify(() => Object.keys(opener.windows).length === 1, 1000, "back")
            const b = opener.windows["webinar"]
            compare(field(b, "Title").text, "Quarterly")
            compare(chosen(b), ["Your organization"])
            verify(named(b, "eventNotice").text.indexOf("Your sign-in ended") === 0, "and it says why")
            compare(rich(b).mockCalls.filter(c => c[0] === "importHtml").map(c => c[1]), ["<p>What we did</p>"])
            verify(b.view.formChanged(), "still not saved")
            press(b, "saveEvent")
            const p = request("create")[0].payload
            compare([p.title, p.access], ["Quarterly", "Organization"])
            // Once: the next sign-in opens nothing.
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Quarterly", state: "Draft" } })
            b.leave()
            backend.signedIn = false; backend.signedIn = true
            wait(20); compare(Object.keys(opener.windows), [])
        }

        // A name typed in a people field and not picked yet comes back in that
        // field, and nobody is looked up until you type on.
        function test_a_name_not_picked_yet_comes_back_data() {
            return [{ tag: "co-organizer", key: "webinar", name: "Add people to help organize the event" },
                    { tag: "presenter", key: "webinar", name: "Add people to speak at the event" },
                    { tag: "external presenter", key: "webinar", name: "Add external presenters" },
                    { tag: "attendee", key: "townhall", name: "Add people and groups who will receive email invites" }]
        }
        function test_a_name_not_picked_yet_comes_back(d) {
            field(openForm(d.key), d.name).text = "Alex"
            chatBackend.draftsDue(); chatBackend.accountGone()
            backend.signedIn = false; backend.signedIn = true
            tryVerify(() => Object.keys(opener.windows).length === 1, 1000, "back")
            const b = opener.windows[d.key]
            const fields = all(b.contentItem, it => it.typeForTest !== undefined && it.placeholder !== undefined)
            compare(fields.filter(p => p.text !== "").map(p => [p.placeholder, p.text]), [[d.name, "Alex"]])
            compare(request("searchPeople").length, 0)
            verify(b.view.formChanged(), "still not saved")
        }

        // A saved draft's unsaved changes come back on that draft.
        function test_a_drafts_changes_come_back_on_the_draft() {
            const w = openForm("webinar")
            press(w, "saveEvent")
            answer(request("create")[0], { id: "e1", card: { id: "e1", title: "Webinar", state: "Draft" } })
            field(w, "Title").text = "Renamed"
            chatBackend.draftsDue(); chatBackend.accountGone()
            backend.signedIn = false; backend.signedIn = true
            tryVerify(() => Object.keys(opener.windows).length === 1, 1000, "back")
            const b = opener.windows["webinar"]
            const up = saveAgain(b)
            compare([up.payload.id, up.payload.title, request("create").length], ["e1", "Renamed", 1])
        }
    }
}
