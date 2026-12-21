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
    // presses (QtTest's keyClick) through the pages list as Teams' moves:
    // the page scrolled to its end (its first control then out of view,
    // checked and logged), Up to another page, Tab to the open page's first
    // control, scrolled into view; back on the list, Down, Down, End, Down
    // wraps to General, Up wraps to About, Home, Enter opens General and
    // takes the focus into it; back on the list, Down, Space opens
    // Appearance the same way; back again, Up, then Tab goes into the open
    // page; every focus in a page must be in view: "TABS ok|FAIL <what>
    // <state>" each, a picture with the ring
    // (settings-tabs-ring.png), "TABS-DONE <failures>" and quit. Only
    // Settings' open page and the focus change (nothing is chosen in a
    // page: the keys stop once the focus is in one); General at the end.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--settings-tabs-test") >= 0 && backend.signedIn
        interval: 1200; repeat: true
        readonly property string dir: (args.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
        property var tc: null
        property int step: 0
        property int fails: 0
        // [key (or "refocus": the open page focused again, as Tab brings
        // it), what it should leave: the focused page ("" off the list) and
        // the open one, and whether the focus is in the page]
        readonly property var plan: [
            // (first, on Notifications and activity, the long page: scrolled
            // to its end, Up to another page, then Tab must bring the open
            // page's first control into view)
            ["scrolldown", "Notifications and activity", "notifications", false],
            [Qt.Key_Up, "Chats and channels", "notifications", false],
            [Qt.Key_Tab, "", "notifications", true],
            ["refocus", "Notifications and activity", "notifications", false],
            [Qt.Key_Down, "Accounts and orgs", "notifications", false],
            [Qt.Key_Down, "Privacy", "notifications", false],
            [Qt.Key_End, "About OST", "notifications", false],
            [Qt.Key_Down, "General", "notifications", false],
            [Qt.Key_Up, "About OST", "notifications", false],
            [Qt.Key_Home, "General", "notifications", false],
            [Qt.Key_Return, "", "general", true],
            ["refocus", "General", "general", false],
            [Qt.Key_Down, "Appearance", "general", false],
            [Qt.Key_Space, "", "appearance", true],
            ["refocus", "Appearance", "appearance", false],
            [Qt.Key_Up, "General", "appearance", false],
            [Qt.Key_Tab, "", "appearance", true]
        ]
        function check(what, ok, state) { if (!ok) fails++; console.warn("TABS", ok ? "ok  " : "FAIL", what, JSON.stringify(state)) }
        onTriggered: {
            const st = needSettings()
            // (the window's size fixed, whatever the run asked for: the
            // scroll case needs a page taller than its page area)
            if (step === 0) { harness.overlapCommand("size", "1000x800"); rail.current = "settings"; window.requestActivate() }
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
                if (step > 3) {
                    const q = plan[step - 4], s = st.tabsStateForTest()
                    check(q[0] + " leaves " + (q[1] || "the page") + " focused, " + q[2] + " open", s.focused === q[1] && s.page === q[2] && s.inPage === q[3] && (!q[3] || s.inView), s)
                    // (the scroll's precondition for the Tab that follows:
                    // the open page's first control out of view, so that
                    // finding it in view after the Tab means it was scrolled
                    // there)
                    if (q[0] === "scrolldown") {
                        const fc = st.firstControlForTest()
                        // (loudly if the page no longer scrolls at this size:
                        // the Tab after it would then prove nothing)
                        if (fc.max === 0) check("the page the scroll case relies on (Notifications and activity) is taller than the 1000x800 window's page: it no longer is, so this check proves nothing until it uses a page that scrolls", false, fc)
                        check("scrolled: the page's first control is out of view", fc.contentY > 0 && !fc.inView, fc)
                    }
                }
                if (p[0] === "refocus") st.focusOpenTabForTest(); else if (p[0] === "scrolldown") st.scrollForTest(); else tc.keyClick(p[0])
            } else if (step - 3 === plan.length) {
                const q = plan[plan.length - 1], s = st.tabsStateForTest()
                check(q[0] + " leaves " + (q[1] || "the page") + " focused, " + q[2] + " open", s.focused === q[1] && s.page === q[2] && s.inPage === q[3] && (!q[3] || s.inView), s)
            } else { st.pageForTest("general"); console.warn("TABS-DONE", fails); stop(); Qt.quit() }
            step++
        }
    }
    ]
}
