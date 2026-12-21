// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meetings-pane-test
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

    // --meetings-pane-test with --open-chat=<channel id> --shots=<dir>
    // (TASK-0374): the channel's Meetings pane (mp-pane.png), its Date
    // popup (mp-date.png), the Organizer suggestions (mp-org.png) and a
    // search ("ost", mp-search.png), the first meeting's More options
    // its filters (OST Test 1, This week, Nov 1 to today; mp-range.png), and the first
    // meeting's page (mp-page.png); logged as MPANE; then quit.
    Timer {
        running: Qt.application.arguments.indexOf("--meetings-pane-test") >= 0 && backend.signedIn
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
            const log = (tag, what, arg) => console.warn("MPANE", tag, JSON.stringify(channelMeetings.forTest(what || "", arg || "")))
            if (step === 0) { if (!conversation.teamName) return; conversation.openMeetings() }
            else if (step === 2) { log("pane"); shot("mp-pane") }
            else if (step === 3) log("date", "date")
            else if (step === 4) shot("mp-date")
            else if (step === 5) { log("close", "close"); log("organizer", "organizer") }
            else if (step === 6) { log("suggestions"); shot("mp-org") }
            else if (step === 7) log("type", "type", "ost")
            else if (step === 8) { log("search"); shot("mp-search") }
            else if (step === 9) log("pick", "pick", "OST Test 1")
            else if (step === 10) { log("by OST Test 1"); shot("mp-picked"); log("week", "week") }
            else if (step === 11) { log("this week"); log("range", "range", "2026-11-01T00:00:00") }
            else if (step === 12) { log("Nov 1 to today"); shot("mp-range") }
            else if (step === 13) log("clear", "clear")
            else if (step === 15) {
                const m = channelMeetings.meetings[0]
                if (!m) { console.warn("MPANE no meetings"); Qt.quit(); return }
                window.openChannelMeeting(channelMeetings.withOrganizer(m), conversation.teamId)
            }
            else if (step === 18) { console.warn("MPANE page", rail.current, JSON.stringify(needCalendar().openPageForTest())); shot("mp-page")
                // --add-to-calendar: its Add to calendar.
                if (Qt.application.arguments.indexOf("--add-to-calendar") >= 0) needCalendar().addToCalendarForTest() }
            else if (step === 22) Qt.quit()
            step++
        }
    }
    ]
}
