// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --banner-screen-test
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

    // --banner-screen-test (issue #401): Teams' toasts use the primary
    // monitor's corner wherever the main window is, and stay there when it
    // moves. The main window goes to the right edge of the desktop (the
    // other monitor where it's right of the primary), a banner shows, then
    // the window goes back to the left one while it shows. Each line names
    // the screen each window is on. (On Wayland the compositor places
    // windows: move the main window from outside.) BANNERSCREEN lines.
    // =hold: nothing moved here; the banner stays up 40 s for moves and
    // screenshots from outside. =twice: two banners, each up 15 s with 15 s
    // between them, for the focused output to be changed from outside in
    // between (where the compositor places the banner). Each banner's line
    // names its output rule (backend.bannerOutput: the output, or the
    // compositor's choice, and why).
    // Its gap (TASK-0801): "gap 90 above the work area ..." as measured
    // under X11, and the run fails (exit 1, "BANNERSCREEN FAIL") when it
    // isn't the margin the Wayland banner has. The banner's distance from
    // its output's own edge follows ("edge 136"): under Wayland only the
    // compositor knows it (tools/testinfra/compositor-sandbox layers, or a
    // screenshot). Given to the X11 run as --banner-screen-edge=136, that
    // fails too when the two differ, a panel X11 didn't tell of included.
    Timer {
        readonly property bool hold: Qt.application.arguments.indexOf("--banner-screen-test=hold") >= 0
        readonly property bool twice: Qt.application.arguments.indexOf("--banner-screen-test=twice") >= 0
        running: Qt.application.arguments.indexOf("--banner-screen-test") >= 0 || hold || twice
        interval: 1500; repeat: true
        property int step: 0
        property bool failed: false
        readonly property string edgeArg: (Qt.application.arguments.find(a => a.startsWith("--banner-screen-edge=")) || "").slice(21)
        function gap(log) {
            const r = JSON.parse(backend.bannerGap(banners.corner))
            const from = banners.corner.startsWith("T") ? "below" : "above"
            if (!r.measured && banners.x11) { failed = true; log("FAIL no banner to measure"); return }
            if (!r.measured) { log("gap", r.gap, from, "the compositor's usable area (its margin, not measured)"); return }
            log("gap", r.gap, from, "the work area", r.area, "side", r.side, "edge", r.edge)
            if (!r.ok) { failed = true; log("FAIL the gap isn't the Wayland banner's") }
            if (edgeArg !== "" && r.edge !== Number(edgeArg)) { failed = true; log("FAIL edge", r.edge, "where the Wayland banner has", edgeArg) }
        }
        function end(log) { log("done", failed ? "FAILED" : "ok"); Qt.exit(failed ? 1 : 0) }
        onTriggered: {
            const st = step++
            const log = (...a) => console.warn("BANNERSCREEN", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const where = w => (w.screen ? w.screen.name : "") + " " + w.x + "," + w.y + " " + w.width + "x" + w.height
            const toast = (id, secs) => ({ id: id, kind: "standard", title: "OST Test", text: "Banner screen check", chatId: "", messageId: "", senderMri: "", senderName: "OST Test", quickReply: false, seconds: secs, silent: true })
            // =twice: banner 1 at 3 s, gone at 18 s; banner 2 at 33 s, gone
            // at 48 s; each logged while up.
            if (twice) {
                if (st === 0) { log("desktop", "screens", Array.from(Application.screens, sc => sc.name + " " + sc.virtualX + "," + sc.virtualY + " " + sc.width + "x" + sc.height).join(" | "), "banner support", backend.bannerSupport(), "has primary", backend.bannerHasPrimary()); return }
                if (st === 2) { banners.add(toast("bs-1", 60)); return }
                if (st === 22) { banners.add(toast("bs-2", 60)); return }
                if ((st > 2 && st < 12) || (st > 22 && st < 32)) { log(st < 12 ? "banner 1" : "banner 2", where(banners), "visible", banners.visible, "rule", backend.bannerOutput()); gap(log); return }
                if (st === 12) { banners.dismiss("bs-1"); log("banner 1 dismissed: change the focused output now"); return }
                if (st === 32) { banners.dismiss("bs-2"); return }
                if (st === 33) end(log)
                return
            }
            // =hold: the banner stays up 40 s, both windows logged at each
            // step, so the main window can be moved and photographed around it.
            if (hold && st >= 4) {
                if (st < 30) { log("hold", st, "main", where(window), "banner", where(banners), "visible", banners.visible, "rule", backend.bannerOutput()); gap(log); return }
                banners.dismiss("bs-1"); end(log); return
            }
            if (st === 0) {
                log("desktop", window.screen.desktopAvailableWidth + "x" + window.screen.desktopAvailableHeight, "banner support", backend.bannerSupport(), "has primary", backend.bannerHasPrimary())
                window.x = window.screen.desktopAvailableWidth - window.width - 60; window.y = 60
            } else if (st === 1) {
                log("main", where(window))
                banners.add(toast("bs-1", hold ? 120 : 60))
            } else if (st === 3) {
                log("banner", where(banners), "rule", backend.bannerOutput())
                gap(log)
                if (!hold) { window.x = 60; window.y = 60 }
            } else if (st === 5) {
                log("main", where(window))
                log("banner after the window moved", where(banners))
                gap(log)
                banners.dismiss("bs-1")
            } else if (st === 6) end(log)
        }
    }
    ]
}
