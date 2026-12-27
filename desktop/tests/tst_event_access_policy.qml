// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Who can attend an event in the Events app's form, by the organization's
// events policy (TASK-1245; the classic window's is
// tst_event_form_window.qml): a choice the policy rules out is shown and
// can't be picked, a new or duplicated event starts with one it allows, an
// event that exists keeps its own, and a policy that couldn't be read is
// said. The events service is this file's: `asked` holds the requests.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1300
    height: 900

    property var asked: []
    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({
            regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }),
            tenantId: "t1",
            eventsRequest: (kind, id, payload) => { top.asked = top.asked.concat([{ kind: kind, id: id, payload: JSON.parse(payload) }]) }
        })
    }
    SettingsBackend { id: settingsBackend }
    ChatBackend { id: chatBackend }
    FilesBackend { id: filesBackend }
    // (A context property in the app: the web apps' profile.)
    QtObject { id: webAppsProfile }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend; Backends.chat = chatBackend; Backends.files = filesBackend }

    Component { id: eventsComponent; Ost.EventsView { width: 1300; height: 900 } }

    TestCase {
        name: "EventAccessPolicy"
        when: windowShown

        property var view: null

        function init() {
            failOnWarning(/TypeError|ReferenceError|is not a function|Unable to assign/)
            top.asked = []
            view = createTemporaryObject(eventsComponent, top)
        }
        function all(it, ok, out) {
            const l = out || []
            if (!it || it.visible === false) return l
            if (ok(it)) l.push(it)
            const kids = it.children || []
            for (let i = 0; i < kids.length; i++) all(kids[i], ok, l)
            return l
        }
        function request(kind) { return top.asked.filter(r => r.kind === kind) }
        function answer(r, v) { backend.eventsReply(r.id, JSON.stringify(v)) }
        // The engine's answer (api::event_access) for these choices ruled out.
        function policy(webinar, townhall) {
            const app = { webinar: { policy: webinar ? "P" : "", refused: webinar || [] }, townhall: { policy: townhall ? "P" : "", refused: townhall || [] } }
            answer(request("policy").pop(), { access: { app: app } })
        }
        function choice(name) { const c = all(view, it => it.Accessible.role === Accessible.RadioButton && String(it.Accessible.name) === name)[0]; verify(c, name); return c }
        function chosen() { return all(view, it => it.Accessible.role === Accessible.RadioButton && it.Accessible.checked).map(it => String(it.Accessible.name)) }
        // The form's third section, closed at first.
        function openChoices() { all(view, it => it.Accessible.role === Accessible.Button && String(it.Accessible.name) === "Who can attend?")[0].Accessible.pressAction() }
        function note() { return all(view, it => it.objectName === "accessNote").map(it => it.words) }

        function test_a_new_event_starts_with_what_the_policy_allows_data() {
            return [{ tag: "everyone", key: "webinar", webinar: [], townhall: [], first: "Public", free: [true, true, true] },
                    { tag: "webinar for the org", key: "webinar", webinar: ["Public"], townhall: [], first: "Your organization", free: [false, true, true], why: "webinar policy" },
                    { tag: "webinar for the invited", key: "webinar", webinar: ["Public", "Organization"], townhall: [], first: "Specific people and groups", free: [false, false, true], why: "webinar policy" },
                    { tag: "town hall has its own", key: "townhall", webinar: ["Public"], townhall: [], first: "Your organization", free: [true, true, true] },
                    { tag: "town hall for the org", key: "townhall", webinar: [], townhall: ["Public"], first: "Your organization", free: [false, true, true], why: "town hall policy" }]
        }
        function test_a_new_event_starts_with_what_the_policy_allows(d) {
            // The policy before the form, then after it.
            for (const late of [false, true]) {
                if (late) { view.destroy(); wait(0); init() }
                if (!late) policy(d.webinar, d.townhall)
                view.startFormKey(d.key)
                openChoices()
                if (late) { compare(chosen(), ["Your organization"], "not Public before the policy says so"); policy(d.webinar, d.townhall) }
                const names = ["Public", "Your organization", "Specific people and groups"]
                compare(chosen(), [d.first], "late: " + late)
                compare(names.map(n => choice(n).usable), d.free)
                compare(note(), [], "nothing to say but on the choice")
                for (let i = 0; i < names.length; i++) {
                    const c = choice(names[i])
                    compare(String(c.Accessible.description).indexOf("restricted by your organization's " + d.why) >= 0, !d.free[i], names[i])
                    c.Accessible.pressAction()
                    compare(chosen()[0] === names[i], d.free[i], names[i])
                }
            }
        }

        // A duplicate starts anew; an event that exists keeps what it has.
        function test_a_duplicate_follows_the_policy_and_an_edit_doesnt() {
            policy(["Public"], [])
            const event = { type: "Webinar", title: "Open day", access: "Public", start: "2026-12-28T10:00:00Z", end: "2026-12-28T11:00:00Z" }
            view.duplicateEvent({ id: "e1" })
            answer(request("event")[0], event)
            openChoices()
            compare(chosen(), ["Your organization"])
            view.editEvent({ id: "e1", title: "Open day" })
            answer(request("event")[1], event)
            openChoices()
            compare(chosen(), ["Public"])
            verify(choice("Your organization").usable, "it can leave it")
        }

        // Teams offers everything then; OST says that it may be refused, and
        // starts with Your organization.
        function test_an_unread_policy_is_said() {
            view.startFormKey("webinar")
            openChoices()
            compare(note(), [], "not while it is asked")
            answer(request("policy")[0], { error: "offline" })
            compare(chosen(), ["Your organization"]); verify(choice("Public").usable)
            choice("Public").Accessible.pressAction(); compare(chosen(), ["Public"])
            compare(note().length, 1); verify(note()[0].indexOf("Saving may fail") >= 0, note()[0])
            all(view, it => it.objectName === "policyAgain")[0].clicked()
            compare(request("policy").length, 2, "asked again")
            policy(["Public"], [])
            compare(note(), []); compare(chosen(), ["Your organization"])
        }
    }
}
