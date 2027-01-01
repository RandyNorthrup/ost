// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The call window's microphone and speaker counts (CallWindow.qml,
// TASK-1211): not known yet is -1, never 0, so nothing says "no
// microphone"; the list that comes later is counted while the window is
// open, and so is one that changes. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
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
        name: "CallWindowDeviceCounts"
        when: windowShown

        // (Kept in a plain object: the stand-in's answer changes without a
        // property changing, as the real one's does.)
        readonly property var now: ({ list: "" })
        function initTestCase() { callBackend.mockReturns = ({ phoneNumberCheck: JSON.stringify({ enabled: false }), audioDevices: () => now.list }) }
        /// The backend's next list, without word of it.
        function list(d) { now.list = JSON.stringify(d) }
        /// An answer of the sound server that differs.
        function answer(d) { list(d); callBackend.audioDevicesRev++ }

        function test_unknown_then_known_then_changed() {
            list({ known: false, inputs: [], outputs: [], micNamed: false })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, { barMounted: true })
            verify(w)
            w.readDeviceCounts()
            compare(w.micDeviceCount, -1, "not known yet")
            compare(w.speakerDeviceCount, -1)
            answer({ known: true, inputs: ["Test headset"], outputs: ["Test headset", "Test monitor"], micNamed: false })
            compare(w.micDeviceCount, 1, "the list came")
            compare(w.speakerDeviceCount, 2)
            answer({ known: true, inputs: [], outputs: ["Test monitor"], micNamed: false })
            compare(w.micDeviceCount, 0, "unplugged: known to be none")
            compare(w.speakerDeviceCount, 1)
        }
    }
}
