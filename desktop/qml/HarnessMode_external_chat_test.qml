// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --external-chat-test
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

    // --external-chat-test=<chat id> with --shots=<dir>: a chat with someone
    // on Teams free (TASK-0289): the chat opened (with
    // --external-request-look its request pane, even once answered; EXTCHAT lines: the header
    // flags, the banner, the compose note and tools, the call buttons;
    // external-chat.png), then with --external-preview its "preview their
    // messages." (external-preview.png), with --external-accept Accept
    // (external-accepted.png), and with --external-send=<text> that text
    // sent from its box (external-sent.png); then it waits for
    // --external-wait=<text> to arrive (external-reply.png) for up to two
    // minutes, and quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--external-chat-test=")) && backend.signedIn && chatList.chats.length > 1
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const has = k => Qt.application.arguments.indexOf(k) >= 0
            const log = (...a) => console.warn("EXTCHAT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const dir = (arg("--shots") || ".") + "/"
            const shot = tag => window.contentItem.grabToImage(r => { r.saveToFile(dir + tag + ".png"); log("shot", tag) })
            const id = decodeURIComponent(arg("--external-chat-test"))
            const c = conversation
            const state = () => ({ chat: c.chatId, name: c.chatName, isGroup: c.isGroup, external: c.externalChat, oneOnOne: c.externalOneOnOne,
                request: c.chatRequest, person: c.externalPerson, photo: c.chatPhotoId, callsDisabled: c.callsDisabled, callsTip: c.callsOffTip,
                tools: c.composeBox.toolModel.map(t => t.id), note: c.composeBox.noteText, members: c.chatMembers.map(m => m.name + " " + m.mri + " " + (m.mail || "")),
                messages: c.messages.filter(m => m.kind === "message").slice(-3).map(m => (m.sender || "") + ": " + (m.text || "").slice(0, 60)) })
            if (step === 0) { rail.current = "chat"; const e = chatList.chats.find(x => x.id === id); log("listed", e ? { name: e.name, isGroup: e.isGroup, peerMri: e.peerMri, request: e.request, external: e.external } : null); chatBackend.selectChat(id, e ? e.name : "") }
            else if (step === 2 && has("--external-request-look")) c.requestLookForTest = true
            else if (step === 3) { log("state", state()); shot("external-chat") }
            else if (step === 4 && has("--external-preview") && c.chatRequest) { c.requestPreview = true }
            else if (step === 6 && has("--external-preview") && c.chatRequest) { log("preview", state()); shot("external-preview") }
            else if (step === 7 && has("--external-accept") && c.chatRequest) { log("accepting"); chatBackend.answerChatRequest(c.chatId, c.externalPerson.mri, "accept") }
            else if (step === 10 && has("--external-accept")) { log("after accept", state()); shot("external-accepted") }
            else if (step === 11 && arg("--external-send")) { c.setComposeText(decodeURIComponent(arg("--external-send"))); c.sendForTest(); log("sent") }
            else if (step === 14 && arg("--external-send")) { log("after send", state()); shot("external-sent") }
            else if (step === 15) {
                const want = decodeURIComponent(arg("--external-wait"))
                if (want && !c.messages.some(m => (m.text || "").indexOf(want) >= 0) && waited++ < 48) return
                if (want) { log("reply", waited, state()); shot("external-reply") }
            }
            else if (step === 17) Qt.quit()
            step++
        }
    }
    ]
}
