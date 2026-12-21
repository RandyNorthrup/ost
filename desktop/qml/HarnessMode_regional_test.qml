// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --regional-test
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
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --regional-test: Settings ▸ General's Language and regional formats:
    // Follow OS on, then off with English (United Kingdom), yyyy-MM-dd and
    // 01:01 - 23:59 chosen, then Save and restart; after the restart the
    // formats are in effect (chat list and a chat captured), then your
    // settings are put back. Logs REGIONAL lines.
    // --regional-chats=<name>|<name>…: after the restart also open each of
    // these chats, capture it and log its event rows (system messages, calls)
    // and the chat list's names and previews.
    Timer {
        running: Qt.application.arguments.indexOf("--regional-test") >= 0 && backend.signedIn && chatList.chats.some(c => /^OST TEST/.test(c.name) || c.name === "OST Test 2")
        interval: 2500; repeat: true
        property int step: 0
        readonly property bool restarted: settingsBackend.setting("regionalTest") !== ""
        // --regional-lang=<code>: the app language to pick (default en-gb).
        readonly property string lang: (Qt.application.arguments.find(a => a.startsWith("--regional-lang=")) || "--regional-lang=en-gb").slice(16)
        readonly property var chats: (Qt.application.arguments.find(a => a.startsWith("--regional-chats=")) || "--regional-chats=").slice(17).split("|").filter(s => s.length > 0)
        property int cstep: 0
        onTriggered: {
            const log = (...a) => console.warn("REGIONAL", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const keys = ["regionalFollowOs", "appLanguage", "regionalDateFormat", "regionalTimeFormat"]
            const card = () => needSettings().regionalForTest()
            if (!restarted) {
                switch (step) {
                case 0: log("in effect", root.th.regional); rail.current = "settings"; needSettings().pageForTest("general"); break
                case 2: needSettings().scrollToRegionalForTest(); break
                case 3: cap("follow"); break
                case 4: card().followOs = false; break
                case 5: cap("off"); break
                case 6: card().appLanguage = lang; card().dateFormat = "yyyy-MM-dd"; card().timeFormat = "hh:mm tt"; break
                case 7: log("chosen", card().appLanguage, card().dateFormat, card().timeFormat, "changed", card().changed); cap("chosen"); break
                case 8: settingsBackend.setSetting("regionalTest", JSON.stringify(keys.map(k => settingsBackend.setting(k)))); card().followOs = false; backend.saveRegionalAndRestart(false, lang, "yyyy-MM-dd", "hh:mm tt"); return
                }
            } else {
                if (step === 1 && cstep < 3 * chats.length) {
                    const i = Math.floor(cstep / 3), c = chatList.chats.find(x => x.name === chats[i])
                    if (cstep % 3 === 0 && c) chatBackend.selectChat(c.id, c.name)
                    if (cstep % 3 === 2) {
                        cap("after-chat-" + i)
                        log("rows", chats[i], c ? JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.event || m.call_state).map(m => m.event ? m.text : m.call_state + " " + m.call_seconds + "s") : "no such chat")
                    }
                    cstep++
                    return
                }
                switch (step) {
                case 0: log("after restart", root.th.regional, "now", root.th.dateTime(new Date()), root.th.dateMaybeYear(new Date(2025, 2, 4)), root.th.time(new Date(2026, 0, 31, 16, 9))); log("chat list", chatList.chats.slice(0, 12).map(c => c.name + " | " + (c.preview || ""))); break
                case 1: { const c = chatList.chats.find(c => /^OST TEST/.test(c.name)) || chatList.chats.find(c => c.name === "OST Test 2"); chatBackend.selectChat(c.id, c.name); break }
                case 3: cap("after-chat"); break
                case 4: rail.current = "settings"; needSettings().pageForTest("general"); break
                case 5: needSettings().scrollToRegionalForTest(); break
                case 6: cap("after-settings"); break
                case 7: rail.current = "activity"; break
                case 8: cap("after-activity"); break
                case 9: rail.current = "calendar"; break
                case 11: cap("after-calendar"); break
                case 12: rail.current = "chat"; needSettings().pageForTest("general"); rail.current = "settings"; break
                case 13: cap("after-settings-top"); break
                case 14: { const before = JSON.parse(settingsBackend.setting("regionalTest")); keys.forEach((k, i) => settingsBackend.setSetting(k, before[i])); settingsBackend.setSetting("regionalTest", ""); log("restored", keys.map(k => settingsBackend.setting(k))); break }
                case 15: Qt.quit(); return
                }
            }
            step++
        }
    }
    ]
}
