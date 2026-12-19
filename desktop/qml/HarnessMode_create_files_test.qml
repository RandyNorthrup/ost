// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --create-files-test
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

    // --create-files-test (TASK-0638): OneDrive's Create or upload: the
    // menu (CREATE menu), the Word dialog, a Word file made and listed, the
    // same name refused (SharePoint's message), Text and Markdown
    // documents, Link's Add shortcut (Name from the host), and
    // --create-upload=<path> dropped on My files with the notice and bar
    // sampled (CREATE notice); everything made is deleted and purged from
    // the recycle bin. With --create-channel, then OST Test Team's "OST test
    // channel" Shared tab: its toolbar, Create or upload and ··· More, a
    // Word file made at once (SharePoint names it), the upload, both
    // deleted. Pictures create-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--create-files-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property var made: []
        property string upload: (Qt.application.arguments.find(a => a.startsWith("--create-upload=")) || "").slice("--create-upload=".length)
        readonly property string base: "OST create test 0638"
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-create-" + tag + ".png")))
            const od = () => needOneDrive()
            const cf = () => od().createFilesForTest()
            const log = (...a) => console.warn("CREATE", ...a)
            const names = () => od().items.map(i => i.name)
            if (step === 0) { rail.current = "onedrive"; od().open("myfiles") }
            else if (step === 2) { log("menu", JSON.stringify(od().createMenuForTest())); cap("menu") }
            else if (step === 3) { od().createForTest("word") }
            else if (step === 4) { log("word dialog", JSON.stringify(cf().stateForTest())); cap("word"); cf().typeNameForTest(base); cf().createForTest() }
            else if (step === 7) { log("opened", rail.current, window.officeFile ? window.officeFile.appName : ""); cap("opened"); window.officeFile = null; rail.current = "onedrive"; od().open("myfiles") }
            else if (step === 9) { log("word made", names().indexOf(base + ".docx") >= 0, cf().lastMade); made.push(base + ".docx"); cap("made"); od().createForTest("word") }
            else if (step === 10) { cf().typeNameForTest(base); cf().createForTest() }
            else if (step === 12) { log("same name", JSON.stringify(cf().stateForTest())); cap("refused"); cf().closeForTest(); od().createForTest("text") }
            else if (step === 13) { log("text dialog", JSON.stringify(cf().stateForTest())); cf().typeNameForTest(base + " t"); cf().createForTest() }
            else if (step === 15) { rail.current = "onedrive"; od().open("myfiles"); made.push(base + " t.txt"); od().createForTest("markdown") }
            else if (step === 16) { log("markdown dialog", JSON.stringify(cf().stateForTest())); cap("markdown"); cf().typeNameForTest(base + " m"); cf().createForTest() }
            else if (step === 18) { rail.current = "onedrive"; od().open("myfiles"); made.push(base + " m.md"); od().createForTest("link") }
            else if (step === 19) { cf().typeLinkForTest("https://example.com/page"); log("link", JSON.stringify(cf().stateForTest())); cap("link") }
            else if (step === 20) { cf().typeLinkForTest("https://example.com/page", base + " l"); cf().addLinkForTest() }
            else if (step === 22) { od().open("myfiles"); made.push(base + " l.url") }
            else if (step === 24) {
                log("made", JSON.stringify(made.map(n => [n, names().indexOf(n) >= 0])))
                cap("list")
                if (upload) { log("drop", od().dropForTest([upload])); made.push(upload.split("/").pop()) }
            }
            else if (step >= 25 && step <= 30) { log("notice", step, JSON.stringify(od().noticeForTest())); if (step === 25) cap("uploading"); if (step === 30) cap("uploaded") }
            else if (step === 31) { od().open("myfiles") }
            else if (step === 33) { log("uploaded listed", JSON.stringify(made.map(n => [n, names().indexOf(n) >= 0]))); for (const n of made) od().deleteForTest(n) }
            else if (step === 37) { od().open("myfiles") }
            else if (step === 39) { const left = made.filter(n => names().indexOf(n) >= 0); log("left", JSON.stringify(left)); for (const n of left) od().deleteForTest(n) }
            else if (step === 40) { od().open("recycle") }
            else if (step === 41) {
                const gone = od().deleted.filter(i => made.indexOf(i.name) >= 0)
                log("purging", JSON.stringify(gone.map(i => i.name)))
                if (gone.length) filesBackend.drivePurge(gone.map(i => i.id).join(","))
            }
            else if (step === 44) { od().open("recycle") }
            else if (step === 46) {
                log("recycle left", JSON.stringify(od().deleted.filter(i => made.indexOf(i.name) >= 0).map(i => i.name)))
                if (Qt.application.arguments.indexOf("--create-channel") < 0) { Qt.quit(); return }
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team && (team.channels || []).find(c => c.name === "OST test channel")
                log("channel", !!ch)
                if (ch) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            }
            else if (step === 48) conversation.tab = "Shared"
            else if (step === 51) { const c = conversation.channelFilesForTest(); log("ch menu", JSON.stringify(c.createMenuForTest())); cap("ch-menu") }
            else if (step === 52) { const c = conversation.channelFilesForTest(); c.closeMenusForTest(); log("ch more", JSON.stringify(c.moreMenuForTest())); cap("ch-more") }
            else if (step === 53) { const c = conversation.channelFilesForTest(); c.closeMenusForTest(); c.createForTest("word") }
            else if (step === 56) {
                log("ch opened", rail.current, window.officeFile ? window.officeFile.appName : ""); window.officeFile = null
                rail.current = "chat"; conversation.tab = "Shared"
                const c = conversation.channelFilesForTest(); const n = c.createFilesForTest().lastMade
                log("ch made", n, c.items.some(i => i.name === n)); cap("ch-made")
                if (upload) c.uploadForTest([upload])
            }
            else if (step >= 57 && step <= 60) { const c = conversation.channelFilesForTest(); log("ch notice", step, JSON.stringify(c.noticeForTest())); if (step === 57) cap("ch-uploading") }
            else if (step === 62) {
                const c = conversation.channelFilesForTest(); const n = c.createFilesForTest().lastMade; const u = upload.split("/").pop()
                log("ch listed", JSON.stringify([[n, c.items.some(i => i.name === n)], [u, c.items.some(i => i.name === u)]]))
                if (n) c.deleteForTest(n)
            }
            else if (step === 64) { const c = conversation.channelFilesForTest(); const u = upload.split("/").pop(); if (u) c.deleteForTest(u) }
            else if (step === 67) { const c = conversation.channelFilesForTest(); log("ch left", JSON.stringify(c.items.map(i => i.name))); Qt.quit() }
            step++
        }
    }
    ]
}
