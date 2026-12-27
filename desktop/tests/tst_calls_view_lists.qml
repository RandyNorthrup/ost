// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Calls app's lists (CallsView.qml, TASK-0782), which read their
// backends through the registry: the history's rows, a group call's two
// faces, a selected call's buttons, the tabs of other lines, and speed
// dial: a contact is called, a phone number dialled, one is removed, and
// someone found is added.
Item {
    id: top
    width: 1100
    height: 800

    Ost.Theme { id: theme }
    Backend {
        id: backend
        userMri: "8:orgid:me"
        peopleNamesJson: "{}"
        mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }
    Component {
        id: viewMade
        Ost.CallsView {
            calls: [
                { message_id: "m1", direction: "outgoing", state: "Accepted", peer_mri: "8:orgid:bo", peer_name: "Bo Diaz", start: "2026-12-20T10:00:00Z", end: "2026-12-20T10:01:00Z", participants: [] },
                { message_id: "m2", direction: "incoming", state: "Accepted", peer_mri: "", peer_name: "", is_group: true, start: "2026-12-20T09:00:00Z", end: "2026-12-20T09:01:00Z",
                  participants: [{ mri: "8:orgid:bo", name: "Bo Diaz" }, { mri: "8:orgid:cy", name: "Cy Voss" }] }
            ]
            contacts: [{ id: "c1", mri: "8:orgid:bo", name: "Bo Diaz", speed_dial: true }, { id: "c2", name: "Front desk", phones: ["+18055550100"], speed_dial: true }, { id: "c3", mri: "8:orgid:cy", name: "Cy Voss" }]
            people: [{ id: "dee", name: "Dee Lane", mail: "dee@one.example" }]
        }
    }
    SignalSpy { id: called; signalName: "callPerson" }
    SignalSpy { id: removed; signalName: "removeSpeedDial" }
    SignalSpy { id: added; signalName: "addSpeedDial" }

    TestCase {
        name: "CallsViewLists"
        when: windowShown

        readonly property var bad: /ReferenceError|TypeError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]/

        property var view: null
        function init() {
            failOnWarning(bad)
            callBackend.mockCalls = []
            view = createTemporaryObject(viewMade, top, { width: 1100, height: 800 })
            verify(view)
            for (const s of [called, removed, added]) { s.target = view; s.clear() }
        }
        function all(item, test, out) {
            if (!item.visible) return out
            if (test(item)) out.push(item)
            for (let i = 0; i < item.children.length; i++) all(item.children[i], test, out)
            return out
        }
        function shows(text) { return all(view, i => i.text === text, []) }
        /// The speed dial rows drawn.
        function dialRows() { return all(view, i => i.modelData !== undefined && !!i.modelData && i.modelData.contact !== undefined, []) }
        function button(row, icon) { return all(row, i => i.modelData !== undefined && !!i.modelData && i.modelData.icon === icon, [])[0] || null }

        function test_the_history_and_a_group_calls_faces() {
            const history = () => all(view, i => i.modelData !== undefined && !!i.modelData && i.modelData.message_id !== undefined, [])
            tryVerify(() => history().length === 2, 2000, "two rows")
            const rows = history()
            compare(rows.map(r => r.modelData.message_id), ["m1", "m2"])
            compare(rows.map(r => r.k), ["outgoing", "incoming"])
            const halves = all(rows[1], i => i.photoId !== undefined && i.square === true, [])
            compare(halves.map(h => h.name), ["Bo Diaz", "Cy Voss"])
        }

        function test_a_selected_calls_buttons() {
            view.selectedId = "m1"
            const keys = all(view, i => i.modelData !== undefined && !!i.modelData && i.modelData.on !== undefined && i.modelData.icon !== undefined, []).map(i => i.modelData.key)
            compare(keys, ["chat", "org", "video", "call"])
        }

        function test_other_lines_tabs() {
            view.phoneLinesForTest = { tabs: [{ id: "p", tabType: "PERSONAL" }, { id: "l1", tabType: "LINE", delegatorId: "", displayName: "+1 805-555-0101" }] }
            const tab = all(view, i => i.modelData !== undefined && !!i.modelData && i.modelData.tabType !== undefined, [])
            compare(tab.map(t => t.label), ["+1 805-555-0101"])
            verify(tab[0].width > 24)
        }

        function test_speed_dial_calls_dials_and_removes() {
            tryVerify(() => dialRows().length === 2, 2000, "two rows")
            const rows = dialRows()
            compare(rows.map(r => r.modelData.name), ["Bo Diaz", "Front desk"])
            mouseMove(rows[0], rows[0].width / 2, 24)
            tryVerify(() => !!button(rows[0], "call-20"), 2000, "its buttons under the pointer")
            mouseClick(button(rows[0], "call-20"))
            compare(called.count, 1)
            compare([called.signalArguments[0][0], called.signalArguments[0][1]], ["bo", "Bo Diaz"])

            mouseMove(rows[1], rows[1].width / 2, 24)
            tryVerify(() => !!button(rows[1], "call-20"), 2000)
            mouseClick(button(rows[1], "call-20"))
            compare(callBackend.mockCalls.filter(c => c[0] === "callPhoneNumber"), [["callPhoneNumber", "+18055550100"]])
            compare(called.count, 1, "a number is dialled, not called as a person")

            mouseClick(button(rows[1], "dismiss-12"))
            compare(removed.count, 1)
            compare(removed.signalArguments[0][0].id, "c2")
        }

        function test_someone_found_is_added() {
            view.addingSpeedDial = true
            const field = all(view, i => i.cursorPosition !== undefined && i.text === "" && i.width > 200, [])
            verify(field.length > 0, "the search field")
            const box = field[field.length - 1]
            box.text = "de"
            const found = all(view, i => i.modelData !== undefined && !!i.modelData && i.modelData.mail === "dee@one.example", [])
            compare(found.length, 1, "found: " + field.length)
            mouseClick(found[0])
            compare(added.count, 1)
            compare(added.signalArguments[0][0].mri, "8:orgid:dee")
            verify(!view.addingSpeedDial)
        }
    }
}
