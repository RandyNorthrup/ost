// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --rail-reorder-test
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

    // --rail-reorder-test (TASK-0633): the app bar's drag to reorder as its
    // drop runs it: the first pinned app dropped on the next pinned one
    // moves there (Teams' sortable app bar), then back. RAILDRAG lines.
    Timer {
        running: Qt.application.arguments.indexOf("--rail-reorder-test") >= 0 && backend.signedIn && rail.apps.length > 3
        interval: 2500; repeat: true
        property int step: 0
        property var pinned: []
        onTriggered: {
            var st = step++
            var log = function () { console.warn("RAILDRAG", Array.prototype.slice.call(arguments).map(function (x) { return typeof x === "string" ? x : JSON.stringify(x) }).join(" ")) }
            var order = function () { return rail.apps.filter(function (e) { return rail.movable(e) }).map(function (e) { return e.key }) }
            var indexOf = function (key) { return rail.apps.findIndex(function (e) { return e.key === key }) }
            var yOf = function (i) { var it = rail.itemForTest(i); return it ? it.y + it.height / 2 : -1 }
            if (st === 0) { pinned = order(); log("before", pinned) }
            else if (st === 1) {
                if (pinned.length < 2) { log("not enough pinned apps"); Qt.quit(); return }
                var from = indexOf(pinned[0]), to = indexOf(pinned[1])
                rail.dragFrom = from; rail.dragY = yOf(to)
                log("indicator over", rail.appAt(rail.dragY), "from", from)
                rail.dropAt(from, yOf(to))
            }
            else if (st === 3) log("after", order())
            else if (st === 4) { var from2 = indexOf(pinned[0]); rail.dropAt(from2, yOf(indexOf(pinned[1]))) }
            else if (st === 6) { log("restored", order(), "same", JSON.stringify(order()) === JSON.stringify(pinned)); log("done"); Qt.quit() }
        }
    }
    ]
}
