// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-files-test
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

    // --personal-files-test=<chat name> (TASK-0300, a personal account):
    // the chat's file chips and pictures, the two-item Attach menu, the
    // OneDrive picker (My files > Microsoft Teams Chat Files), the Files and
    // Photos tabs, a file's ··· menu and the storage-full banner (forced),
    // each captured. --personal-send=<path>[,<path>] first sends those
    // files ("OST TASK-0300 … from OST"); --personal-cloud=<name> attaches
    // and sends that file from the picker. Logs PFILES lines.
    Timer {
        readonly property var args: Qt.application.arguments
        readonly property string who: (args.find(a => a.startsWith("--personal-files-test=")) || "").slice(22)
        readonly property var sendPaths: (args.find(a => a.startsWith("--personal-send=")) || "").slice(16).split(",").filter(x => !!x)
        readonly property string cloudName: (args.find(a => a.startsWith("--personal-cloud=")) || "").slice(17)
        running: who.length > 0 && args.indexOf("--files2") < 0 && backend.signedIn && chatList.chats.some(c => c.name === who)
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const v = conversation
            const cap = tag => (window.contentItem.parent || window.contentItem).grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PFILES", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const picker = v.cloudAttachForTest().personalPickerNow()
            const files = () => v.messages.reduce((a, m) => a.concat((m.files || []).map(f => ({ name: f.name, share: f.share_url, preview: !!f.preview_url, local: !!f.preview_local, w: f.preview_width, h: f.preview_height }))), [])
            switch (step) {
            case 0: { const c = chatList.chats.find(c => c.name === who); chatBackend.selectChat(c.id, c.name); break }
            case 2: log("tabs", v.tabNames); log("files", files()); cap("chat"); break
            case 3: v.attachFile(); break
            case 4: log("menu", v.attachMenuForTest().stateForTest()); cap("menu"); break
            case 5: v.attachMenuForTest().close(); if (!sendPaths.length) { step = 9; return } v.attachForTest(sendPaths); v.setComposeText("OST TASK-0300 files from OST"); break
            case 6: cap("compose"); v.sendForTest(); break
            case 9: if (backend.busy && waited++ < 30) return; log("sent; status", backend.statusText); break
            case 11: log("files now", files()); cap("sent"); break
            case 12: picker.open(); break
            case 14: picker.go("myfiles"); break
            case 16: log("myfiles", picker.stateForTest()); picker.tapForTest("Microsoft Teams Chat Files"); break
            case 18: log("chat files", picker.stateForTest()); cap("picker"); break
            case 19: if (!cloudName) { picker.close(); step = 25; return } log("picked", picker.tapForTest(cloudName)); break
            case 20: picker.attach(); break
            case 22: { const c = v.cloudForTest(); if (c.some(x => x.loading) && waited++ < 20) return; log("cloud compose", c); v.setComposeText("OST TASK-0300 cloud file from OST"); cap("cloud-compose"); break }
            case 23: v.sendForTest(); break
            case 24: if (backend.busy && waited++ < 30) return; log("cloud sent; status", backend.statusText); break
            case 25: v.tab = "Files"; break
            case 28: log("files tab", v.personalFilesForTest() ? v.personalFilesForTest().stateForTest() : null); cap("files-tab"); break
            case 29: v.tab = "Photos"; break
            case 32: log("photos tab", v.personalPhotosForTest() ? v.personalPhotosForTest().stateForTest() : null); cap("photos-tab"); break
            case 33: { const t = v.personalPhotosForTest(); if (t && t.photos.length) t.open(t.photos[0]); break }
            case 34: log("viewer", imageLightbox.images.length, imageLightbox.sender); cap("photo-viewer"); break
            case 35: imageLightbox.close(); v.tab = ""; break
            case 36: break
            case 37: break
            case 38: { const f = v.messages.reduce((a, m) => a.concat(m.files || []), []).filter(f => !f.preview_url).pop(); log("card menu", f ? v.openFileCardMenuForTest(f.object_url) : false); break }
            case 39: log("card menu items", v.fileCardMenuForTest()); cap("card-menu"); break
            case 40: {
                v.closeFileCardMenuForTest()
                // Download a file someone else sent (Teams free redeems its link).
                const f = v.messages.filter(m => !m.mine).reduce((a, m) => a.concat(m.files || []), []).filter(f => !f.preview_url).pop()
                log("download", f ? f.name : null)
                if (f) v.fileCardActForTest(f, "Download")
                break
            }
            case 41: log("download status", backend.statusText); v.composeForTest().storageFull = true; break
            case 42: log("storage banner", v.composeForTest().storageBannerForTest().visible); cap("storage-full"); break
            case 43: v.composeForTest().storageFull = false; break
            case 44: Qt.quit(); return
            }
            step++
        }
    },

    // --personal-files-test=<chat name> --files2 (TASK-0387, a personal
    // account, a group chat): --personal-send=<video> sends a lone video
    // from the compose box first; then the chat's video cards (logged,
    // pictured, the newest played for a few seconds: a test pattern, never
    // a camera), the Files tab's Upload menu, and --personal-tab-upload=
    // <path> uploaded from the tab three times: new, then "This file
    // already exists" answered Upload a copy, then Replace. Logs PFILES2.
    Timer {
        readonly property var args: Qt.application.arguments
        readonly property string who: (args.find(a => a.startsWith("--personal-files-test=")) || "").slice(22)
        readonly property var sendPaths: (args.find(a => a.startsWith("--personal-send=")) || "").slice(16).split(",").filter(x => !!x)
        readonly property string tabPath: (args.find(a => a.startsWith("--personal-tab-upload=")) || "").slice(22)
        running: who.length > 0 && args.indexOf("--files2") >= 0 && backend.signedIn && chatList.chats.some(c => c.name === who)
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property int round: 0
        onTriggered: {
            const v = conversation
            const cap = tag => (window.contentItem.parent || window.contentItem).grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PFILES2", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const videos = () => Object.keys(v.videoCardsForTest).filter(k => { var c = v.videoCardsForTest[k]; return c && c.visible })
            const tab = () => v.personalFilesForTest()
            switch (step) {
            case 0: { const c = chatList.chats.find(c => c.name === who); chatBackend.selectChat(c.id, c.name); break }
            case 2: log("files", v.messages.reduce((a, m) => a.concat((m.files || []).map(f => ({ name: f.name, poster: !!f.preview_local }))), [])); if (!sendPaths.length) { step = 6; return } v.attachForTest(sendPaths); break
            case 3: cap("video-compose"); v.sendForTest(); break
            case 4: if (backend.busy && waited++ < 40) return; waited = 0; log("sent; status", backend.statusText); break
            case 7: { const vs = videos(); log("video cards", vs.length, vs.map(k => v.videoCardsForTest[k].playerForTest().videoClip.thumb_local ? "poster" : "no poster")); cap("video-card"); break }
            case 8: { const vs = videos(); if (!vs.length) { step = 12; return } v.videoCardsForTest[vs[vs.length - 1]].playerForTest().play(); break }
            case 11: { const vs = videos(); const p = v.videoCardsForTest[vs[vs.length - 1]].playerForTest(); log("player", p.state_, p.error); cap("video-playing"); break }
            case 13: v.tab = "Files"; break
            case 16: log("files tab", tab() ? tab().stateForTest() : null); tab().uploadMenuForTest().popupUnder(tab()); break
            case 17: log("upload menu", tab().uploadMenuForTest().items.map(i => i.label)); cap("tab-upload-menu"); break
            case 18: tab().uploadMenuForTest().close(); if (!tabPath) { step = 40; return } break
            case 19: tab().uploadForTest([tabPath]); break
            case 20: {
                const t = tab()
                if (t.uploading && !t.conflictForTest() && waited++ < 30) return
                waited = 0
                const c = t.conflictForTest()
                log("round", round, "conflict", c)
                if (c) cap("tab-conflict-" + round); else step = 21
                break
            }
            case 21: tab().answerConflictForTest(round === 1 ? "copy" : "replace"); break
            case 22: { const t = tab(); if (t.uploading && waited++ < 30) return; waited = 0; log("round", round, "done", t.uploading); break }
            case 25: { round++; log("files tab", tab().stateForTest()); cap("tab-after-" + round); if (round < 3) { tab().uploadForTest([tabPath]); step = 20; return } break }
            case 41: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
