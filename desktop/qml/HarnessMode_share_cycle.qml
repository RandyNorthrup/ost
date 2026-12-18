// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --share-cycle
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

    // --share-cycle (with a call test that stays, e.g. --remote-hangup):
    // 35 s after the call connects, share a window; 15 s after it is
    // shared, stop; 10 s after it stopped, share again; 15 s later stop
    // (the desktop's picker asks unless OST_SCREENCAST_RESTORE names a
    // kept source). A step that doesn't happen within 2 minutes ends the
    // cycle. SHARE lines.
    Timer {
        id: shareCycle
        running: Qt.application.arguments.indexOf("--share-cycle") >= 0 && callBackend.callState === "connected" && phase < 4
        interval: 5000; repeat: true
        property int phase: 0
        property int waited: 0
        property int held: 0
        function next() { phase++; waited = 0; held = 0; console.warn("SHARE phase", phase, "sharing", callBackend.callSharing) }
        onTriggered: {
            waited += 5
            const sharing = callBackend.callSharing
            if (waited > 120) { console.warn("SHARE gave up in phase", phase, "sharing", sharing); phase = 4; return }
            // Phase 0: the call settles; 2: the share stopped. 1 and 3: shared.
            if (phase === 1 || phase === 3 ? sharing : !sharing) held += 5
            if (phase === 0 && held >= 35 || phase === 2 && held >= 10) { callBackend.startShare("window"); next() }
            else if ((phase === 1 || phase === 3) && held >= 15) { callBackend.toggleShare(); next() }
        }
    }
    ]
}
