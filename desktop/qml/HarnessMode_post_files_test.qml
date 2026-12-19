// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --post-files-test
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

    // --post-files-test (TASK-0421): a channel post's and reply's file
    // cards in the posts list, the post view, the channel's window and the
    // post's window, for the "OST TEST 421" posts in OST Test Team >
    // --post-files-channel= (OST test channel 2). --post-files-send=<post
    // file>|<reply file>|<reply file> first sends a post with the first file
    // and a reply to it with the others, as the compose boxes do; the
    // channel's folder is then listed. --post-files-cleanup=<name>,… deletes
    // those files from the channel's folder at the end. Logs POSTFILES
    // lines; shots are <shot>-<what>-<n>.png.
    Timer {
        running: Qt.application.arguments.indexOf("--post-files-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var team: null
        property var chan: null
        property var targets: []
        property var popout: null
        onTriggered: {
            const arg = k => { var a = Qt.application.arguments.find(a => a.startsWith("--post-files-" + k + "=")); return a ? a.slice(a.indexOf("=") + 1) : "" }
            const cap = (item, tag) => item.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("POSTFILES", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const send = arg("send").split("|").filter(x => x)
            const names = f => (f || []).map(x => x.name)
            const n = targets.length
            if (step === 0) {
                team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team") || null
                chan = team ? team.channels.find(c => c.name === (arg("channel") || "OST test channel 2")) || null : null
                if (!chan) { if (waited++ < 10) return; log("no channel"); Qt.quit(); return }
                waited = 0
                chatBackend.selectChat(chan.id, chan.name)
            } else if (step === 3 && send.length) {
                chatBackend.sendFiles(send[0], "OST TEST 421 new post with a file from this device, sent by OST")
            } else if (step === 4 && send.length) {
                const p = conversation.messages.filter(m => !m.root_id || m.root_id === m.id).filter(m => (m.text || "").indexOf("OST TEST 421 new post with a file from this device, sent by OST") >= 0 && (m.files || []).length).pop()
                if (!p) { if (waited++ < 40) return; log("post not seen"); Qt.quit(); return }
                waited = 0
                log("post", p.id, p.files)
                chatBackend.sendThreadFilesHtml(chan.id, p.id, send.slice(1).join("\n"), "<p>OST TEST 421 reply with files from this device, sent by OST</p>", "[]", "")
                targets = [p.id]
            } else if (step === 5 && send.length) {
                const r = conversation.messages.find(m => m.root_id === targets[0] && m.id !== targets[0] && (m.files || []).length >= send.length - 1)
                if (!r) { if (waited++ < 40) return; log("reply not seen"); Qt.quit(); return }
                waited = 0
                log("reply", r.id, r.files)
            } else if (step === 6) {
                // The Teams post and OST's (the newest of each).
                const posts = conversation.messages.filter(m => (m.text || "").indexOf("OST TEST 421 new post") >= 0 && (m.files || []).length)
                const pick = by => posts.filter(m => (m.text || "").indexOf("sent by " + by) >= 0).map(m => m.id).pop()
                targets = [pick("Teams desktop"), pick("OST")].filter(x => x)
                log("targets", targets, posts.map(m => [m.id, m.text, names(m.files)]))
                if (!targets.length) { log("no posts"); Qt.quit(); return }
            } else if (step >= 7 && step < 7 + 10 * n) {
                // Each post: the posts list, the post view, then the
                // channel's window and the post's window at Teams' pop-out
                // size (1280 x 680).
                const i = Math.floor((step - 7) / 10), k = (step - 7) % 10, id = targets[i]
                if (k === 0) conversation.seeMoreShowForTest(id)
                else if (k === 1) { log("replies", id, conversation.postRepliesForTest(id)); cap(window.contentItem, "list-" + i) }
                else if (k === 2) conversation.openPostView(id)
                else if (k === 3) cap(window.contentItem, "view-" + i)
                else if (k === 4) {
                    conversation.openPostView("")
                    popout = window.openChannelWindow(chan.id)
                    if (popout) { popout.width = 1280; popout.height = 680 }
                } else if (k === 5 && popout) {
                    if (!popout.showPost(id) && waited++ < 8) return
                    waited = 0
                } else if (k === 6 && popout) cap(popout.contentItem, "window-" + i)
                else if (k === 7) {
                    if (popout) popout.close()
                    popout = conversation.openThreadWindow({ id: id })
                    if (popout) { popout.width = 1280; popout.height = 680 }
                } else if (k === 9 && popout) cap(popout.contentItem, "thread-" + i)
            } else if (step === 7 + 10 * n) {
                if (popout) popout.close()
                popout = null
                filesBackend.channelFilesLoad(team.id, chan.id, "", "")
            } else if (step === 9 + 10 * n) {
                const v = filesBackend.channelFilesJson ? JSON.parse(filesBackend.channelFilesJson) : {}
                if (!v.items && waited++ < 20) return
                waited = 0
                const mine = (v.items || []).filter(it => /^OST-TEST-421/.test(it.name || ""))
                log("folder", v.channel === chan.id, v.root ? v.root.web_url : "", mine.map(it => [it.name, it.web_url]))
                const gone = arg("cleanup").split(",").filter(x => x)
                const del = mine.filter(it => gone.indexOf(it.name) >= 0)
                log("deleting", del.map(it => it.name))
                for (const it of del) filesBackend.channelFilesChange("delete", it.drive_id || v.drive_id, "", it.id)
            } else if (step === 13 + 10 * n) {
                filesBackend.channelFilesLoad(team.id, chan.id, "", "")
            } else if (step === 15 + 10 * n) {
                const v = filesBackend.channelFilesJson ? JSON.parse(filesBackend.channelFilesJson) : {}
                log("after cleanup", (v.items || []).filter(it => /^OST-TEST-421/.test(it.name || "")).map(it => it.name))
                // Nothing of this test may be in your OneDrive's chat files.
                filesBackend.driveLoad("folder", "", "")
            } else if (step === 17 + 10 * n) {
                const v = filesBackend.driveJson ? JSON.parse(filesBackend.driveJson) : {}
                const f = (v.items || v.rows || []).find(it => it.name === "Microsoft Teams Chat Files")
                if (!f) { log("onedrive: no chat files folder"); Qt.quit(); return }
                filesBackend.driveLoad("folder", f.drive_id, f.id)
            } else if (step === 19 + 10 * n) {
                const v = filesBackend.driveJson ? JSON.parse(filesBackend.driveJson) : {}
                log("onedrive chat files", (v.items || v.rows || []).length, (v.items || v.rows || []).filter(it => /^OST-TEST-421/.test(it.name || "")).map(it => it.name))
                Qt.quit()
            }
            step++
        }
    }
    ]
}
