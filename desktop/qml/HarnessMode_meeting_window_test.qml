// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meeting-window-test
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

    // --meeting-window-test (TASK-0399): a solo Meet now with the new
    // meeting controls. The pre-join's title row ("Meeting join | <title>")
    // and its Settings and more (Pin window on top, Zoom, Report a problem),
    // Zoom in from that menu (the app's level: the main window's and this
    // window's scale), the meeting name field's box; then the meeting
    // window's title row, its menu and Pin window on top; More's grid:
    // Facilitator's item (a toggle, not a menu) and its chevron's menu
    // (Enable voice only, under the chevron, right edges level). Lines
    // MEETINGWINDOW; pictures meetingwindow-<tag>.png. Hangs up and quits.
    Timer {
        running: Qt.application.arguments.indexOf("--meeting-window-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string controlsBefore: ""
        onTriggered: {
            const log = (...a) => console.warn("MEETINGWINDOW", ...a)
            const shot = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-meetingwindow-" + tag + ".png")))
            const r2 = v => Math.round(v * 100) / 100
            const box = (it, to) => { var p = it.mapToItem(to || null, 0, 0); return [r2(p.x), r2(p.y), r2(it.width), r2(it.height)] }
            const menuRows = m => m.items.map(i => i.separator ? "|" : i.zoom ? "Zoom(" + i.percent + ")" : i.label + (i.keys ? " " + i.keys : ""))
            if (step === 0) {
                controlsBefore = settingsBackend.setting("newMeetingControls")
                settingsBackend.setSetting("newMeetingControls", "true"); needCallWindow().newControls = true
                window.zoomReset()
                calendarBackend.calendarAction("meetNow", JSON.stringify({ subject: "OST TEST 399 meeting window", start: true }))
            }
            else if (step === 3) {
                const t = needPreJoin().titleRowForTest
                log("prejoin", needPreJoin().visible, "title", JSON.stringify(t.title), "row", box(t, needPreJoin().contentItem), "pinned", needPreJoin().pinned)
                const f = needPreJoin().titleBoxForTest
                log("name box", box(f, needPreJoin().contentItem), "color", f.color, "border", f.border.width, f.border.color, "radius", f.radius)
                t.settingsMenuForTest()
            }
            else if (step === 4) {
                const m = needPreJoin().titleRowForTest.settingsMenu
                log("prejoin menu", m.opened, JSON.stringify(menuRows(m)), "box", box(m.contentItem, needPreJoin().contentItem), "width", r2(m.width))
                shot(needPreJoin(), "prejoin-menu")
                m.zoomPicked("in")
            }
            else if (step === 5) {
                const m = needPreJoin().titleRowForTest.settingsMenu
                log("zoom in", window.zoomPercent, "prejoin scale", r2(needPreJoin().contentItem.scale), "main scale", r2(window.contentItem.scale), "menu open", m.opened, JSON.stringify(menuRows(m)))
                shot(needPreJoin(), "prejoin-zoom105")
                window.zoomReset()
            }
            else if (step === 6) {
                log("zoom reset", window.zoomPercent, r2(needPreJoin().contentItem.scale))
                needPreJoin().titleRowForTest.settingsMenu.close()
                needPreJoin().titleRowForTest.togglePin()
            }
            else if (step === 7) {
                log("prejoin pinned", needPreJoin().pinned, (needPreJoin().flags & Qt.WindowStaysOnTopHint) !== 0)
                needPreJoin().titleRowForTest.togglePin()
                shot(needPreJoin(), "prejoin")
            }
            else if (step === 8) { needPreJoin().audio = "computer"; needPreJoin().micOn = false; needPreJoin().cameraOn = false; needPreJoin().joinNow() }
            else if (step === 13) {
                const t = needCallWindow().titleRowForTest
                log("meeting", callBackend.callState, "title", JSON.stringify(t.title), "row", box(t, needCallWindow().contentItem), "bar y", r2(needCallWindow().barForTest ? needCallWindow().barForTest.y : -1))
                needCallWindow().inviteDialogForTest().close()
                t.settingsMenuForTest()
            }
            else if (step === 14) {
                const m = needCallWindow().titleRowForTest.settingsMenu
                log("meeting menu", m.opened, JSON.stringify(menuRows(m)))
                shot(needCallWindow(), "meeting-menu")
                m.close()
                needCallWindow().titleRowForTest.togglePin()
            }
            else if (step === 15) {
                log("meeting pinned", needCallWindow().pinned, (needCallWindow().flags & Qt.WindowStaysOnTopHint) !== 0)
                needCallWindow().titleRowForTest.togglePin()
                needCallWindow().newMoreForTest()
            }
            else if (step === 16) {
                const e = needCallWindow().gridEntry("FacilitatorButton")
                log("facilitator item", JSON.stringify({ label: e.label, menuOnly: !!e.menuOnly, enabled: e.enabled, checked: e.checked, menu: (e.submenu || []).map(i => i.label + (i.enabled === false ? " (disabled)" : "")) }))
                const o = needCallWindow().gridChevronMenuForTest("FacilitatorButton")
                if (!o) { log("no facilitator chevron"); return }
                Qt.callLater(() => log("facilitator menu", JSON.stringify(o.menu.items.map(i => i.label)), "menu", box(o.menu.contentItem, needCallWindow().contentItem), "surface", r2(o.menu.x), r2(o.menu.y), r2(o.menu.width), "chevron", box(o.chevron, needCallWindow().contentItem)))
            }
            else if (step === 17) shot(needCallWindow(), "facilitator-menu")
            else if (step === 18) { needCallWindow().closeMenusForTest(); callBackend.hangUp() }
            else if (step === 21) {
                log("left", callBackend.callState)
                settingsBackend.setSetting("newMeetingControls", controlsBefore || "false")
                Qt.quit()
            }
            step++
        }
    },

    Connections {
        target: calendarBackend
        enabled: Qt.application.arguments.indexOf("--meeting-window-test") >= 0
        function onCalendarActionDone(op, result, error) {
            if (op !== "meetNow") return
            let r = {}
            try { r = JSON.parse(result) } catch (e) {}
            console.warn("MEETINGWINDOW made", !!r.joinUrl, error)
            if (r.joinUrl && !(!!preJoin && preJoin.visible)) needPreJoin().openMeetNowLink(r.joinUrl, r.subject || "Meeting")
        }
    }
    ]
}
