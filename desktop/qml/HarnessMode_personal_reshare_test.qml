// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-reshare-test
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

    // --personal-reshare-test=<chat name> --personal-reshare=<path> (TASK-0394,
    // a personal account): the file (whose name is already in your chat
    // files) attached in the compose box: Teams free's "Uploading a copy
    // because a file with the same name is shared in a Teams chat." banner
    // with the copy's name on the chip, the older file's hover card, then
    // Reshare older file instead (the older file's name on the chip and
    // its "reshare:" line); --reshare-send sends it, else the chip is
    // removed. Logs RESHARE lines.
    Timer {
        readonly property var args: Qt.application.arguments
        readonly property string who: (args.find(a => a.startsWith("--personal-reshare-test=")) || "").slice(24)
        readonly property string path: (args.find(a => a.startsWith("--personal-reshare=")) || "").slice(19)
        running: who.length > 0 && path.length > 0 && backend.signedIn && chatList.chats.some(c => c.name === who)
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const v = conversation
            const c = v.composeForTest()
            const cap = tag => (window.contentItem.parent || window.contentItem).grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("RESHARE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step) {
            case 0: { const ch = chatList.chats.find(x => x.name === who); chatBackend.selectChat(ch.id, ch.name); break }
            case 2: v.attachForTest([path]); break
            case 3: { const st = v.fileConflictForTest(); if (!st.path && waited++ < 12) return; waited = 0; log("conflict", st); log("banner", c.conflictBannerForTest()); log("chips", v.fileLabels); cap("banner"); break }
            case 4: c.showOlderCardForTest(true); break
            case 5: log("card", c.conflictBannerForTest().card); cap("older-card"); break
            case 6: c.showOlderCardForTest(false); v.reshareForTest(); break
            case 7: log("reshared", v.fileConflictForTest()); log("banner after", c.conflictBannerForTest().shown); log("chips", v.fileLabels); cap("reshared"); break
            case 8: if (args.indexOf("--reshare-send") < 0) { v.clearFiles(); step = 12; return } v.sendForTest(); break
            case 9: if (backend.busy && waited++ < 30) return; waited = 0; log("sent; status", backend.statusText); break
            case 11: log("last files", (v.messages[v.messages.length - 1] || {}).files); cap("sent"); break
            case 13: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
