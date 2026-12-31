// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// "Turn off my camera and mic when my screen locks" and the pre-join's
// camera: one that opens behind the lock (a headset's button accepts a call)
// leaves the camera off, whatever the last join had, and its switch says so;
// it stays off after the unlock until you turn it on. At the lock the
// microphone's meter and its test let go of the microphone. The real PreJoin
// with its backends' stand-ins. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ otherAccountsJson: "[]" }) }
    ChatBackend { id: chatBackend; mockReturns: ({ threadWindowsJson: "[]" }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: key => key === "prejoinVideoState" ? "true" : "" }) }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property bool prejoinConnecting: false; property var md: null }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }

    TestCase {
        name: "PreJoinCameraLock"
        when: windowShown

        readonly property string url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_Zm9v%40thread.v2/0"
        property bool locked: false
        property var w: null

        function initTestCase() {
            callBackend.mockReturns = ({ videoDevices: "{}", roomDevices: "[]", audioDevices: "{}", setCameraPreview: true, inMeetingElsewhere: false, networkOnline: true, cameraOffByLock: () => locked })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PreJoin.qml"))
            compare(c.status, Component.Ready, c.errorString())
            w = c.createObject(top, { width: 1200, height: 800 })
            verify(w)
        }
        function cleanupTestCase() { w.destroy() }
        function init() { locked = false; w.cameraOn = false; callBackend.mockCalls = [] }
        function cleanup() { w.close() }
        function calls(name) { return callBackend.mockCalls.filter(c => c[0] === name).map(c => c[1]) }
        function started() { return callBackend.mockCalls.filter(c => c[0] === "setCameraPreview" && c[1] === true).length }

        function test_it_opens_with_the_camera_as_you_left_it() {
            w.openFor(url, "Weekly", "", "")
            verify(w.cameraOn)
            verify(started() > 0)
        }

        function test_behind_the_lock_the_camera_stays_off() {
            locked = true
            w.openFor(url, "Weekly", "", "")
            verify(w.visible)
            verify(!w.cameraOn, "the switch says so")
            compare(started(), 0)
            // Unlocked: still off, until you turn it on.
            locked = false
            wait(50)
            verify(!w.cameraOn)
            compare(started(), 0)
            w.cameraOn = true
            compare(started(), 1)
        }

        function test_the_lock_closes_the_microphones_meter() {
            w.openFor(url, "Weekly", "", "")
            w.deviceFlyoutForTest("mic")
            tryVerify(() => calls("audioTestMeter").length > 0)
            verify(calls("audioTestMeter").pop(), "its meter has the microphone")
            callBackend.mediaOffByLock()
            tryVerify(() => calls("audioTestMeter").pop() === false)
        }

        function test_the_lock_ends_the_microphones_test() {
            w.openFor(url, "Weekly", "", "")
            const t = w.audioTestForTest()
            t.start()
            tryVerify(() => t.opened)
            t.page = "mic"
            verify(calls("audioTestMonitor").pop(), "it listens")
            callBackend.mediaOffByLock()
            tryVerify(() => calls("audioTestMonitor").pop() === false)
            tryVerify(() => !t.visible)
        }
    }
}
