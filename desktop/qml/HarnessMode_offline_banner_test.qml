// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --offline-banner-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --offline-banner-test with --shots=<dir> (TASK-0633): Teams' offline
    // banner as the network state shows it, then cleared (OFFLINE lines,
    // offline-*.png). The machine's network is untouched: the backend's
    // networkOffline is what NetworkManager's state sets.
    Timer {
        running: Qt.application.arguments.indexOf("--offline-banner-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        onTriggered: {
            var st = step++
            var dir = ((Qt.application.arguments.find(function (a) { return a.startsWith("--shots=") }) || "--shots=/tmp/shell").slice(8)) + "/"
            var shot = function (n) { window.contentItem.grabToImage(function (r) { r.saveToFile(dir + "offline-" + n + ".png") }) }
            var log = function () { console.warn("OFFLINE", Array.prototype.slice.call(arguments).map(function (x) { return typeof x === "string" ? x : JSON.stringify(x) }).join(" ")) }
            if (st === 0) { rail.current = "chat"; log("before", appBanner.kind) }
            else if (st === 1) backend.networkOffline = true
            else if (st === 2) { log("offline", appBanner.kind, appBanner.height, bannerText.text); shot("on") }
            else if (st === 3) backend.networkOffline = false
            else if (st === 4) { log("online", appBanner.kind, appBanner.height); shot("off") }
            else { log("done"); Qt.quit() }
        }
    }
    ]
}
