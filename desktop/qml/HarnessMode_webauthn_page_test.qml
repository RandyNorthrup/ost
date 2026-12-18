// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --webauthn-page-test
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

    // --webauthn-page-test=<url> (issue #402): once signed in, <url> (e.g.
    // Microsoft's Security info) in a window on OST's shared web profile, so
    // it has OST's sign-in, with WebAuthDialog wired as on the sign-in.
    // Driven from outside over the debugging port (the page's own buttons);
    // with --webauthn-auto-pin-test the dialog answers the key's PIN. Logs
    // WEBPAGE lines (main-frame addresses, host and path only, and the
    // dialog's requests) and captures -page-<n>.png every 20 s; quits after
    // 15 minutes.
    Timer {
        id: webAuthPageTest
        readonly property string url: (Qt.application.arguments.find(a => a.startsWith("--webauthn-page-test=")) || "").slice(21)
        running: url.length > 0 && backend.signedIn
        interval: 1000; repeat: true
        property int t: 0
        property var win: null
        function where(u) { const m = /^https:\/\/([^/?#]+)([^?#]*)/.exec(String(u)); return m ? m[1] + m[2].slice(0, 80) : String(u).slice(0, 20) }
        property Component winComp: Component {
            Window {
                id: pageWin
                width: 1000; height: 720; visible: true
                title: "OST WebAuthn page test"
                property alias view: pageView
                property alias dialog: pageDialog
                WebEngineView {
                    id: pageView
                    anchors.fill: parent
                    onWebAuthUxRequested: request => { console.warn("WEBPAGE request", request.state, request.relyingPartyId); pageDialog.show(request) }
                    onNavigationRequested: r => { if (r.isMainFrame) console.warn("WEBPAGE nav", webAuthPageTest.where(r.url)) }
                    onLoadingChanged: info => { if (info.status === WebEngineView.LoadSucceededStatus) console.warn("WEBPAGE loaded", webAuthPageTest.where(info.url), String(pageView.title).slice(0, 60)) }
                }
                WebAuthDialog { id: pageDialog; th: theme; onCalled: m => console.warn("WEBPAGE call", m) }
            }
        }
        onTriggered: {
            t++
            if (t === 3) { win = winComp.createObject(null); win.view.profile = webAppsProfile.shared(); win.view.url = url; console.warn("WEBPAGE open", where(url)); return }
            if (win && t % 20 === 0) { const n = t / 20; win.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-page-" + n + ".png"))) }
            if (t > 900) { console.warn("WEBPAGE done"); Qt.quit() }
        }
    }
    ]
}
