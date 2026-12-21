// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --setj-hub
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

    // --setj-hub --shots=<dir> (TASK-0244 AC1): with another account on
    // this device, opens "Activity in other accounts and orgs", the Unread
    // pill, Filter (and Orgs), Account settings (Switch); then picks the
    // first chat, which the other account's window opens (its log says
    // "another account's hub opened a chat here"). SETJHUB lines; pictures
    // sj-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--setj-hub") >= 0 && backend.signedIn && window.otherAccounts.length > 0
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "sj-" + n + ".png"))
            const log = tag => console.warn("SETJHUB", tag, JSON.stringify(mtmaHub.stateForTest()))
            switch (step) {
            case 1: log("tile"); shot("tile"); mtmaHub.show(); break
            case 2: log("open"); shot("hub"); mtmaHub.pill = "unread"; break
            case 3: log("unread"); shot("hub-unread"); mtmaHub.pill = ""; mtmaHub.filterForTest(); break
            case 4: shot("hub-filter"); mtmaHub.orgsForTest(); break
            case 5: shot("hub-orgs"); mtmaHub.closeMenusForTest(); mtmaHub.orgMenuForTest(); break
            case 6: shot("hub-account"); mtmaHub.closeMenusForTest(); break
            case 7: console.warn("SETJHUB picked", mtmaHub.pickFirstChatForTest()); break
            case 9: log("after pick"); Qt.quit(); break
            }
            step++
        }
    }
    ]
}
