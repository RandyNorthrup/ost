// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The meeting-updates notice (RosterPushNotice.qml, TASK-0876): shown in a
// connected meeting whose updates are missing, never in a 1:1 or group
// call or the lobby; gone by itself when an update comes; told to a screen
// reader once each time it turns on, not again while it stays. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 200

    Ost.Theme { id: theme }

    Ost.RosterPushNotice {
        id: notice
        th: theme
        property var told: []
        onAnnounce: text => told = told.concat([text])
    }

    TestCase {
        name: "RosterPushNotice"
        when: windowShown
        readonly property string wording: "OST isn't getting updates about this meeting, so it can't show whether it's being recorded."

        function init() {
            notice.missing = false
            notice.meeting = false
            notice.connected = false
            notice.dismissedNow = false
            notice.told = []
        }

        function test_a_meeting_without_updates_shows_it_and_says_it_once() {
            notice.meeting = true
            notice.connected = true
            verify(!notice.visible)
            notice.missing = true
            verify(notice.visible)
            compare(notice.Accessible.name, wording)
            compare(notice.Accessible.role, Accessible.AlertMessage)
            compare(notice.told, [wording])
            // Still missing: nothing more is said.
            notice.connected = true
            notice.missing = true
            compare(notice.told, [wording])
        }

        function test_an_update_takes_it_away_by_itself() {
            notice.meeting = true
            notice.connected = true
            notice.missing = true
            verify(notice.visible)
            notice.missing = false
            verify(!notice.visible)
            compare(notice.told.length, 1)
            // Missing again later (the push address lost): shown and said again.
            notice.missing = true
            verify(notice.visible)
            compare(notice.told.length, 2)
        }

        function test_never_in_a_one_to_one_call() {
            notice.meeting = false
            notice.connected = true
            notice.missing = true
            verify(!notice.visible)
            compare(notice.told, [])
        }

        function test_never_while_the_lobby_holds_us() {
            notice.meeting = true
            notice.connected = false
            notice.missing = true
            verify(!notice.visible)
            compare(notice.told, [])
            // Let in: now it shows.
            notice.connected = true
            verify(notice.visible)
            compare(notice.told, [wording])
        }

        function test_dismissed_it_stays_away_until_it_turns_on_again() {
            notice.meeting = true
            notice.connected = true
            notice.missing = true
            const close = findChild(notice, "rosterPushNoticeDismiss")
            verify(close)
            mouseClick(close)
            verify(!notice.visible)
            compare(notice.told.length, 1)
            notice.missing = false
            notice.missing = true
            verify(notice.visible)
            compare(notice.told.length, 2)
        }
    }
}
