// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --webauthn-dialog-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
import QtWebEngine
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --webauthn-dialog-test (issue #402, TASK-0723): WebAuthDialog driven
    // through every state by a stand-in with Qt's WebAuthn request API
    // (QWebEngineWebAuthUxRequest: state, userNames, relyingPartyId,
    // pinRequest, requestFailureReason, cancel, retry, setSelectedAccount,
    // setPin). Logs WEBAUTHN lines (what it shows, the calls it makes) and
    // captures -webauthn-<state>.png.
    Timer {
        id: webAuthDialogTest
        running: Qt.application.arguments.indexOf("--webauthn-dialog-test") >= 0
        interval: 600; repeat: true
        property int step: 0
        property var dlg: null
        property var fake: null
        function log(a, b, c, d) { console.warn("WEBAUTHN", step, a, b === undefined ? "" : b, c === undefined ? "" : c, d === undefined ? "" : d) }
        // (`then`, if given, runs once the picture is saved: a state changed
        // in the same step would otherwise be what the picture shows.)
        function shot(n, then) { window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-webauthn-" + n + ".png")); if (then) then() }) }
        function shown() { log("shows", JSON.stringify({ open: dlg.opened, title: dlg.title, body: dlg.body, error: dlg.errorText, primary: dlg.primaryText, primaryOn: dlg.primaryOn })) }
        function go(s) { fake.state = s }
        // The item with the keyboard focus: an account row by its account,
        // a button by its screen-reader name.
        function who(it) { return !it ? "none" : it.modelData !== undefined ? "account " + it.modelData : it.Accessible.name }
        // Tab's next stop from the focused item (its focus chain), focused.
        function tab() { const next = window.activeFocusItem.nextItemInFocusChain(true); next.forceActiveFocus(); log("tab", who(next)) }
        readonly property var st: WebEngineWebAuthUxRequest.WebAuthUxState
        onTriggered: {
            step++
            const S = st
            const R = WebEngineWebAuthUxRequest.PinEntryReason
            const E = WebEngineWebAuthUxRequest.PinEntryError
            const F = WebEngineWebAuthUxRequest.RequestFailureReason
            switch (step) {
            case 1:
                fake = Qt.createQmlObject('import QtQuick; QtObject { property int state; property var userNames: []; property string relyingPartyId: "login.microsoft.com"; '
                    + 'property var pinRequest: ({}); property int requestFailureReason; property var calls: []; property int cancelledState; property int retryState; '
                    + 'function cancel() { calls.push("cancel"); state = cancelledState } function retry() { calls.push("retry"); state = retryState } '
                    + 'function setSelectedAccount(n) { calls.push("setSelectedAccount " + n) } function setPin(p) { calls.push("setPin " + p.length) } }', window, "webAuthStandIn")
                fake.cancelledState = S.Cancelled; fake.retryState = S.NotStarted
                // (As on the sign-in: with "Use a passkey from your browser
                // or password manager", TASK-0774.)
                dlg = Qt.createComponent("WebAuthDialog.qml").createObject(window.contentItem, { th: theme, offerBrowser: true })
                dlg.called.connect(m => log("call", m))
                dlg.browserChosen.connect(() => log("browser chosen"))
                // As Qt 6.12 hands it over: at its start, in Discovery (7).
                fake.state = 7
                dlg.show(fake)
                break
            case 2: shown(); log("state", dlg.stateName, "focus", who(window.activeFocusItem)); shot("insert", () => go(S.FinishTokenCollection)); break
            case 3: shown(); shot("touch", () => { fake.userNames = ["ann@contoso.com", "bo@contoso.com"]; go(S.SelectAccount) }); break
            case 4:
                // The keyboard's way through: the first account has the
                // focus; Tab reaches the second (chosen, as Space does there),
                // then Cancel, then Continue (pressed, as Return does).
                shown(); shot("account"); log("focus", who(window.activeFocusItem))
                tab(); dlg.chosen = 1; log("chosen", dlg.chosen)
                tab(); tab(); dlg.primary(); log("calls", JSON.stringify(fake.calls))
                break
            case 5:
                fake.pinRequest = { reason: R.Challenge, error: E.WrongPin, minPinLength: 4, remainingAttempts: 3 }
                go(S.CollectPin)
                break
            case 6: shown(); shot("pin"); dlg.pinField.text = "12"; dlg.primary(); shown(); dlg.pinField.text = "1234"; dlg.primary(); log("calls", JSON.stringify(fake.calls)); break
            case 7:
                fake.pinRequest = { reason: R.Set, error: E.NoError, minPinLength: 6, remainingAttempts: -1 }
                go(S.FinishTokenCollection); go(S.CollectPin)
                break
            case 8: dlg.pinField.text = "123456"; dlg.confirmField.text = "123457"; dlg.primary(); shown(); shot("newpin"); dlg.confirmField.text = "123456"; dlg.primary(); log("calls", JSON.stringify(fake.calls)); break
            case 9: fake.requestFailureReason = F.Timeout; go(S.RequestFailed); break
            case 10: shown(); log("focus", who(window.activeFocusItem)); shot("failed"); dlg.primary(); log("after retry", dlg.stateName, dlg.opened); break
            case 11: fake.requestFailureReason = F.HardPinBlock; go(S.RequestFailed); break
            case 12: shown(); shot("locked"); break
            case 13: dlg.close(); break
            case 14: log("after cancel", dlg.stateName, dlg.opened, JSON.stringify(fake.calls)); fake.calls = []; go(S.SelectAccount); dlg.show(fake); break
            case 15: go(S.Completed); break
            case 16: log("after completed", dlg.stateName, dlg.opened, JSON.stringify(fake.calls)); break
            // The browser's way (TASK-0774): the request is cancelled and
            // the sign-in in the browser starts.
            case 17: fake.calls = []; fake.state = 7; dlg.show(fake); break
            case 18: shown(); dlg.useBrowser(); log("after browser", dlg.stateName, dlg.opened, JSON.stringify(fake.calls)); break
            default: log("done"); stop(); Qt.quit()
            }
        }
    }
    ]
}
