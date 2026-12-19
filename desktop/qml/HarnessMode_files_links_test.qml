// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --files-links-test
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

    // --files-links-test: Settings ▸ Files and links (the two new rows);
    // a web link opened with Microsoft Edge chosen (run with a stand-in
    // microsoft-edge on PATH that records its URL); a download with "Always
    // ask where to save" on, answered with /tmp/ostdl/chosen.txt. Restores
    // both settings.
    Timer {
        id: filesLinksTest
        running: Qt.application.arguments.indexOf("--files-links-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string askBefore: ""
        property string browserBefore: ""
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (tag, x) => console.warn("FILESLINKS", tag, JSON.stringify(x))
            if (step === 0) { askBefore = settingsBackend.setting("askDownloadLocation"); browserBefore = settingsBackend.setting("linkBrowser"); log("browsers", JSON.parse(backend.webBrowsers())); rail.current = "settings"; needSettings().pageForTest("files") }
            else if (step === 1) cap("page")
            else if (step === 2) { settingsBackend.setSetting("linkBrowser", "edge"); backend.openExternal("https://example.com/ost-link-test") }
            else if (step === 3) { settingsBackend.setSetting("askDownloadLocation", "true"); rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 5 && !(needOneDrive().driveData.items || []).some(i => i.name === "ost-share-test.txt")) return
            else if (step === 5) { const it = (needOneDrive().driveData.items || []).find(i => i.name === "ost-share-test.txt"); log("download", !!it); filesBackend.driveDownload(JSON.stringify(it)) }
            else if (step === 8) { settingsBackend.setSetting("askDownloadLocation", askBefore); settingsBackend.setSetting("linkBrowser", browserBefore); log("restored", [settingsBackend.setting("askDownloadLocation"), settingsBackend.setting("linkBrowser")]); Qt.quit() }
            step++
        }
    },

    Connections {
        target: filesBackend
        enabled: Qt.application.arguments.indexOf("--files-links-test") >= 0
        function onSaveAsRequested(id, name, folder) {
            console.warn("FILESLINKS", "asked", JSON.stringify([id, name, folder]))
            saveAsDialog.close()
            filesBackend.saveAsAnswer(id, "/tmp/ostdl/chosen.txt")
        }
    }
    ]
}
