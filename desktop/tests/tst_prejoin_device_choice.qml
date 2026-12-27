// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The pre-join's microphone and speaker (PreJoin.qml, TASK-1211): the saved
// ones until the devices are known; once they are, a saved one that isn't
// there gives way to the default, and is back with its device. Nothing is
// ever saved over. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ otherAccountsJson: "[]" }) }
    ChatBackend { id: chatBackend; mockReturns: ({ threadWindowsJson: "[]" }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property bool prejoinConnecting: false; property var md: null }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    TestCase {
        name: "PreJoinDeviceChoice"
        when: windowShown

        readonly property var saved: ({ micDevice: "Test headset", speakerDevice: "Test headset" })
        // (Kept in a plain object: the stand-in's answer changes without a
        // property changing, as the real one's does.)
        readonly property var now: ({ list: "" })
        function initTestCase() { callBackend.mockReturns = ({ videoDevices: "{}", roomDevices: "[]", audioDevices: () => now.list }) }
        function list(d) { now.list = JSON.stringify(d) }
        function answer(d) { list(d); callBackend.audioDevicesRev++ }
        function prejoin() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PreJoin.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, {})
            verify(w)
            return w
        }

        function test_unknown_then_known_then_changed() {
            settingsBackend.mockReturns = ({ setting: name => saved[name] || "" })
            settingsBackend.mockCalls = []
            list({ known: false, inputs: [], outputs: [] })
            const w = prejoin()
            compare(w.mic, "Test headset", "the saved microphone, not known to be gone")
            compare(w.speaker, "Test headset")
            const without = { known: true, inputs: ["Test webcam"], outputs: ["Test monitor"], defaultInput: "Test webcam", defaultOutput: "Test monitor" }
            answer(without)
            compare(w.mic, "Test webcam", "the saved one isn't there: the default")
            compare(w.speaker, "Test monitor")
            answer({ known: true, inputs: ["Test webcam", "Test headset"], outputs: ["Test monitor", "Test headset"], defaultInput: "Test webcam", defaultOutput: "Test monitor" })
            compare(w.mic, "Test headset", "plugged in again")
            compare(w.speaker, "Test headset")
            compare(settingsBackend.mockCalls.filter(c => c[0] === "setSetting" && /Device$/.test(c[1])), [], "nothing saved over")
        }
    }
}
