// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meeting-chat-settings-test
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

    // --meeting-chat-settings-test[=<base64 of a JSON object>] (TASK-0924's
    // live check): logs MCS lines, "MCS settings" with your chatSettings'
    // meeting-chat values as the service holds them and "MCS row" with each
    // meeting chat's mute as the list shows it (muted, settingsMute); then
    // reloads your settings every 60 s and logs both again (the rows the
    // settings mute follow them, with no list read). With =<base64 JSON>,
    // saves that object into your chatSettings (as Settings' dropdowns
    // do), reloads, logs what the service then holds ("MCS saved") and
    // quits: the live check's revert.
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--meeting-chat-settings-test")) || ""
        readonly property string patch: arg.indexOf("=") > 0 ? Qt.atob(arg.slice(arg.indexOf("=") + 1)) : ""
        running: arg.length > 0 && backend.signedIn && settingsBackend.settingsJson.indexOf("\"loaded\":true") >= 0
        interval: 5000; repeat: true
        property int tick: 0
        function meetingSettings() {
            let cs = {}
            try { cs = JSON.parse(settingsBackend.settingsJson).props.userPersonalSettings.chatSettings || {} } catch (e) { cs = {} }
            const out = {}
            for (const k of Object.keys(cs)) {
                if (k.indexOf("meetingChatNotification") === 0) out[k] = cs[k]
            }
            return JSON.stringify(out)
        }
        function logAll() {
            console.warn("MCS settings", new Date().toISOString(), meetingSettings())
            let rows = []
            try { rows = JSON.parse(chatBackend.chatsJson || "[]") } catch (e) { rows = [] }
            for (const c of rows) {
                if (c.meeting === true) console.warn("MCS row", c.id, JSON.stringify(c.name || ""), "muted", c.muted === true, "settingsMute", JSON.stringify(c.settingsMute === undefined ? null : c.settingsMute))
            }
        }
        onTriggered: {
            if (patch.length > 0) {
                if (tick === 0) {
                    console.warn("MCS before", meetingSettings(), "saving", patch)
                    settingsBackend.changeSetting("prop", "userPersonalSettings", JSON.stringify({ chatSettings: JSON.parse(patch) }))
                } else if (tick === 3) {
                    settingsBackend.loadSettings()
                } else if (tick === 6) {
                    console.warn("MCS saved", meetingSettings(), "error", JSON.stringify(settingsBackend.settingsError))
                    Qt.quit()
                    return
                }
            } else if ((chatBackend.chatsJson || "").length > 2) {
                // Logged once the list is in, then a reload every 60 s,
                // logged 10 s after it.
                if (tick % 12 === 0) logAll()
                else if (tick % 12 === 10) settingsBackend.loadSettings()
            } else {
                return
            }
            tick++
        }
    }
    ]
}
