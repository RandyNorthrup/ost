// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --podcast-cleanup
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

    // --podcast-cleanup: your audio recaps of "OST TEST …" meetings deleted
    // (PODCASTCLEANUP line), then quit.
    Connections {
        enabled: Qt.application.arguments.indexOf("--podcast-cleanup") >= 0
        target: backend
        function onSignedInChanged() { if (backend.signedIn) backend.eventsRequest("podcastCleanup", "podcastcleanup", "{}") }
        function onEventsReply(id, json) { if (id === "podcastcleanup") { console.warn("PODCASTCLEANUP", json); Qt.quit() } }
    }
    ]
}
