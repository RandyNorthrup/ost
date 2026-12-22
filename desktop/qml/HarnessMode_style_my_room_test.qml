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
    // room entry (TASK-0778), with the camera off (nothing a camera sees
    // is drawn or saved). In a Meet now's pre-join, never joined: logs the
    // gate, opens the Video effects pane, finds the Decorate tile, opens
    // Style my room's view, presses Start (which sends nothing: generation
    // isn't built) and Go back, in the light, dark and high contrast
    // themes (forced on the window's Theme for this run only, so the saved
    // Appearance setting is never written), then puts the theme back. Logs
    // SMR lines; a missing tile or view is "SMR FAIL".
    Timer {
        running: Qt.application.arguments.indexOf("--style-my-room-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property var before: null
        readonly property var themes: ["light", "dark", "highContrast"]
        function find(item, name) {
            if (!item) return null
            if (item.objectName === name && item.visible) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) { const f = find(kids[i], name); if (f) return f }
            return null
        }
        onTriggered: {
            const log = (...a) => console.warn("SMR", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const pre = () => needPreJoin()
            const cap = tag => pre().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const theme = themes[Math.floor((step - 2) / 7)]
            const k = (step - 2) % 7
            if (step === 0) {
                before = window.appTheme.forced
                log("gate", { styleMyRoom: videoEffects.policy.styleMyRoom, policy: videoEffects.policy.policy, shown: videoEffects.showStyleMyRoom })
                pre().openMeetNow("", "OST style my room test")
            } else if (step === 1) {
                pre().cameraOn = false
                pre().effectsPaneKind = "effects"
                pre().effectsPaneOpen = true
            } else if (theme === undefined) {
                pre().effectsPaneOpen = false
                pre().cancel()
                window.appTheme.forced = before
                log("done; theme put back", before || "(the saved setting)")
                Qt.quit()
                return
            } else if (k === 0) {
                window.appTheme.forced = theme
            } else if (k === 1) {
                const tile = find(pre().contentItem, "styleMyRoomTile")
                log(theme, "tile", !!tile)
                if (!tile) { log("FAIL no Decorate tile"); step = 1 + themes.length * 7; return }
                // The picture is drawn on the next frame: open the view
                // on the next tick, or the picture shows it.
                cap("tile-" + theme)
            } else if (k === 2) {
                find(pre().contentItem, "styleMyRoomTile").picked()
            } else if (k === 3) {
                const title = find(pre().contentItem, "styleMyRoomTitle")
                const consent = find(pre().contentItem, "styleMyRoomConsent")
                log(theme, "view", title ? title.text : null, consent ? consent.text : null)
                if (!title || !consent) { log("FAIL no Style my room view"); step = 1 + themes.length * 7; return }
                cap("view-" + theme)
            } else if (k === 4) {
                // Start: the confirmation. Generation isn't built, so the
                // view stays and nothing is sent.
                const start = find(pre().contentItem, "styleMyRoomStart")
                if (start) start.parent.start()
                log(theme, "start pressed; view still shown", !!find(pre().contentItem, "styleMyRoomTitle"))
            } else if (k === 5) {
                const back = find(pre().contentItem, "styleMyRoomBack")
                if (back) back.parent.parent.back()
            } else if (k === 6) {
                log(theme, "back; view gone", !find(pre().contentItem, "styleMyRoomTitle"), "tile again", !!find(pre().contentItem, "styleMyRoomTile"))
            }
            step++
        }
    }
    ]
}
