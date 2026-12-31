// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Dialogs with a field to fill in, by keyboard alone (TASK-1419): Tab goes
// round through the field and every button, and a key presses them. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    /// What the captcha dialog asks of the call backend.
    QtObject {
        id: calls
        property string prejoinCaptchaJson: ""
        property var asked: []
        function fetchPrejoinCaptcha(kind) { asked = asked.concat([kind]) }
    }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.BreakoutTextDialog { id: roomName; title: "Rename room" }
    Ost.RenameMyselfDialog { id: myName; th: theme; core: backend }
    Ost.ReportDialog { id: report }
    Ost.ReportUserDialog { id: reportUser }
    Ost.CaptchaDialog { id: captcha; th: theme; calls: calls }

    SignalSpy { id: named; target: roomName; signalName: "confirmed" }
    SignalSpy { id: renamed; target: myName; signalName: "confirmed" }
    SignalSpy { id: solved; target: captcha; signalName: "submit" }

    KeyTestCase {
        id: t
        name: "FormDialogsKeys"
        property var dlg: null

        function type(text) { for (const c of text) keyClick(c) }
        function onField(name) { onStop(name); verify(focused() instanceof TextInput || focused() instanceof TextEdit, name + " is a field") }
        /// Tab from here goes through `names`, a "_" before a field's.
        function round(names) {
            for (const n of names) { keyClick(Qt.Key_Tab); if (n.startsWith("_")) onField(n.slice(1)); else on(n, "Tab") }
        }
        function back(names) {
            for (const n of names) { keyClick(Qt.Key_Backtab); if (n.startsWith("_")) onField(n.slice(1)); else on(n, "Shift+Tab") }
        }
        function shown(d) { dlg = d; tryVerify(() => d.opened) }
        function links() { return backend.mockCalls.filter(c => c[0] === "openExternal").map(c => c[1]) }

        function init() {
            guard()
            opener.forceActiveFocus()
            chatBackend.mockCalls = []
            backend.mockCalls = []
            calls.asked = []
            for (const s of [named, renamed, solved]) s.clear()
        }
        function cleanup() {
            guarded()
            dlg.close()
            tryVerify(() => !dlg.visible)
        }

        function test_a_rooms_name() {
            roomName.initial = "Room 1"
            roomName.show(); shown(roomName)
            onField("Rename room")
            round(["Cancel", "Close", "_Rename room"])
            keySequence(StandardKey.SelectAll)
            type("Blue")
            round(["Cancel", "Rename", "Close"])
            back(["Rename"])
            keyClick(Qt.Key_Space)
            compare(named.count, 1)
            compare(named.signalArguments[0][0], "Blue")
            verify(!roomName.opened)
        }
        function test_my_name() {
            myName.show("Test 1"); shown(myName)
            onField("Display name")
            round(["Cancel", "Save", "Close", "Learn more"])
            keyClick(Qt.Key_Return)
            compare(links(), ["https://aka.ms/edit-participant-name-documentation"])
            round(["_Display name", "Cancel"])
            back(["_Display name"])
            keyClick(Qt.Key_Return)
            compare(renamed.count, 1)
        }
        function test_report_a_message() {
            report.message = { id: "7", sender: "Test 4", sender_mri: "8:orgid:4", text: "Hello" }
            report.open(); shown(report)
            onField("Enter an explanation (optional)")
            type("odd")
            round(["Learn more", "Cancel", "Report"])
            keyClick(Qt.Key_Return)
            const sent = chatBackend.mockCalls.filter(c => c[0] === "reportMessage")
            compare(sent.length, 1)
            compare(sent[0][2], "odd")
            round(["Close", "_Enter an explanation (optional)"])
        }
        // The reasons are one stop: Tab chooses none, the arrows do.
        function test_report_a_person() {
            reportUser.show("8:orgid:4"); shown(reportUser)
            const words = reportUser.reasons.map(r => r.label), details = "_Include details about the offensive behavior"
            round(["Close", words[0]])
            compare(reportUser.reason, "", "reached, not chosen")
            round([details, "Privacy and cookies", "Cancel", "Close"])
            round([words[0]])
            keyClick(Qt.Key_Down); on(words[1])
            compare(reportUser.reason, reportUser.reasons[1].key)
            keyClick(Qt.Key_Up); on(words[0])
            compare(reportUser.reason, reportUser.reasons[0].key)
            round([details])
            type("x")
            back([words[0]])
            round([details, "Privacy and cookies", "Cancel", "Send"])
            keyClick(Qt.Key_Return)
            const sent = backend.mockCalls.filter(c => c[0] === "eventsRequest")
            compare(sent.length, 1)
            compare(JSON.parse(sent[0][3]).notes, "x", "Tab typed nothing")
        }
        function test_a_person_reported_again_starts_with_nothing_chosen() {
            reportUser.show("8:orgid:4"); shown(reportUser)
            round(["Close", reportUser.reasons[0].label])
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            compare(reportUser.reason, reportUser.reasons[2].key)
            reportUser.close(); tryVerify(() => !reportUser.visible)
            reportUser.show("8:orgid:4"); shown(reportUser)
            round(["Close", reportUser.reasons[0].label])
            compare(reportUser.reason, "")
            keyClick(Qt.Key_Space)
            compare(reportUser.reason, reportUser.reasons[0].key, "Space chooses it")
        }
        function test_the_captcha() {
            calls.prejoinCaptchaJson = JSON.stringify({ kind: "Audio", dataUrl: "data:audio/wav;base64,UklGRg==" })
            captcha.show("Audio"); shown(captcha)
            onField("Type what you hear")
            round(["Verify with an image instead"])
            keyClick(Qt.Key_Return)
            compare(calls.asked, ["Audio", "Visual"])
            round(["Refresh the Captcha challenge", "Close", "Play captcha audio", "_Type what you hear"])
            type("ab")
            round(["Verify with an image instead", "Submit the Captcha challenge"])
            keyClick(Qt.Key_Return)
            compare(solved.count, 1)
            compare(solved.signalArguments[0][0], "ab")
        }
    }
}
