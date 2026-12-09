// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The test harness's script runners (docs/desktop.md "Test harness"): the
// only code that runs JavaScript a harness run supplies (--cal-page-steps,
// --loop-steps). build.rs adds this file to the QML module only in builds
// with the test-harness feature, so release builds have no code that
// evaluates caller-supplied script: Main.qml's loader finds nothing there.
Item {
    visible: false
    // Marks this file in a build's resources (the release-harness-off CI
    // job checks it isn't there).
    readonly property string marker: "ost-harness-script"

    // A --cal-page-steps step, with f (the event page) and cv (the calendar).
    function run(code, f, cv) {
        return Function("f", "cv", code)(f, cv)
    }

    // A --cal-page-steps "log:" expression's value.
    function value(expr, f, cv) {
        return Function("f", "cv", "return (" + expr + ")")(f, cv)
    }

    // A --loop-steps line, in the Loop page's web view.
    function runInPage(view, code, cb) {
        view.runJavaScript(code, cb)
    }
}
