// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-apps-test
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

    // --channel-apps-test=<channel> (~ for spaces; TASK-0640): that channel
    // of OST Test Team in Manage channel: its tabs (CHANAPPS tabs), Apps
    // (its own apps, or Teams' empty state) and Tags; channel-apps-*.png.
    Timer {
        readonly property string name: (Qt.application.arguments.find(a => a.startsWith("--channel-apps-test=")) || "").slice("--channel-apps-test=".length).replace(/~/g, " ")
        running: name.length > 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-channel-apps-" + tag + ".png")))
            const log = (...a) => console.warn("CHANAPPS", ...a)
            if (step === 0) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team && (team.channels || []).find(c => c.name === name)
                log("channel", !!ch, ch ? ch.channel_type : -1)
                if (!ch) { Qt.quit(); return }
                rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name)
                window.openManageChannel(ch.id)
            }
            else if (step === 2) { const m = window.manageChannel; log("tabs", m ? m.channelType : -1); if (m) m.tab = "apps" }
            else if (step === 5) { const a = window.manageChannel.channelAppsForTest(); log("apps", a.loaded, JSON.stringify(a.apps.map(x => x.name)), "empty", a.channelEmpty); cap("apps") }
            else if (step === 6) window.manageChannel.tab = "tags"
            else if (step === 8) { cap("tags"); Qt.quit() }
            step++
        }
    }
    ]
}
