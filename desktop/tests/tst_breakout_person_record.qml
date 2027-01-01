// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Breakout Rooms tab places someone no lookup gives a name (TASK-1350):
// the list to assign from shows them as "Unknown user", and what is sent to
// the service says who they are by id, without that word and without an
// empty address. Both ways of assigning (automatically, in the dialog).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: page
    width: 900
    height: 700

    readonly property string meeting: "19:meeting_abc@thread.v2"
    readonly property var ann: ({ id: "8:orgid:ann", name: "Ann", upn: "ann@example.test", objectId: "ann", tenantId: "t", role: "attendee" })
    readonly property var lost: ({ id: "8:orgid:lost", name: "Unknown user", upn: "", objectId: "lost", tenantId: "t", role: "" })

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ picture: "" }) }
    ChatBackend { id: chatBackend }
    CallBackend {
        id: callBackend
        meetingBreakoutJson: JSON.stringify({
            thread: page.meeting, busy: false, people: [page.ann, page.lost],
            rooms: [{ name: "Room 1", thread: "19:room1@thread.v2", participants: [] }]
        })
    }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend
        Backends.call = callBackend; Backends.settings = settingsBackend
    }

    Component { id: tabC; Ost.BreakoutTab { width: 892; height: 571; thread: page.meeting; organizer: "me" } }

    TestCase {
        name: "BreakoutPersonRecord"
        when: windowShown

        /// The records of the one "assign" asked for, by id.
        function sent() {
            const asked = callBackend.mockCalls.filter(c => c[0] === "meetingBreakoutAction" && c[3] === "assign")
            compare(asked.length, 1)
            const args = JSON.parse(asked[0][4])
            compare(args.total, 2)
            compare(args.rooms.length, 1)
            compare(args.rooms[0].thread, "19:room1@thread.v2")
            return args.rooms[0].participants.sort((a, b) => a.mri < b.mri ? -1 : 1)
        }
        readonly property var expected: [
            { mri: "8:orgid:ann", upn: "ann@example.test", objectId: "ann", tenantId: "t", role: "admin" },
            { mri: "8:orgid:lost", objectId: "lost", tenantId: "t", role: "admin" }
        ]
        function init() { callBackend.mockCalls = [] }

        function test_automatically() {
            const tab = createTemporaryObject(tabC, page)
            tab.assignAutomatically()
            compare(sent(), expected)
        }

        function test_in_the_dialog() {
            const tab = createTemporaryObject(tabC, page)
            tab.assignForTest()
            const dialog = Array.from(tab.resources).find(r => typeof r.place === "function")
            verify(dialog)
            compare(dialog.shown.map(p => p.name), ["Ann", "Unknown user"])
            dialog.place([page.ann.id, page.lost.id], "19:room1@thread.v2")
            dialog.save()
            compare(sent(), expected)
        }
    }
}
