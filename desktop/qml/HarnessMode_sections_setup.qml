// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sections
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

    // --sections-setup=<section>:<item>|<item>… [--sections-fav=<item>|…]
    // (~ for spaces; items are chat names or "Channel (Team)"): a section
    // of yours made with those items (Teams' New section, then Move to
    // section), and the --sections-fav items moved into Favorites;
    // --sections-teardown=<section> [--sections-unfav=<item>|…] deletes
    // that section (its items go back) and takes those out of Favorites.
    // SECTIONS lines with every section's items after.
    Timer {
        running: Qt.application.arguments.some(a => /^--sections-(setup|teardown)=/.test(a)) && backend.signedIn && chatList.folders.length > 0 && chatList.folders[0].id !== "" && chatList.chats.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property var queue: []
        onTriggered: {
            const st = step++
            const arg = k => { var a = Qt.application.arguments.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1).replace(/~/g, " ") : "" }
            const log = (...a) => console.warn("SECTIONS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const idOf = n => {
                var c = chatList.chats.find(c => c.name === n)
                if (c) return c.id
                for (var t of chatList.teams) for (var ch of (t.channels || [])) if (ch.name + " (" + t.name + ")" === n) return ch.id
                return ""
            }
            const nameOf = id => { var c = chatList.chats.find(c => c.id === id); if (c) return c.name; for (var t of chatList.teams) { var ch = (t.channels || []).find(ch => ch.id === id); if (ch) return ch.name + " (" + t.name + ")" } return id }
            const dump = () => log("now", chatList.folders.filter(f => f.kind === "Favorites" || chatList.isUsers(f)).map(f => ({ title: f.title, kind: f.kind, sort: f.sort, items: f.items.map(nameOf) })))
            const fav = chatList.folders.find(f => f.kind === "Favorites")
            const setup = arg("--sections-setup"), teardown = arg("--sections-teardown")
            if (st === 0) {
                rail.current = "chat"; dump()
                if (setup) {
                    const [name, list] = setup.split(":")
                    const ids = list.split("|").map(idOf)
                    log("items", list.split("|"), ids)
                    if (ids.some(i => !i)) { log("not found"); Qt.quit(); return }
                    chatBackend.folderAction("create", JSON.stringify({ name: name, item: ids[0] }))
                    queue = ids.slice(1).map(i => ({ item: i, section: name }))
                    for (const n of arg("--sections-fav").split("|").filter(n => n)) queue.push({ item: idOf(n), fav: true })
                } else {
                    const f = chatList.folders.find(f => f.title === teardown && chatList.isUsers(f))
                    if (f) chatBackend.folderAction("delete", JSON.stringify({ id: f.id }))
                    else log("no section", teardown)
                    for (const n of arg("--sections-unfav").split("|").filter(n => n)) queue.push({ item: idOf(n), unfav: true })
                }
            } else if (st >= 2 && queue.length) {
                const q = queue.shift()
                if (q.unfav) chatBackend.folderAction("remove", JSON.stringify({ item: q.item, from: fav.id }))
                else {
                    const to = q.fav ? fav : chatList.folders.find(f => f.title === q.section && chatList.isUsers(f))
                    if (!to) { log("section not there yet"); queue.unshift(q); return }
                    chatBackend.folderAction("move", JSON.stringify({ item: q.item, to: to.id }))
                }
                log("moved", nameOf(q.item), q.fav ? "Favorites" : q.unfav ? "out of Favorites" : q.section)
            } else if (st >= 2 && !queue.length) { step = 100 }
            else if (st === 102) dump()
            else if (st === 103) Qt.quit()
        }
    }
    ]
}
