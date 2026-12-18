// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --reorder-test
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

    // --reorder-test=<section name|teams> with --shots=<dir>: Teams'
    // reordering in that section (or Teams and channels). Settings ▸
    // Accessibility with "Turn on single pointer controls" turned on; the
    // second row's menu (Start reordering); Move Up, then Move Down (back
    // as it was); then a drag of the first row below the second (the
    // overlay and drop line captured mid-drag), and a drag back. Each step
    // logs REORDER lines with the order shown and, after the server
    // answers, the order it keeps. The setting is put back at the end.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--reorder-test=")) && !Qt.application.arguments.some(a => a.startsWith("--reorder-drag=")) && backend.signedIn && chatList.folders.length > 0 && chatList.folders[0].id !== ""
        interval: 2500; repeat: true
        property int step: 0
        property string group: ""
        property bool before: false
        property var start: []
        onTriggered: {
            const st = step++
            const arg = k => { var a = Qt.application.arguments.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp/act") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "reorder-" + n + ".png"))
            const log = (...a) => console.warn("REORDER", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const names = () => {
                if (group === "teams") return chatList.teams.map(t => t.name)
                var f = chatList.folders.find(f => f.id === group)
                return f ? f.items.map(id => (chatList.chats.find(c => c.id === id) || { name: id }).name) : []
            }
            const rowOf = k => chatList.dragRows[group + "|" + k]
            const scene = (it, dy) => it.mapToItem(null, it.width / 2, dy)
            if (st === 0) {
                const want = arg("--reorder-test")
                const f = chatList.folders.find(f => f.title === want)
                group = want === "teams" ? "teams" : f ? f.id : ""
                if (!group) { log("no such section", want); Qt.quit(); return }
                rail.current = "settings"; needSettings().pageForTest("accessibility")
                before = window.singlePointReordering
                settingsBackend.setSetting("singlePointReordering", "true"); window.singlePointReordering = true
            }
            else if (st === 1) shot("setting")
            else if (st === 2) {
                rail.current = "chat"
                start = chatList.groupOrder(group)
                log("start", group, names(), JSON.stringify(start))
                if (start.length < 2) { log("needs two rows"); Qt.quit(); return }
                const it = rowOf(start[1])
                if (it) chatList.scrollIntoViewForTest(it)
            }
            else if (st === 3) {
                // The second row's menu, with Start reordering.
                if (group === "teams") { const t = chatList.teams.find(t => t.thread_id === start[1]); chatList.openTeamMenu(t, rowOf(start[1]), 60, 30); log("menu", JSON.stringify(chatList.teamMenuForTest().menu.items.map(i => i.label || "-"))) }
                else { chatList.openRowMenuForTest(start[1]); const r = chatList.rowsForTest[start[1]]; log("menu", r ? JSON.stringify(r.menuItemsForTest().map(i => i.label || "-")) : "no row") }
            }
            else if (st === 4) shot("menu")
            else if (st === 5) {
                if (group === "teams") chatList.teamMenuForTest().menu.close(); else chatList.closeRowMenuForTest()
                chatList.startReorder(group, start[1])
            }
            else if (st === 6) { log("reordering", chatList.reorderKey, "focused", chatList.reorderButtonFocused); shot("mode") }
            else if (st === 7) { chatList.reorderStep(-1); log("moved up", names()) }
            else if (st === 9) {
                log("kept", names(), "still reordering", chatList.reorderKey === start[1]); shot("moved-up")
                // --reorder-only-up: leave it moved (to compare with Teams;
                // the same run again moves it back when there are two).
                if (Qt.application.arguments.indexOf("--reorder-only-up") >= 0) {
                    chatList.stopReorder()
                    settingsBackend.setSetting("singlePointReordering", before ? "true" : "false"); window.singlePointReordering = before
                    step = 30
                }
            }
            else if (st === 32) Qt.quit()
            else if (st === 10) chatList.reorderStep(1)
            else if (st === 12) { log("back", names(), JSON.stringify(chatList.groupOrder(group)) === JSON.stringify(start)); chatList.stopReorder() }
            else if (st === 13) {
                // Drag the first row below the second.
                const a = rowOf(start[0])
                if (!a) { log("rows not shown"); return }
                chatList.dragStart(group, start[0], { name: names()[0], kind: group === "teams" ? "team" : "chat", photoId: group === "teams" ? "team:" + (chatList.teams.find(t => t.thread_id === start[0]) || {}).id : "" }, a, Qt.point(a.width / 2, a.dragHeight / 2))
                chatList.dragMove(scene(a, a.dragHeight / 2))
            }
            else if (st === 14) { const b = rowOf(start[1]); chatList.dragMove(scene(b, b.dragHeight * 0.8)); log("dragging", JSON.stringify(chatList.dropAt)) }
            else if (st === 15) shot("drag")
            else if (st === 16) { chatList.dragEnd(); log("dropped", names()) }
            else if (st === 18) {
                log("kept", names())
                const now = chatList.groupOrder(group)
                const a = rowOf(now[1])
                if (a) { chatList.dragStart(group, now[1], { name: "", kind: "chat" }, a, Qt.point(a.width / 2, a.dragHeight / 2)); chatList.dragMove(scene(a, a.dragHeight / 2)) }
            }
            else if (st === 19) { const now = chatList.groupOrder(group); const b = rowOf(now[0]); if (b) chatList.dragMove(scene(b, 2)); log("dragging back", JSON.stringify(chatList.dropAt)); chatList.dragEnd() }
            else if (st === 21) {
                log("back", names(), JSON.stringify(chatList.groupOrder(group)) === JSON.stringify(start))
                settingsBackend.setSetting("singlePointReordering", before ? "true" : "false"); window.singlePointReordering = before
                shot("end")
            }
            else if (st === 22) Qt.quit()
        }
    },

    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--reorder-test=")) && Qt.application.arguments.some(a => a.startsWith("--reorder-drag=")) && backend.signedIn && chatList.folders.length > 0 && chatList.folders[0].id !== ""
        interval: 2500; repeat: true
        property int step: 0
        property string group: ""
        property var start: []
        property string key: ""
        onTriggered: {
            const st = step++
            const arg = k => { var a = Qt.application.arguments.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp/act") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "reorder-drag-" + n + ".png"))
            const log = (...a) => console.warn("REORDER", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const nameOf = id => { var c = chatList.chats.find(c => c.id === id); if (c) return c.name; for (var t of chatList.teams) { var ch = (t.channels || []).find(ch => ch.id === id); if (ch) return ch.name + " (" + t.name + ")" } return id }
            const names = () => chatList.groupOrder(group).map(nameOf)
            const rowOf = k => chatList.dragRows[group + "|" + k]
            const [from, to] = arg("--reorder-drag").split(":").map(n => parseInt(n))
            // Press on row a's middle, release over row b (above its middle
            // when moving up, below it when moving down).
            const drag = (a, b, up) => {
                var ra = rowOf(a), rb = rowOf(b)
                if (!ra || !rb) { log("rows not shown", a, b); return false }
                var p = ra.mapToItem(reorderTyper, ra.width / 2, ra.dragHeight / 2)
                var q = rb.mapToItem(reorderTyper, rb.width / 2, rb.dragHeight * (up ? 0.25 : 0.75))
                log("mouse drag", nameOf(a), "from", Math.round(p.x), Math.round(p.y), "to", nameOf(b), Math.round(q.x), Math.round(q.y))
                reorderTyper.drag(p.x, p.y, q.x, q.y)
                return true
            }
            if (st === 0) {
                rail.current = "chat"
                const want = arg("--reorder-test").replace(/~/g, " ")
                const f = chatList.folders.find(f => f.title === want)
                group = f ? f.id : ""
                if (!group) { log("no such section", want, JSON.stringify(chatList.folders.map(f => f.title))); Qt.quit(); return }
                start = chatList.groupOrder(group)
                log("start", want, group, "reorderable", chatList.sectionReorderable(f), names(), JSON.stringify(start))
                if (!(from >= 0 && to >= 0 && from < start.length && to < start.length && from !== to)) { log("bad rows", from, to, start.length); Qt.quit(); return }
                key = start[from]
                const it = rowOf(start[Math.min(from, to)])
                if (it) chatList.scrollIntoViewForTest(it)
            }
            else if (st === 1) shot("before")
            else if (st === 2) { if (!drag(key, start[to], to < from)) { Qt.quit(); return } }
            else if (st === 3) { log("dropped", names(), "moved to", chatList.groupOrder(group).indexOf(key)); shot("dropped") }
            else if (st === 6) {
                log("kept", names(), "at", chatList.groupOrder(group).indexOf(key), "as asked", chatList.groupOrder(group).indexOf(key) === to)
                if (Qt.application.arguments.indexOf("--reorder-leave") >= 0) { step = 20; return }
                const now = chatList.groupOrder(group)
                drag(key, now[from], from < to)
            }
            else if (st === 7) log("dragged back", names())
            else if (st === 10) { log("back", names(), JSON.stringify(chatList.groupOrder(group)) === JSON.stringify(start)); shot("end") }
            else if (st === 11 || st === 21) Qt.quit()
        }
    }
    ]
}
