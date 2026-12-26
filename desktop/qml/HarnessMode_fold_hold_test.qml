// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calendar-window-test --fold-hold-test --onedrive-fold-test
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
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --onedrive-fold-test (TASK-0414): OneDrive's window (Open in new
    // window) narrowed width by width in Home, Shared and My files (FOLD
    // lines: the columns, the Name cell's line and glyph, the first rows;
    // pictures fold-<view>-<width>.png), Home's More menu and the narrow
    // All menu (Agent's colour Copilot mark); then Calendar's app bar menu,
    // its Open in new window and the window (946 x 593): its toolbar, the
    // week before there while the main window's calendar keeps its range, a New
    // event form there, an event's card there. Quits at the end.
    // --calendar-window-test: only the Calendar part.
    // --fold-hold-test=<recent|shared|myfiles>:<width>: OneDrive's window at that
    // view and width, held (side by side checks); calendar instead
    // holds the Calendar window.
    Timer {
        id: foldTest
        readonly property var args: Qt.application.arguments
        readonly property string hold: (args.find(a => a.startsWith("--fold-hold-test=")) || "").slice(17)
        readonly property bool full: args.indexOf("--onedrive-fold-test") >= 0
        readonly property bool calendarOnly: args.indexOf("--calendar-window-test") >= 0
        running: (full || calendarOnly || hold.length > 0) && backend.signedIn && rail.barApps.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property int waits: 0
        property var w: null
        property var cw: null
        property var plan: null
        property string snapshot: ""
        function log(tag, x) { console.warn("FOLD", tag, JSON.stringify(x)) }
        function cap(tag, win) { const c = (win || window).contentItem; (c.parent || c).grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-fold-" + tag + ".png"))) }
        function wv() { return w ? w.oneDriveForTest() : null }
        function cv() { return cw ? cw.calendarForTest() : null }
        function ready(v) { return !!v && !filesBackend.driveBusy && !!v.driveData && v.driveData.view === (v.asked ? v.asked.view : "") && (v.shown || []).length > 0 }
        function openOneDrive() {
            const e = rail.barEntries.find(x => x.key === "onedrive")
            if (e) rail.runMenu(e, "popOut")
            w = window.appWindows["onedrive"] || null
            log("onedrive window", w ? { title: w.title, size: [w.width, w.height] } : "no OneDrive on the bar")
        }
        function openCalendar() {
            const e = rail.barEntries.find(x => x.key === "calendar")
            log("calendar menu", e ? rail.flatMenu(rail.menuFor(e, true)).map(x => x.separator ? "|" : x.label) : "no Calendar on the bar")
            if (e) rail.runMenu(e, "popOut")
            cw = window.appWindows["calendar"] || null
            log("calendar window", cw ? { title: cw.title, size: [cw.width, cw.height], token: cw.calendarToken } : null)
        }
        // A step is [what it does, what it waits for first].
        function sweep(view, widths) {
            const p = [[() => { w.width = 946; wv().open(view) }, null]]
            for (const width of widths) {
                p.push([() => { w.width = width }, () => ready(wv())])
                p.push([() => { log(view + " " + width, wv().foldForTest(6)); cap(view + "-" + width, w) }, null])
            }
            return p
        }
        function calendarSteps() {
            return [
                [() => { rail.current = "calendar"; openCalendar() }, null],
                [() => { log("calendar window toolbar", JSON.parse(cv().narrowStateForTest())); cap("calendar-window", cw) }, () => !!cv() && cw.calendarEvents.length > 0],
                [() => { log("main before", { start: needCalendar().rangeStartIso, events: JSON.parse(calendarBackend.calendarJson || "[]").length }); snapshot = JSON.stringify(cw.calendarEvents); cv().shift(-1) }, null],
                [() => {
                    var keys = Object.keys(JSON.parse(calendarBackend.calendarWindowsJson || "{}"))
                    log("apart", { main: needCalendar().rangeStartIso, window: cv().rangeStartIso, mainEvents: needCalendar().events.length, windowEvents: cv().events.length, windows: keys,
                                   mainShown: JSON.parse(calendarBackend.calendarJson || "[]").map(e => e.start_utc.slice(0, 10)).filter((x, i, a) => a.indexOf(x) === i).sort(),
                                   windowShown: cw.calendarEvents.map(e => e.start_utc.slice(0, 10)).filter((x, i, a) => a.indexOf(x) === i).sort() })
                    cap("calendar-window-prev", cw)
                }, () => JSON.stringify(cw.calendarEvents) !== snapshot && cv().rangeStartIso !== needCalendar().rangeStartIso],
                [() => { cv().shift(1); cv().openForm(null, [], null) }, null],
                [() => { log("form", { window: cv().formLayerForTest.visible, main: needCalendar().formLayerForTest.visible }); cap("calendar-window-new", cw) }, null],
                [() => { cv().formLayerForTest.visible = false; var e = cw.calendarEvents.find(x => !x.is_all_day && x.join_url); log("card", e ? { subject: e.subject, shown: cv().cardForTest(e.subject) } : "no meeting this week") }, null],
                [() => { cap("calendar-window-card", cw); cv().detailsForTest.close() }, null],
                [() => { log("prefs", { window: cv().prefsLoaded, timeScale: cv().timeScale }); cw.close() }, null],
                [() => log("closed", { windows: Object.keys(JSON.parse(calendarBackend.calendarWindowsJson || "{}")), main: needCalendar().rangeStartIso }), null]
            ]
        }
        function buildPlan() {
            if (hold === "calendar") return [[() => openCalendar(), null]]
            // (more: Home's More menu open, captured as fold-more-<theme>.png.)
            if (hold === "more") return [[() => openOneDrive(), null], [() => wv().open("recent"), null],
                                         [() => { wv().openPillMenuForTest(); log("more", wv().pillMenuForTest()) }, () => ready(wv())],
                                         [() => cap("more-" + (root.th.forced || "default"), w), () => wv().pillMenuForTest().agentPicture !== ""]]
            if (hold) {
                const v = hold.split(":")[0], width = parseInt(hold.split(":")[1] || "946")
                return [[() => openOneDrive(), null], [() => { w.width = width; wv().open(v) }, null], [() => log("held", wv().foldForTest(6)), () => ready(wv())]]
            }
            let p = []
            if (full) {
                p.push([() => { window.width = 1280; window.height = 680; rail.current = "onedrive"; openOneDrive() }, null])
                p = p.concat(sweep("recent", [946, 800, 782, 780, 700, 670, 660, 540, 520]))
                p.push([() => { w.width = 946; wv().pills = [] }, () => ready(wv())])
                p.push([() => { wv().openPillMenuForTest(); log("more menu 946", wv().pillMenuForTest()) }, () => ready(wv())])
                p.push([() => cap("recent-more", w), () => wv().pillMenuForTest().agentPicture !== ""])
                p.push([() => { wv().closePillMenusForTest(); w.width = 700 }, null])
                p.push([() => { wv().openPillMenuForTest(); log("all menu 700", wv().pillMenuForTest()) }, null])
                p.push([() => cap("recent-all", w), null])
                p.push([() => wv().closePillMenusForTest(), null])
                p = p.concat(sweep("shared", [946, 800, 700, 600, 520]))
                p = p.concat(sweep("myfiles", [946, 916, 908, 800, 700, 600]))
                p.push([() => { w.close(); w = null }, null])
            }
            return p.concat(calendarSteps()).concat([[() => Qt.quit(), null]])
        }
        onTriggered: {
            if (!plan) plan = buildPlan()
            if (step >= plan.length) { stop(); return }
            const s = plan[step]
            if (s[1] && !s[1]()) { if (++waits < 20) return; log("gave up waiting", step) }
            waits = 0
            try { s[0]() } catch (e) { log("error", step + " " + e) }
            step++
        }
    }
    ]
}
