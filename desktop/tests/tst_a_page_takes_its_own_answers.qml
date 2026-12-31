// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/calendar_place.mjs" as CalPlace

// The calendar shows one meeting's page after another in the same form
// (TASK-1358). What the page of A asked for goes to A alone: its answer
// isn't taken by the page of B, what it made is said, and what was open
// over A (a dialog, a menu, the system's file dialog) closes. The real
// CalendarView; its requests and answers go the way Main.qml sends them.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 900

    Backend { id: backend; userMri: "8:live:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend; mockReturns: ({ composePictureCopy: p => JSON.stringify({ path: p }) }) }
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
        name: "APageTakesItsOwnAnswers"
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
        function ev(id) {
            return { id: id, subject: "Meeting " + id, event_type: "singleInstance", is_organizer: true, calendar_id: "", ical_uid: "U" + id, organizer_address: "me@example.test",
                start_utc: "2027-01-11T18:00:00Z", end_utc: "2027-01-11T18:30:00Z", join_url: "https://example.test/" + id, location: "",
                attendees: [{ address: id.toLowerCase() + "@example.test", name: "Guest " + id, kind: "required", response: "none" }] }
        }
        function openIt(id) { view.openPage(ev(id)); if (form.discardShownForTest()) form.discardOkForTest(); tryVerify(() => view.openPageForTest().open && form.event.id === id) }
        /// What the last `op` asked, as the backend gets it.
        function asked(op) {
            for (let i = actions.count - 1; i >= 0; i--)
                if (actions.signalArguments[i][0] === op) return JSON.parse(CalPlace.tag(actions.signalArguments[i][1], ""))
            return null
        }
        /// Its answer, as Main.qml hands it on.
        function answer(op, a, result, error) {
            verify(a, op + " was asked"); compare(a._page, undefined, "the page goes in _from only")
            compare(CalPlace.route(a._from || "", ""), "main")
            view.actionDone(op, error ? "" : JSON.stringify(result), error || "", CalPlace.pageOf(a._from))
        }
        function toasts() { return backend.mockCalls.filter(c => c[0] === "showToast").map(c => c[1]) }
        /// What the page holds that an answer could change.
        function holds() {
            return JSON.stringify([form.attachments, form.facilitatorOn, form.dirty, form.bodyEditorForTest().text, form.freeBusy, form.timeSuggestions,
                form.meetingOptionsForTest.opened, form.meetingOptionsForTest.options, form.uploadToForTest().trail, form.suggestionsLoading])
        }

        // ── answers ─────────────────────────────────────────────────
        // (Meeting options' answers name their meeting, so any page of that
        // meeting takes them.)
        readonly property var options: ({ joinUrl: "https://example.test/A", meeting: { links: { join: "https://example.test/A" } }, options: [{ name: "AutoAdmittedUsers", currentValue: "Everyone" }], invitees: [], people: [], facilitator: true, translations: {} })
        function test_answers_data() {
            const link = { url: "https://contoso.sharepoint.com/plan.docx", name: "plan.docx", icon: "" }
            return [
                { tag: "uploadShare", args: { path: "/tmp/plan.docx", folderId: "" }, r: link, says: "\"plan.docx\" is in your OneDrive. Its link wasn't added to \"Meeting A\"." },
                { tag: "shareLink", args: { driveId: "d", itemId: "i", name: "plan.docx" }, r: link, says: "The link to \"plan.docx\" wasn't added to \"Meeting A\"." },
                { tag: "attachFile", args: { path: "/tmp/plan.docx" }, r: { id: "att", name: "plan.docx", size: 3 }, says: "\"plan.docx\" was attached to \"Meeting A\"." },
                { tag: "deleteAttachment", args: { attachmentId: "x" }, r: { attachmentId: "x" } },
                { tag: "graphicsFile", args: { url: "u", sticker: true, alt: "" }, r: { path: "/tmp/p.png", url: "u", alt: "", dataUri: "data:,", width: 10, height: 10, sticker: true } },
                { tag: "eventOptions", names: true, args: { joinUrl: "https://example.test/A" }, r: options },
                { tag: "setEventOptions", names: true, args: { joinUrl: "https://example.test/A", changes: {} }, r: options },
                { tag: "eventFacilitator", names: true, args: { joinUrl: "https://example.test/A", on: true }, r: { joinUrl: "https://example.test/A", facilitator: true } },
                { tag: "createFolder", args: { parentId: "root", name: "New" }, r: { id: "f", name: "New" } },
                { tag: "availability", r: { freeBusy: { "a@example.test": "2222" } } }
            ]
        }
        // B is open when A's answer comes: B stays as it is.
        function test_answers(d) {
            openIt("A")
            if (d.args) form.calendarCall(d.tag, d.args)
            const a = asked(d.tag)
            if (d.args) compare(a.id, "A")
            openIt("B")
            const was = holds()
            answer(d.tag, a, d.r)
            compare(holds(), was)
            compare(toasts(), d.says ? [d.says] : [])
        }
        // A's page is still there: it takes it, and nothing is said.
        function test_answers_to_its_own_page_data() { return test_answers_data() }
        function test_answers_to_its_own_page(d) {
            openIt("A")
            if (d.args) form.calendarCall(d.tag, d.args)
            const a = asked(d.tag), was = holds()
            answer(d.tag, a, d.r)
            verify(holds() !== was, "taken")
            compare(toasts(), [])
        }
        // A's page was closed, or closed and opened again: the same.
        function test_answers_after_it_closed_data() {
            const l = []
            for (const d of test_answers_data()) for (const again of [false, true]) l.push(Object.assign({}, d, { op: d.tag, tag: d.tag + (again ? ", opened again" : ""), again: again }))
            return l
        }
        function test_answers_after_it_closed(d) {
            openIt("A")
            if (d.args) form.calendarCall(d.op, d.args)
            const a = asked(d.op)
            form.closed()
            if (d.again) openIt("A")
            const was = holds()
            answer(d.op, a, d.r)
            if (d.names) { verify(holds() !== was, "its meeting's"); compare(form.meetingOptionsForTest.opened, false) }
            else compare(holds(), was)
            compare(toasts(), d.says ? [d.says] : [])
        }
        // Two uploads under way: each link goes to its own, whichever comes
        // first; and one that failed says nothing here.
        function test_two_uploads() {
            const link = n => ({ url: "https://contoso.sharepoint.com/" + n, name: n, icon: "" })
            openIt("A")
            form.calendarCall("uploadShare", { path: "/tmp/a", folderId: "" })
            const a = asked("uploadShare")
            openIt("B")
            form.calendarCall("uploadShare", { path: "/tmp/b", folderId: "" })
            const b = asked("uploadShare")
            answer("uploadShare", b, link("b.docx"))
            verify(form.bodyEditorForTest().text.indexOf("b.docx") >= 0)
            answer("uploadShare", a, link("a.docx"))
            verify(form.bodyEditorForTest().text.indexOf("a.docx") < 0)
            compare(toasts(), ["\"a.docx\" is in your OneDrive. Its link wasn't added to \"Meeting A\"."])
            answer("uploadShare", a, null, "HTTP 500")
            compare(toasts().length, 1)
        }
        // Options pressed in A opens A's dialog, never one in B.
        function test_options_asked_in_the_last_page() {
            openIt("A")
            form.optionsWanted = true
            openIt("B")
            answer("eventOptions", asked("eventOptions"), Object.assign({}, options, { joinUrl: "https://example.test/B" }))
            compare(form.meetingOptionsForTest.opened, false)
            compare(form.facilitatorOn, true, "B's own answer")
        }
        // A new meeting has no id: its page is known all the same.
        function test_a_new_meetings_answer() {
            view.openForm(null, [], null)
            form.typeTitleForTest("Lunch")
            form.calendarCall("uploadShare", { path: "/tmp/a", folderId: "" })
            const a = asked("uploadShare")
            view.openForm(null, [], null)
            if (form.discardShownForTest()) form.discardOkForTest()
            answer("uploadShare", a, { url: "https://contoso.sharepoint.com/a.docx", name: "a.docx", icon: "" })
            verify(form.bodyEditorForTest().text.indexOf("a.docx") < 0)
            compare(toasts(), ["\"a.docx\" is in your OneDrive. Its link wasn't added to \"Lunch\"."])
        }
        // A save's answer closes the page that saved, not another.
        function test_a_saves_answer_data() { return [{ tag: "its page", other: false }, { tag: "another page", other: true }] }
        function test_a_saves_answer(d) {
            openIt("A")
            form.typeTitleForTest("Meeting A2")
            form.submitForTest(); form.chooseAudienceForTest(2)
            const a = asked("update")
            compare(a.id, "A")
            if (d.other) { openIt("B"); form.typeTitleForTest("Mine") }
            answer("update", a, {})
            compare(view.openPageForTest().open, d.other)
            if (d.other) compare(form.formForTest ? form.formForTest().subject : form.called, "Mine")
        }

        // A new meeting's save that failed changes how its own page saves
        // again (TASK-1213, TASK-1214), not how the next one does.
        function test_a_failed_save_data() { return [{ tag: "its page", other: false }, { tag: "another page", other: true }] }
        function test_a_failed_save(d) {
            view.openForm(null, [], null)
            form.typeTitleForTest("Lunch")
            form.submitForTest()
            const a = asked("schedule")
            if (d.other) { view.openForm(null, [], null); form.discardOkForTest(); form.typeTitleForTest("Dinner") }
            const says = () => [form.foundId, form.transactionId, form.mayBeMade]
            const was = says()
            view.actionDone("schedule", JSON.stringify({ foundId: "AAMkX" }), "HTTP 500", CalPlace.pageOf(a._from))
            compare(says(), d.other ? was : ["AAMkX", was[1], true])
            view.actionDone("schedule", JSON.stringify({ renewTransactionId: true }), "HTTP 500", CalPlace.pageOf(a._from))
            compare(form.transactionId === was[1], d.other)
            compare(form.called, d.other ? "Dinner" : "Lunch")
        }

        // ── what is open over it ────────────────────────────────────
        function type(o) { return String(o).split("(")[0].replace(/_QMLTYPE_.*/, "").replace("QQuick", "") }
        function popups(o, path, seen, out) {
            if (!o || typeof o !== "object" || seen.has(o)) return out
            seen.add(o)
            const here = path + "/" + type(o)
            if (o.closePolicy !== undefined && typeof o.open === "function") {
                out.push([o, here + (o.title ? " \"" + o.title + "\"" : "") + (o.items && o.items.length ? " [" + o.items.map(i => i && (i.key || i.act || i.label)).join(",") + "]" : "")])
                return out
            }
            for (const l of [o.resources, o.children, o.data]) for (let i = 0; l && i < l.length; i++) popups(l[i], here, seen, out)
            popups(o.contentItem, here, seen, out)
            popups(o.item, here, seen, out)
            return out
        }
        function closing(all, from, to, few) {
            const stayed = []
            let tried = 0
            for (const [p, path] of all) {
                from()
                if (path.endsWith("ToolTip")) continue
                // (The panel's Start and End time have a date field each that is
                // never shown.)
                if (path.indexOf("/OutlookTimePanel/") > 0 && p.parent && !p.parent.visible) continue
                try { p.open() } catch (e) { continue }
                wait(0)
                if (!p.visible) continue
                tried++
                to()
                let still = false
                try { still = p.opened } catch (e) { /* gone with what held it */ }
                if (still) { stayed.push(path); p.close() }
            }
            compare(stayed.join("\n"), "")
            verify(tried >= few, "only " + tried + " of " + all.length + " popups could be opened")
        }
        function test_every_popup_closes() {
            openIt("A")
            form.timeOpen = true
            closing(popups(form, "", new Set(), []), () => { if (form.event.id !== "A") openIt("A"); form.timeOpen = true }, () => openIt("B"), 25)
        }
        function test_a_personal_pages_popups_close() {
            backend.personalAccount = true
            view.openPage(ev("A"))
            const p = view.personalPageForTest()
            verify(p)
            closing(popups(p, "", new Set(), []), () => view.openPage(ev("A")), () => view.openPage(ev("B")), 4)
        }
        function dialog(title) { for (const l of [form.resources, form.data]) for (let i = 0; i < l.length; i++) if (l[i] && l[i].title === title && l[i].selectedFile !== undefined) return l[i]; return null }
        // The system's own dialogs, one that answers all the same included.
        function test_file_dialogs_data() {
            return [{ tag: "Browse this computer" }, { tag: "Upload and share" }, { tag: "Insert pictures inline" }]
        }
        function test_file_dialogs(d) {
            openIt("A")
            const p = dialog(d.tag)
            verify(p); p.start()
            openIt("B")
            compare(p.visible, false)
            const was = holds()
            actions.clear(); p.accepted()
            compare([asked("attachFile"), form.uploadToForTest().opened, holds()], [null, false, was])
            compare(toasts(), ["Couldn't attach the file. Please try again."])
            p.start(); p.accepted(); p.close()
            compare(toasts().length, 1, "B's own is taken")
        }

        // ── a personal account's page ───────────────────────────────
        function test_a_personal_pages_options() {
            backend.personalAccount = true
            view.openPage(ev("A"))
            const p = view.personalPageForTest()
            p.openOptions()
            const a = asked("personalMeetingOptions")
            compare(a.id, "A")
            view.openPage(ev("B"))
            answer("personalMeetingOptions", a, options)
            const opened = () => popups(p, "", new Set(), []).filter(([x]) => x.opened).length
            compare(opened(), 0)
            p.openOptions()
            answer("personalMeetingOptions", asked("personalMeetingOptions"), Object.assign({}, options, { meeting: { links: { join: "https://example.test/B" } } }))
            tryVerify(() => opened() === 1)
        }
        // Back to the calendar before they come: they don't open over it,
        // nor over the same event's page opened again.
        function test_a_personal_pages_options_after_back() {
            backend.personalAccount = true
            view.openPage(ev("A"))
            const p = view.personalPageForTest()
            const opened = () => popups(p, "", new Set(), []).filter(([x]) => x.opened).length
            p.openOptions()
            const a = asked("personalMeetingOptions")
            p.back()
            answer("personalMeetingOptions", a, options)
            compare(opened(), 0, "over the calendar")
            view.openPage(ev("A"))
            answer("personalMeetingOptions", a, options)
            compare(opened(), 0, "over the page opened again")
        }
    }
}
