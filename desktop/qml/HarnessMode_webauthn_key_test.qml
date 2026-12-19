// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --webauthn-key-test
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

    // --webauthn-key-test=<url> (issue #402): OST's WebAuthDialog driven
    // through a real CTAP2 security key (testpc1's virtual FIDO2 key,
    // test-infra tool #8) by a localhost page (navigator.credentials.create
    // and get, resident keys, user verification required), wired as the
    // sign-in's view. Steps: create with no PIN set (Set a PIN), create
    // again (the PIN), get with two accounts (PIN, then choose), three wrong
    // PINs (the tries left, then the soft block), a touch the key waits for
    // (FinishTokenCollection, touched from outside), and Cancel while the
    // key waits (the page gets NotAllowedError). "KEYTEST ctl <args>" lines
    // ask the run's script to change the key (fidokey.sh ctl), with time
    // to do it. Logs KEYTEST lines and captures -key-<step>.png.
    Timer {
        id: webAuthKeyTest
        readonly property string url: (Qt.application.arguments.find(a => a.startsWith("--webauthn-key-test=")) || "").slice(20)
        running: url.length > 0
        interval: 500; repeat: true
        property int t: 0
        property int i: 0
        property int waitedAt: 0
        property var win: null
        property var req: null
        readonly property var stateNames: ["NotStarted", "SelectAccount", "CollectPin", "FinishTokenCollection", "RequestFailed", "Cancelled", "Completed", "Discovery"]
        property var pageLines: []
        // A wrong PIN leaves the state at CollectPin: the next try waits
        // until the tries left change. Cancel comes a tick after the picture.
        property int lastRemaining: -99
        property int closeAt: 0
        readonly property var steps: [
            { ctl: "wipe" }, { ctl: "mode auto 800" },
            { js: "op('create','ann')" }, { want: "CollectPin", shot: "setpin", pin: "123456", confirm: "123456" }, { page: "created ann" },
            { js: "op('create','bo')" }, { want: "CollectPin", shot: "pin", pin: "123456" }, { page: "created bo" },
            { js: "op('get')" }, { want: "CollectPin", pin: "123456" }, { want: "SelectAccount", shot: "account", choose: "bo" }, { page: "got bo" },
            { js: "op('get')" }, { want: "CollectPin", pin: "000000" }, { want: "CollectPin", error: true, shot: "wrongpin", pin: "000000" },
            { want: "CollectPin", error: true, pin: "000000" }, { want: "RequestFailed", shot: "pinblock", close: true }, { page: "error NotAllowedError" },
            { ctl: "replug" }, { ctl: "mode manual" },
            { js: "op('get')" }, { want: "CollectPin", pin: "123456" }, { want: "FinishTokenCollection", shot: "touch" }, { ctl: "touch" },
            { want: "SelectAccount", choose: "ann" }, { page: "got ann" },
            { ctl: "mode deny" },
            { js: "op('get')" }, { want: "CollectPin", pin: "123456" }, { want: "FinishTokenCollection", shot: "cancel", close: true }, { page: "error NotAllowedError" },
            { ctl: "mode manual" }
        ]
        function log(a, b, c) { console.warn("KEYTEST", t, i, a, b === undefined ? "" : b, c === undefined ? "" : c) }
        function shot(n) { win.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-key-" + n + ".png"))) }
        function stateName() { return req ? stateNames[req.state] || String(req.state) : "none" }
        property Component winComp: Component {
            Window {
                id: keyWin
                width: 900; height: 640; visible: true
                title: "OST security key test"
                property alias view: keyView
                property alias dialog: keyDialog
                WebEngineView {
                    id: keyView
                    anchors.fill: parent
                    onWebAuthUxRequested: request => { webAuthKeyTest.req = request; webAuthKeyTest.log("request", webAuthKeyTest.stateNames[request.state], request.relyingPartyId); keyDialog.show(request) }
                    onJavaScriptConsoleMessage: (level, message) => { if (message.indexOf("KEYTEST page ") === 0) { webAuthKeyTest.pageLines = webAuthKeyTest.pageLines.concat([message.slice(13)]); console.warn(message) } }
                }
                WebAuthDialog { id: keyDialog; th: theme; onCalled: m => console.warn("KEYTEST call", m) }
            }
        }
        onTriggered: {
            t++
            if (t === 1) { win = winComp.createObject(null); win.view.url = url; return }
            if (t < 8) return
            if (closeAt > 0 && t >= closeAt) { closeAt = 0; log("cancel"); win.dialog.close(); return }
            if (t > 600) { log("timeout at step", i, JSON.stringify(steps[i])); Qt.quit(); return }
            if (i >= steps.length) { log("done"); Qt.quit(); return }
            const s = steps[i]
            if (s.ctl) {
                if (waitedAt === 0) { console.warn("KEYTEST ctl " + s.ctl); waitedAt = t; return }
                if (t - waitedAt < 4) return
                waitedAt = 0; i++; return
            }
            if (s.js) { pageLines = []; req = null; lastRemaining = -99; win.view.runJavaScript(s.js); log("page", s.js); i++; return }
            if (s.page) {
                if (pageLines.indexOf(s.page) >= 0) { log("page said", s.page); i++; return }
                return
            }
            if (s.want) {
                if (!req || !win.dialog.opened || stateName() !== s.want) return
                const pr = req.pinRequest
                if (s.want === "CollectPin" && !!s.error !== (pr.error !== 0)) return
                if (s.want === "CollectPin" && s.error && pr.remainingAttempts === lastRemaining) return
                if (waitedAt === 0) { waitedAt = t; return }
                if (t - waitedAt < 2) return
                waitedAt = 0
                log("state", s.want, s.want === "CollectPin" ? JSON.stringify({ reason: pr.reason, error: pr.error, minPinLength: pr.minPinLength, remainingAttempts: pr.remainingAttempts }) : "")
                log("dialog", win.dialog.title, win.dialog.stateName)
                if (s.shot) shot(s.shot)
                if (s.pin) { lastRemaining = pr.remainingAttempts; win.dialog.pinField.text = s.pin; if (s.confirm) win.dialog.confirmField.text = s.confirm; win.dialog.primary() }
                // (By name: the key lists its accounts in its own order.)
                if (s.choose !== undefined) { win.dialog.chosen = (req.userNames || []).indexOf(s.choose); log("accounts", JSON.stringify(req.userNames || [])); win.dialog.primary() }
                if (s.close) closeAt = t + 2
                i++
            }
        }
    }
    ]
}
