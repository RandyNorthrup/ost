// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// "Invite people to join you" over the call window (TASK-1426): opened by
// itself in a Meet now of one's own, it stays while that meeting goes on
// and closes with it, however it ends, and when another call takes the
// window. The next meeting then has its window undimmed and its shortcuts
// at once (push-to-talk here). Made offscreen with the backends' stand-ins
// (as tst_call_window_bound_rows.qml), shown for its keys.
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }),
        // (The bar has the Mic: push-to-talk needs it usable.)
        ubarArrange: JSON.stringify({ bar: ["MicrophoneButton"], end: [], overflowed: [], more: [], disabled: {}, movable: [] }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }), micBlocked: false }) }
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
    TestCase {
        name: "CallInviteCloses"
        when: windowShown

        readonly property string here: "https://teams.example/meet/1"
        readonly property string there: "https://teams.example/meet/2"
        property var w: null
        property var box: null

        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            w = createTemporaryObject(c, top, { visible: true, selfId: "8:orgid:me" })
            verify(w)
            box = w.inviteDialogForTest()
            meetNow(here)
        }
        // A Meet now of one's own, nobody else in it: the box opens by itself.
        function meetNow(link) {
            w.state = "connecting"
            w.meeting = true; w.meetNow = true; w.hasAudio = true; w.muted = true
            w.inviteUrl = link
            w.roster = [{ id: "8:orgid:me", name: "Me", role: "organizer" }]
            w.state = "connected"
            tryCompare(box, "opened", true)
            verify(box.dimmed, "the window is dimmed behind it")
        }

        function test_it_stays_while_its_meeting_goes_on() {
            w.muted = false
            w.threadId = "19:meeting_a@thread.v2"
            w.title = "Budget review"
            w.lobby = [{ id: "8:orgid:x", name: "Someone" }]
            wait(1200) // (the window's clock moved on)
            verify(box.opened)
            compare(box.link, here)
        }

        function test_it_goes_with_its_call_data() {
            return [
                { tag: "ended: Leave, End meeting, the other side, an error", state: "ended" },
                { tag: "ended without the ended screen", state: "" },
                { tag: "another call is placed", state: "calling" },
                { tag: "another call is answered or joined", state: "connecting" },
                { tag: "another meeting's lobby", state: "lobby" },
                { tag: "the call is parked", state: "parked" }
            ]
        }
        function test_it_goes_with_its_call(data) {
            w.state = data.state
            tryCompare(box, "visible", false)
            verify(!box.dimmed)
        }

        function test_it_goes_when_a_held_call_comes_back_data() {
            return [{ tag: "a meeting", link: there }, { tag: "a call without a link", link: "" }]
        }
        function test_it_goes_when_a_held_call_comes_back(data) {
            w.inviteUrl = data.link
            compare(w.state, "connected")
            tryCompare(box, "visible", false)
        }

        function test_the_next_meeting_starts_clear() {
            w.state = "ended"
            w.state = ""
            w.state = "connecting"
            w.inviteUrl = there
            // (Someone is there already: the box doesn't open by itself.)
            w.roster = [{ id: "8:orgid:me", name: "Me", role: "attendee" }, { id: "8:orgid:x", name: "Someone", role: "organizer" }]
            w.state = "connected"
            wait(50)
            verify(!box.visible)
            w.requestActivate()
            tryCompare(w, "active", true)
            keyPress(Qt.Key_Space, Qt.ControlModifier)
            tryCompare(w, "talkHeld", true, 1000, "push-to-talk works at once")
            keyRelease(Qt.Key_Space, Qt.ControlModifier)
            box.open()
            tryCompare(box, "opened", true)
            compare(box.link, there)
            verify(!box.dimmed)
        }
    }
}
