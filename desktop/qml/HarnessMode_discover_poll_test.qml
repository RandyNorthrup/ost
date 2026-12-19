// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --discover-poll-test --discover-reply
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

    // --discover-poll-test [--shots=dir] (TASK-0377): Discover's New updates.
    // With the feed loaded, the first page it last had is made stale and
    // Discover polls as its 5-minute timer does: the prompt shows (shot, and
    // hovered); used, the feed loads again and it goes. With
    // --discover-reply=TEXT, Reply in thread on the first card sends TEXT,
    // then the reply is deleted again. Quits.
    Timer {
        readonly property string replyText: (Qt.application.arguments.find(a => a.startsWith("--discover-reply=")) || "").slice(17)
        running: (Qt.application.arguments.indexOf("--discover-poll-test") >= 0 || replyText.length > 0) && backend.signedIn && chatList.chats.length > 0 && chatList.teams.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property string replyId: ""
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "discover-" + n + ".png"))
            const poll = Qt.application.arguments.indexOf("--discover-poll-test") >= 0
            const st = step++
            const i0 = () => needDiscover().itemsForTest()[0]
            const replies = () => { var i = i0(); return i ? (needDiscover().threads[i.channel_id + ";messageid=" + i.post_id] || []).filter(m => m.id !== i.post_id) : [] }
            if (st === 0) { rail.current = "chat"; chatList.openQuick("discover") }
            else if (st === 5) {
                console.warn("DISCOVER poll interval", needDiscover().pollInterval, "state", JSON.stringify(needDiscover().newUpdatesForTest()))
                // --discover-timer: leave it to the 5-minute timer (quits after 6 minutes).
                if (Qt.application.arguments.indexOf("--discover-timer") >= 0) { console.warn("DISCOVER waiting for the timer"); step = 1000; return }
                if (!poll) { step = 11; return }
                needDiscover().setTopPostForTest("stale"); needDiscover().pollForTest()
            }
            else if (st === 7) { console.warn("DISCOVER polled", JSON.stringify(needDiscover().newUpdatesForTest())); shot("new-updates") }
            else if (st === 8) { const b = needDiscover().hoverNewUpdatesForTest(); const p = b.mapToItem(window.contentItem, b.width / 2, b.height / 2); console.warn("DISCOVER button centre", p.x, p.y) }
            else if (st === 9) needDiscover().showNewUpdates()
            else if (st === 10) { console.warn("DISCOVER refreshed", needDiscover().itemsForTest().length, JSON.stringify(needDiscover().newUpdatesForTest())); shot("refreshed") }
            else if (st === 11 && !replyText) Qt.quit()
            else if (st === 12) { console.warn("DISCOVER reply on", JSON.stringify([i0().team_name, i0().channel_name, i0().post_id]), "replies before", replies().length); needDiscover().scrollToTopForTest(); needDiscover().replyFirstForTest(replyText) }
            else if (st === 16) {
                const mine = replies().filter(m => m.mine && (m.text || "").indexOf(replyText) >= 0)
                console.warn("DISCOVER replied", mine.length, JSON.stringify(mine.map(m => [m.id, m.sender, m.text, !!m.pending])))
                shot("replied")
                replyId = mine.length ? mine[mine.length - 1].id : ""
            }
            else if (st === 17 && replyId) chatBackend.deleteMessage(replyId)
            else if (st === 21) {
                const left = replies().filter(m => m.id === replyId)
                console.warn("DISCOVER reply deleted", JSON.stringify(left.map(m => [m.id, !!m.deleted])))
                shot("reply-deleted")
            }
            else if (st === 22) Qt.quit()
            else if (st === 1120) { console.warn("DISCOVER after the timer", JSON.stringify(needDiscover().newUpdatesForTest())); Qt.quit() }
        }
    }
    ]
}
