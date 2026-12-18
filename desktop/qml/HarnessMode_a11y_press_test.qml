// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --a11y-press-test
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

    // --a11y-press-test (TASK-0662): an assistive technology's press and
    // toggle act as a click on the app bar's buttons (an app, More apps
    // and a row of its flyout), Settings' page tabs, the pre-join's
    // Microphone and Camera switches and the clip recorder's Close camera.
    // Each target is found by its accessible name and its action emitted
    // from QML (as AT-SPI's DoAction does); A11Y lines say whether the
    // click's effect followed. Nothing is placed or sent.
    Timer {
        running: Qt.application.arguments.indexOf("--a11y-press-test") >= 0 && backend.signedIn && chatList.chats.length > 0
        interval: 900; repeat: true
        property int step: 0
        property var win: null
        property var rec: null
        property int toggles: 0
        onTriggered: {
            const st = step++
            const log = (...a) => console.warn("A11Y", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            // The first visible item under `it` whose accessible name `ok` takes.
            const find = (it, ok) => {
                if (!it) return null
                if (it.visible && it.Accessible && ok(String(it.Accessible.name || ""), it)) return it
                var kids = it.children || []
                for (var i = 0; i < kids.length; i++) { var f = find(kids[i], ok); if (f) return f }
                return null
            }
            // (Popups such as More apps sit in the window's overlay, a child
            // of its content item.)
            const overlay = () => { var kids = window.contentItem.children; for (var i = 0; i < kids.length; i++) if (String(kids[i]).indexOf("QQuickOverlay") === 0) return kids[i]; return null }
            const label = key => { var e = rail.apps.find(a => a.key === key); return e ? e.label : "" }
            if (st === 0) { rail.current = "chat"; return }
            if (st === 1) {
                const b = find(rail, n => n === label("calendar") || n.indexOf(label("calendar") + " (") === 0)
                if (b) b.Accessible.pressAction()
                log("app bar", label("calendar"), "found", !!b, "opened", rail.current === "calendar")
                return
            }
            if (st === 2) {
                const b = find(rail, n => n === label("more") || n.indexOf(label("more") + " (") === 0)
                if (b) b.Accessible.pressAction()
                log("more apps", label("more"), "found", !!b)
                return
            }
            if (st === 3) {
                const open = rail.flyoutStateForTest().open
                const first = (rail.flyoutEntries || [])[0]
                const row = open && first ? find(overlay(), (n, it) => n === first.label && it.Accessible.role === Accessible.Button) : null
                log("more apps opened", open, "row", first ? first.label : "-", "found", !!row)
                if (row) row.Accessible.pressAction()
                return
            }
            if (st === 4) {
                log("more apps row", "flyout closed", !rail.flyoutStateForTest().open, "app", rail.current)
                rail.current = "settings"
                return
            }
            if (st === 5) {
                const sv = window.needSettings()
                const target = sv.pages.find(pg => pg.key !== sv.page && !pg.divider)
                const tab = target ? find(sv, (n, it) => n === target.label && it.Accessible.role === Accessible.PageTab) : null
                if (tab) tab.Accessible.pressAction()
                log("settings tab", target ? target.label : "-", "found", !!tab, "opened", !!target && sv.page === target.key)
                return
            }
            if (st === 6) {
                rail.current = "chat"
                win = window.needPreJoin()
                win.openFor("https://teams.microsoft.com/l/meetup-join/19%3ameeting_a11ypresstest%40thread.v2/0", "OST a11y press test (not joined)", "", "")
                return
            }
            if (st === 7) {
                const mic = find(win.contentItem, (n, it) => n === qsTr("Microphone") && it.Accessible.role === Accessible.CheckBox)
                const before = win.micOn
                if (mic) mic.Accessible.toggleAction()
                const afterToggle = win.micOn
                if (mic) mic.Accessible.pressAction()
                log("pre-join mic", "found", !!mic, "toggle flipped", afterToggle !== before, "press flipped back", win.micOn === before)
                const cam = find(win.contentItem, (n, it) => n === qsTr("Camera") && it.Accessible.role === Accessible.CheckBox)
                if (cam) cam.toggled.connect(on => { toggles++; log("pre-join camera toggled", on) })
                if (cam) cam.Accessible.toggleAction()
                log("pre-join camera", "found", !!cam, "asked", toggles, "now", win.cameraOn)
                if (win.cameraOn) cam.Accessible.toggleAction()
                return
            }
            if (st === 8) {
                log("pre-join camera after", win.cameraOn)
                win.cancel()
                const c = chatList.chats[0]
                chatBackend.selectChat(c.id, c.name)
                return
            }
            if (st === 9) {
                rec = conversation.clipRecorderForTest(); rec.testSilent = true; rec.openFor(chatBackend.currentChatId); rec.cameraOn = false
                return
            }
            if (st === 10) {
                const close = find(rec.contentItem, (n, it) => n === qsTr("Close camera") && it.Accessible.role === Accessible.Button)
                const was = rec.opened
                if (close) close.Accessible.pressAction()
                log("clip recorder close", "found", !!close, "was open", was)
                return
            }
            if (st === 12) { log("clip recorder closed", !rec.opened); log("done"); Qt.quit() }
        }
    }
    ]
}
