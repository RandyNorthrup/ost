// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --files-cleanup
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

    // --files-cleanup=<name>|<name>…: delete these from My files and OST
    // Test Team's "OST test channel" folder, then purge them from your
    // OneDrive's recycle bin (a run's leftovers; FILESCLEAN logs).
    Timer {
        property var names: (Qt.application.arguments.find(a => a.startsWith("--files-cleanup=")) || "").slice("--files-cleanup=".length).split("|").filter(n => !!n)
        running: names.length > 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const od = needOneDrive()
            const log = (...a) => console.warn("FILESCLEAN", ...a)
            if (step === 0) { rail.current = "onedrive"; od.open("myfiles") }
            else if (step === 2) { const hit = names.filter(n => od.items.some(i => i.name === n)); log("myfiles", JSON.stringify(hit)); for (const n of hit) od.deleteForTest(n) }
            else if (step === 5) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team && (team.channels || []).find(c => c.name === "OST test channel")
                if (ch) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            }
            else if (step === 7) conversation.tab = "Shared"
            else if (step === 10) { const c = conversation.channelFilesForTest(); const hit = names.filter(n => c.items.some(i => i.name === n)); log("channel", JSON.stringify(hit)); for (const n of hit) c.deleteForTest(n) }
            else if (step === 14) { const c = conversation.channelFilesForTest(); log("channel left", JSON.stringify(names.filter(n => c.items.some(i => i.name === n)))); rail.current = "onedrive"; od.open("myfiles") }
            else if (step === 16) { log("myfiles left", JSON.stringify(names.filter(n => od.items.some(i => i.name === n)))); od.open("recycle") }
            else if (step === 18) { const gone = od.deleted.filter(i => names.indexOf(i.name) >= 0); log("purging", JSON.stringify(gone.map(i => i.name))); if (gone.length) filesBackend.drivePurge(gone.map(i => i.id).join(",")) }
            else if (step === 21) od.open("recycle")
            else if (step === 23) { log("recycle left", JSON.stringify(od.deleted.filter(i => names.indexOf(i.name) >= 0).map(i => i.name))); Qt.quit() }
            step++
        }
    }
    ]
}
