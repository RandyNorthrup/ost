// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What a screen reader says for the place button of a day's work plan
// (WorkPlanCard.qml, TASK-1346): the day, the place and the hours in one
// sentence, as Outlook's calendar words it; a day with no hours: the place.
Item {
    id: top
    width: 800
    height: 700

    // What the card reads from Main.qml's context: the theme and the
    // backends (the registry's members are this test's stand-ins).
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ picture: "", regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Component.onCompleted: Backends.core = backend

    // The calendar as far as the card asks it.
    Item {
        id: calendar
        anchors.fill: parent
        readonly property var me: ({ name: "Test Person" })
        readonly property date now: new Date(2026, 11, 28, 9, 0)
        function planName(seg) { return !seg ? "No plan" : seg.type === "Office" ? "Office" : "Remote" }
        function planStatus(seg) { return "" }
        function sameDay(a, b) { return a.toDateString() === b.toDateString() }
        function calendarAction(op, json) { }
    }
    Item { id: dayButton; parent: calendar; x: 10; y: 10; width: 80; height: 24 }
    Ost.WorkPlanCard {
        id: card
        th: theme
        view: calendar
        chat: ({ peoplePresenceJson: "{}", loadPresences: () => {} })
        app: null
    }

    TestCase {
        name: "WorkPlanCardName"
        when: windowShown

        function placeButton(item) {
            if (item.Accessible.role === Accessible.ComboBox && item.visible) return item
            for (let k = 0; k < item.children.length; k++) {
                const f = placeButton(item.children[k])
                if (f) return f
            }
            return null
        }

        function cleanup() { card.pop.close(); tryCompare(card.pop, "opened", false) }

        function test_the_button_says_the_day_the_place_and_the_hours() {
            const day = new Date(2026, 11, 30)
            const seg = { type: "Office", start: "2026-12-30T09:00:00", end: "2026-12-30T17:00:00" }
            card.pop.openFor(day, seg, dayButton)
            tryCompare(card.pop, "opened", true)
            const b = placeButton(card.pop.contentItem)
            verify(b, "the place button is there")
            compare(b.Accessible.name, "Wed 12/30/2026, work location Office, 9:00 AM - 5:00 PM")
        }

        function test_a_day_with_no_hours_says_the_place_alone() {
            card.pop.openFor(new Date(2026, 11, 30), null, dayButton)
            tryCompare(card.pop, "opened", true)
            compare(placeButton(card.pop.contentItem).Accessible.name, "No plan")
        }
    }
}
