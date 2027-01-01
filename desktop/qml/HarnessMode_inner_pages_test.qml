// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --inner-pages-test
//
// A test-harness mode (TASK-0866). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has one of
// the flags above ("always": in every harness run), in its own context:
// harness.<name>, HarnessTimers.qml's ids and Main.qml's (window,
// backend, ...) are in scope here. tools/harness/harness_modes.py check
// keeps that line in step with the blocks' own running conditions.

import QtQuick
import QtWebEngine
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --inner-pages-test=<url>|<url>... (issue #402): once signed in, each
    // https page in a web view on OST's shared web profile (as an embedded
    // page loads), for 20 s: INNERPAGE lines with each main-frame address
    // (host and path, no query), whether Microsoft's sign-in came up, the
    // title, and -inner-<n>.png.
    Timer {
        id: innerPagesTest
        readonly property string list: (Qt.application.arguments.find(a => a.startsWith("--inner-pages-test=")) || "").slice(19)
        readonly property var urls: list.split("|").filter(u => /^https:\/\//.test(u))
        running: list.length > 0 && backend.signedIn
        interval: 20000; repeat: true
        property int i: -1
        property var view: null
        property bool sawSignIn: false
        function where(u) { const m = /^https:\/\/([^/?#]+)([^?#]*)/.exec(String(u)); return m ? m[1] + m[2].slice(0, 80) : String(u).slice(0, 20) }
        // Main-frame sign-ins are what the user sees as Microsoft's page; a
        // frame's (an MSAL app's silent sign-in) is logged too.
        property int frameSignIns: 0
        function nav(u, main) {
            const login = /^https:\/\/login\.(microsoftonline|microsoft)\.com\//.test(String(u))
            if (main) {
                console.warn("INNERPAGE nav", where(u))
                if (login) sawSignIn = true
            } else if (login) {
                frameSignIns++
                console.warn("INNERPAGE frame-signin", where(u))
            }
        }
        property Component page: Component {
            WebEngineView {
                anchors.fill: parent
                z: 100
                onNavigationRequested: r => innerPagesTest.nav(r.url, r.isMainFrame)
            }
        }
        function next() {
            i++
            if (i >= urls.length) { console.warn("INNERPAGE done"); stop(); Qt.quit(); return }
            sawSignIn = false; frameSignIns = 0
            view = page.createObject(window.contentItem, { profile: webAppsProfile.shared() })
            console.warn("INNERPAGE", i, "open", where(urls[i]))
            view.url = urls[i]
            start()
        }
        onTriggered: {
            if (!view) { next(); return }
            stop()
            console.warn("INNERPAGE", i, "end", where(view.url), "signin", sawSignIn, "frame-signins", frameSignIns, "title", String(view.title).slice(0, 60))
            const n = i, v = view
            // The picture first, then the view goes (and the next page).
            window.contentItem.grabToImage(r => {
                r.saveToFile(window.shotPath.replace(".png", "-inner-" + n + ".png"))
                v.destroy(); innerPagesTest.view = null
                innerPagesTest.next()
            })
        }
    }
    ]
}
