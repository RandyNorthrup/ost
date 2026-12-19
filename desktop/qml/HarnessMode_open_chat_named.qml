// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --open-chat-named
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

    // --open-chat-named=<name start> (~ for spaces): open the first chat whose
    // name starts with it, log its id, its kind (backroom) and its newest
    // rows (CHATNAMED lines: system rows' text, call rows and recap cards),
    // capture chat-named.png at the newest messages, then quit.
    Timer {
        readonly property string want: { const a = Qt.application.arguments.find(a => a.startsWith("--open-chat-named=")); return a ? a.slice(18).replace(/~/g, " ") : "" }
        running: Qt.application.arguments.some(a => a.startsWith("--open-chat-named=")) && want.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const log = (...a) => console.warn("CHATNAMED", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const all = chatList.chats.filter(c => (c.name || "").indexOf(want) >= 0)
            // Several chats can share the name (a meeting's chat and its
            // group chat): the last one asked for with --open-chat-index.
            const ia = Qt.application.arguments.find(a => a.startsWith("--open-chat-index="))
            const c = all[ia ? Number(ia.slice(18)) : 0]
            if (step === 0 && all.length > 1) log("same name", all.map(x => ({ id: x.id, backroom: x.backroom || "" })))
            if (!c) {
                if (waited++ === 5) log("none; backroom chats", chatList.chats.filter(x => x.backroom).map(x => x.name + " [" + x.backroom + "]"))
                if (waited > 20) Qt.quit()
                return
            }
            if (step === 0) { log("chat", { id: c.id, name: c.name, backroom: c.backroom || "", topic: c.topic || "", creator: !!c.isCreator }); chatBackend.selectChat(c.id, c.name) }
            else if (step === 3) {
                conversation.jumpToNewest()
                for (const m of (conversation.messages || []).slice(-12))
                    log("row", { kind: m.kind, state: m.call_state || "", text: String(m.text || "").slice(0, 160), recap: m.recap ? { subject: m.recap.subject, start: m.recap.start, end: m.recap.end, recs: (m.recap.recordings || []).map(r => ({ s: r.duration_seconds, days: r.expires_days, thumb: !!r.thumb_local })), transcript: m.recap.transcript } : null })
            } else if (step === 5) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-chat-named.png")))
            else if (step === 7) { Qt.quit(); return }
            step++
        }
    }
    ]
}
