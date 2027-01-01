// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Report a concern lists a meeting's people without a name too, so that no
// two look the same, and reports the ids of those chosen, never the words
// they're shown by (TASK-1356): from a meeting chat's menu and in the call.
// Before, a meeting chat's list left them out and the call's had an empty
// line. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900; height: 800
    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:ME"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }), audioDevices: "" }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }

    readonly property string ann: "8:orgid:0a11aaaa-0000-4000-8000-000000000001"
    readonly property string first: "8:orgid:3f2a9c1e-0000-4000-8000-000000000002"
    readonly property string second: "8:orgid:77b0d4e2-0000-4000-8000-000000000003"
    readonly property var labels: ["Ann Lee", "Unknown user (3f2a9c1e)", "Unknown user (77b0d4e2)"]

    Component { id: dialogC; Ost.MeetingReportDialog {} }

    TestCase {
        name: "ReportPeopleWithoutAName"
        when: windowShown

        function named(item, name) {
            if (!item || !item.visible) return null
            if (item.Accessible.name === name) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = named(item.children[i], name)
                if (f) return f
            }
            return null
        }
        // The list's lines, as they're read out.
        function rows(item) {
            let out = item.visible && item.Accessible.role === Accessible.ListItem ? [item.Accessible.name] : []
            for (let i = 0; item.visible && i < item.children.length; ++i) out = out.concat(rows(item.children[i]))
            return out
        }
        function shown(name) { return named(top.Overlay.overlay, name) }
        // Whether `text` is drawn somewhere on top of the page.
        function drawn(text, item) {
            const i = item || top.Overlay.overlay
            return i.visible && (i.text === text || Array.from(i.children).some(c => drawn(text, c)))
        }
        function press(name) {
            tryVerify(() => shown(name), 5000, name)
            waitForPolish(top.Window.window)
            mouseClick(shown(name))
        }
        function init() { chatBackend.mockCalls = []; callBackend.mockCalls = [] }

        function test_the_list_the_pill_and_the_report_data() { return [{ tag: "a meeting chat", thread: "19:meeting_1356@thread.v2" }, { tag: "a call", thread: "" }] }
        function test_the_list_the_pill_and_the_report(data) {
            const d = createTemporaryObject(dialogC, top, { chatThread: data.thread, chatIcal: "ical" })
            d.people = [{ id: top.ann, name: "Ann Lee" }, { id: top.first, name: "" }, { id: top.second, name: "" }]
            d.open()
            tryVerify(() => d.opened)
            d.openListForTest()
            tryVerify(() => rows(top.Overlay.overlay).length === 3, 5000, "three lines")
            compare(rows(top.Overlay.overlay), top.labels)
            for (const l of top.labels) verify(drawn(l), "to read: " + l)
            press("Unknown user (77b0d4e2)")
            tryVerify(() => shown("Remove Unknown user (77b0d4e2)"), 5000, "the pill")
            tryVerify(() => rows(top.Overlay.overlay).length === 0, 5000, "the list closed")
            verify(drawn("Unknown user (77b0d4e2)"), "to read on the pill")
            compare(d.chosen.map(p => p.id), [top.second])
            press("Report")
            const sent = data.thread ? chatBackend.mockCalls.find(c => c[0] === "reportMeetingChat") : callBackend.mockCalls.find(c => c[0] === "reportMeeting")
            compare(sent ? sent.slice(1) : null, (data.thread ? [data.thread, "ical"] : []).concat(["", JSON.stringify([top.second])]))
            d.close()
        }

        function test_one_person_without_a_name() {
            const d = createTemporaryObject(dialogC, top, { person: { id: top.first, name: "" } })
            compare(d.unknownUser, "Unknown user")
            d.open()
            tryVerify(() => d.opened)
            verify(drawn("Unknown user"), "the card says who, not nothing")
            d.close()
        }

        // The People pane lists the chat's others as before: by name.
        function test_the_people_pane_has_no_line_without_a_name() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PeoplePane.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const p = createTemporaryObject(c, top, { width: 320, height: 600, meeting: true, people: [{ id: "me", name: "Me", you: true }],
                chatMembers: [{ mri: top.ann, name: "Ann Lee" }, { mri: top.first, name: "" }] })
            verify(p)
            const chat = p.sectionList.find(s => s.key === "chat")
            compare(chat ? chat.people.map(i => i.name) : null, ["Ann Lee"])
        }

        // The call's list: its chat's members first, then who else is in it;
        // a name from either.
        function test_the_calls_people() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, { barMounted: true, meeting: true })
            verify(w)
            w.chatMembers = [{ mri: "8:orgid:me", name: "Me", me: true }, { mri: top.ann, name: "" }, { mri: top.first, name: "" }]
            w.roster = [{ id: "me", name: "Me" }, { id: top.ann, name: "Ann Lee" }, { id: top.second, name: "" }]
            w.openMeetingReport()
            const d = w.meetingReportForTest()
            compare(d.listed.map(p => p.id), [top.ann, top.first, top.second])
            compare(d.listed.map(p => p.label), top.labels)
            d.close()
        }
    }
}
