// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --banner-focus-test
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

    // --banner-focus-test: banners never take the keyboard (TASK-0634).
    // Opens the test group chat, focuses its compose box (BANNERFOCUS ready),
    // then raises a banner every 700 ms for 25 s while something outside
    // types into the window; each line says whether the main window is
    // still active and the compose box still has the focus. At the end:
    // Ctrl+Alt+T and a click in Send a quick reply still take the keyboard
    // (BANNERFOCUS ctrl+alt+t took keys, quick reply took keys); at the end
    // the text typed (BANNERFOCUS typed), the draft cleared, nothing sent.
    Timer {
        running: Qt.application.arguments.indexOf("--banner-focus-test") >= 0 && backend.signedIn && chatList.chats.length > 0
        interval: 700; repeat: true
        property int step: 0
        property int lost: 0
        property string typed: ""
        property Item replyField: null
        onTriggered: {
            const st = step++
            const log = (...a) => console.warn("BANNERFOCUS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const c = conversation.composeForTest()
            const name = f => f ? (f.Accessible.name || f.objectName || String(f).split("(")[0]) : "none"
            if (st === 0) { rail.current = "chat"; const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } if (ch) chatBackend.selectChat(ch.id, ch.name); return }
            if (st < 6) return
            if (st === 6) { conversation.focusCompose(); log("ready", "active", window.active, "compose", conversation.input.activeFocus, "banner support", backend.bannerSupport()); return }
            if (st <= 42) {
                // (Through OST's own notification path: Settings' Test
                // notification, a banner where this desktop allows OST's own,
                // else the desktop's notification.)
                settingsBackend.testNotification()
                const ok = window.active && conversation.input.activeFocus
                if (!ok) lost++
                log(st - 6, "active", window.active, "compose", conversation.input.activeFocus, "banners", banners.active, "visible", banners.visible,
                    "main focus", name(window.activeFocusItem), "banner focus", name(banners.activeFocusItem), "takesKeys", banners.takesKeys)
                return
            }
            // Then the two ways in, which must still take the keyboard:
            // Ctrl+Alt+T (focusNewest) and a click in Send a quick reply
            // (its MouseArea's takeKeys on the field).
            if (st === 43) { typed = c.plainText(); banners.add({ id: "bf-reply", kind: "standard", title: "OST Test 2", text: "Banner focus check", chatId: "19:bannerfocus@unq.gbl.spaces", messageId: "1", senderMri: "", senderName: "OST Test 2", quickReply: true, seconds: 120, silent: true }); return }
            if (st === 45) { log("ctrl+alt+t", banners.focusNewest()); return }
            if (st === 48) { log("ctrl+alt+t took keys", !!banners.activeFocusItem && banners.active, "banner focus", name(banners.activeFocusItem), "takesKeys", banners.takesKeys, "main active", window.active); return }
            if (st === 49) {
                // (back to the main window first, so the reply's own path is what asks)
                window.requestActivate(); conversation.focusCompose()
                return
            }
            if (st === 51) {
                const find = it => { if (!it) return null; if (it.Accessible && it.Accessible.name === "Send a quick reply" && it.visible) return it; for (var ch of it.children) { var f = find(ch); if (f) return f } return null }
                replyField = find(banners.contentItem)
                log("main back", window.active && conversation.input.activeFocus, "takesKeys", banners.takesKeys, "reply field", !!replyField)
                if (replyField) banners.takeKeys(replyField)
                return
            }
            if (st === 54) { log("quick reply took keys", !!replyField && replyField.activeFocus && banners.active, "banner focus", name(banners.activeFocusItem), "takesKeys", banners.takesKeys); return }
            if (st === 55) { banners.dismiss("bf-reply"); window.requestActivate(); conversation.focusCompose(); return }
            if (st < 58) return
            log("typed", JSON.stringify(typed), "lost focus", lost, "after", "active", window.active, "compose", conversation.input.activeFocus, "takesKeys", banners.takesKeys)
            c.clear(); chatBackend.setDraft(chatBackend.currentChatId, "")
            log("done"); Qt.quit()
        }
    }
    ]
}
