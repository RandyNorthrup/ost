// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --hovercard-test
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

    // --hovercard-test: in the 1:1 chat with OST Test 2, the title hovered
    // (the compact card opens ~640 ms later), captured, left (it closes
    // 500 ms later), then hovered again and Profile › (the full card).
    Timer {
        running: Qt.application.arguments.indexOf("--hovercard-test") >= 0 && chatList.chats.length > 1
        interval: 1500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (tag, x) => console.warn("HOVERCARD", tag, JSON.stringify(x))
            if (step === 0) { const ch = chatList.chats.find(c => c.name === "OST Test 2"); if (!ch) { log("no chat", ""); Qt.quit(); return } chatBackend.selectChat(ch.id, ch.name) }
            else if (step === 2) conversation.hoverTitleForTest(true)
            else if (step === 3) log("open after 1.5 s", hoverCard.opened)
            else if (step === 4) {
                // Wait (up to 15 s) for the card's data, org chart included.
                if (hoverCard.card.loading && (waited = (waited || 0) + 1) < 10) return
                log("card", { name: hoverCard.displayName, loaded: hoverCard.card.displayName || "", loading: !!hoverCard.card.loading, error: hoverCard.card.error || "", availability: hoverCard.availability, mail: hoverCard.card.mail || "", x: hoverCard.x, y: hoverCard.y, h: hoverCard.height, directs: hoverCard.directs.map(d => d.name), hasOrg: hoverCard.hasOrg })
                cap("card")
            }
            else if (step === 5) conversation.hoverTitleForTest(false)
            else if (step === 6) log("open after leaving", hoverCard.opened)
            else if (step === 7) conversation.hoverTitleForTest(true)
            else if (step === 9) { hoverCard.full("profile"); }
            else if (step === 10) { log("full card", { open: needProfileCard().opened, tab: needProfileCard().tab }); cap("full"); needProfileCard().close() }
            else if (step === 11) Qt.quit()
            step++
        }
    }
    ]
}
