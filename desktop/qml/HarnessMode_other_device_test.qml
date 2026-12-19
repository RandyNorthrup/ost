// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --other-device-test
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

    // --other-device-test (TASK-0399): with this account in a call on
    // another device (Teams), wait (up to 3 min) for the banner, then log
    // it and capture it in the main window, a pop-out (Calls) and the
    // pre-join of a Meet now opened but not joined; Close shows the next
    // call's banner (or none). Never joins. Lines OTHERDEVICE.
    Timer {
        running: Qt.application.arguments.indexOf("--other-device-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var popout: null
        onTriggered: {
            const log = (...a) => console.warn("OTHERDEVICE", ...a)
            const shot = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-otherdevice-" + tag + ".png")))
            if (step === 0 && !callBackend.otherDeviceCallJson && waited < 60) { waited++; return }
            if (step === 0) {
                log("call", callBackend.otherDeviceCallJson.length > 0, "after", waited * 3, "s")
                const c = callBackend.otherDeviceCallJson ? JSON.parse(callBackend.otherDeviceCallJson) : null
                log("banner", otherDeviceBar.shown, JSON.stringify(otherDeviceBar.text), "thread known", !!(c && c.thread), "join link", window.otherDeviceJoinUrl(c).length > 0, "height", otherDeviceBar.height, "app banner y", appBanner.y, appBanner.height)
                shot(window, "main")
                popout = window.popOutApp("calls")
            }
            else if (step === 2) {
                if (popout) {
                    const t = popout.titleRowForTest || null
                    log("popout", popout.title, "banner", t ? t.otherDeviceBanner.shown : "no title row", t ? JSON.stringify(t.otherDeviceBanner.text) : "", "row height", t ? t.height : -1)
                    shot(popout, "popout")
                    if (t) t.settingsMenuForTest()
                } else log("no popout")
            }
            else if (step === 3) {
                const t = popout ? popout.titleRowForTest : null
                if (t) { const m = t.settingsMenu; log("popout menu", m.opened, JSON.stringify(m.items.map(i => i.separator ? "|" : i.zoom ? "Zoom(" + i.percent + ")" : i.label + (i.keys ? " " + i.keys : "")))); shot(popout, "popout-menu") }
            }
            else if (step === 4) { if (popout) popout.close(); otherDeviceBar.dismiss() }
            else if (step === 6) { log("after close", JSON.stringify(callBackend.otherDeviceCallJson.length ? JSON.parse(callBackend.otherDeviceCallJson).id.length : 0), otherDeviceBar.shown, JSON.stringify(otherDeviceBar.text)); shot(window, "after-close") }
            else if (step === 7) Qt.quit()
            step++
        }
        property int waited: 0
    }
    ]
}
