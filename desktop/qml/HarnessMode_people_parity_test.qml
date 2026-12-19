// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --people-parity-test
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

    // --people-parity-test[=<channel id>,…] (TASK-0406): OST Test 2's
    // compact card from the 1:1 chat's title, then the full card's Overview
    // and Profile (PEOPLE lines with the availability box's lines and
    // geometry and the contact entries; with --people-shots=<prefix>,
    // <prefix>-people-hover.png,
    // people-overview.png, people-profile.png), then each channel given
    // (PEOPLE channel lines: the welcome when it has no posts, each post's
    // and reply's author with their picture's presence, yours on Reply in
    // thread; people-channel-<n>.png). Nothing is sent.
    Timer {
        readonly property var channels: ((Qt.application.arguments.find(a => a.startsWith("--people-parity-test=")) || "").slice(21)).split(",").filter(x => x)
        running: Qt.application.arguments.some(a => a === "--people-parity-test" || a.startsWith("--people-parity-test=")) && chatList.chats.length > 1
        interval: 1500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            // Pictures go to --people-shots=<prefix> (no positional shot path,
            // so the generic shot timer stays off).
            const prefix = (Qt.application.arguments.find(a => a.startsWith("--people-shots=")) || "").slice(15)
            const cap = tag => { if (prefix) window.contentItem.grabToImage(r => r.saveToFile(prefix + "-people-" + tag + ".png")) }
            const log = (tag, x) => console.warn("PEOPLE", tag, JSON.stringify(x))
            if (step === 0) { const ch = chatList.chats.find(c => c.name === "OST Test 2"); if (!ch) { log("no chat", ""); Qt.quit(); return } chatBackend.selectChat(ch.id, ch.name) }
            else if (step === 2) conversation.hoverTitleForTest(true)
            else if (step === 3) {
                if ((hoverCard.card.loading || !hoverCard.loaded) && waited++ < 10) return
                log("hover", { availability: hoverCard.availability, workHours: hoverCard.workHours, localTime: hoverCard.localTime, below: hoverCard.below, next: (hoverCard.card.schedule || {}).next || null, presence: hoverCard.p.availability || "", lastActive: hoverCard.p.lastActive || "" })
                cap("hover")
            }
            else if (step === 4) { hoverCard.full("overview") }
            else if (step === 6) { log("overview", { tab: needProfileCard().tab, availability: needProfileCard().availability, workHours: needProfileCard().workHours, localTime: needProfileCard().localTime }); cap("overview") }
            else if (step === 7) needProfileCard().tab = "profile"
            else if (step === 8) { log("profile", { tab: needProfileCard().tab, availability: needProfileCard().availability }); cap("profile") }
            else if (step === 9) { needProfileCard().close(); if (!channels.length) { Qt.quit(); return } waited = 0 }
            else if (step >= 10) {
                const i = Math.floor((step - 10) / 4), k = (step - 10) % 4
                if (i >= channels.length) { Qt.quit(); return }
                if (k === 0) {
                    const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                    const t = teams.find(t => (t.channels || []).some(c => c.id === channels[i]))
                    const c = t ? t.channels.find(c => c.id === channels[i]) : null
                    if (!c) { log("no channel", channels[i]); step += 3 }
                    else chatBackend.selectChat(c.id, c.general ? qsTr("General") : c.name)
                }
                else if (k === 3) { log("channel", Object.assign({ id: channels[i] }, conversation.channelPeopleForTest())); cap("channel-" + i) }
            }
            step++
        }
    }
    ]
}
