// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-header-test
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

    // --channel-header-test with --open-chat=<channel id> --shots=<dir>
    // (TASK-0364): the channel's tabs (logged), the header (hdr.png), the
    // people popover (people.png), the meeting menu (meet.png), the ···
    // menu (more.png), the Meetings pane (meetings.png); with
    // --open-page also the Page tab (page.png); then quit.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-header-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
                return
            }
            const log = tag => console.warn("CHDR", tag, JSON.stringify(conversation.channelHeaderForTest("")))
            if (step === 0) { if (!conversation.teamName || !conversation.channelTabs.length) return; console.warn("CHDR tabs", JSON.stringify(conversation.channelTabs.map(t => ({ id: t.id, name: t.name, kind: t.kind, lie: t.lie, order: t.order, menu: (t.context_menu || []).map(m => m.key + (m.enabled ? "" : "(off)")) })))) }
            else if (step === 1) { log("header"); shot("hdr") }
            else if (step === 2) conversation.channelHeaderForTest("people")
            else if (step === 4) { log("people"); shot("people") }
            else if (step === 5) { conversation.channelHeaderForTest("close"); conversation.channelHeaderForTest("meet") }
            else if (step === 6) { log("meet"); shot("meet") }
            else if (step === 7) { conversation.channelHeaderForTest("close"); conversation.channelHeaderForTest("more") }
            else if (step === 8) { log("more"); shot("more") }
            else if (step === 9) { conversation.channelHeaderForTest("close"); conversation.openMeetings() }
            else if (step === 11) { console.warn("CHDR meetings", JSON.stringify(channelMeetings.meetings.map(m => [m.subject, m.start, m.organizer_name, m.is_organizer, m.location])), channelMeetings.pastCount, channelMeetings.failed); shot("meetings") }
            else if (step === 12) { conversation.channelHeaderForTest("close"); conversation.channelHeaderForTest("more") }
            else if (step === 13) { log("more-with-meetings"); shot("more2") }
            else if (step === 14) { conversation.channelHeaderForTest("close"); conversation.meetingsOpen = false
                // --remove-page: Remove the channel's real Page (as its
                // tab menu's Remove does), then list the tabs again.
                if (Qt.application.arguments.indexOf("--remove-page") >= 0) {
                    const p = conversation.channelTabs.find(t => t.kind === "ChannelPage" && !t.lie)
                    console.warn("CHDR removing", p ? p.id : "none")
                    if (p) appHostBackend.channelTabChange("remove", conversation.teamId, conversation.chatId, p.id, "")
                    step = 30; return
                }
                if (Qt.application.arguments.indexOf("--open-page") < 0) { Qt.quit(); return }
                const p = conversation.channelTabs.find(t => t.kind === "ChannelPage"); if (p) conversation.tab = p.name }
            else if (step === 19) { console.warn("CHDR page", JSON.stringify(conversation.channelTabs.filter(t => t.kind === "ChannelPage").map(t => ({ id: t.id, lie: t.lie, url: !!t.content_url })))); shot("page") }
            else if (step === 34) { console.warn("CHDR after remove", JSON.stringify(conversation.channelTabs.map(t => ({ id: t.id, name: t.name, lie: t.lie })))); shot("removed"); Qt.quit() }
            else if (step === 22) { console.warn("CHDR page after", JSON.stringify(conversation.channelTabs.filter(t => t.kind === "ChannelPage").map(t => ({ id: t.id, lie: t.lie, url: !!t.content_url })))); shot("page2"); Qt.quit() }
            step++
        }
    }
    ]
}
