// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chatlist-menu-test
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

    // --chatlist-menu-test with --shots=<dir>: the chat list's ··· menu (CHATLIST
    // menu rows), its Mark all as read options, Shift+Esc's confirmation
    // (opened and closed again: nothing is marked), and the list's width:
    // Teams' default for the window, a drag to 400 and below 280 (clamped),
    // ArrowRight on the divider, the kept vw, and a double-click reset.
    // The width setting is put back as it was.
    Timer {
        running: Qt.application.arguments.indexOf("--chatlist-menu-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property string keptVw: ""
        onTriggered: {
            const st = step++
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "chatlist-" + n + ".png"))
            const r2 = v => Math.round(v * 100) / 100
            const rowsOf = m => {
                var out = []
                var walk = it => { for (var i = 0; i < it.children.length; i++) { var c = it.children[i]; if (!c.visible) continue; if (c.modelData !== undefined && c.modelData && (c.modelData.label || c.modelData.separator)) { var q = c.mapToItem(m.contentItem, 0, 0); out.push([c.modelData.separator ? "|" : c.modelData.label, r2(q.y), r2(c.height), c.modelData.keys || "", c.modelData.split ? "split" : ""]) } else walk(c) } }
                walk(m.contentItem)
                return out
            }
            if (st === 0) { keptVw = settingsBackend.setting("listWidthVw") || ""; settingsBackend.setSetting("listWidthVw", ""); chatList.widthVw = -1 }
            else if (st === 1) console.warn("CHATLIST width", window.width, chatList.width, "default", chatList.defaultWidth, "max", chatList.maxWidth)
            else if (st === 2) shot("default")
            else if (st === 3) chatList.openListMenuForTest()
            else if (st === 4) {
                const m = chatList.listMenuForTest()
                const p = m.contentItem.mapToItem(null, 0, 0)
                console.warn("CHATLIST menu", r2(p.x), r2(p.y), r2(m.width), r2(m.height), JSON.stringify(rowsOf(m)))
                shot("menu")
            }
            else if (st === 5) chatList.openMarkAllSubmenuForTest()
            else if (st === 6) {
                const sm = chatList.listMenuForTest().subMenu
                if (sm) { const p = sm.contentItem.mapToItem(null, 0, 0); console.warn("CHATLIST markall", r2(p.x), r2(p.y), r2(sm.width), JSON.stringify(rowsOf(sm))) }
                shot("menu-markall")
            }
            else if (st === 7) { chatList.listMenuForTest().close(); window.shiftEscMarkAll() }
            else if (st === 8) {
                const p = markAllDialog.contentItem.mapToItem(null, 0, 0)
                console.warn("CHATLIST dialog", markAllDialog.opened, r2(markAllDialog.width), r2(markAllDialog.height), markAllDialog.title, "|", markAllDialog.body)
                shot("maar-dialog")
            }
            else if (st === 9) markAllDialog.checked = true
            else if (st === 10) shot("maar-dialog-checked")
            else if (st === 11) markAllDialog.close()
            else if (st === 12) { console.warn("CHATLIST skip setting", JSON.stringify(settingsBackend.setting("skipMarkAllAsReadConfirmDialog"))); chatList.setWidthPx(400) }
            else if (st === 13) { console.warn("CHATLIST drag 400 ->", chatList.width, "vw", r2(chatList.widthVw)); shot("wide") }
            else if (st === 14) chatList.setWidthPx(200)
            else if (st === 15) { console.warn("CHATLIST drag 200 ->", chatList.width); chatList.setWidthPx(chatList.width + 20) }
            else if (st === 16) console.warn("CHATLIST arrow right ->", chatList.width, "kept", settingsBackend.setting("listWidthVw"))
            else if (st === 17) chatList.resetWidth()
            else if (st === 18) { console.warn("CHATLIST reset ->", chatList.width, "kept", settingsBackend.setting("listWidthVw")); shot("reset") }
            else if (st === 19) { settingsBackend.setSetting("listWidthVw", keptVw); console.warn("CHATLIST restored", JSON.stringify(keptVw)); Qt.quit() }
        }
    }
    ]
}
