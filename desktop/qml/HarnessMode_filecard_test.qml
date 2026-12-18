// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --filecard-test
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

    // --filecard-test: in OST Test Team > OST layout test, OST TEST 121's
    // file card (Teams' head, location and preview; hovered), its ··· menu,
    // Copy link ("Link copied") and Share this file. --filecard-live also
    // adds the file to OneDrive Favorites, reads the menu (Unfavorite) and
    // takes it off again, then Undo and off once more: it ends as it began.
    // Logs FILECARD lines.
    Timer {
        running: Qt.application.arguments.indexOf("--filecard-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var file: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("FILECARD", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const live = Qt.application.arguments.indexOf("--filecard-live") >= 0
            if (step === 0) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team ? team.channels.find(c => c.name === "OST layout test") : null
                if (!ch) return
                chatBackend.selectChat(ch.id, ch.name)
            } else if (step === 3) {
                const m = conversation.messages.filter(m => (m.files || []).some(f => f.name === "ost-share-test.txt")).pop()
                if (!m) { if (waited++ < 10) return; log("no file message"); Qt.quit(); return }
                file = m.files.find(f => f.name === "ost-share-test.txt")
                log("file", file)
            } else if (step === 5) { log("card", conversation.fileCardForTest(file.object_url)); cap("card") }
            else if (step === 6) conversation.hoverFileCardForTest(file.object_url, true)
            else if (step === 7) cap("hover")
            else if (step === 8) { conversation.hoverFileCardForTest(file.object_url, false); conversation.openFileCardMenuForTest(file.object_url) }
            else if (step === 10) { log("menu", conversation.fileCardMenuForTest(), conversation.fileCardKnownForTest(file.object_url) ? conversation.fileCardKnownForTest(file.object_url).favorite : null); cap("menu") }
            else if (step === 11) { conversation.closeFileCardMenuForTest(); conversation.fileCardActForTest(file, "Copy link") }
            else if (step === 14) { log("copied", conversation.copyLinkStateForTest()); cap("copied") }
            else if (step === 15) { conversation.closeCopyLinkForTest(); conversation.fileCardActForTest(file, "Share") }
            else if (step === 17) cap("share")
            else if (step === 18) { conversation.closeCardShareForTest(); if (!live) { Qt.quit(); return } toast.toastData = null; conversation.fileCardActForTest(file, "Favorite") }
            else if (step === 19) { if (!toast.toastData && waited++ < 12) return; waited = 0; log("favorite toast", toast.toastData ? toast.toastData.text : null); cap("fav-toast") }
            else if (step === 20) conversation.openFileCardMenuForTest(file.object_url)
            else if (step === 22) { log("menu after", conversation.fileCardMenuForTest().items); cap("menu-unfav") }
            else if (step === 23) { conversation.closeFileCardMenuForTest(); toast.toastData = null; conversation.fileCardActForTest(file, "Unfavorite") }
            else if (step === 24) { if (!toast.toastData && waited++ < 12) return; waited = 0; log("unfavorite toast", toast.toastData ? [toast.toastData.text, toast.toastData.action] : null); cap("unfav-toast") }
            else if (step === 25) { const d = toast.toastData; toast.toastData = null; if (d && d.onAction) d.onAction() }
            else if (step === 26) { if (!toast.toastData && waited++ < 12) return; waited = 0; log("undo toast", toast.toastData ? toast.toastData.text : null, "known", conversation.fileCardKnownForTest(file.object_url).favorite) }
            else if (step === 27) { toast.toastData = null; conversation.fileCardActForTest(file, "Unfavorite") }
            else if (step === 28) { if (!toast.toastData && waited++ < 12) return; log("end", toast.toastData ? toast.toastData.text : null, "known", conversation.fileCardKnownForTest(file.object_url).favorite); Qt.quit() }
            step++
        }
    }
    ]
}
