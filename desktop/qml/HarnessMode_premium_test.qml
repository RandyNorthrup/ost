// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --premium-test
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

    // --premium-test: Teams Premium as it stands for the account (PREMIUM
    // line with the mode and days left), the title bar's button, then each
    // page of the Premium dialog in turn (offer, pending, active, home,
    // licensed, ended, benefits scrolled half way, cancel). Pictures in /tmp/act.
    Timer {
        running: Qt.application.arguments.indexOf("--premium-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        readonly property var pages: ["offer", "pending", "active", "home", "licensed", "ended", "benefits", "cancel"]
        onTriggered: {
            const st = step++
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/premium-" + n + ".png"))
            if (st === 2) { console.warn("PREMIUM", backend.premiumJson, "pill", titleBar.premiumPill, "menu", titleBar.premiumMenu, "benefitsRow", titleBar.premiumBenefitsRow, "days", titleBar.premiumDaysLeft); shot("titlebar") }
            else if (st === 3) titleBar.moreMenuForTest(true)
            else if (st === 4) shot("menu")
            else if (st >= 5 && st < 5 + pages.length * 2) {
                const i = Math.floor((st - 5) / 2), pg = pages[i]
                if ((st - 5) % 2 === 0) { titleBar.moreMenuForTest(false); if (pg === "benefits") needPremiumDialog().backTo = needPremiumDialog().st.mode === "ended" ? "ended" : "home"; needPremiumDialog().page = pg; if (!needPremiumDialog().opened) needPremiumDialog().open() }
                else { if (pg === "benefits") void needPremiumDialog().contentItem.parent; shot(pg) }
            }
            else if (st > 5 + pages.length * 2) { needPremiumDialog().close(); Qt.quit() }
        }
    }
    ]
}
