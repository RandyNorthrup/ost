// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --webauthn-live-test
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

    // --webauthn-live-test=<url> (issue #402, TASK-0723): a page asking for a
    // passkey (navigator.credentials.get) in a web view wired as the
    // sign-in's: Qt's own request opens WebAuthDialog; Cancel then has to
    // reject the page's request, so a page like Microsoft's can fall back.
    // (Qt hands its request over only at the first state after it starts:
    // an account to choose, a PIN, a touch or a failure, so only with a
    // security key in.) Logs WEBAUTHN-LIVE lines and captures
    // -webauthn-live.png.
    Timer {
        id: webAuthLiveTest
        readonly property string url: (Qt.application.arguments.find(a => a.startsWith("--webauthn-live-test=")) || "").slice(21)
        running: url.length > 0
        interval: 1000; repeat: true
        property int t: 0
        property var win: null
        property int requestedAt: -1
        function log(a, b, c) { console.warn("WEBAUTHN-LIVE", t, a, b === undefined ? "" : b, c === undefined ? "" : c) }
        // The sign-in's wiring (SignIn.qml): the view's request opens the dialog.
        property Component winComp: Component {
            Window {
                id: liveWin
                width: 900; height: 640; visible: true
                title: "OST WebAuthn test"
                property alias view: liveView
                property alias dialog: liveDialog
                property int requests: 0
                WebEngineView {
                    id: liveView
                    anchors.fill: parent
                    onWebAuthUxRequested: request => { liveWin.requests++; console.warn("WEBAUTHN-LIVE request", request.state, request.relyingPartyId); liveDialog.show(request) }
                    onJavaScriptConsoleMessage: (level, message, line, source) => console.warn("WEBAUTHN-LIVE page", message)
                }
                WebAuthDialog { id: liveDialog; th: theme; onCalled: m => console.warn("WEBAUTHN-LIVE call", m) }
            }
        }
        onTriggered: {
            t++
            if (t === 1) {
                win = winComp.createObject(null)
                win.view.url = url
                return
            }
            if (requestedAt < 0 && win.requests > 0) { requestedAt = t; log("dialog", win.dialog.opened, win.dialog.stateName, win.dialog.title) }
            else if (requestedAt > 0 && t === requestedAt + 2) win.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-webauthn-live.png")))
            else if (requestedAt > 0 && t === requestedAt + 4) { log("cancel"); win.dialog.close() }
            else if (requestedAt > 0 && t === requestedAt + 8) { log("after", win.dialog.opened, win.dialog.stateName); Qt.quit() }
            else if (requestedAt < 0 && t === 60) { log("no request in 60 s"); Qt.quit() }
        }
    }
    ]
}
