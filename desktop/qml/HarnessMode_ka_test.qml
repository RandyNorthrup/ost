// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --ka-test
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

    // --ka-test=<question> [--shots=<dir>] [--ka-stay]: OneDrive's
    // knowledge agent (TASK-0379; ost-test1). My files ▸ Copilot ▸ Ask a
    // question, the question set as the page's prompt (setPrompt, as the
    // host does for Summarize; `~` for spaces), then up to 4 minutes for
    // Copilot's plans to run in the sandbox and its answer. Logs KATEST
    // lines (the pane's state: commands seen, agent on, state sent, plans
    // run); pictures `ka-asked.png`, `ka-answer.png`. Read only: OST's
    // primitives only read your OneDrive.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--ka-test=")) && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/ka-" + tag + ".png"))
            const q = Qt.application.arguments.find(a => a.startsWith("--ka-test=")).slice(10).replace(/~/g, " ")
            const st = () => needOneDrive().copilotForTest()
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 1) needOneDrive().askQuestionForTest()
            else if (step === 2 && st().state !== "asked" && st().state !== "failed" && ++wait < 45) return
            else if (step === 2) { wait = 0; console.warn("KATEST asked", JSON.stringify(st())); cap("asked") }
            else if (step === 3 && ++wait < 5) return
            else if (step === 3) { wait = 0; needOneDrive().copilotSendForTest({ command: "setPrompt", prompt: q, autoSubmit: true }); console.warn("KATEST prompt", q) }
            else if (step === 4 && (st().kaPlans === 0 || st().kaRunning > 0) && ++wait < 120) return
            else if (step === 4) { wait = 0; console.warn("KATEST plans", JSON.stringify(st())) }
            else if (step === 5 && ++wait < 15) return
            else if (step === 5) { console.warn("KATEST answer", JSON.stringify(st())); cap("answer") }
            else if (step === 6) { if (!Qt.application.arguments.includes("--ka-stay")) Qt.quit(); return }
            step++
        }
    }
    ]
}
