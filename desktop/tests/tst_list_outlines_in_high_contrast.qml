// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The keyboard's outline on the lists' rows in High contrast (TASK-1280):
// the open row and the one under the mouse are #1AEBFF there, and so was the
// chat list's outline, so on the open chat it couldn't be seen at all; the
// other lists' was white. The outline as drawn against the row as drawn
// (WCAG 1.4.11: 3 to 1). Real key and mouse events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme; dark: true; highContrast: true }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CallBackend { id: callBackend }
    FilesBackend { id: filesBackend }
    QtObject { id: avatarHost; property var app: ({ outline: "" }) }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend
        Backends.call = callBackend; Backends.files = filesBackend
    }
    Rectangle { anchors.fill: parent; color: theme.surface }

    Component {
        id: chatList
        Ost.ChatList {
            width: 420; height: 700
            chats: [{ id: "19:a@thread.v2", name: "Planning", isGroup: true, time: "2026-12-26T10:00:00Z", preview: "Hi" },
                    { id: "19:b@thread.v2", name: "Release", isGroup: true, time: "2026-12-26T09:00:00Z", preview: "Hi" }]
            currentId: "19:a@thread.v2"
        }
    }
    Component {
        id: activity
        Ost.ActivityView {
            width: 420; height: 700
            items: [{ id: "a1", kind: "mention", title: "Ada", preview: "Hi", time: "2026-12-23T10:00:00Z", unread: false, context: "", channel: "", emoji: "" },
                    { id: "a2", kind: "mention", title: "Bo", preview: "Hi", time: "2026-12-23T09:00:00Z", unread: false, context: "", channel: "", emoji: "" }]
            onOpenItem: item => selectedId = item.id
        }
    }
    Component {
        id: mentions
        Ost.MentionsView {
            width: 420; height: 700
            items: [{ id: "m1", kind: "mention", title: "Ada", preview: "Hi", time: "2026-12-23T10:00:00Z", channel: "", context: "" }]
            onOpenMention: item => selectedId = item.id
        }
    }
    Component {
        id: quick
        Ost.QuickListView {
            width: 420; height: 700
            items: [{ thread_id: "19:a@thread.v2", reply_chain: "1", message_id: "1", channel: false, unread: false, time: "2026-12-23T10:00:00Z", from: "Ada", text: "Hi" }]
            loaded: true
        }
    }
    Component {
        id: drafts
        Ost.DraftsView { width: 420; height: 700; drafts: [{ id: "19:a@thread.v2", name: "Planning", text: "Hi", time: 1766484000000 }] }
    }
    Component { id: rail; Ost.AppRail { width: 68; height: 700; showNames: true } }
    Component { id: people; Ost.PeopleView { width: 900; height: 700 } }
    Component {
        id: agenda
        // (Topic one is over, two is at half.)
        Ost.AgendaTimerRow {
            x: 20; width: 600; viewOnly: false
            agenda: ({ state: "Paused", remainingDuration: 300000,
                       sections: [{ title: "One", originalDuration: 600000 }, { title: "Two", originalDuration: 600000 }] })
        }
    }
    Component { id: recaps; Ost.MeetingRecapsView { width: 900; height: 700; copilot: true } }
    Component { id: roster; Ost.PeoplePane { width: 340; height: 700; canInvite: true } }
    QtObject {
        id: drive
        signal driveActionDone(string op, string result, string error)
        function driveAction(op, item, arg) {
            driveActionDone(op, JSON.stringify([{ kind: "file", name: "Plan.docx", title: "Plan.docx", ext: "docx", url: "https://example.com/plan", ams: "", host: "", description: "",
                                                   preview: "", message_id: "", shared: "2026-12-23T10:00:00Z", by_name: "Ada" }]), "")
        }
    }
    Component {
        id: shared
        Ost.ChatSharedTab { width: 900; height: 700; ui: theme; mainApi: backend; filesApi: drive; chatApi: chatBackend; chatId: "19:a@thread.v2" }
    }
    Ost.LoopCommandingSurface { id: loop }

    KeyTestCase {
        id: t
        name: "ListOutlinesInHighContrast"

        function make(c) {
            const v = createTemporaryObject(c, top)
            verify(v)
            waitForRendering(v)
            mouseMove(top, 890, 690)
            return v
        }
        /// The outlines shown under `from`: borders of 2 px (an avatar's own
        /// rim isn't one).
        function outlines(from) {
            const out = []
            const go = it => {
                if (!it.visible || it.opacity === 0) return
                if (it.border && it.border.width === 2 && it.photoId === undefined) out.push(it)
                for (const c of it.children) go(c)
            }
            go(from)
            return out
        }
        /// What is wrong with the one outline in the view: under 3 to 1 on its
        /// row, at rest or with the mouse on it.
        function faint(view, what) {
            tryVerify(() => outlines(view).length === 1, 1000, what + " has one outline")
            const ring = outlines(view)[0]
            const rest = drawnContrast(ring, ring.width > ring.parent.width, what)
            mouseMove(ring, ring.width / 2, ring.height / 2)
            wait(30)
            const over = drawnContrast(ring, ring.width > ring.parent.width, what + " under the mouse")
            mouseMove(top, 890, 690)
            return (rest < 3 ? [what + " " + rest.toFixed(1)] : []).concat(over < 3 ? [what + " under the mouse " + over.toFixed(1)] : [])
        }

        function test_the_chat_list() {
            const v = make(chatList)
            v.forceActiveFocus()
            let wrong = []
            const buttons = []
            for (const id of ["sec:Favorites", "slice:drafts", "19:a@thread.v2", "19:b@thread.v2"]) {
                verify(v.rowsForTest[id], id + " is in the list")
                v.keyboardNav = true; v.focusOnMore = false; v.focusId = id
                wrong = wrong.concat(faint(v, id))
                v.focusOnMore = true
                if (outlines(v).length) { wrong = wrong.concat(faint(v, "the ··· of " + id)); buttons.push(id) }
            }
            compare(wrong, [], "outlines under 3 to 1")
            compare(buttons, ["slice:drafts", "19:a@thread.v2", "19:b@thread.v2"], "rows with a ···")
        }
        function test_lists_data() {
            return [{ tag: "Activity", make: activity }, { tag: "Mentions", make: mentions }, { tag: "Followed threads", make: quick },
                    { tag: "Drafts", make: drafts }]
        }
        function test_lists(data) {
            const v = make(data.make)
            v.forceActiveFocus()
            keyClick(Qt.Key_Down)
            compare(faint(v, data.tag), [], "outlines under 3 to 1")
        }
        function test_the_agenda() {
            const v = make(agenda), wrong = []
            for (const name of ["One", "Two"]) {
                for (let i = 0; i < 12 && focusName().indexOf(name) < 0; i++) keyClick(Qt.Key_Tab)
                verify(focusName().indexOf(name) >= 0, "Tab reaches " + name + ", on " + focusName())
                wrong.push(...faint(v, name))
            }
            // Between two topics its outline stays in the gap: the one before
            // is #1AEBFF once its time is used.
            for (let i = 0; i < 12 && focusName() !== "Resize between One and Two"; i++) keyClick(Qt.Key_Tab)
            compare(focusName(), "Resize between One and Two")
            tryVerify(() => outlines(v).length === 1)
            const ring = outlines(v)[0], left = ring.mapToItem(v, 0, 0).x
            verify(left >= v.slotX(1) - v.gap && left + ring.width <= v.slotX(1), "in the gap: " + left + " to " + (left + ring.width) + ", the gap " + (v.slotX(1) - v.gap) + " to " + v.slotX(1))
            compare(wrong, [], "outlines under 3 to 1")
        }
        function test_peoples_suggestions() {
            const v = make(people)
            v.openForTest("add")
            tryVerify(() => focused() && focused().cursorPosition !== undefined, 1000, "typing")
            for (const c of "Ada") keyClick(c)
            const asked = () => backend.mockCalls.find(c => c[0] === "eventsRequest" && c[1] === "contactsSearch")
            tryVerify(() => asked(), 1000, "asked")
            backend.eventsReply(asked()[2], JSON.stringify({ q: "Ada", people: [{ mri: "8:orgid:a", name: "Ada", detail: "ada@example.com" }] }))
            compare(faint(top.Window.contentItem, "the first suggestion"), [], "outlines under 3 to 1")
            v.openForTest("close")
        }
        function test_a_recaps_checkbox() {
            const v = make(recaps), now = Date.now()
            const asked = () => backend.mockCalls.filter(c => c[0] === "eventsRequest" && c[1] === "recapMeetings").pop()
            tryVerify(() => asked(), 1000, "asked")
            backend.eventsReply(asked()[2], JSON.stringify({ next: 99, days: [{ meetings: [{ subject: "Planning", eventId: "e1", threadId: "19:meeting_a@thread.v2", iCalUid: "u1", organizer: "Ada",
                start: new Date(now - 7200000).toISOString(), end: new Date(now - 3600000).toISOString(), transcript: true }] }] }))
            tryVerify(() => v.homeRowFor("Planning"), 1000, "the meeting is listed")
            const row = v.homeRowFor("Planning"), box = row.children.find(c => c.objectName === "homePick")
            box.forceActiveFocus()
            tryCompare(box, "opacity", 1)
            compare(faint(row, "a meeting's checkbox"), [], "outlines under 3 to 1")
            mouseMove(box, 16, 16)
            wait(30)
            verify(contrast(box.children[0].border.color, row.color) >= 3, "the box itself, the mouse on it: " + box.children[0].border.color + " on " + row.color)
        }
        function test_the_rosters_picker() {
            const v = make(roster)
            v.typeForTest("Ada")
            const asked = () => backend.mockCalls.filter(c => c[0] === "eventsRequest" && c[1] === "contactsSearch" && c[2].startsWith("callinvite")).pop()
            tryVerify(() => asked(), 1000, "asked")
            backend.eventsReply(asked()[2], JSON.stringify({ q: "Ada", people: [{ mri: "8:orgid:a", name: "Ada", detail: "ada@example.com" }] }))
            keyClick(Qt.Key_Down)
            compare(faint(v, "the first suggestion"), [], "outlines under 3 to 1")
        }
        function test_a_picked_shared_file() {
            const v = make(shared)
            v.shown = true
            tryCompare(v, "loading", false)
            for (let i = 0; i < 30 && !outlines(v).some(o => o.width > 600); i++) keyClick(Qt.Key_Tab)
            let wrong = faint(v, "a file")
            keyClick(Qt.Key_Space)
            compare(Object.keys(v.selected).length, 1, "Space picks it")
            wrong = wrong.concat(faint(v, "the picked file"))
            compare(wrong, [], "outlines under 3 to 1")
        }
        function test_loops_bar() {
            const cmd = (id, more) => Object.assign({ key: id, name: id, aria: id, icon: "", iconColor: "", iconBackground: "", shortcut: "", secondary: "",
                                                          toggle: true, checked: false, disabled: false, sub: null }, more)
            loop.icons = { none: "" }
            loop.show({ seq: 1, focus: true, top: [cmd("bold", { checked: true }), cmd("italic")], main: [cmd("copy")] }, 100, 100)
            tryVerify(() => loop.opened)
            keyClick(Qt.Key_Right); keyClick(Qt.Key_Left)
            const wrong = faint(top.Window.contentItem, "a checked tool")
            loop.toggleMore()
            keyClick(Qt.Key_Down)
            compare(wrong.concat(faint(top.Window.contentItem, "a row of the menu")), [], "outlines under 3 to 1")
            loop.hide()
        }
        function test_the_app_rail() {
            const v = make(rail)
            verify(v.focusFirst())
            v.current = v.apps[0].key
            compare(faint(v, "the open app"), [], "outlines under 3 to 1")
        }
    }
}
