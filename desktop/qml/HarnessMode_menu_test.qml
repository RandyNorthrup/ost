// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --menu-test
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

    // --menu-test: Settings and more as Teams': the menu (MENU lines with
    // each row's place), Zoom in twice then reset, Get the mobile app,
    // Unlock Teams Premium (when offered), Downloads and Cast (searching,
    // then after 20 s nothing found). Pictures in /tmp/act.
    Timer {
        running: Qt.application.arguments.indexOf("--menu-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/menu-" + n + ".png"))
            if (st === 1) {
                const m = titleBar.moreMenuForTest(true)
                const rows = []
                const walk = it => { for (var i = 0; i < it.children.length; i++) { var c = it.children[i]; if (!c.visible) continue; if (c.label !== undefined && c.label) { var p = c.mapToItem(m, 0, 0); rows.push([c.label, Math.round(p.y * 100) / 100, Math.round(c.height * 100) / 100]) } walk(c) } }
                walk(m)
                const mp = m.mapToItem(null, 0, 0)
                console.warn("MENU box", Math.round(mp.x * 100) / 100, Math.round(mp.y * 100) / 100, m.width, m.height, "premium", backend.premiumJson, "rows", JSON.stringify(rows))
            }
            else if (st === 2) shot("open")
            else if (st === 3) { window.zoomIn(); window.zoomIn() }
            else if (st === 4) { console.warn("MENU zoom", window.zoomPercent, window.contentItem.scale, window.contentItem.width); shot("zoom110") }
            else if (st === 5) { window.zoomReset(); titleBar.moreMenuForTest(false); needMobileAppDialog().open() }
            else if (st === 6) shot("mobile")
            else if (st === 7) { needMobileAppDialog().close(); needPremiumDialog().openFor("offer") }
            else if (st === 8) shot("premium")
            else if (st === 9) { needPremiumDialog().close(); downloadsFlyout.open() }
            else if (st === 10) { console.warn("MENU downloads", filesBackend.downloadsJson); shot("downloads") }
            else if (st === 11) { downloadsFlyout.close(); castWindow.start() }
            else if (st === 12) castWindow.contentItem.grabToImage(r => r.saveToFile("/tmp/act/menu-cast.png"))
            else if (st === 27) { console.warn("MENU cast after 20 s, searching", castWindow.searching); castWindow.contentItem.grabToImage(r => r.saveToFile("/tmp/act/menu-cast-none.png")) }
            else if (st > 28) Qt.quit()
        }
    }
    ]
}
