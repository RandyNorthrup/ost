// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The pre-join while another call is on (a call into a meeting accepted over
// a call opens it): Join waits and the alert bar says why, instead of
// closing the page and joining nothing; once that call is over Join joins,
// the meeting's checks first. The real PreJoin with its backends' stand-ins.
// Offscreen (tools/ci/qml-tests.sh).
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

    SignalSpy { id: joined; signalName: "join" }

    TestCase {
        name: "PreJoinOtherCall"
        when: windowShown

        readonly property string url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_Zm9v%40thread.v2/0"
        property var w: null

        function initTestCase() {
            callBackend.mockReturns = ({ videoDevices: "{}", roomDevices: "[]", audioDevices: "{}", setCameraPreview: true, inMeetingElsewhere: false, networkOnline: true, cameraOffByLock: false })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PreJoin.qml"))
            compare(c.status, Component.Ready, c.errorString())
            w = c.createObject(top, { width: 1200, height: 800 })
            verify(w)
            joined.target = w
        }
        function cleanupTestCase() { joined.target = null; w.destroy() }
        function init() {
            callBackend.callState = ""
            callBackend.prejoinInfoJson = JSON.stringify({ title: "Weekly" })
            joined.clear()
        }
        function cleanup() { w.close() }

        function test_join_waits_for_the_other_calls_end() {
            for (const state of ["connected", "calling", "ringing"]) {
                callBackend.callState = state
                w.openFor(url, "Weekly", "", "")
                verify(!w.canJoin, state)
                verify(w.alertForTest().visible, state)
                compare(w.alertForTest().text, "You're in another call. Leave it to join this meeting.")
                w.joinNow()
                w.previewAsAttendee()
                compare(joined.count, 0, state)
                verify(w.visible && !w.connecting, state)
            }
            callBackend.callState = ""
            verify(w.canJoin && !w.alertForTest().visible)
            w.joinNow()
            compare(joined.count, 1)
            verify(w.connecting)
            // Our own join isn't another call.
            callBackend.callState = "connecting"
            verify(!w.alertForTest().visible)
        }

        // An ended call that still shows holds nothing up, and the meeting's
        // checks are waited for as without it.
        function test_an_ended_call_is_over() {
            callBackend.callState = "ended"
            callBackend.prejoinInfoJson = ""
            w.openFor(url, "Weekly", "", "")
            verify(w.canJoin && !w.alertForTest().visible)
            w.joinNow()
            compare(callBackend.callState, "")
            verify(w.waitingForChecks, "the checks aren't known yet")
            compare(joined.count, 0)
        }
    }
}
