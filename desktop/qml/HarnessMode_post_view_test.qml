// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --post-view-test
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

    // --post-view-test (TASK-0431..0433): a post's view in the main window
    // and in its own window at Teams' pop-out size (588 x 493), for the
    // newest post in OST Test Team > --post-view-channel= (OST test channel)
    // whose text has --post-view-text= (or, with --post-view-kind=call, the
    // newest channel meeting's post). Logs POSTVIEW lines: the view's
    // state (rows with their kind or call state, file cards with their
    // preview). --post-view-send=<file> first posts "OST TEST 433 post with
    // a file from OST" with that file; --post-view-delete-files deletes the
    // post's files from the channel's folder, then looks again;
    // --post-view-list instead shows the post in the channel's window's
    // posts list at 588 x 493 and 1280 x 680. Shots are
    // <shot>-<what>.png.
    Timer {
        running: Qt.application.arguments.indexOf("--post-view-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var team: null
        property var chan: null
        property string rootId: ""
        property var popout: null
        onTriggered: {
            const arg = k => { var a = Qt.application.arguments.find(a => a.startsWith("--post-view-" + k + "=")); return a ? a.slice(a.indexOf("=") + 1) : "" }
            const cap = (item, tag) => item.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("POSTVIEW", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const send = arg("send"), postText = "OST TEST 433 post with a file from OST"
            const text = arg("text") || (send ? postText : "")
            const delFiles = Qt.application.arguments.indexOf("--post-view-delete-files") >= 0
            const listToo = Qt.application.arguments.indexOf("--post-view-list") >= 0
            const view = () => conversation.postViewForTest()
            const filesOf = () => { var p = conversation.messages.find(m => m.id === rootId); return ((p && p.files) || []).map(f => f.name) }
            if (step === 0) {
                team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team") || null
                chan = team ? team.channels.find(c => c.name === (arg("channel") || "OST test channel")) || null : null
                if (!chan) { if (waited++ < 10) return; log("no channel"); Qt.quit(); return }
                waited = 0
                chatBackend.selectChat(chan.id, chan.name)
            } else if (step === 3 && send) {
                chatBackend.sendFiles(send, postText)
            } else if (step === 4) {
                const kind = arg("kind")
                const p = conversation.messages.filter(m => (!m.root_id || m.root_id === m.id) && (kind ? m.kind === kind : (m.text || "").indexOf(text) >= 0) && (!send || (m.files || []).length)).pop()
                if (!p) { if (waited++ < 40) return; log("post not seen", text); Qt.quit(); return }
                waited = 0
                rootId = p.id
                log("post", p.id, p.kind, p.call_id || "", (p.files || []).map(f => [f.name, f.object_url]))
                log("thread calls", conversation.messages.filter(m => m.root_id === p.id && m.id !== p.id && m.kind === "call").map(m => [m.id, m.call_state, m.call_id]))
                conversation.openPostView(rootId)
            } else if (step === 7) {
                log("view", view() ? view().stateForTest() : null)
                cap(window.contentItem, "view")
            } else if (step === 8) {
                conversation.openPostView("")
                popout = conversation.openThreadWindow({ id: rootId })
                if (popout) { popout.width = 588; popout.height = 493 }
            } else if (step === 11 && popout) {
                log("window", popout.viewForTest().stateForTest())
                cap(popout.contentItem, "window")
            } else if (step === 12 && listToo) {
                // The posts list in the channel's window, at Teams' pop-out
                // sizes (588 x 493, then 1280 x 680).
                if (popout) popout.close()
                popout = window.openChannelWindow(chan.id)
                if (popout) { popout.width = 588; popout.height = 493 }
            } else if (step === 14 && listToo && popout) {
                if (!popout.showPost(rootId) && waited++ < 8) return
                waited = 0
            } else if (step === 16 && listToo && popout) {
                cap(popout.contentItem, "list-588")
            } else if (step === 17 && listToo && popout) {
                popout.width = 1280; popout.height = 680
            } else if (step === 18 && listToo && popout) {
                popout.showPost(rootId)
            } else if (step === 20 && listToo) {
                if (popout) cap(popout.contentItem, "list-1280")
            } else if (step === 21 && listToo) {
                if (popout) popout.close()
                Qt.quit()
            } else if (step === 12) {
                if (popout) popout.close()
                popout = null
                if (!delFiles) { Qt.quit(); return }
                filesBackend.channelFilesLoad(team.id, chan.id, "", "")
            } else if (step === 14) {
                const v = filesBackend.channelFilesJson ? JSON.parse(filesBackend.channelFilesJson) : {}
                if (!v.items && waited++ < 20) return
                waited = 0
                const names = filesOf()
                const del = (v.items || []).filter(it => names.indexOf(it.name) >= 0)
                log("deleting", del.map(it => it.name))
                for (const it of del) filesBackend.channelFilesChange("delete", it.drive_id || v.drive_id, "", it.id)
            } else if (step === 18) {
                filesBackend.channelFilesLoad(team.id, chan.id, "", "")
            } else if (step === 20) {
                const v = filesBackend.channelFilesJson ? JSON.parse(filesBackend.channelFilesJson) : {}
                const names = filesOf()
                log("after delete", (v.items || []).filter(it => names.indexOf(it.name) >= 0).map(it => it.name))
                conversation.openPostView(rootId)
            } else if (step === 23) {
                log("view after delete", view() ? view().stateForTest() : null)
                cap(window.contentItem, "view-deleted")
                conversation.openPostView("")
                Qt.quit()
            }
            step++
        }
    }
    ]
}
