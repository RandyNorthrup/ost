// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-files-test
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

    // --channel-files-test: OST Test Team's General channel, Shared tab:
    // make a folder, capture, delete it.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-files-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const cf = conversation.channelFilesForTest()
            if (step === 0) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team && (team.channels || []).find(c => c.name === "General")
                console.warn("CF channel", !!ch)
                if (ch) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            } else if (step === 2) conversation.tab = "Shared"
            else if (step === 4) { console.warn("CF folder", cf.here ? cf.here.name : "-", "items", cf.items.length, cf.error, "busy", cf.busy, "empty shown", cf.emptyShownForTest()); cap("shared") }
            // --channel-files-share: Share instead (OneDrive's dialog), captured.
            else if (step === 5 && Qt.application.arguments.indexOf("--channel-files-share") >= 0) { console.warn("CF share ids", JSON.stringify(cf.here ? [cf.here.sp_site, cf.here.sp_list, cf.here.sp_item] : null)); cf.shareForTest() }
            else if (step === 6 && Qt.application.arguments.indexOf("--channel-files-share") >= 0) cap("share")
            else if (step === 7 && Qt.application.arguments.indexOf("--channel-files-share") >= 0) Qt.quit()
            // --channel-files-copy-link (TASK-0644): the toolbar's Copy link,
            // OneDrive's "Link created" sheet for the folder, logged and
            // captured.
            else if (step === 5 && Qt.application.arguments.indexOf("--channel-files-copy-link") >= 0) cf.copyLinkForTest()
            else if (step === 6 && Qt.application.arguments.indexOf("--channel-files-copy-link") >= 0) { /* the link is made */ }
            else if (step === 7 && Qt.application.arguments.indexOf("--channel-files-copy-link") >= 0) { console.warn("CF copy link", JSON.stringify(cf.copyLinkStateForTest())); cap("copy-link") }
            else if (step === 8 && Qt.application.arguments.indexOf("--channel-files-copy-link") >= 0) Qt.quit()
            // --channel-files-shortcut: Add shortcut to OneDrive ▸ My files
            // (TASK-0331); the notice is logged and captured, then My files
            // lists the shortcuts (CF myfiles). --channel-files-unshortcut
            // instead removes the test shortcuts ("OST Test Team - …") from
            // My files.
            else if (step === 5 && Qt.application.arguments.indexOf("--channel-files-unshortcut") >= 0) { step = 8; return }
            else if (step === 5 && Qt.application.arguments.indexOf("--channel-files-shortcut") >= 0) { backend.statusText = ""; cf.addShortcut("myfiles") }
            else if (step === 7 && Qt.application.arguments.indexOf("--channel-files-shortcut") >= 0) { console.warn("CF shortcut", JSON.stringify(backend.statusText)); cap("shortcut") }
            else if (step === 8 && (Qt.application.arguments.indexOf("--channel-files-shortcut") >= 0 || Qt.application.arguments.indexOf("--channel-files-unshortcut") >= 0)) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 10 && Qt.application.arguments.indexOf("--channel-files-shortcut") >= 0) {
                console.warn("CF myfiles", JSON.stringify(needOneDrive().items.filter(i => i.remote_id).map(i => [i.name, i.sharing, i.child_count])))
                cap("myfiles")
            }
            else if (step === 10 && Qt.application.arguments.indexOf("--channel-files-unshortcut") >= 0) {
                const mine = needOneDrive().items.filter(i => i.remote_id && i.name.indexOf("OST Test Team - ") === 0)
                console.warn("CF removing", JSON.stringify(mine.map(i => i.name)))
                for (const i of mine) needOneDrive().deleteForTest(i.name)
            }
            else if (step === 14 && Qt.application.arguments.indexOf("--channel-files-unshortcut") >= 0) { console.warn("CF left", JSON.stringify(needOneDrive().items.filter(i => i.remote_id).map(i => i.name))); Qt.quit() }
            else if (step === 11 && Qt.application.arguments.indexOf("--channel-files-shortcut") >= 0) Qt.quit()
            else if (step === 5) cf.newFolderForTest("OST channel test")
            else if (step === 6) { console.warn("CF made", cf.items.some(i => i.name === "OST channel test")); cap("made"); cf.deleteForTest("OST channel test") }
            else if (step === 8) { console.warn("CF deleted", !cf.items.some(i => i.name === "OST channel test")); Qt.quit() }
            step++
        }
    }
    ]
}
