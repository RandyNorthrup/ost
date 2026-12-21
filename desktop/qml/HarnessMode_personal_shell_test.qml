// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-shell-test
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

    // --personal-shell-test --shots=<dir> (TASK-0297): a personal account's
    // shell: each app on Teams free's bar (ps-<key>), the other-accounts
    // flyout (ps-hub), Settings and more (ps-more), Upgrade's Plans and
    // upgrades (ps-plans; the browser isn't opened), the Privacy, People
    // sub-pages (ps-sub-<name>) and Communities' Create a group chat
    // (ps-comm-create). Changes nothing; logs what it saw.
    Timer {
        running: Qt.application.arguments.indexOf("--personal-shell-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        readonly property var subs: [["privacy", "findMe"], ["privacy", "profile"], ["people", "tflBlocked"], ["people", "tflSync"]]
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const apps = rail.barEntries.map(e => e.key)
            const n = apps.length
            if (step === 0) console.warn("PS bar", JSON.stringify(rail.apps.map(a => a.key)), "upgrade", rail.upgradeForTest().visible, "personal", backend.personalAccount)
            if (step < 2 * n) {
                if (step % 2 === 0) rail.current = apps[step / 2]
                else shot("ps-" + apps[(step - 1) / 2])
            } else if (step === 2 * n) { rail.current = "chat"; mtmaHub.show() }
            else if (step === 2 * n + 1) { console.warn("PS hub", JSON.stringify(mtmaHub.simpleStateForTest())); shot("ps-hub") }
            else if (step === 2 * n + 2) { mtmaHub.hide(); titleBar.moreMenuForTest(true) }
            else if (step === 2 * n + 3) shot("ps-more")
            else if (step === 2 * n + 4) { titleBar.moreMenuForTest(false); rail.current = "settings"; needSettings().launchSection("plans") }
            else if (step === 2 * n + 5) { console.warn("PS pages", JSON.stringify(needSettings().pages.map(p => p.label)), "plans", needSettings().page); shot("ps-plans") }
            else if (step < 2 * n + 6 + 2 * subs.length) {
                const j = step - (2 * n + 6), i = Math.floor(j / 2)
                if (j % 2 === 0) needSettings().pageForTest(subs[i][0], subs[i][1])
                else shot("ps-sub-" + subs[i][1])
            } else if (step === 2 * n + 6 + 2 * subs.length) { console.warn("PS personal", JSON.stringify(JSON.parse(settingsBackend.settingsJson || "{}").personal || null).slice(0, 1500)); rail.current = "tfl-communities" }
            else if (step === 2 * n + 7 + 2 * subs.length) { if (tflCommunities.item) tflCommunities.item.openCreateForTest() }
            else if (step === 2 * n + 8 + 2 * subs.length) shot("ps-comm-create")
            step++
        }
    }
    ]
}
