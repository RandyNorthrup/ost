// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --profile-card-race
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

    // --profile-card-race=<who A>,<who B> (review H7a): six rounds, each
    // opening one person's card and at once the other's (A then B, then B
    // then A), so the first card's answer comes while the second is open;
    // then PROFILERACE with whom the card is for, its name and the MRI its
    // chat, call and quick message use (each must be the second person's).
    // Quits unless --profile-race-stay.
    Timer {
        readonly property var people: ((Qt.application.arguments.find(a => a.startsWith("--profile-card-race=")) || "").slice(20)).split(",").filter(x => x)
        running: people.length === 2 && backend.signedIn
        interval: 4000; repeat: true
        property int round: 0
        onTriggered: {
            if (round > 0) {
                const want = people[(round - 1) % 2 === 0 ? 1 : 0]
                console.warn("PROFILERACE", round, "want", want, "for", needProfileCard().card.for || "", "loading", !!needProfileCard().card.loading,
                             "name", needProfileCard().card.displayName || "", "mri", needProfileCard().mri, needProfileCard().mri === want || needProfileCard().mri === Mri.work(want) ? "OK" : "WRONG")
            }
            if (round === 6) { needProfileCard().close(); if (Qt.application.arguments.indexOf("--profile-race-stay") < 0) Qt.quit(); running = false; return }
            const first = people[round % 2], second = people[(round + 1) % 2]
            needProfileCard().show(first)
            needProfileCard().show(second)
            round++
        }
    }
    ]
}
