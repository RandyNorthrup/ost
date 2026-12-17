// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --popout-width-test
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

    // --popout-width-test (TASK-0423): the channel's window and the post's
    // window for OST Test Team > OST test channel 2's newest post with
    // replies (--popout-width-channel=<name>) at the sizes Teams' pop-outs
    // were measured at (winpc 2026-12-01): 588 x 493, 719, 720 and
    // 1100 x 600, and maximized, 1280 x 680. Logs POPOUTW lines (the card,
    // the post's and its first reply's name and time in the card's terms,
    // Post in channel and the compose box) and saves a shot of each.
    Timer {
        running: Qt.application.arguments.indexOf("--popout-width-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var chan: null
        property string rootId: ""
        property var popout: null
        readonly property var sizes: [[588, 493], [719, 600], [720, 600], [1100, 600], [1280, 680]]
        onTriggered: {
            const arg = Qt.application.arguments.find(a => a.startsWith("--popout-width-channel="))
            const log = (...a) => console.warn("POPOUTW", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const r1 = v => Math.round(v * 10) / 10
            const find = (it, ok) => { if (ok(it)) return it; for (var c of it.children || []) { var f = find(c, ok); if (f) return f } return null }
            // The visible texts in an item, in its terms, top to bottom.
            const texts = (it, rel, maxY) => {
                var out = []
                var walk = n => { for (var c of n.children || []) { if (!c.visible) continue
                    if (typeof c.text === "string" && c.text && c.font !== undefined && c.width > 0) { var p = c.mapToItem(rel, 0, 0); if (p.y < maxY) out.push([c.text.replace(/<[^>]*>/g, "").slice(0, 22), r1(p.x), r1(p.y)]) }
                    walk(c) } }
                walk(it)
                return out.sort((a, b) => a[2] - b[2] || a[1] - b[1]).slice(0, 12)
            }
            const n = sizes.length
            if (step === 0) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team") || null
                chan = team ? team.channels.find(c => c.name === (arg ? arg.slice(arg.indexOf("=") + 1) : "OST test channel 2")) || null : null
                if (!chan) { if (waited++ < 10) return; log("no channel"); Qt.quit(); return }
                waited = 0
                chatBackend.selectChat(chan.id, chan.name)
            } else if (step === 1) {
                const msgs = conversation.messages
                const roots = msgs.filter(m => m.kind === "message" && (!m.root_id || m.root_id === m.id) && msgs.some(r => r.root_id === m.id && r.id !== m.id))
                if (!roots.length) { if (waited++ < 20) return; log("no post with replies"); Qt.quit(); return }
                waited = 0
                rootId = roots[roots.length - 1].id
                log("post", rootId)
                popout = window.openChannelWindow(chan.id)
                if (!popout) { log("no channel window"); Qt.quit(); return }
            } else if (step >= 2 && step < 2 + 4 * n) {
                // The channel's window: each size, the post shown, then
                // its compose box.
                const i = Math.floor((step - 2) / 4), k = (step - 2) % 4
                if (k === 0) { popout.posting = false; popout.width = sizes[i][0]; popout.height = sizes[i][1] }
                else if (k === 1) { if (!popout.showPost(rootId) && waited++ < 8) return; waited = 0 }
                else if (k === 2) {
                    const posts = popout.postsForTest()
                    const card = find(posts, c => c.objectName === "postCard" && c.modelData && c.modelData.id === rootId)
                    const pb = find(posts, c => c.text === qsTr("Post in channel") && c.visible)
                    const btn = pb ? pb.parent.parent.mapToItem(popout.contentItem, 0, 0) : null
                    log("channel", sizes[i], "compact", posts.compact, "card", card ? [r1(card.mapToItem(posts, 0, 0).x), r1(card.width)] : null,
                        "button", btn ? r1(btn.x) : null, "texts", card ? texts(card, card, 260) : [])
                    popout.grabForTest(window.shotPath.replace(".png", "-channel-" + sizes[i][0] + ".png"))
                } else {
                    popout.posting = true
                    Qt.callLater(() => { var c = popout.composeForTest(); var p = c.mapToItem(popout.contentItem, 0, 0); log("channel compose", sizes[i], [r1(p.x), r1(c.width), r1(popout.width - p.x - c.width)]); popout.posting = false })
                }
            } else if (step === 2 + 4 * n) {
                popout.close()
                popout = conversation.openThreadWindow({ id: rootId })
                if (!popout) { log("no post window"); Qt.quit(); return }
            } else if (step > 2 + 4 * n && step <= 2 + 6 * n) {
                // The post's window: each size, then measured.
                const i = Math.floor((step - 3 - 4 * n) / 2), k = (step - 3 - 4 * n) % 2
                if (k === 0) { popout.width = sizes[i][0]; popout.height = sizes[i][1]; popout.flickForTest().contentY = 0 }
                else {
                    const flick = popout.flickForTest(), card = find(flick, c => c.objectName === "postCard"), c = popout.composeForTest()
                    const p = card.mapToItem(popout.contentItem, 0, 0), q = c.mapToItem(popout.contentItem, 0, 0), f = flick.mapToItem(popout.contentItem, 0, 0)
                    log("post window", sizes[i], "card", [r1(p.x), r1(p.y - f.y + flick.contentY), r1(card.width)], "compose", [r1(q.x), r1(c.width), r1(popout.width - q.x - c.width)],
                        "texts", texts(card, card, 480))
                    popout.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-post-" + sizes[i][0] + ".png")))
                }
            } else if (step === 3 + 6 * n) {
                popout.close()
                Qt.quit()
            }
            step++
        }
    }
    ]
}
