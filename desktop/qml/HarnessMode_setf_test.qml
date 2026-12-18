// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --setf-test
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

    // --setf-test --shots=<dir> (TASK-0088/0165): Teams 26304's new Settings
    // items and Copilot's surfaces. General (window-mode table), Chats and
    // channels (private chats in meetings, Compose), Notifications (Reminders,
    // Channel Notifications and its Manage page), Privacy (Delete Copilot
    // activity history); the chat list's Copilot; the search box's
    // placeholder and "Ask Copilot about …", then the results with Copilot
    // asked (nothing is sent to anyone). Logs SETF lines; pictures sf-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--setf-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson && settingsBackend.settingsJson.length > 0
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "sf-" + n + ".png"))
            const q = "what meetings do I have today"
            // --setf-worklocation: turn Manage my work location on for the
            // run (Wi-Fi check-in logs WORKLOC lines) and off again at the end.
            const wl = Qt.application.arguments.indexOf("--setf-worklocation") >= 0
            if (step === 0 && wl) settingsBackend.changeSetting("prop", "placesSettings", JSON.stringify({ autoUpdateLocationPreference: "Enabled", autoLocationFirstEngagement: "SETTING_TOGGLE" }))
            if (step === 34 && wl) settingsBackend.changeSetting("prop", "placesSettings", JSON.stringify({ autoUpdateLocationPreference: "Disabled", autoLocationFirstEngagement: "SETTING_TOGGLE" }))
            if (step === 0) { console.warn("SETF copilot", chatBackend.composeCopilotJson, "installed", window.copilotInstalled, "chatList", window.copilotInChatList, "workLocationAuto", window.workLocationAuto); rail.current = "settings"; needSettings().pageForTest("general") }
            else if (step === 1) { needSettings().scrollToForTest(250); }
            else if (step === 2) shot("general")
            else if (step === 3) needSettings().pageForTest("chats")
            else if (step === 4) shot("chats")
            else if (step === 5) needSettings().scrollToForTest(700)
            else if (step === 6) shot("chats-2")
            else if (step === 7) { needSettings().pageForTest("notifications"); needSettings().scrollToForTest(1300) }
            else if (step === 8) shot("notif")
            else if (step === 9) needSettings().pageForTest("notifications", "channelNotifs")
            else if (step === 10) shot("notif-manage")
            else if (step === 11) needSettings().pageForTest("privacy")
            else if (step === 12) { needSettings().scrollToForTest(400); }
            else if (step === 13) shot("privacy")
            else if (step === 14) rail.current = "chat"
            else if (step === 15) shot("chatlist")
            else if (step === 16) { console.warn("SETF placeholder", titleBar.placeholderForTest()); titleBar.setSearchText(q); titleBar.keepSuggestionsOpen = true }
            else if (step === 17) { console.warn("SETF suggestions", JSON.stringify(titleBar.suggestionsForTest().slice(0, 3))); shot("suggest") }
            else if (step === 18) { const i = titleBar.suggestionsForTest().findIndex(x => x.kind === "copilot"); if (i >= 0) titleBar.chooseForTest(i); else console.warn("SETF no Ask Copilot suggestion") }
            else if (step === 26) { console.warn("SETF search copilot", needSearch().copilotOpen, !!needSearch().copilotLaunch, needSearch().copilotSent); shot("search-copilot") }
            else if (step === 34) { console.warn("SETF search copilot later", needSearch().copilotSent); shot("search-copilot-2") }
            else if (step === 35) { rail.current = "settings"; needSettings().pageForTest("calls"); console.warn("SETF callingPolicy", JSON.stringify((JSON.parse(settingsBackend.settingsJson).mt || {}).callingPolicy || null)) }
            else if (step === 37) shot("calls")
            else if (step === 38) needSettings().scrollToForTest(500)
            else if (step === 39) shot("calls-2")
            else if (step === 40) Qt.quit()
            step++
        }
    }
    ]
}
