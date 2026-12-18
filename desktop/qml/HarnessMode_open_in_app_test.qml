// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --open-in-app-test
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

    // --open-in-app-test=<name>,<name>…: My files ▸ each file's Open ▸ Open
    // in app in turn, logging the answer (the local copy's path, or the
    // refusal) and the notice under the list (OPENAPP lines; shots in
    // --shots=<dir>). --open-in-app-upload=<local path> first uploads that
    // file to My files (never over a namesake) and deletes it again at the
    // end.
    Timer {
        id: openAppTest
        running: Qt.application.arguments.some(a => a.startsWith("--open-in-app-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string phase: "list"   // list, upload, open, clean, done
        property int waited: 0
        property int at: 0
        property int k: 0
        property var uploadedItem: null
        function arg(n) { const a = Qt.application.arguments.find(x => x.startsWith("--" + n + "=")); return a ? a.slice(n.length + 3) : "" }
        property var conn: Connections {
            target: filesBackend
            enabled: openAppTest.running
            function onDriveActionDone(op, result, error) {
                if (op.endsWith(":open_app")) console.warn("OPENAPP answer", error ? "ERROR " + error : "ok " + (result || "").replace(/.*\//, ".../"))
            }
        }
        onTriggered: {
            const names = arg("open-in-app-test").split(",").filter(s => s.length > 0)
            const upload = arg("open-in-app-upload"), uploaded = upload.replace(/.*\//, "")
            const fa = needOneDrive().fileActions
            const find = n => (needOneDrive().driveData.items || []).find(i => i.name === n)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile((arg("shots") || "/tmp") + "/openapp-" + tag + ".png"))
            const quit = why => { console.warn("OPENAPP done", why); phase = "done"; Qt.quit() }
            step++
            if (step === 1) { rail.current = "onedrive"; needOneDrive().open("myfiles"); return }
            if (phase === "list") {
                // My files loaded (an empty folder is a listing too).
                if (needOneDrive().busy || needOneDrive().driveData.items === undefined) { if (++waited > 20) quit("My files didn't load"); return }
                waited = 0
                if (!upload) { phase = "open"; return }
                // The upload must not meet a namesake (it would be renamed,
                // and the clean-up would delete someone else's file).
                if (find(uploaded)) { console.warn("OPENAPP refused: My files already has", uploaded); quit(""); return }
                console.warn("OPENAPP upload", uploaded)
                filesBackend.uploadTo(needOneDrive().uploadTag, needOneDrive().here.drive_id, needOneDrive().here.item_id, upload)
                phase = "upload"
            } else if (phase === "upload") {
                // The backend reloads the listing once the upload is done.
                uploadedItem = find(uploaded) || null
                if (!uploadedItem) { if (++waited > 40) quit("upload not listed: " + backend.statusText); return }
                console.warn("OPENAPP uploaded", uploaded)
                phase = "open"
            } else if (phase === "open" && at < names.length) {
                const m = k++ % 3
                if (m === 0) { const it = find(names[at]); console.warn("OPENAPP open", names[at], !!it); if (it) fa.actForTest(it, "Open in app") }
                else if (m === 1) { console.warn("OPENAPP notice", names[at], JSON.stringify(fa.stateForTest().toast)); cap(String(at)) }
                else at++
            } else if (phase === "open") {
                if (!uploadedItem) { quit(""); return }
                console.warn("OPENAPP delete", uploaded)
                needOneDrive().remove(uploadedItem.drive_id, uploadedItem.id)
                phase = "clean"; waited = 0
            } else if (phase === "clean" && ++waited >= 3) quit("uploaded file gone " + !find(uploaded))
        }
    }
    ]
}
