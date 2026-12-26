// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Outlook time panel's Start date (TASK-1207 #3): a bare date picker
// fills the field, and the field's own tap opens it. One click must leave
// the calendar open (not open it and close it at once). Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 900

    Ost.Theme { id: theme }
    Ost.MeetingForm { id: form; anchors.fill: parent }

    TestCase {
        name: "NestedTapsProofForm"
        when: windowShown

        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; i++) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        function calendarOpen() {
            return !!find(top.Window.contentItem, i => i.visible && /, change year$/.test(i.Accessible.name || ""))
        }

        function test_start_date_opens_the_calendar_once() {
            form.mode = "edit"
            form.teamsPage = false
            form.channel = null
            form.startAt = new Date(2027, 0, 11, 9, 0)
            form.timeOpen = true
            verify(form.outlookEdit, "an Outlook event in edit")
            let dp = null
            tryVerify(() => !!(dp = find(form, i => i.visible && i.bare === true && i.openPicker !== undefined)), 2000, "the bare date picker shown")
            verify(!calendarOpen(), "closed before the click")
            const box = dp.parent
            mouseClick(box, box.width / 2, box.height / 2)
            wait(100)
            verify(calendarOpen(), "one click leaves the calendar open")
        }
    }
}
