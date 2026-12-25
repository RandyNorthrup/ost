// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// CalendarView's start from the device's copy of the week (TASK-0799): the
// week is taken at once, its weather isn't. The forecast waits for this
// run's settings, whose weather went through this run's gate, so a copy an
// earlier run saved can't ask for it. (No applyWeek here: it would write
// the copy into the runner's calendar.ini, which the other calendar tests
// read.) Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "CalendarDeviceWeek"
        when: windowShown

        readonly property string saved: JSON.stringify({
            weekStart: 1, workDays: [1, 2, 3, 4], workStart: 540, workEnd: 1020,
            weather: { enabled: true, unit: 1, locations: [{ Name: "Seattle" }] }
        })

        function test_the_devices_copy_gives_the_week_but_not_the_weather() {
            const w = view.deviceWeek(saved)
            compare(w.weekStart, 1)
            compare(w.workDays, [1, 2, 3, 4])
            verify(!("weather" in w), "the weather waits for this run's settings")
            compare(view.deviceWeek(""), {})
        }
    }
}
