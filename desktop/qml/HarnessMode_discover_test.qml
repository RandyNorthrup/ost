// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --discover-test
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

    // --discover-test [--shots=dir] (TASK-0365): Quick views ▸ Discover:
    // the feed (logged and shot), a card's ··· menu, the end of the feed and
    // the settings dialog. Nothing is changed; quit.
    Timer {
        running: Qt.application.arguments.indexOf("--discover-test") >= 0 && backend.signedIn && chatList.chats.length > 0 && chatList.teams.length > 0
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "discover-" + n + ".png"))
            const st = step++
            if (st === 0) { rail.current = "chat"; chatList.openQuick("discover") }
            else if (st === 6) { console.warn("DISCOVER items", JSON.stringify(needDiscover().itemsForTest().map(i => [i.reason, i.team_name, i.post_id, i.author_name]))); shot("feed") }
            else if (st === 7) { const i0 = needDiscover().itemsForTest()[0]; if (i0) console.warn("DISCOVER thread0", JSON.stringify((needDiscover().threads[i0.channel_id + ";messageid=" + i0.post_id] || []).map(m => [m.id, m.kind, m.sender, (m.text || "").slice(0, 30), m.time, !!m.deleted, m.client_message_id || ""]))); needDiscover().openFirstMenuForTest() }
            else if (st === 8) { console.warn("DISCOVER menu", JSON.stringify(needDiscover().firstMenuForTest())); shot("menu") }
            else if (st === 9) { needDiscover().closeMenusForTest(); needDiscover().scrollToEndForTest() }
            else if (st === 11) needDiscover().scrollToEndForTest()
            else if (st === 13) needDiscover().scrollToEndForTest()
            else if (st === 15) { console.warn("DISCOVER end", needDiscover().itemsForTest().length, needDiscover().ended); shot("end") }
            else if (st === 16) needDiscover().settingsForTest().start()
            else if (st === 18) shot("settings")
            else if (st === 19) needDiscover().settingsForTest().close()
            // With --discover-hide: hide the first post's channel, show the
            // hidden card and Settings listing it, then Undo (nothing left).
            else if (st === 20 && Qt.application.arguments.indexOf("--discover-hide") < 0) Qt.quit()
            else if (st === 20) { needDiscover().scrollToTopForTest(); needDiscover().hide(needDiscover().itemsForTest()[0], "CHANNEL") }
            else if (st === 22) shot("hidden")
            else if (st === 23) needDiscover().settingsForTest().start()
            else if (st === 25) { console.warn("DISCOVER excluded", JSON.stringify(needDiscover().settingsForTest().list)); shot("settings-listed") }
            else if (st === 26) { needDiscover().settingsForTest().close(); needDiscover().undoHide(needDiscover().itemsForTest()[0]) }
            else if (st === 28) { needDiscover().settingsForTest().start() }
            else if (st === 30) { console.warn("DISCOVER excluded after undo", JSON.stringify(needDiscover().settingsForTest().list)); needDiscover().settingsForTest().close() }
            // With --discover-feedback: Is this useful? Yes on the first post.
            else if (st === 31 && Qt.application.arguments.indexOf("--discover-feedback") < 0) Qt.quit()
            else if (st === 31) needDiscover().sendFeedback(needDiscover().itemsForTest()[0], true)
            else if (st === 33) { shot("feedback"); const i0 = needDiscover().itemsForTest()[0]; chatBackend.toggleReaction(i0.post_id, "like", true) }
            else if (st === 37) { const i0 = needDiscover().itemsForTest()[0]; const p = (needDiscover().threads[i0.channel_id + ";messageid=" + i0.post_id] || []).find(m => m.id === i0.post_id); console.warn("DISCOVER reacted", JSON.stringify(p ? p.reactions : null)); shot("reacted"); chatBackend.toggleReaction(i0.post_id, "like", false) }
            else if (st === 41) { const i0 = needDiscover().itemsForTest()[0]; const p = (needDiscover().threads[i0.channel_id + ";messageid=" + i0.post_id] || []).find(m => m.id === i0.post_id); console.warn("DISCOVER unreacted", JSON.stringify(p ? p.reactions : null)); Qt.quit() }
        }
    }
    ]
}
