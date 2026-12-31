// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The pre-join while another call is on (a call into a meeting that asks
// first, accepted over a call, opens it): Join waits and the alert bar says
// why, instead of closing the page and joining nothing; once that call is
// over Join joins, the meeting's checks first. The real PreJoin with its backends' stand-ins.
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
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    SignalSpy { id: joined; signalName: "join" }

    TestCase {
        name: "PreJoinOtherCall"
        when: windowShown

        readonly property string url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_Zm9v%40thread.v2/0"
        readonly property string waits: "You're in another call. Leave it to join this meeting."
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
                compare(w.alertForTest().text, waits)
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

        // Called into a meeting that asks first, over a call: accepted, that
        // call is back and the page asks (Main.qml's onJoinChecksAsked).
        // Agreeing doesn't join, close the page or lose the answer; the
        // other call left, Join joins with it.
        function test_accepted_over_a_call_the_page_waits_with_its_answer() {
            callBackend.callState = "connected"
            w.openFor(url, "Weekly", "", "")
            w.retryChecks("consentRequired")
            const dialog = w.consentDialogForTest()
            tryVerify(() => dialog.visible)
            dialog.accept()
            tryVerify(() => !dialog.visible)
            compare(joined.count, 0)
            verify(w.visible && !w.connecting && !w.canJoin)
            compare(w.alertForTest().text, waits)
            compare(callBackend.callState, "connected", "the other call goes on")
            callBackend.callState = "ended"
            verify(w.canJoin)
            w.joinNow()
            compare(joined.count, 1)
            verify(!dialog.visible && w.connecting)
        }

        // A protected meeting's own alert comes once the other call is over,
        // before anything is joined.
        function test_the_meetings_alert_shows_once_the_call_is_over() {
            callBackend.callState = "connected"
            callBackend.prejoinInfoJson = ""
            w.openFor(url, "Weekly", "", "")
            w.alertType = "watermarkUnsupported"
            w.retryChecks("")
            compare(w.alertForTest().text, waits)
            callBackend.callState = ""
            verify(w.alertForTest().visible)
            verify(w.alertForTest().text.indexOf("watermark") >= 0, w.alertForTest().text)
            compare(joined.count, 0)
        }

        // Asked for the same meeting again, the page stays as it's set;
        // another meeting's, or a retry's, opens afresh.
        function test_a_page_open_for_the_meeting_stays_as_set() {
            w.openOnce(url, "Weekly")
            w.audio = "none"
            w.openOnce(url, "Again")
            compare(w.audio, "none")
            compare(w.subject, "Weekly")
            w.openOnce(url.replace("Zm9v", "YmFy"), "Other")
            compare(w.audio, "computer")
            compare(w.subject, "Other")
        }
    }
}
