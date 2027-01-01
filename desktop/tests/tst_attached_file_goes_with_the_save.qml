// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/calendar_place.mjs" as CalPlace

// A file picked on an event's page isn't on the event until the event is
// sent or saved (TASK-1456): its chip says so, the save takes it along once,
// and every way off the page before that leaves nothing behind. The real
// CalendarView; its requests and answers go the way Main.qml sends them.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 900

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (The theme reads the regional formats once: after the backend.)
    property Ost.Theme theme: null
    Component { id: themeC; Ost.Theme {} }
    Component.onCompleted: theme = themeC.createObject(top)
    Loader { id: made; anchors.fill: parent; active: false; sourceComponent: Ost.CalendarView {} }
    SignalSpy { id: actions; target: made.item; signalName: "calendarAction" }

    TestCase {
        name: "AttachedFileGoesWithTheSave"
        when: windowShown && top.theme !== null
        readonly property var view: made.item
        readonly property var form: view ? view.pageFormForTest() : null
        readonly property var plan: ({ path: "/tmp/plan.docx", name: "plan.docx", size: 3, modified: "17", contentType: "x/docx" })
        readonly property var notes: ({ path: "/tmp/notes.txt", name: "notes.txt", size: 5, modified: "18", contentType: "text/plain" })
        readonly property var old: ({ id: "old-1", name: "agenda.pdf", size: 7, contentType: "application/pdf" })

        function init() {
            failOnWarning(/TypeError|ReferenceError/)
            made.active = false; made.active = true
            verify(form)
            backend.mockCalls = []; actions.clear()
        }
        function ev(id, meeting) {
            return { id: id, subject: "Event " + id, event_type: "singleInstance", is_organizer: true, calendar_id: "", ical_uid: "U" + id, organizer_address: "me@example.test",
                start_utc: "2027-01-11T18:00:00Z", end_utc: "2027-01-11T18:30:00Z", join_url: meeting ? "https://example.test/" + id : "", location: "",
                attendees: meeting ? [{ address: "a@example.test", name: "Guest", kind: "required", response: "none" }] : [] }
        }
        /// A's page, with what Outlook has on the event.
        function openIt(id, meeting) {
            view.openPage(ev(id, meeting))
            tryVerify(() => view.openPageForTest().open && form.event.id === id)
            view.actionDone("outlookEvent", JSON.stringify({ id: id, allowForwarding: true, requestResponses: true, attachments: [old] }), "", "")
            compare(shown(), ["agenda.pdf"])
            actions.clear()
        }
        function all(op) { return actions.signalArguments.filter(a => a[0] === op).map(a => JSON.parse(CalPlace.tag(a[1], ""))) }
        function asked() { return actions.signalArguments.map(a => a[0]) }
        function answer(op, result, error) {
            const a = all(op).pop()
            verify(a, op + " was asked")
            view.actionDone(op, JSON.stringify(result || {}), error || "", CalPlace.pageOf(a._from))
        }
        function toasts() { return backend.mockCalls.filter(c => c[0] === "showToast").map(c => c[1]) }
        function pick(f) { form.calendarCall("pickFile", { path: f.path }); answer("pickFile", f) }
        function shown() { return form.chips.map(c => c.name) }
        /// The chips on the page, as a screen reader names them.
        function items(name) {
            const out = [], walk = i => { if (!i || !i.visible) return; if (i.modelData && i.waits !== undefined) out.push(i); for (const c of i.children || []) walk(c) }
            walk(form)
            return out.filter(i => i.modelData.name === name)
        }
        function said(name) { const i = items(name); compare(i.length, 1, name); return i[0].Accessible.name }
        function menuOf(name) {
            const find = o => { for (const l of [o.resources, o.data, o.children]) for (let i = 0; l && i < l.length; i++) { const x = l[i]; if (x && x.acts !== undefined) return x; const y = x && x.children ? find(x) : null; if (y) return y } return null }
            return find(items(name)[0])
        }
        function choose(name, label) { const m = menuOf(name); verify(m); m.picked(m.items.findIndex(i => i.label === label)) }
        function send() { form.submitForTest(); form.chooseAudienceForTest(2) }

        function test_a_picked_file_is_not_on_the_event_data() { return [{ tag: "a meeting", meeting: true, says: "Attached when you send" }, { tag: "an appointment", meeting: false, says: "Attached when you save" }] }
        function test_a_picked_file_is_not_on_the_event(d) {
            openIt("A", d.meeting)
            pick(plan)
            compare(shown(), ["agenda.pdf", "plan.docx"])
            compare(asked(), ["pickFile"], "nothing else is asked of the service")
            verify(said("plan.docx").endsWith(" · " + d.says), said("plan.docx"))
            verify(said("agenda.pdf").indexOf("·") < 0)
            compare(toasts(), [])
        }
        // Every way off the page before the save: nothing was written, and
        // the event's page opens without the file.
        function test_a_page_left_leaves_nothing_data() {
            return [{ tag: "Discard" }, { tag: "another page takes its place" }, { tag: "its own window closed" }, { tag: "the calendar goes" }]
        }
        function test_a_page_left_leaves_nothing(d) {
            openIt("A", true)
            pick(plan)
            if (d.tag === "Discard") { form.requestClose(); verify(form.discardShownForTest()); form.discardOkForTest(); tryVerify(() => !view.openPageForTest().open) }
            else if (d.tag === "its own window closed") { view.popOutForm(); const w = view.popoutForTest; tryVerify(() => w.visible); w.close(); tryVerify(() => !form.poppedOut) }
            else if (d.tag === "the calendar goes") { wait(50); made.active = false; wait(0) }
            else { view.openPage(ev("B", true)); verify(form.discardShownForTest()); form.discardOkForTest(); tryVerify(() => form.event.id === "B"); compare(form.newFiles, []) }
            const wrote = made.active ? asked().filter(o => ["pickFile", "detail", "outlookEvent", "eventOptions", "availability"].indexOf(o) < 0) : []
            compare(wrote, [])
            compare(toasts(), [])
            if (!made.active) return
            view.openPage(ev("A", true))
            if (form.discardShownForTest()) form.discardOkForTest()
            tryVerify(() => view.openPageForTest().open && form.event.id === "A")
            compare(form.newFiles, [])
        }
        function test_the_save_takes_it_along_once() {
            openIt("A", true)
            pick(plan); pick(notes)
            send()
            compare(all("update").length, 1)
            compare(all("update")[0].files, [plan, notes])
            // Pressed again before the answer, each way a save starts.
            send(); form.primaryAction(); form.submitOnce(form.form(true, 2))
            compare(all("update").length, 1)
            compare(form.primaryEnabled, false)
            answer("update", {})
            compare(view.openPageForTest().open, false)
            compare(form.newFiles, [])
        }
        function test_no_file_no_change() {
            openIt("A", true)
            form.typeTitleForTest("A2")
            send()
            compare(all("update")[0].files, [])
            // (Nothing of a file is on its way: the page closes as before.)
            form.requestClose(); verify(form.discardShownForTest()); form.discardOkForTest()
            compare(toasts(), [])
        }
        function test_while_it_is_saved_the_page_stays_data() { return [{ tag: "Close" }, { tag: "another page" }] }
        function test_while_it_is_saved_the_page_stays(d) {
            openIt("A", true)
            pick(plan)
            send()
            if (d.tag === "Close") form.requestClose(); else view.openPage(ev("B", true))
            compare(form.discardShownForTest(), false)
            compare(toasts(), ["The event is still being saved."])
            compare([view.openPageForTest().open, form.event.id, form.newFiles.length], [true, "A", 1])
            choose("plan.docx", "Remove attachment")
            compare(form.newFiles.length, 1, "it's on its way")
        }
        function test_a_failed_save_keeps_the_page_to_try_again() {
            openIt("A", true)
            pick(plan); pick(notes)
            send()
            answer("update", { left: [] }, "no")
            compare(view.openPageForTest().open, true)
            compare(shown(), ["agenda.pdf", "plan.docx", "notes.txt"])
            // One that couldn't be taken off again is the event's now.
            send()
            answer("update", { left: [{ id: "new-1", name: "plan.docx", size: 3, contentType: "" }] }, "no")
            compare(form.newFiles, [notes])
            compare(form.attachments.map(a => a.id), ["old-1", "new-1"])
            verify(said("plan.docx").indexOf("·") < 0)
            send()
            compare(all("update").length, 3)
            compare(all("update")[2].files, [notes])
        }
        function test_one_that_may_be_on_it_waits_still() {
            openIt("A", true)
            pick(plan)
            send()
            answer("update", { left: [{ id: "", name: "plan.docx" }] }, "no")
            compare([form.newFiles.length, form.attachments.length], [1, 1])
            send()
            compare(all("update").length, 2, "it can be tried again")
        }
        function test_its_menu() {
            openIt("A", true)
            pick(plan)
            compare(menuOf("plan.docx").items.map(i => i.label), ["Preview", "Remove attachment"])
            compare(menuOf("agenda.pdf").items.map(i => i.label), ["Preview", "Download", "Remove attachment"])
            actions.clear()
            choose("plan.docx", "Preview")
            compare(backend.mockCalls.filter(c => c[0] === "openLocalPath").map(c => c[1]), [plan.path])
            choose("plan.docx", "Remove attachment")
            compare(shown(), ["agenda.pdf"])
            compare(asked(), [], "the service had nothing of it")
            choose("agenda.pdf", "Download")
            compare(all("attachmentFile").map(a => [a.attachmentId, a.download]), [["old-1", true]])
            choose("agenda.pdf", "Remove attachment")
            compare(all("deleteAttachment").map(a => a.attachmentId), ["old-1"])
        }
        function test_picked_again_is_the_file_as_it_is_now() {
            openIt("A", true)
            pick(plan)
            const now = Object.assign({}, plan, { size: 9, modified: "99" })
            pick(now)
            compare(form.newFiles, [now])
        }
        function test_one_that_cannot_be_attached_is_said() {
            openIt("A", true)
            form.calendarCall("pickFile", { path: "/tmp/big.iso" })
            answer("pickFile", { tooBig: true, name: "big.iso" })
            form.calendarCall("pickFile", { path: "/tmp/gone" })
            answer("pickFile", {}, "No such file")
            compare(toasts(), ["\"big.iso\" is too large to attach.", "Couldn't attach the file. Please try again."])
            compare(shown(), ["agenda.pdf"])
            compare(form.dirty, false)
        }
    }
}
