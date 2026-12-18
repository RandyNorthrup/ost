// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --open-file-test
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

    // --open-file-test: Settings ▸ Files and links' "Always open Word,
    // PowerPoint, and Excel files in", then ost-open-test.docx opened with
    // Desktop app chosen (by its drive item, then by its address); the
    // setting is put back afterwards.
    Timer {
        running: Qt.application.arguments.indexOf("--open-file-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string before: ""
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const f = (needOneDrive().driveData.items || []).find(i => i.name === "ost-open-test.docx")
            if (step === 0) { before = settingsBackend.setting("fileOpenIn"); console.warn("OPENFILE app", JSON.stringify(backend.officeAppName()), "setting", JSON.stringify(before)); rail.current = "settings"; needSettings().pageForTest("files") }
            else if (step === 1) cap("settings")
            else if (step === 2) { settingsBackend.setSetting("fileOpenIn", "desktop"); rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 4) { console.warn("OPENFILE item", !!f); if (f) filesBackend.openFile(f.web_url, f.name, JSON.stringify(f)) }
            else if (step === 7 && f) filesBackend.openFile(f.web_url, f.name, "")
            else if (step === 10) { settingsBackend.setSetting("fileOpenIn", before); console.warn("OPENFILE restored", JSON.stringify(settingsBackend.setting("fileOpenIn"))); Qt.quit() }
            step++
        }
    }
    ]
}
