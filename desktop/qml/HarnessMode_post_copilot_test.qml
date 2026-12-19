// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --post-copilot-test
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

    // --post-copilot-test=<team>/<channel>/<post id> (~ for spaces;
    // TASK-0263): a Posts channel post's view (Teams' See details) and its
    // header's Open Copilot with the Copilot app beside it; then the post's
    // own window (588 wide) and its Copilot. POSTCOPILOT lines;
    // -post-copilot*.png.
    Timer {
        readonly property var arg: (Qt.application.arguments.find(a => a.startsWith("--post-copilot-test=")) || "").slice(20).replace(/~/g, " ").split("/")
        running: arg.length === 3 && backend.signedIn && chatList.chats.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var win: null
        onTriggered: {
            const log = (...a) => console.warn("POSTCOPILOT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const view = win ? null : conversation.postViewForTest()
            const geo = (it, root_) => { if (!it) return null; var p = it.mapToItem(root_ || window.contentItem, 0, 0); return { x: Math.round(p.x * 10) / 10, y: Math.round(p.y * 10) / 10, w: Math.round(it.width * 10) / 10, h: Math.round(it.height * 10) / 10, visible: it.visible } }
            const header = v => {
                var out = []
                var walk = it => { for (var c of it.children) { if (c.Accessible && c.Accessible.name && c.visible && c.width > 0 && c.width < 140 && c.height > 20 && c.height < 40) out.push([c.Accessible.name, geo(c, v)]); walk(c) } }
                walk(v)
                return out.filter(o => o[1].y < 61)
            }
            if (step === 0) {
                const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                const t = teams.find(t => t.name === arg[0])
                const ch = t ? (t.channels || []).find(c => c.name === arg[1]) : null
                if (!ch) { log("no channel", arg); Qt.quit(); return }
                rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name)
            } else if (step === 3) {
                conversation.openPostView(arg[2])
            } else if (step === 5) {
                if (!view) { log("no post view"); Qt.quit(); return }
                log("gate", JSON.parse(chatBackend.composeCopilotJson || "{}").channelPost, "view", geo(view), "header", header(view), "findInline", view.findInline)
                shot()
            } else if (step === 6 && !view.copilotOpen) {
                view.toggleCopilot()
                return
            } else if (step === 6) {
                const pane = view.copilotForTest()
                const app = pane.appForTest()
                const ev = app ? app.hostEvents : []
                if ((!app || ev.indexOf("ChatReady") < 0) && waited++ < 30) return
                waited = 0
                log("pane", { geo: geo(pane), request: pane.request, url: pane.launch ? pane.launch.url : "", context: pane.launch ? pane.launch.contextualChat : null, events: ev })
                log("app context", app ? app.contextForTest() : null)
                log("open header", header(view), "viewW", view.viewW, "findInline", view.findInline)
            } else if (step === 7) {
                shot("open")
            } else if (step === 9) {
                view.toggleCopilot()
            } else if (step === 10) {
                log("closed", { open: view.copilotOpen, viewW: view.viewW })
                win = conversation.openThreadWindow({ id: arg[2], root_id: arg[2] })
            } else if (step === 12) {
                const pt = win.contentItem.children.find(c => c.copilotForTest) || null
                log("window", { w: win.width, h: win.height }, "header", pt ? header(pt) : null, "findInline", pt ? pt.findInline : null)
                win.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-post-copilot-window.png")))
                if (pt) pt.toggleCopilot()
            } else if (step === 15) {
                const pt = win.contentItem.children.find(c => c.copilotForTest) || null
                const pane = pt ? pt.copilotForTest() : null
                log("window pane", pane ? geo(pane, win.contentItem) : null, "covers", pt ? pt.copilotCovers : null)
                win.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-post-copilot-window-open.png")))
            } else if (step === 16) {
                win.close()
                if (Qt.application.arguments.indexOf("--post-copilot-quit") >= 0) { Qt.quit(); return }
                stop(); return
            }
            step++
            function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-post-copilot" + (n ? "-" + n : "") + ".png"))) }
        }
    }
    ]
}
