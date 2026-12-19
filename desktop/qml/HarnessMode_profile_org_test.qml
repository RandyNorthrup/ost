// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --profile-org-test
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

    // --profile-org-test=<object id>: that person's profile card on
    // Organization (Teams' org chart from Loki, TASK-0133): PROFILEORG lines
    // with the chart (managers, focus, reports, works with), pictures
    // profile-org-1.png; then the first manager (or report) as the person in
    // focus (profile-org-2.png), Back, Home. Quits unless --profile-org-stay.
    Timer {
        readonly property string who: (Qt.application.arguments.find(a => a.startsWith("--profile-org-test=")) || "").slice(19)
        running: who.length > 0 && backend.signedIn
        interval: 5000; repeat: true
        property int step: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-profile-org-" + n + ".png"))) }
        function log(tag) {
            const o = needProfileCard().card.org
            console.warn("PROFILEORG", tag, needProfileCard().card.displayName, o ? JSON.stringify({ managers: (o.managers || []).map(m => m.name), focus: o.focus.name + " " + o.focus.reports + "/" + o.focus.directs,
                directs: (o.directs || []).map(m => m.name + (m.jobTitle ? " (" + m.jobTitle + ")" : "")), worksWith: (o.worksWith || []).map(m => m.name) }) : "no org " + (needProfileCard().card.error || ""))
        }
        onTriggered: {
            if (step === 0) needProfileCard().show(who)
            else if (step === 2) { needProfileCard().tab = "organization" }
            else if (step === 3) { log("first"); shot(1) }
            else if (step === 4) { const o = needProfileCard().card.org; const next = o ? ((o.managers || [])[0] || (o.directs || [])[0]) : null; if (next) needProfileCard().visit(next.mri) }
            else if (step === 6) { log("visited"); shot(2); console.warn("PROFILEORG nav", needProfileCard().historyAt, needProfileCard().history.length) }
            else if (step === 7) { needProfileCard().stepTo(needProfileCard().historyAt - 1) }
            else if (step === 9) { log("back") }
            else if (step === 10) { if (Qt.application.arguments.indexOf("--profile-org-stay") < 0) Qt.quit() }
            step++
        }
    }
    ]
}
