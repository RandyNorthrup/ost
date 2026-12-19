// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --settings-tabs-test
//
// A test-harness mode (TASK-0681). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has one of the
// flags above, in its own context: harness.<name>, HarnessTimers.qml's ids
// and Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --settings-tabs-test [--shots=<dir>]: Settings ▸ Notifications and
    // activity, the open page focused as Tab brings it, then real key
    // presses (QtTest's keyClick) through the pages list as Teams' moves
    // (Down, Down, End, Down wraps to General, Home, Up wraps to About,
    // Enter opens About, Up, Space opens the page before it, Tab leaves the
    // list): "TABS ok|FAIL <what> <state>" each, a picture with the ring
    // (settings-tabs-ring.png), "TABS-DONE <failures>" and quit. Only
    // Settings' open page changes; it goes back to General at the end.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--settings-tabs-test") >= 0 && backend.signedIn
        interval: 1200; repeat: true
        readonly property string dir: (args.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
        property var tc: null
        property int step: 0
        property int fails: 0
        // [key, what it should leave: the focused page and the open one]
        readonly property var plan: [
            [Qt.Key_Down, "Accounts and orgs", "notifications"],
            [Qt.Key_Down, "Privacy", "notifications"],
            [Qt.Key_End, "About OST", "notifications"],
            [Qt.Key_Down, "General", "notifications"],
            [Qt.Key_Home, "General", "notifications"],
            [Qt.Key_Up, "About OST", "notifications"],
            [Qt.Key_Return, "About OST", "about"],
            [Qt.Key_Up, "Recognition", "about"],
            [Qt.Key_Space, "Recognition", "recognition"],
            [Qt.Key_Tab, "", "recognition"]
        ]
        function check(what, ok, state) { if (!ok) fails++; console.warn("TABS", ok ? "ok  " : "FAIL", what, JSON.stringify(state)) }
        onTriggered: {
            const st = needSettings()
            if (step === 0) { rail.current = "settings"; window.requestActivate() }
            else if (step === 1) st.pageForTest("notifications")
            else if (step === 2) {
                tc = Qt.createQmlObject('import QtTest; TestCase { when: false; name: "settingsTabs" }', window.contentItem)
                st.focusOpenTabForTest()
                const s0 = st.tabsStateForTest()
                check("Tab's focus lands on the open page", s0.focused === "Notifications and activity" && s0.ring, s0)
                window.contentItem.grabToImage(r => r.saveToFile(dir + "settings-tabs-ring.png"))
            } else if (step - 3 < plan.length) {
                const p = plan[step - 3]
                // (each key's result is read the step after it)
                if (step > 3) { const q = plan[step - 4], s = st.tabsStateForTest(); check(q[0] + " leaves " + (q[1] || "the list") + " focused, " + q[2] + " open", s.focused === q[1] && s.page === q[2], s) }
                tc.keyClick(p[0])
            } else if (step - 3 === plan.length) {
                const q = plan[plan.length - 1], s = st.tabsStateForTest()
                check(q[0] + " leaves " + (q[1] || "the list") + " focused, " + q[2] + " open", s.focused === q[1] && s.page === q[2], s)
            } else { st.pageForTest("general"); console.warn("TABS-DONE", fails); stop(); Qt.quit() }
            step++
        }
    }
    ]
}
