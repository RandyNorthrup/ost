// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --transfer-dialog-test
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

    // --transfer-dialog-test with --shots=<dir> (TASK-0622): Teams'
    // Transfer the call and Consult then transfer the call dialogs on their
    // own (no call; nothing is transferred): the suggestions, a directory
    // match for "OST Test 2" picked, the destinations, the call topic, then
    // the consult dialog; TRANSFERDLG lines give the dialog's size and
    // transfer-*.png each step, then OST quits.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--transfer-dialog-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property var dlg: null
        onTriggered: {
            var dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/calls").slice(8) + "/"
            var shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "transfer-" + n + ".png"))
            var log = n => console.warn("TRANSFERDLG", n, Math.round(dlg.width) + "x" + Math.round(dlg.height), "rows", JSON.stringify(dlg.rowsForTest()), "chosen", JSON.stringify(dlg.chosen), "to", dlg.to, "canTransfer", dlg.canTransfer)
            if (step === 0) {
                dlg = Qt.createComponent("TransferDialog.qml").createObject(window.contentItem, {
                    look: theme,
                    suggestions: window.recentCallPeople(), excluded: [backend.userMri],
                    directory: Qt.binding(() => chatBackend.peopleJson ? JSON.parse(chatBackend.peopleJson) : [])
                })
                dlg.search.connect(q => chatBackend.searchPeople(q))
                dlg.transferTo.connect((oid, name, to, topic, rb) => console.warn("TRANSFERDLG transfer", name, to, JSON.stringify(topic), rb))
                dlg.openAs("transfer")
            }
            else if (step === 1) { log("open"); shot("open") }
            else if (step === 2) dlg.typeForTest("OST Test 2")
            else if (step === 3) { log("typed"); shot("typed"); dlg.pickForTest(0) }
            else if (step === 4) { log("picked"); shot("picked") }
            else if (step === 5) { dlg.topicForTest("Billing question"); log("topic"); }
            else if (step === 6) { shot("topic"); dlg.setToForTest("voicemail") }
            else if (step === 7) { log("voicemail"); shot("voicemail"); dlg.close() }
            else if (step === 8) dlg.openAs("consult")
            else if (step === 9) { log("consult"); shot("consult"); dlg.typeForTest("OST Test 2") }
            else if (step === 10) { dlg.pickForTest(0); }
            else if (step === 11) { log("consult-picked"); shot("consult-picked"); dlg.close() }
            else if (step === 12) Qt.quit()
            step++
        }
    }
    ]
}
