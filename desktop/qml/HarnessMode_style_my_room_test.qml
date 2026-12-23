// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --style-my-room-test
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

    // --style-my-room-test (with --style-my-room-preview): Teams' Style my
    // room (TASK-0778), with the camera off (nothing a camera sees is
    // drawn or saved) and nothing generated (no still is taken, nothing is
    // sent). In a Meet now's pre-join, never joined: logs the gate, opens
    // the Video effects pane, finds the Decorate tile and opens Style my
    // room's view; checks that the line about the still picture is shown
    // and read before "Generate backgrounds"; chooses a theme; checks that
    // opening the view and choosing sent nothing (the backend's asks,
    // stills and calls unchanged); then pictures the results view (empty
    // pictures) and OST's own error, and goes back, in the light, dark and
    // high contrast themes (forced on the window's Theme for this run
    // only, so the saved Appearance setting is never written), then puts
    // the theme back. Logs SMR lines; anything missing is "SMR FAIL".
    Timer {
        running: Qt.application.arguments.indexOf("--style-my-room-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property var before: null
        property var counts: null
        readonly property var themes: ["light", "dark", "highContrast"]
        readonly property int per: 10
        function find(item, name) {
            if (!item) return null
            if (item.objectName === name && item.visible) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) { const f = find(kids[i], name); if (f) return f }
            return null
        }
        /// `a` comes before `b` among their common column's children (the
        /// order a screen reader reads them in).
        function readBefore(a, b) {
            if (!a || !b || a.parent !== b.parent && a.parent !== b.parent.parent) return false
            const kids = a.parent.children
            let ia = -1, ib = -1
            for (let i = 0; i < kids.length; i++) { if (kids[i] === a) ia = i; if (kids[i] === b || kids[i] === b.parent) ib = i }
            return ia >= 0 && ib > ia && a.y < (b.parent === a.parent ? b.y : b.parent.y)
        }
        function sent() {
            const i = JSON.parse(callBackend.styleMyRoomInfo())
            return { asks: i.asks, stills: i.stills, requests: i.requests }
        }
        onTriggered: {
            const log = (...a) => console.warn("SMR", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const pre = () => needPreJoin()
            const cap = tag => pre().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const fail = why => { log("FAIL " + why); step = 1 + themes.length * per }
            const view = () => { var t = find(pre().contentItem, "styleMyRoomTitle"); return t ? t.parent.parent : null }
            const theme = themes[Math.floor((step - 2) / per)]
            const k = (step - 2) % per
            if (step === 0) {
                before = window.appTheme.forced
                counts = sent()
                log("gate", { styleMyRoom: videoEffects.policy.styleMyRoom, policy: videoEffects.policy.policy, shown: videoEffects.showStyleMyRoom }, "sent", counts)
                pre().openMeetNow("", "OST style my room test")
            } else if (step === 1) {
                pre().cameraOn = false
                pre().effectsPaneKind = "effects"
                pre().effectsPaneOpen = true
            } else if (theme === undefined) {
                pre().effectsPaneOpen = false
                pre().cancel()
                window.appTheme.forced = before
                const now = sent()
                log("nothing sent in the whole run", JSON.stringify(now) === JSON.stringify(counts), now)
                log("done; theme put back", before || "(the saved setting)")
                Qt.quit()
                return
            } else if (k === 0) {
                window.appTheme.forced = theme
            } else if (k === 1) {
                const tile = find(pre().contentItem, "styleMyRoomTile")
                log(theme, "tile", !!tile)
                if (!tile) { fail("no Decorate tile"); return }
                // The picture is drawn on the next frame: open the view
                // on the next tick, or the picture shows it.
                cap("tile-" + theme)
            } else if (k === 2) {
                find(pre().contentItem, "styleMyRoomTile").picked()
            } else if (k === 3) {
                const v = view()
                const line = find(pre().contentItem, "styleMyRoomDisclosure")
                const gen = find(pre().contentItem, "styleMyRoomGenerate")
                log(theme, "view", v ? v.phase : null, "line", line ? line.text : null, "read before Generate", readBefore(line, gen))
                if (!v || !line || !gen || !readBefore(line, gen)) { fail("no view, line or Generate, or the line after it"); return }
                cap("view-" + theme)
            } else if (k === 4) {
                // Choosing a theme (what the chip's tap does) sends nothing.
                view().theme = "fancy"
                const now = sent()
                log(theme, "chose", view().theme, "sent nothing", JSON.stringify(now) === JSON.stringify(counts), now)
                if (JSON.stringify(now) !== JSON.stringify(counts)) { fail("something was asked before the button"); return }
                cap("chosen-" + theme)
            } else if (k === 5) {
                // The results view, laid out with two empty pictures.
                const v = view()
                v.results = [{ key: "style-my-room-harness-1", theme: "fancy" }, { key: "style-my-room-harness-2", theme: "fancy" }]
                v.selected = "style-my-room-harness-1"
                v.phase = "results"
            } else if (k === 6) {
                const line = find(pre().contentItem, "styleMyRoomDisclosure")
                const more = find(pre().contentItem, "styleMyRoomGenerateMore")
                log(theme, "results", !!find(pre().contentItem, "styleMyRoomResults"), "line read before Generate more", readBefore(line, more))
                if (!readBefore(line, more)) { fail("the line isn't before Generate more"); return }
                // The picture is drawn on the next frame: change the view
                // on the next tick, or the picture shows the change.
                cap("results-" + theme)
            } else if (k === 7) {
                view().clearAll()
                view().error = "service"
            } else if (k === 8) {
                const err = find(pre().contentItem, "styleMyRoomError")
                log(theme, "error", err ? err.text : null)
                if (!err) { fail("no error shown"); return }
                cap("error-" + theme)
            } else if (k === 9) {
                view().back()
                log(theme, "back; tile again", !!find(pre().contentItem, "styleMyRoomTile"))
            }
            step++
        }
    }
    ]
}
