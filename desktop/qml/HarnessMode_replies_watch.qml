// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --replies-watch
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

    // --replies-watch[=<seconds>] with --open-chat=<channel id> (TASK-0383):
    // opens the channel and every 5 s logs each replies line ("Open N
    // replies from …") with whether it is bold for unread replies, the
    // channel's read horizon at open and the post's read state (REPLIESWATCH
    // lines), for <seconds> (default 300), then quits. With
    // --replies-watch-open=<seconds> it opens the newest post whose line is
    // bold that long after start (as a click on the line) and goes back to
    // the channel 15 s later. --shots=<dir> saves rw-<n>.png when lines
    // change.
    Timer {
        readonly property bool on: Qt.application.arguments.some(a => a === "--replies-watch" || a.startsWith("--replies-watch="))
        running: on && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 5000; repeat: true
        property int tick: 0
        property string last: ""
        property string opened: ""
        property int openedAt: -1
        onTriggered: {
            const args = Qt.application.arguments
            const id = (args.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const secs = Number((args.find(a => a.startsWith("--replies-watch=")) || "").slice(16)) || 300
            const openAfter = Number((args.find(a => a.startsWith("--replies-watch-open=")) || "").slice(21)) || 0
            const dir = (args.find(a => a.startsWith("--shots=")) || "").slice(8)
            const log = (...a) => console.warn("REPLIESWATCH", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (tick === 0) {
                const teams = JSON.parse(chatBackend.teamsJson)
                const ch = teams.reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                if (!ch) return
                rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name)
            } else {
                const cp = conversation.channelPostsForTest()
                const lines = (cp.posts || []).filter(g => g.replies.length > 3).map(g => {
                    var r = cp.repliesForTest(g.id)
                    return { post: g.id, line: r.line, bold: r.bold, hidden: g.replies[g.replies.length - 4].id, readTo: r.post ? r.post.thread_read_to : 0, bookmark: r.post ? r.post.thread_bookmark : 0 }
                }).slice(-4)
                const now = JSON.stringify(lines.map(l => [l.post, l.line, l.bold, l.readTo]))
                log("t=" + tick * 5, "channelReadTo", cp.channelReadTo, "postView", conversation.postViewRoot || "-", lines)
                if (now !== last && dir) window.contentItem.grabToImage(r => r.saveToFile(dir + "/rw-" + tick + ".png"))
                last = now
                if (openAfter && !opened && tick * 5 >= openAfter) {
                    const b = lines.filter(l => l.bold).pop()
                    if (b) { opened = b.post; openedAt = tick; log("open", b.post); conversation.openPostView(b.post) }
                }
                if (opened && openedAt >= 0 && tick === openedAt + 3) { log("back to channel"); conversation.postViewRoot = "" }
                if (tick * 5 >= secs) { stop(); Qt.quit(); return }
            }
            tick++
        }
    }
    ]
}
