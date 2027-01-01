// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Leave menu and its questions ("End the meeting?", "Are you sure you
// want to leave?", CallWindow.qml) are about the call they were opened in.
// When that call ends while one stands open and a held call comes back into
// the window, or a waiting call is accepted over it, the answer would end or
// leave the call now shown: they close with the call. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    QtObject { id: avatarHost; property var app: ({}) }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }
    Component { id: callWindow; Ost.CallWindow { state: "connected"; meeting: true } }

    TestCase {
        name: "LeaveAsksOfAnotherCall"
        when: windowShown
        property var w: null
        SignalSpy { id: ended; signalName: "endMeeting" }

        function init() {
            w = createTemporaryObject(callWindow, top)
            verify(w)
            ended.target = w
            ended.clear()
        }
        function open() {
            for (const ask of w.leaveAsksForTest()) { ask.open(); verify(ask.visible, "open") }
        }
        function closed() { return w.leaveAsksForTest().every(ask => !ask.opened) }

        function test_a_held_call_coming_back_closes_them() {
            open()
            callBackend.callSwitched()
            tryVerify(closed)
            compare(ended.count, 0)
        }

        function test_a_waiting_call_accepted_or_the_end_closes_them_data() {
            return [{ tag: "accepted", state: "connecting" }, { tag: "ended", state: "ended" }, { tag: "gone", state: "" }]
        }
        function test_a_waiting_call_accepted_or_the_end_closes_them(row) {
            open()
            w.state = row.state
            tryVerify(closed)
            compare(ended.count, 0)
        }

        // In the call they were opened in, they stay.
        function test_they_stay_while_the_call_goes_on() {
            w.state = "connecting"
            open()
            w.state = "connected"
            wait(50)
            verify(w.leaveAsksForTest().every(ask => ask.opened))
        }
    }
}
