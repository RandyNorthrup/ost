// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --web-window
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

    // --web-window=<https url>: that page in a window of its own, in the
    // web profile every embedded page shares (signed in as the account's
    // apps are), for setting up test services by hand or over
    // QTWEBENGINE_REMOTE_DEBUGGING; WEBWINDOW lines with its address and
    // title as they change.
    Loader {
        readonly property string url: (Qt.application.arguments.find(a => a.startsWith("--web-window=")) || "").slice(13)
        active: url.indexOf("https://") === 0 && backend.signedIn
        // (In the window, as in Main.qml: the main window is its window's
        // transient parent.)
        parent: window.contentItem
        sourceComponent: Window {
            width: 1200; height: 900; visible: true
            title: webWindowView.title
            WebEngineView {
                id: webWindowView
                anchors.fill: parent
                Component.onCompleted: { profile = webAppsProfile.shared(); url = Qt.application.arguments.find(a => a.startsWith("--web-window=")).slice(13) }
                onUrlChanged: console.warn("WEBWINDOW url", String(url).split("?")[0])
                onTitleChanged: console.warn("WEBWINDOW title", title)
                onNewWindowRequested: req => { url = req.requestedUrl }
            }
        }
    }
    ]
}
