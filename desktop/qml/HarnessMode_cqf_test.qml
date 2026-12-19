// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --cqf-test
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

    // --cqf-test[=good] (with a call that ends, e.g. --join-test, and
    // --cqf-always so the call is asked about): Teams' call quality survey
    // once the call ends (Settings ▸ Privacy's opt-in must be on): the
    // rating page; then Had issues, the second category with its first two
    // reasons ticked, Send feedback (Report a problem opens filled in; it
    // is closed unsent) and the thank-you; or with =good, Good and the
    // thank-you. CQF lines; pictures -cqf-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--cqf-test")) && (callBackend.callState === "ended" || step > 0)
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const good = Qt.application.arguments.indexOf("--cqf-test=good") >= 0
            const v = needCallWindow().qualitySurveyForTest()
            const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cqf-" + n + ".png")))
            const log = t => console.warn("CQF", t, "page", v.page, "shown", v.visible, "category", v.current ? v.current.id : "", "ticked", JSON.stringify(v.reasons))
            if (step === 0) {
                console.warn("CQF survey", JSON.stringify(needCallWindow().qualitySurvey))
                if (!needCallWindow().qualitySurvey) { console.warn("CQF none"); Qt.quit(); return }
                log("rate"); shot("rate")
            } else if (step === 1) v.rate(good ? 5 : 1)
            else if (step === 2) { log(good ? "thanks" : "issues"); shot(good ? "thanks" : "issues"); if (good) step = 20 }
            else if (step === 3) {
                if (v.categories.length > 1) v.category = 1
                const items = v.current.items
                const t = {}; t[items[0].id] = true; t[items[1].id] = true; v.ticked = t
            } else if (step === 4) { log("ticked"); shot("ticked") }
            else if (step === 5) { v.sendFeedback(v.reasons); v.thank() }
            else if (step === 6) {
                const fw = window.feedbackWindow
                console.warn("CQF feedback", !!fw, fw ? fw.area : "", JSON.stringify(fw ? fw.context : ""))
                if (fw) fw.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cqf-feedback.png")))
                shot("thanks")
            } else if (step === 7) { if (window.feedbackWindow) window.feedbackWindow.close(); log("closed") }
            else if (step === 23 || step === 9) { console.warn("CQF done", callBackend.callState); Qt.quit() }
            step++
        }
    }
    ]
}
