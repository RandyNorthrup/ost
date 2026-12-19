// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sign-language-test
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

    // --sign-language-test=<SIGNER|INTERPRETER|off>[,<interpreter MRI>…]
    // (TASK-0182): Settings ▸ Accessibility's Sign language mode set that
    // way (captured), then, with --join-test, SIGN lines every 4 s in the
    // meeting: your role, the roster's sign states, who comes first, the
    // featured tile in the Sign language view (picked at the third line),
    // People lines. `off` puts the mode back off with no interpreters.
    Timer {
        readonly property var arg: ((Qt.application.arguments.find(a => a.startsWith("--sign-language-test=")) || "").slice(21)).split(",").filter(s => s)
        running: arg.length > 0 && backend.signedIn
        interval: 4000; repeat: true
        property int step: 0
        property int inCall: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-sl-" + n + ".png"))) }
        function callShot(n) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-sl-" + n + ".png"))) }
        onTriggered: {
            const role = arg[0]
            if (step === 0) {
                if (role === "off") needSettings().setPropForTest("callAccessibilitySettings", "", { accessibilityModeEnabledV2: false, signLanguageModeSelection: "SIGNER", selectedDHHInterpreters: [] })
                else needSettings().setPropForTest("callAccessibilitySettings", "", { accessibilityModeEnabledV2: true, signLanguageModeSelection: role, showSignerIdentificationToOthers: true, selectedDHHInterpreters: arg.slice(1) })
            } else if (step === 1) { rail.current = "settings"; needSettings().pageForTest("accessibility") }
            else if (step === 2) { console.warn("SIGN settings", JSON.stringify(syncedProps.callAccessibilitySettings), "cards", JSON.stringify(needSettings().cardsForTest())); shot("settings") }
            else if (step === 3 && arg.length > 1) { needSettings().pageForTest("accessibility", "interpreters"); backend.resolveNames(JSON.stringify(arg.slice(1))) }
            else if (step === 4 && arg.length > 1) { shot("interpreters"); needSettings().pageForTest("accessibility") }
            if (needCallWindow().live) {
                inCall++
                const w = needCallWindow()
                // --sign-language-admit: let in whoever waits (the other
                // test account).
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                if (Qt.application.arguments.indexOf("--sign-language-admit") >= 0 && lobby.length) {
                    console.warn("SIGN admitting", JSON.stringify(lobby.map(p => p.name)))
                    lobby.forEach(p => callBackend.admitFromLobby(p.id, p.name, true))
                }
                console.warn("SIGN call", JSON.stringify({ mode: w.signMode, iSign: w.iSign, published: w.signPublished, layout: w.layout,
                    roster: w.others.map(p => [p.name, p.sign_role || "", p.sign_content || "", w.hasVideo(p)]),
                    first: w.signFirst.map(p => p.name), people: w.people.map(p => [p.name, p.signLine || "", !!p.signFirst]),
                    menu: w.signMode }))
                if (inCall === 3) { w.layout = "accessibility"; w.contentItem.Accessible.announce("Accessibility mode was set") }
                if (inCall === 5) callShot("call-" + w.layout)
            }
            step++
        }
    }
    ]
}
