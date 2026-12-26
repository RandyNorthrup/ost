// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The muted notice (MutedNotice.qml) offers Unmute only while it can do
// something: not while the meeting has muted us and can't be asked
// (CallWindow.qml sets unmuteOffered from the Mic's CannotUnmuteSelf,
// TASK-1149). Without it the card is the family's short one. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    width: 400
    height: 200

    Ost.Theme { id: theme }
    Ost.MutedNotice { id: notice }

    TestCase {
        name: "MutedNoticeUnmute"
        when: windowShown

        function test_unmute_offered_only_when_it_can_work() {
            compare(notice.action, "Unmute")
            const tall = notice.height
            notice.unmuteOffered = false
            compare(notice.action, "")
            verify(notice.height < tall, "the card without its button")
            notice.unmuteOffered = true
            compare(notice.action, "Unmute")
            compare(notice.height, tall)
        }
    }
}
