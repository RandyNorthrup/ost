// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// Outlook's event page, its weekly repeat's day circles by keyboard
// (TASK-0857.02): each switch makes a new recurrence, and the circles
// stay, so the focus stays on the switched day; the arrows go on from it,
// and Tab leaves the days, one stop together (TASK-0857.01).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: false
    }

    TestCase {
        name: "OutlookRepeatDaysKeys"
        when: windowShown

        function own() {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "repeat-days-keys", subject: "OST-TEST repeat days", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "organizer", response_requested: true, is_cancelled: false, attendees: []
            }
        }

        function find(item, test) {
            if (!item || item.visible === false)
                return null
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }

        function circle(day) {
            return find(form, it => it.Accessible && it.Accessible.role === Accessible.CheckBox
                        && it.Accessible.name === day && it.width === 32 && it.height === 32)
        }

        function focusedName() {
            const f = root.Window.activeFocusItem
            return f && f.Accessible ? f.Accessible.name : ""
        }

        function init() {
            form.openEvent(own(), true)
            wait(100)
            verify(form.outlookPage, "Outlook's page")
            const start = new Date(form.startAt)
            form.recurrence = form.repeatTo("week", 1, [1], start, null)
            // (The time panel open, as by its time row.)
            form.timeOpen = true
            wait(50)
            verify(form.outlookEdit, "the page in edit")
        }

        function test_a_day_switched_by_space_keeps_the_focus() {
            const wed = circle("Wednesday")
            verify(wed, "Wednesday's circle")
            wed.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            verify(form.recurrence.days.indexOf(3) >= 0, "Wednesday on")
            compare(focusedName(), "Wednesday", "the focus still there")
            keyClick(Qt.Key_Right)
            compare(focusedName(), "Thursday", "Right goes on from there")
            keyClick(Qt.Key_Space)
            verify(form.recurrence.days.indexOf(4) >= 0, "Thursday on")
            compare(focusedName(), "Thursday", "the focus still on Thursday")
            keyClick(Qt.Key_Space)
            verify(form.recurrence.days.indexOf(4) < 0, "Thursday off again")
            compare(focusedName(), "Thursday", "and still there")
            keyClick(Qt.Key_Tab)
            verify(focusedName() && !focusedName().endsWith("day"), "Tab leaves the days, now on " + focusedName())
        }
    }
}
