// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The app's own drags (AppDrag, TASK-1288): a chat, the chat list's edge and a
// meeting are dragged as before. A popup over them keeps its drags for itself,
// and the next drag beneath, with the popup closed or beside it, is theirs
// again. tst_popup_press.qml has every kind of press.
Item {
    id: root
    width: 1240
    height: 900

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.calendar = calendarBackend; Backends.settings = settingsBackend }
    Ost.Theme { id: theme }

    Component { id: listC; Ost.ChatList { width: listWidth; height: root.height; chats: ["a", "b", "c"].map(k => root.chat(k)) } }
    Component { id: calendarC; Ost.CalendarView { width: root.width; height: root.height } }
    SignalSpy { id: actions; signalName: "calendarAction" }
    function chat(k) { return { id: "19:" + k + "@thread.v2", title: "Chat " + k, name: "Chat " + k, kind: "group", isGroup: true, time: "2026-12-23T10:00:00Z", preview: "Hello" } }

    // Over what is dragged beneath; nothing in it to press.
    Popup {
        id: over
        parent: Overlay.overlay
        width: 260; height: 200; padding: 0
        closePolicy: Popup.CloseOnEscape
        background: Ost.FluentSurface {}
        contentItem: Item {}
    }

    TestCase {
        name: "AppDrags"
        when: windowShown

        /// From the item's point (x, y) by (dx, dy), as a hand does it.
        function drag(it, x, y, dx, dy) {
            mousePress(it, x, y)
            for (let i = 1; i <= 10; i++) mouseMove(root, it.mapToItem(root, 0, 0).x + x + dx * i / 10, it.mapToItem(root, 0, 0).y + y + dy * i / 10, 0, Qt.LeftButton)
            mouseRelease(root, it.mapToItem(root, 0, 0).x + x + dx, it.mapToItem(root, 0, 0).y + y + dy)
        }
        /// The same press and way with a popup over the start, `modal` or not.
        function dragInPopup(it, x, y, dx, dy, modal) {
            const p = it.mapToItem(root, x, y)
            over.modal = modal
            over.x = Math.max(0, p.x - 20); over.y = Math.max(0, p.y - 20)
            over.open()
            tryVerify(() => over.opened)
            drag(it, x, y, dx, dy)
            over.close()
            tryVerify(() => !over.visible)
        }

        function chatsMoved() { return chatBackend.mockCalls.filter(c => JSON.stringify(c).indexOf("reorder") >= 0) }
        function test_a_chat() {
            chatBackend.foldersJson = JSON.stringify({ folders: [{ id: "f1", kind: "Favorites", title: "Favorites", expanded: true, items: ["a", "b", "c"].map(k => "19:" + k + "@thread.v2") }] })
            const l = createTemporaryObject(listC, root)
            tryVerify(() => !!l.rowsForTest["19:c@thread.v2"], 3000, "the chats are listed")
            waitForRendering(l)
            const row = l.rowsForTest["19:c@thread.v2"]
            for (const modal of [true, false]) {
                chatBackend.mockCalls = []
                dragInPopup(row, 60, 10, 4, -90, modal)
                compare(chatsMoved().length, 0, "dragged in a popup over it")
                compare(l.drag, null)
            }
            drag(row, 60, 10, 4, -90)
            compare(chatsMoved().length, 1, "dragged: " + JSON.stringify(chatBackend.mockCalls))
            verify(JSON.stringify(chatsMoved()[0]).indexOf("19:c@thread.v2") >= 0)
        }

        function test_the_lists_edge() {
            const l = createTemporaryObject(listC, root)
            waitForRendering(l)
            const was = l.width
            dragInPopup(l, was - 2, 400, 40, 0, false)
            compare(l.width, was, "dragged in a popup over it")
            drag(l, was - 2, 400, 40, 0)
            verify(Math.abs(l.width - was - 40) < 3, was + " to " + l.width)
        }

        function tile(it) {
            if (it.ev && it.ev.id === "E1" && it.laneW !== undefined) return it
            for (const c of it.children || []) { const f = tile(c); if (f) return f }
            return null
        }
        function test_a_meeting() {
            const v = createTemporaryObject(calendarC, root)
            actions.target = v
            // (Next week: with today in view the grid opens at the time it is
            // now, and at many hours of the day this meeting isn't in sight.)
            v.shift(1)
            const day = v.dayAt(2), at = h => new Date(day.getFullYear(), day.getMonth(), day.getDate(), h).toISOString().replace(".000Z", "Z")
            v.events = [{ id: "E1", subject: "Plan", event_type: "singleInstance", is_organizer: true, start_utc: at(10), end_utc: at(11), attendees: [], location: "" }]
            tryVerify(() => !!tile(v), 3000, "the meeting is drawn")
            waitForRendering(v)
            const patches = () => { const out = []; for (let i = 0; i < actions.count; i++) if (actions.signalArguments[i][0] === "patchEvent") out.push(JSON.parse(actions.signalArguments[i][1])); return out }
            actions.clear()
            dragInPopup(tile(v), 30, 30, 0, v.hourHeight, false)
            compare(patches().length, 0, "dragged in a popup over it")
            drag(tile(v), 30, 30, 0, v.hourHeight)
            compare(patches().length, 1)
            compare(patches()[0].id, "E1")
            compare(patches()[0].patch.start.dateTime + "Z", at(11), "an hour later")
        }
    }
}
