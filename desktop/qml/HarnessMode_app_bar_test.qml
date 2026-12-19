// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-bar-test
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

    Timer {
        readonly property var ops: Qt.application.arguments.some(a => a.startsWith("--app-bar-test"))
            ? ((Qt.application.arguments.find(a => a.startsWith("--app-bar-test=")) || "").slice(15) || "menus").split(",") : []
        running: Qt.application.arguments.some(a => a.startsWith("--app-bar-test")) && ops.length > 0 && backend.signedIn && rail.barApps.length > 0
        interval: 4000; repeat: true
        property int idx: -1
        function tile(name) {
            for (let i = 0; i < rail.repeaterForTest().count; i++) { const it = rail.repeaterForTest().itemAt(i); if (it && it.modelData.label === name) return it }
            return null
        }
        function state() {
            return rail.barEntries.map(e => e.label + (e.app ? "=" + e.app.order : "")).join(" ") + " | store " + (rail.storeUnpinned ? "unpinned" : "pinned")
                + " | flyout " + rail.flyoutEntries.map(e => e.label).join(", ")
                // The app in use and the bar's extra tile, and View more
                // apps' rows as drawn (TASK-0556).
                + " | current " + rail.current + " | hoisted " + rail.hoistedEntries.map(e => e.label).join(", ")
                + " | rows " + rail.moreAppsRowsForTest("").join(", ")
                // The tiles the bar shows and the pinned apps that don't
                // fit, in a window this tall (TASK-0558).
                + " | shown " + rail.shownEntries.map(e => e.label).join(", ") + " | overflow " + rail.overflowEntries.map(e => e.label).join(", ")
                + " | window " + window.height + " rail " + rail.height
        }
        onTriggered: {
            if (idx < 0) { console.warn("APPBAR start", state()); idx = 0; return }
            if (idx >= ops.length) { if (Qt.application.arguments.indexOf("--app-bar-stay") < 0) Qt.quit(); stop(); return }
            const op = ops[idx++]
            const [verb, name, arg] = op.split(":")
            // (The open flyout stays for flyoutstate, clear and instore.)
            if (["flyoutstate", "clear", "instore"].indexOf(verb) < 0) rail.closeMenusForTest()
            const flyKey = n => { var e = rail.flyoutEntries.concat(rail.overflowEntries).find(f => f.label === n); return e ? e.key : "" }
            const pickIn = (n, label) => { var t = tile(n); if (t) return t.menuForTest() && t.pickForTest(label); var k = flyKey(n); return k ? rail.flyoutPickForTest(k, label) : false }
            let r = ""
            if (verb === "menus") {
                const out = {}
                for (const e of rail.apps) { const t = tile(e.label); if (t) { out["bar " + e.label] = t.menuForTest().join(" ; ") } }
                for (const e of rail.flyoutEntries) out["flyout " + e.label] = rail.flyoutMenuForTest(e.key).join(" ; ")
                if (rail.storeUnpinned) out["flyout Store"] = rail.flyoutMenuForTest("add").join(" ; ")
                for (const k in out) console.warn("APPBAR menu", k, "::", out[k])
                r = "listed"
            } else if (verb === "shot") {
                const t = tile(name); if (t) { r = t.menuForTest().join(" ; "); Qt.callLater(() => window.contentItem.grabToImage(g => g.saveToFile(window.shotPath.replace(".png", "-app-bar-" + name.replace(/\W/g, "") + ".png")))) }
            } else if (verb === "flyout") {
                rail.openFlyout(); Qt.callLater(() => window.contentItem.grabToImage(g => g.saveToFile(window.shotPath.replace(".png", "-app-bar-flyout.png")))); r = "open"
            // open:<app>: that View more apps row picked (the app takes the
            // bar's extra slot); go:<key>: another app picked (rail.pick);
            // rail:<app>: what that tile draws (TASK-0555: glyph, tinted
            // outline or colour icon) and app-bar-rail-<app>-<selected>.png.
            } else if (verb === "open") {
                const k = flyKey(name); if (k) { rail.openApp(k); r = k }
            } else if (verb === "go") { rail.pick(name); r = name
            // search:<text>: View more apps open with <text> in its search
            // box; the rows' keys and app-bar-search-<text>.png.
            } else if (verb === "search") {
                rail.openFlyout()
                r = rail.moreAppsRowsForTest(name, false).join(", ")
                const f = window.shotPath.replace(".png", "-app-bar-search-" + name.replace(/\W/g, "") + ".png")
                Qt.callLater(() => { rail.moreAppsRowsForTest(name, true); Qt.callLater(() => window.contentItem.grabToImage(g => g.saveToFile(f))) })
            // height:<px>: the window that tall (TASK-0558); flyoutstate:
            // the open View more apps' heights, clear button and No
            // results found (TASK-0559); clear / instore: its clear button
            // or Search in Store pressed (then the Store's search).
            } else if (verb === "height") { window.height = parseInt(name); r = name
            } else if (verb === "flyoutstate") { r = JSON.stringify(rail.flyoutStateForTest())
            } else if (verb === "clear") { rail.clearSearchForTest(); r = JSON.stringify(rail.flyoutStateForTest())
            } else if (verb === "instore") {
                rail.searchInStoreForTest()
                const f = window.shotPath.replace(".png", "-app-bar-instore.png")
                r = rail.current
                Qt.callLater(() => { console.warn("APPBAR store", window.store ? window.store.query : "", window.store ? window.store.page : ""); window.contentItem.grabToImage(g => g.saveToFile(f)) })
            } else if (verb === "rail") {
                const t = tile(name)
                if (t) {
                    const e = t.modelData
                    r = JSON.stringify({ selected: t.selected, glyph: e.iconUrl || e.image ? "" : e.icon, outline: e.iconUrl || "", colour: e.image || "", size: e.image ? e.imageSize : 0,
                        core: e.app ? e.app.core : null })
                    const f = window.shotPath.replace(".png", "-app-bar-rail-" + name.replace(/\W/g, "") + "-" + (t.selected ? "selected" : "unselected") + ".png")
                    Qt.callLater(() => window.contentItem.grabToImage(g => g.saveToFile(f)))
                }
            } else if (verb === "pin") r = pickIn(name, qsTr("Pin"))
            else if (verb === "unpin") r = pickIn(name, qsTr("Unpin"))
            else if (verb === "up") r = pickIn(name, qsTr("Move up"))
            else if (verb === "down") r = pickIn(name, qsTr("Move down"))
            else if (verb === "window") r = pickIn(name, qsTr("Open in new window"))
            // split:on / split:off: Settings' Separate / Combined (Teams'
            // synced simpleCollabUserSettings), to look at split view.
            else if (verb === "split") { settingsBackend.changeSetting("prop", "simpleCollabUserSettings", JSON.stringify({ hasUserEnabledAdaptiveRailForDesktop: true, hasUserEnabledUnifiedAppForDesktop: name !== "on" })); r = name }
            else if (verb === "wlist") { const w = window.appWindows[name]; r = w ? JSON.stringify(w.listForTest()) : "no window" }
            else if (verb === "wshot") {
                // wshot:<key>[:<chat id to show>]: that app's window, pictured.
                const w = window.appWindows[name]
                if (w) {
                    if (arg && w.showChat) {
                        const cid = op.slice(op.indexOf(arg))
                        let ch = chatList.chats.find(c => c.id === cid)
                        for (const t of (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : [])) if (!ch) ch = (t.channels || []).find(c => c.id === cid)
                        w.showChat(cid, ch ? ch.name : "")
                    }
                    r = JSON.stringify({ title: w.title, size: [w.width, w.height], chat: w.chatId || "" })
                    w.contentItem.grabToImage(g => g.saveToFile(window.shotPath.replace(".png", "-app-window-" + name + ".png")))
                }
            } else if (verb === "core") { r = !!window.popOutCore(name)   // core:<key>: that app's window directly
            } else if (verb === "wtab") { const w = window.appWindows[name]; if (w) { const c = w.conversationForTest(); r = JSON.stringify({ tabs: c.tabNames, shown: c.windowTabs }) }
            } else if (verb === "wplus") {
                // wplus:<key>: the window's chat's "+" (Add a tab); its picker
                // in that window (app-window-<key>-picker.png 2 s later), or
                // wplus:<key>:close to close it.
                const w = window.appWindows[name]
                if (w && arg === "close") { w.tabPickerForTest().close(); r = "closed" }
                else if (w) {
                    w.conversationForTest().addTab()
                    const p = w.tabPickerForTest()
                    r = JSON.stringify({ inWindow: p.opened, mainPicker: tabPicker.opened, size: [p.width, p.height], window: [w.width, w.height] })
                    pickerShot.target = w; pickerShot.key = name; pickerShot.restart()
                }
            } else if (verb === "wevents") {
                // wevents:events: the Events window's state (Discover's lists),
                // and the main window's Events for comparison.
                const w = window.appWindows[name]; const ev = w && w.eventsForTest ? w.eventsForTest() : null
                r = JSON.stringify({ window: ev ? JSON.parse(ev.stateForTest()) : null, past: ev && ev.discoverData ? (ev.discoverData.past || []).map(c => c.title) : null })
            } else if (verb === "wclose") { const w = window.appWindows[name]; if (w) { w.close(); r = true } }
            // tip:<app>: that tile's tooltip shown (as on hover), then its
            // place in the window and whether it is a popup over the panes
            // beside the bar (Teams: 4 px right of the bar, centred on the
            // button), and app-bar-tip-<app>.png; tip:<app>:off hides it.
            else if (verb === "tip") {
                const t = tile(name)
                if (t) {
                    tipCheck.target = t; tipCheck.key = name.replace(/\W/g, "")
                    t.tipShownForTest = arg !== "off"
                    if (arg !== "off") tipCheck.restart()
                    r = arg !== "off" ? "shown" : "hidden"
                }
            }
            else if (verb === "block") r = pickIn(name, qsTr("Block bot conversation"))
            else if (verb === "unblock") r = pickIn(name, qsTr("Unblock bot conversation"))
            else if (verb === "botchat") { const a = rail.barApps.find(x => x.name === name); const c = rail.botChat(a); r = JSON.stringify({ bot: a ? a.bot_id : "", chat: c ? c.id : "", blocked: c ? !!c.messagingDisabled : null }) }
            else if (verb === "storeunpin") r = pickIn(qsTr("Store"), qsTr("Unpin"))
            else if (verb === "storepin") r = rail.flyoutPickForTest("add", qsTr("Pin"))
            else if (verb === "uninstall") { r = pickIn(name, qsTr("Uninstall")); if (r) Qt.callLater(() => { console.warn("APPBAR dialog", appUninstall.title, "/", appUninstall.body); appUninstall.close(); appUninstall.confirmed() }) }
            else if (verb === "move") {
                const a = rail.barApp((rail.barEntries.find(e => e.label === name) || {}).key || "") || rail.barApps.find(x => x.name === name)
                if (a) { rail.barChangeRequested(a.id, "move", parseInt(arg)); r = true }
            } else if (verb === "moveid" || verb === "unpinid" || verb === "pinid") {
                // By app id (an app the bar doesn't show by name).
                rail.barChangeRequested(name, verb === "moveid" ? "move" : verb === "unpinid" ? "unpin" : "pin", parseInt(arg || "0")); r = true
            } else if (verb === "customize") {
                r = pickIn(rail.barEntries[0].label, qsTr("Customize app bar"))
                Qt.callLater(() => window.contentItem.grabToImage(g => g.saveToFile(window.shotPath.replace(".png", "-app-bar-customize.png"))))
            }
            console.warn("APPBAR", op, "->", r)
            Qt.callLater(() => console.warn("APPBAR after", op, state()))
        }
    }
    ]
}
