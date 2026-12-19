// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --presence-watch-test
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

    // --presence-watch-test[=<seconds>] --shots=<dir> (TASK-0607): log your
    // status as the title bar words it whenever it changes (pushed or
    // polled), with the profile flyout captured (pw-<n>.png), and every
    // banner OST raises (PW banner <json>, captured as pw-banner-<n>.png);
    // quits after <seconds> (default 600). --presence-watch-picture opens
    // the flyout's Change your profile picture dialog first (pw-picture.png).
    Timer {
        id: presenceWatch
        running: Qt.application.arguments.some(a => a.startsWith("--presence-watch-test")) && backend.signedIn && backend.userMail.length > 0
        interval: 1000; repeat: true
        property int ticks: 0
        property int n: 0
        property string last: ""
        property int flyoutAt: -1
        readonly property string dir: (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
        function shot(name) { window.contentItem.grabToImage(r => r.saveToFile(dir + name + ".png")) }
        onTriggered: {
            ticks++
            const limit = parseInt((Qt.application.arguments.find(a => a.startsWith("--presence-watch-test=")) || "").slice(22)) || 600
            if (ticks >= limit) { console.warn("PW done"); Qt.quit(); return }
            // --presence-watch-picture[=<file>]: the dialog (pw-picture), and
            // with a file, that picture chosen and saved (pw-picture-saved).
            const pic = Qt.application.arguments.find(a => a.startsWith("--presence-watch-picture"))
            const file = pic ? pic.slice(25) : ""
            if (pic && ticks === 3) { titleBar.pauseForTest("picture"); return }
            if (pic && ticks === 5) { shot("pw-picture"); if (file) titleBar.pictureDialogForTest().choose("file://" + file); else titleBar.pauseForTest("close"); return }
            if (pic && file && ticks === 8) { shot("pw-picture-chosen"); titleBar.pictureDialogForTest().save(); return }
            if (pic && file && ticks === 14) { console.warn("PW picture", JSON.stringify(titleBar.pictureDialogForTest().stateForTest())); shot("pw-picture-saved"); titleBar.pauseForTest("close"); return }
            if (pic && ticks < 15) return
            // (Its last active time changes every poll: not a change here.)
            const info = Object.assign({}, titleBar.presenceInfo); delete info.lastActive
            const now = JSON.stringify({ label: titleBar.selfLabel, presence: titleBar.presence, info: info, tray: window.trayStatusLabel() })
            // The flyout stays open 10 s (for a screen capture beside Teams').
            if (flyoutAt === ticks) shot("pw-" + n)
            if (flyoutAt > 0 && ticks === flyoutAt + 9) { titleBar.pauseForTest("close"); flyoutAt = -1 }
            if (now !== last) {
                last = now; n++
                console.warn("PW", n, new Date().toISOString(), now)
                titleBar.pauseForTest("flyout"); flyoutAt = ticks + 1
            }
        }
        property int bannerN: 0
        property var bannerConn: Connections {
            target: presenceWatch.running ? backend : null
            function onBannerRequested(json) {
                const k = ++presenceWatch.bannerN
                console.warn("PW banner", k, new Date().toISOString(), json)
                presenceWatch.bannerShot.k = k; presenceWatch.bannerShot.restart()
            }
        }
        property var bannerShot: Timer {
            property int k: 0
            interval: 1200
            onTriggered: banners.contentItem.grabToImage(r => r.saveToFile(presenceWatch.dir + "pw-banner-" + k + ".png"))
        }
    }
    ]
}
