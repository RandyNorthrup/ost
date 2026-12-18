// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-invitee-test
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

    // --personal-invitee-test <shot.png> (TASK-0394, a personal account):
    // an invitee's card and event page drawn from the invitation captured
    // on teams.live.com (OST Personal 1's "OST TEST 387 attendee view 2" as
    // OST Personal 2 sees it), cancelled and not: the card, the page (its
    // state logged) and the RSVP menu, each pictured. Nothing is sent.
    // Logs PINVITEE lines.
    Timer {
        readonly property bool on: Qt.application.arguments.indexOf("--personal-invitee-test") >= 0
        running: on && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const shot = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PINVITEE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const page = () => needCalendar().personalPageForTest()
            const ev = cancelled => ({
                id: "invitee-test-" + (cancelled ? "c" : "n"), subject: (cancelled ? "Canceled: " : "") + "OST TEST 387 attendee view 2",
                start_utc: "2026-11-29T19:30:00Z", end_utc: "2026-11-29T20:00:00Z", is_all_day: false, location: "",
                organizer: "OST Personal 1", organizer_address: "ost-personal1-5135@outlook.com", is_online_meeting: true,
                join_url: "https://teams.live.com/meet/9311426652675?p=Op8VRzorQNUvpUqUUV", is_organizer: false,
                ical_uid: "040000008200e00074c5b7101a82e00800000000ba44c9313580dd01000000000000000010000000398ce0c57ef77f47a5371254bc50d75d",
                event_type: "singleInstance", response: "notResponded", response_requested: true, is_cancelled: cancelled,
                attendees: [{ name: "", address: "ost-personal2-0238@outlook.com", kind: "required", response: "none" }]
            })
            step++
            if (step === 2) { rail.current = "calendar" }
            else if (step === 4) { needCalendar().personalPeekForTest().show(ev(true), null) }
            else if (step === 5) shot("card-cancelled")
            else if (step === 6) { needCalendar().personalPeekForTest().close(); needCalendar().personalPeekForTest().show(ev(false), null) }
            else if (step === 7) shot("card")
            else if (step === 8) { needCalendar().personalPeekForTest().close(); needCalendar().openPage(ev(true)) }
            else if (step === 10) { log("page cancelled", page() ? page().stateForTest() : null); shot("page-cancelled") }
            else if (step === 11) needCalendar().openPage(ev(false))
            else if (step === 13) { log("page", page() ? page().stateForTest() : null); shot("page") }
            else if (step === 14) { const m = page().rsvpMenuForTest(); m.x = page().width - 400; m.y = 50; m.open() }
            else if (step === 15) { log("rsvp menu", page().rsvpMenuForTest().items.map(i => i.label)); shot("rsvp-menu") }
            else if (step === 16) { page().rsvpMenuForTest().close(); Qt.quit() }
        }
    }
    ]
}
