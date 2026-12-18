// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --wl-banner-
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

    // --wl-banner-test[=link|action|close] --shots=<dir> (TASK-0249): waits
    // for a work location banner the Wi-Fi check-in raises, logs WLB lines
    // (the mode, the banner, placesSettings, the device home banner's
    // state) and captures it (wlb-<kind>.png), then, if asked, follows its
    // link, presses its button or closes it and captures what follows
    // (wlb-<kind>-<act>.png, and the dialog's "Set my location
    // automatically" with =link on the first-run banner). Keeps running for
    // the next banner. --wl-banner-show=deviceHome|firstRun only shows that
    // banner (nothing saved) for wlb-show-<kind>.png and quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--wl-banner-")) && backend.signedIn && backend.userMail.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property string seen: ""
        property var lastBanner: null
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const log = n => console.warn("WLB", n, "mode", window.workLocationMode, "policy", backend.workLocationPolicyJson, "banner", JSON.stringify(window.wlBanner), "bannerHeight", appBanner.height,
                                          "placesSettings", JSON.stringify(window.syncedProps.placesSettings), "deviceHome", settingsBackend.setting("placesDeviceHomeBannerState"),
                                          "toast", toast.toastData ? toast.toastData.text : "", "settings", rail.current === "settings" ? needSettings().page + "/" + needSettings().subPage : "")
            const show = (Qt.application.arguments.find(a => a.startsWith("--wl-banner-show=")) || "").slice(17)
            if (show) {
                if (step === 0) window.showWlBanner({ kind: show, placeId: "" }, 600)
                else if (step === 2) { log("show"); shot("wlb-show-" + show) }
                else if (step === 3) { window.wlBanner = null; Qt.quit() }
                step++; return
            }
            const act = (Qt.application.arguments.find(a => a.startsWith("--wl-banner-test=")) || "").slice(17)
            if (step === 0) { if (step++ === 0) log("waiting") }
            if (step === 1) {
                if (!window.wlBanner || window.wlBanner === lastBanner) return
                lastBanner = window.wlBanner; seen = window.wlBanner.kind; log("shown"); shot("wlb-" + seen); step = act ? 2 : 0; return
            }
            if (step === 2) {
                if (act === "link") window.wlBannerLink(); else if (act === "action") window.wlBannerAction(); else if (act === "close") window.wlBannerClose()
                step = 3; return
            }
            if (step === 3) { log(act); shot("wlb-" + seen + "-" + act); step = act === "link" && seen === "firstRun" ? 4 : 0; return }
            if (step === 4) { wlLearnMore.answered = true; wlLearnMore.close(); wlLearnMore.turnOn(); step = 5; return }
            if (step === 5) { log("dialog-on"); shot("wlb-firstRun-dialog-on"); step = 0 }
        }
    }
    ]
}
