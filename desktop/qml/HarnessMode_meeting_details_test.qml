// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meeting-details-test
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

    // --meeting-details-test: the "OST calendar test" meeting chat's header
    // (Join, roster, Meeting details), then Meeting details: the meeting in
    // the calendar.
    Timer {
        running: Qt.application.arguments.indexOf("--meeting-details-test") >= 0 && backend.signedIn && chatList.chats.length > 1
        interval: 3000
        property int step: 0
        repeat: true
        onTriggered: {
            const grab = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-md-" + n + ".png")))
            const c = chatList.chats.find(x => (x.name || "").indexOf("OST calendar test") === 0)
            const plan = {
                0: () => { rail.current = "chat"; if (c) chatBackend.selectChat(c.id, c.name) },
                3: () => { console.warn("MD meeting", chatBackend.chatMeetingJson.slice(0, 300), "shown", conversation.meetingDetailsShown, conversation.meetingDetailsInline); grab("header") },
                4: () => { var m = JSON.parse(chatBackend.chatMeetingJson || "{}"); console.warn("MD start", m.start); conversation.openMeetingDetails("", m.ical_uid, m.start || "") },
                8: () => { console.warn("MD calendar", rail.current, JSON.stringify(needCalendar().pendingMeeting)); grab("calendar") },
                9: () => { rail.current = "chat"; harness.selectTestGroupChat() },
                11: () => conversation.openChatMenuForTest(), 12: () => grab("chatmenu"),
                13: () => { conversation.closeChatMenuForTest(); Qt.quit() }
            }
            if (plan[step]) plan[step]()
            step++
        }
    }
    ]
}
