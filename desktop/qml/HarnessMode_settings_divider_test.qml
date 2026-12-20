// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --settings-divider-test
//
// A test-harness mode (TASK-0865). Only test-harness builds have it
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
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --settings-divider-test [--theme=<light|dark|highContrast>]
    // [--shots=<dir>]: Settings ▸ Notifications and activity (a long page),
    // at rest and scrolled 300 down: "SETTINGS-DIVIDER <theme> rest|scrolled
    // <json>" (the title divider's place and colour, where the page starts
    // and whether it clips there, SettingsView titleDividerForTest), the
    // expected colour for the theme and "ok" or "WRONG"; a picture of each
    // (settings-divider-<theme>-<when>.png); then quit. Changes nothing.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--settings-divider-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        readonly property string dir: (args.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
        property int step: 0
        onTriggered: {
            const st = needSettings()
            if (step === 0) rail.current = "settings"
            else if (step === 1) st.pageForTest("notifications")
            else if (step === 2 || step === 4) {
                const when = step === 2 ? "rest" : "scrolled"
                const d = st.titleDividerForTest()
                // (The theme's name from Theme's own flags: `mode` is only
                // Main.qml's instance's, so a typed theme has none.)
                const name = root.th.highContrast ? "highContrast" : root.th.dark ? "dark" : "light"
                const want = root.th.pick("#e0e0e0", "#0a0a0a", "#ffffff")
                const ok = d.color.toLowerCase() === want && d.height === 1 && d.y + d.height === d.headerBottom
                    && d.pageTop === d.headerBottom && d.clips && (when === "rest" ? d.scrolled === 0 : d.scrolled > 0)
                console.warn("SETTINGS-DIVIDER", name, when, JSON.stringify(d), "want", want, ok ? "ok" : "WRONG")
                window.contentItem.grabToImage(r => r.saveToFile(dir + "settings-divider-" + name + "-" + when + ".png"))
                if (step === 2) st.scrollByForTest(300)
            } else if (step === 5) { stop(); Qt.quit() }
            step++
        }
    }
    ]
}
