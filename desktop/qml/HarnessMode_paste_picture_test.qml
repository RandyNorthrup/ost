// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --paste-picture-test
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
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --paste-picture-test: in the test group chat, the clipboard's picture is
    // pasted into the compose box as Ctrl+V does (PASTEPIC lines,
    // paste-picture.png); --paste-picture-send then sends it with "OST TEST
    // 203 pasted picture from OST" and logs what went.
    Timer {
        running: Qt.application.arguments.indexOf("--paste-picture-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-paste-picture" + tag + ".png")))
            const log = (...a) => console.warn("PASTEPIC", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const c = conversation.composeForTest()
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k)) || "").slice(k.length).replace(/~/g, " ")
            // --paste-picture-in=<team>/<channel>: a new post in that posts
            // channel; --paste-picture-file=<png> --paste-picture-size=<w>x<h>
            // instead of the clipboard; --paste-picture-text=<text> (`|`
            // starts a new line; the picture goes after the line holding
            // "[pic]" or after the text).
            const inChannel = arg("--paste-picture-in=")
            const file = arg("--paste-picture-file=")
            const text = arg("--paste-picture-text=") || "OST TEST 203 pasted picture from OST"
            const lines = text.split("|")
            const picAt = Math.max(0, lines.findIndex(l => l.indexOf("[pic]") >= 0))
            switch (step) {
            case 0: {
                if (inChannel) {
                    const parts = inChannel.split("/")
                    const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                    const t = teams.find(x => x.name === parts[0])
                    const ch = t ? t.channels.find(x => x.name === parts[1]) : null
                    if (!ch) return
                    log("channel", ch.id); chatBackend.selectChat(ch.id, ch.name)
                } else { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } chatBackend.selectChat(ch.id, ch.name) }
                break
            }
            case 1: if (inChannel) { log("layout", conversation.channelLayout); conversation.posting = true } break
            case 2: {
                c.focusEditor()
                if (inChannel || file) {
                    // The text before the picture.
                    const esc = t => root.th.esc(t)
                    c.insertText(lines.slice(0, picAt + 1).map(l => esc(l.replace("[pic]", "").trim())).join("<br>") + "<br>")
                }
                if (file) { const sz = arg("--paste-picture-size=").split("x"); c.pictureForTest(file, parseInt(sz[0]) || 0, parseInt(sz[1]) || 0); log("pasted file", file, "media", c.mediaInUse()) }
                else log("pasted", c.pastePicture(), "state", c.pastedPictures, "media", c.mediaInUse())
                break
            }
            case 3: cap(""); if (Qt.application.arguments.indexOf("--paste-picture-send") < 0) { Qt.quit(); return } break
            case 4:
                if (!inChannel && !file) c.insertText(text)
                else if (picAt + 1 < lines.length) c.insertText("<br>" + lines.slice(picAt + 1).map(l => root.th.esc(l.trim())).join("<br>"))
                break
            case 5: log("check", c.preSendCheck() || "fine"); conversation.sendForTest(); break
            case 10: {
                const m = (conversation.messages || []).filter(x => x.mine && String(x.html || "").indexOf(lines[0].replace("[pic]", "").trim()) >= 0).pop()
                // The picture's upload can take a while: wait for the post.
                if (!m && sendWaits++ < 30) return
                log("sent", m ? { id: m.id, html: String(m.html || "").slice(0, 600) } : null)
                conversation.jumpToNewest(); break
            }
            case 12: cap("-sent"); Qt.quit(); return
            }
            step++
        }
        property int sendWaits: 0
    }
    ]
}
