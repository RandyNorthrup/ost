// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --everyone-test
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

    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--everyone-test")) && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const st = step++
            const arg = Qt.application.arguments.find(a => a.startsWith("--everyone-test="))
            const name = arg ? arg.split("=").slice(1).join("=") : "OST large chat test"
            const c = conversation.composeForTest()
            if (st === 0) { const ch = chatList.chats.find(x => x.name === name); console.warn("EVERYONE chat", ch ? ch.id : "missing"); if (!ch) { Qt.quit(); return } rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            else if (st >= 1 && st < 6) { if (c.memberCount > 0) { console.warn("EVERYONE roster after", st, "s"); step = 6 } else if (st === 5) step = 1 + (waited++ < 40 ? 0 : 5) }
            else if (st === 6) { console.warn("EVERYONE members", c.memberCount, "others", c.everyoneOthers, "allowed", c.everyoneAllowed); conversation.focusCompose(); everyoneTyper.typeText("@Everyone") }
            else if (st === 9) window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/everyone-picker.png"))
            else if (st === 10) { everyoneTyper.typeText("\n") }
            else if (st === 11) { console.warn("EVERYONE banner", JSON.stringify(c.bannerText), "danger", c.bannerDanger, "compose", c.formattedText()); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/everyone-banner.png")) }
            else if (st === 15) { console.warn("EVERYONE after 3 s", JSON.stringify(c.bannerText)); c.clear() }
            else if (st > 16) Qt.quit()
        }
    }
    ]
}
