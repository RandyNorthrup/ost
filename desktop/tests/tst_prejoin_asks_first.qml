// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A meeting that called us in and asks before it lets anyone in (its
// pre-meeting consent, a CAPTCHA; Codex on #1131): its call isn't answered,
// its pre-join opens and asks at once, as Main.qml's onJoinChecksAsked opens
// it. Agreed: joined once, with the answer. Declined, closed or cancelled:
// nothing is joined and nothing said. The real PreJoin with its backends'
// stand-ins. Offscreen (tools/ci/qml-tests.sh).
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
        id: test
        name: "PreJoinAsksFirst"
        when: windowShown

        readonly property string url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_Zm9v%40thread.v2/0"
        property var w: null

        function initTestCase() {
            callBackend.mockReturns = ({ videoDevices: "{}", roomDevices: "[]", audioDevices: "{}", setCameraPreview: true, inMeetingElsewhere: false, networkOnline: true })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PreJoin.qml"))
            compare(c.status, Component.Ready, c.errorString())
            w = c.createObject(top, { width: 1200, height: 800 })
            verify(w)
            joined.target = w
        }
        function cleanupTestCase() { joined.target = null; w.destroy() }
        function init() { callBackend.callState = ""; callBackend.prejoinInfoJson = ""; callBackend.mockCalls = []; joined.clear() }
        function cleanup() { w.close() }

        // As Main.qml's onJoinChecksAsked, then the preheat's answer.
        function asked(reason, checks) {
            w.openFor(url, "Weekly", "", "")
            w.titleFromDetails = true
            w.retryChecks(reason)
            callBackend.prejoinInfoJson = JSON.stringify({ title: "Weekly sync", checks: checks || {} })
            tryCompare(w, "subject", "Weekly sync")
        }
        function dialog() { return w.consentDialogForTest() }
        function answers() { return callBackend.mockCalls.filter(c => c[0] === "setPrejoinAnswers").map(c => c.slice(1)) }

        function test_agreed_is_joined_once() {
            asked("consentRequired", { consent: true, consentTitle: "House rules", consentContent: "Be kind." })
            tryVerify(() => dialog().visible, 3000, "asked at once")
            compare(dialog().title, "House rules")
            compare(dialog().content, "Be kind.")
            compare(joined.count, 0)
            dialog().accept()
            tryCompare(joined, "count", 1)
            compare(answers(), [["", true]])
            wait(50)
            compare(joined.count, 1)
        }

        function test_declined_or_closed_joins_nothing() {
            asked("consentRequired", { consent: true, consentTitle: "House rules", consentContent: "Be kind." })
            tryVerify(() => dialog().visible)
            dialog().close()
            tryVerify(() => !dialog().visible)
            compare(joined.count, 0)
            compare(answers(), [])
            verify(w.visible, "the pre-join stays")
            // Join now asks again.
            w.joinNow()
            tryVerify(() => dialog().visible)
            dialog().close()
            w.cancel()
            tryVerify(() => !w.visible)
            compare(joined.count, 0)
            compare(answers(), [])
        }

        // The details never say so (or never come): it still asks.
        function test_the_reason_alone_asks() {
            asked("consentRequired", {})
            tryVerify(() => dialog().visible)
            dialog().close()
            w.joinNow()
            tryVerify(() => dialog().visible)
            compare(joined.count, 0)
        }

        function test_a_captcha_is_asked_before_joining() {
            asked("captchaRequired", {})
            verify(w.captchaRequired && !w.captchaAnswered)
            verify(!dialog().visible)
            w.joinNow()
            wait(50)
            compare(joined.count, 0)
            w.cancel()
            compare(joined.count, 0)
        }
    }
}
