// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Use phone for audio by keyboard (PhoneAudioDialog.qml, TASK-0857): Tab and
// Shift+Tab go round in the open dialog, Enter or Space acts once, a view that
// changes keeps the focus in the dialog, and Esc or Close puts it back where
// it was. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend; Backends.settings = settingsBackend }
    Ost.Theme { id: theme }

    property string favorites: ""
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: n => JSON.stringify({ enabled: String(n).length > 3, display: String(n) }) }) }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: k => k === "phoneFavorites" ? top.favorites : "" }) }
    Component {
        id: hostC
        Item {
            width: 900; height: 700
            property alias before: beforeStop
            property alias dialog: phoneDialog
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.PhoneAudioDialog { id: phoneDialog; anchors.fill: parent }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "PhoneAudioDialogKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/); callBackend.mockCalls = []; backend.mockCalls = []; top.favorites = "" }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        readonly property var dial: ({ toll: "+1 555-0100", tollAria: "Toll number", tollFree: "+1 555-0101", tollFreeAria: "Toll-free number", localNumbersUrl: "https://example.com/n", conferenceText: "Conference ID: 000" })
        function phone(more) { return Object.assign({ available: true, dialIn: true, dialOut: true, dial: dial, state: "", number: "" }, more || {}) }
        function make(p) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.dialog.phone = p || phone()
            h.before.forceActiveFocus()
            h.dialog.open()
            waitForRendering(h.dialog)
            return h.dialog
        }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }
        function calls(name) { return callBackend.mockRec.calls.filter(c => c[0] === name).map(c => c.slice(1)) }
        function opened() { return backend.mockRec.calls.filter(c => c[0] === "openExternal").map(c => c[1]) }
        /// On the number box (its own line under it, no outline).
        function onBox() { compare(nameOf(focused()), "Enter phone number") }

        function test_call_me_round_and_esc() {
            const d = make()
            onBox()
            keyClick(Qt.Key_Tab)
            on("Dial in manually", "no number: Call me is no stop")
            keyClick(Qt.Key_Tab)
            on("Close", "round in the dialog")
            keyClick(Qt.Key_Backtab)
            on("Dial in manually")
            tabs(2)
            onBox()
            for (const k of [Qt.Key_5, Qt.Key_5, Qt.Key_5, Qt.Key_1]) keyClick(k)
            keyClick(Qt.Key_Tab)
            on("Call me")
            keyClick(Qt.Key_Space)
            compare(calls("callMeBack"), [["5551"]])
            // The call goes: its view replaces the box, the focus on the card.
            d.phone = phone({ state: "connecting", number: "5551" })
            compare(nameOf(focused()), "We are calling your phone")
            keyClick(Qt.Key_Return)
            compare(calls("callMeBack").length, 1)
            keyClick(Qt.Key_Tab)
            on("Close")
            d.phone = phone({ state: "connected", number: "5551" })
            keyClick(Qt.Key_Tab)
            on("Disconnect")
            keyClick(Qt.Key_Return)
            compare(calls("disconnectPhoneAudio").length, 1)
            verify(!d.showing)
            on("before")
        }
        function test_dial_in_and_back() {
            const d = make()
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(d.view, "dialIn")
            compare(focused().Accessible.role, Accessible.Dialog, "on the dialog itself")
            keyClick(Qt.Key_Return)
            compare(opened(), [], "another Enter dials nothing")
            keyClick(Qt.Key_Tab)
            on("Close")
            keyClick(Qt.Key_Tab)
            on("Toll number")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Tab)
            on("Toll-free number")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Tab)
            on("Get local numbers")
            keyClick(Qt.Key_Enter)
            compare(opened(), ["tel:+1 555-0100", "tel:+1 555-0101", "https://example.com/n"])
            keyClick(Qt.Key_Tab)
            on("Call me back")
            keyClick(Qt.Key_Space)
            compare(d.view, "callMe")
            onBox()
            keyClick(Qt.Key_Escape)
            verify(!d.showing)
            on("before")
        }
        function test_favorites_are_one_stop() {
            top.favorites = "+1 555-0110,+1 555-0111"
            make()
            keyClick(Qt.Key_Tab)
            on("+1 555-0110")
            keyClick(Qt.Key_Down)
            on("+1 555-0111")
            keyClick(Qt.Key_Tab)
            on("Dial in manually")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            compare(calls("callMeBack"), [["+1 555-0111"]])
        }
        function test_not_available_close() {
            const d = make({})
            compare(nameOf(focused()), "Phone audio isn't available")
            verify(!ringed(focused()))
            keyClick(Qt.Key_Tab)
            on("Close")
            keyClick(Qt.Key_Tab)
            on("Close")
            keyClick(Qt.Key_Space)
            verify(!d.showing)
            on("before")
        }
    }
}
