// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --toast-check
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

    // --toast-check (TASK-0595): QML's own error and success toasts reach
    // the window's toast through backend.showToast: the chat list's failed
    // notification change (its real handler, fed a failed result), then a
    // success toast as Pending requests shows one. TOASTCHECK ok / FAIL.
    Timer {
        running: Qt.application.arguments.indexOf("--toast-check") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property int fails: 0
        function check(name, ok) { console.warn("TOASTCHECK", ok ? "ok  " : "FAIL", name); if (!ok) fails++ }
        onTriggered: {
            if (step === 1) { toast.toastData = null; chatBackend.channelActionResult = JSON.stringify({ op: "notify-on", ok: false }) }
            else if (step === 2) {
                check("a failed notification change shows Teams' error toast (" + JSON.stringify(toast.toastData) + ")",
                      !!toast.toastData && toast.toastData.text === qsTr("Something went wrong on our end. Please try again.") && toast.toastData.intent === "error")
                toast.toastData = null; backend.showToast(qsTr("You have accepted all pending requests."), "success")
            }
            else if (step === 3) check("showToast's success toast (" + JSON.stringify(toast.toastData) + ")", !!toast.toastData && toast.toastData.intent === "success")
            else if (step === 5) { console.warn("TOASTCHECK done, failures:", fails); Qt.quit() }
            step++
        }
    }
    ]
}
