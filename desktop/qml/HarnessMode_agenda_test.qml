// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --agenda-test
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

    // --agenda-test (with --join-test, TASK-0073): in a meeting with a
    // Facilitator agenda, AGENDA lines every 3 s with the strip's state
    // (view, topics with their widths, current topic) and pictures
    // -agenda-<n>.png: the strip as it opens, the topic editor, the first
    // topic marked discussed (then not), the first divider moved 1 minute
    // right (then back), the More options menu, the switcher's menu and
    // the ad-hoc view. --agenda-test-edit=0 only looks; with
    // --agenda-test-transcribe it first starts transcription (which brings
    // the Facilitator in) and waits up to 2 minutes for its agenda.
    Timer {
        running: Qt.application.arguments.indexOf("--agenda-test") >= 0 && callBackend.callState === "connected"
        interval: 3000; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const strip = needCallWindow().timerStripForTest()
            const row = strip.agendaRowForTest()
            if (Qt.application.arguments.indexOf("--agenda-test-transcribe") >= 0 && !strip.agendaActive && waited < 40) {
                if (waited === 0) callBackend.recorderCommand("startTranscription", "en-us", false)
                waited++
                console.warn("AGENDA waiting", waited, "state", row.state_, "topics", row.sections.length)
                return
            }
            const edit = (Qt.application.arguments.find(a => a.startsWith("--agenda-test-edit=")) || "--agenda-test-edit=1").slice(19) !== "0"
            const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-agenda-" + n + ".png")))
            const topics = row.sections.map((s, i) => `${s.title}|${Math.round(s.originalDuration / 60000)}m|w${row.widthOf(i).toFixed(1)}|${row.discussed(s) ? "done" : "open"}`)
            console.warn("AGENDA", step, "visible", strip.visible, "view", strip.shownView, "active", strip.agendaActive, "editable", strip.agendaEditable,
                         "state", row.state_, "elapsed", Math.round(row.elapsed / 1000), "current", row.current, "topics", JSON.stringify(topics), "labels", row.labelsForTest())
            if (step === 1) grab("open")
            else if (step === 2 && edit) row.editorForTest().openFor(0)
            else if (step === 3 && edit) { grab("editor"); row.editorForTest().close() }
            else if (step === 4 && edit) row.toggleDiscussed(0)
            else if (step === 6 && edit) { grab("discussed"); row.toggleDiscussed(0) }
            else if (step === 8 && edit) { row.resizeFrom = row.sections; row.resizeBy(0, 60000, true) }
            else if (step === 10 && edit) { grab("resized"); row.resizeFrom = row.sections; row.resizeBy(0, -60000, true) }
            else if (step === 12) {
                grab("restored")
                // --agenda-test-stage=<index>:<stage>: set a topic's lifecycle
                // stage (as the Facilitator does), then back to NotStarted.
                const st = (Qt.application.arguments.find(a => a.startsWith("--agenda-test-stage=")) || "").slice(20)
                if (st) { const [i, v] = st.split(":"); callBackend.agendaEdit("stage", JSON.stringify({ index: parseInt(i), stage: v, sections: row.sections })) }
            }
            else if (step === 22) {
                const st = (Qt.application.arguments.find(a => a.startsWith("--agenda-test-stage=")) || "").slice(20)
                if (st) callBackend.agendaEdit("stage", JSON.stringify({ index: parseInt(st.split(":")[0]), stage: "NotStarted", sections: row.sections }))
            }
            else if (step === 13) strip.view = "adhoc"
            else if (step === 14) { grab("adhoc"); strip.view = "agenda" }
            else if (step === 15) grab("back")
            step++
        }
    }
    ]
}
