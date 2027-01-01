// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A personal account's event page, editing (TASK-1244): the people suggested
// under the attendees field lie over the date, the times and the place. They
// show over them, and a click on one adds that person and does nothing else.
Item {
    id: top
    width: 1300
    height: 900

    Backend { id: backend; userMri: "8:live:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP" }) }) }
    CalendarBackend { id: calendarBackend }
    // (The theme reads the regional formats once: after the backend.)
    property Ost.Theme theme: null
    Component { id: themeC; Ost.Theme {} }
    Component.onCompleted: { Backends.core = backend; Backends.calendar = calendarBackend; theme = themeC.createObject(top) }

    Loader { id: made; active: false; width: 1200; height: 800; sourceComponent: Ost.PersonalEventPage {} }

    TestCase {
        name: "PersonalEventPeopleSuggestions"
        when: windowShown && top.theme !== null
        readonly property var v: made.item
        readonly property var names: ["Ann", "Bob", "Cat", "Dan", "Eve", "Fay"]

        function find(scope, pred) {
            if (!scope || !scope.visible) return null
            if (pred(scope)) return scope
            for (let i = 0; i < scope.children.length; ++i) { const f = find(scope.children[i], pred); if (f) return f }
            return null
        }
        function field() { return find(v, it => it.cursorPosition !== undefined && it.width === 200 && it.height === 24) }
        function openRow(name) { return find(v, it => it.modelData !== undefined && it.modelData !== null && it.modelData.name === name && it.height === 52) }

        function init() {
            made.active = false
            made.active = true
            v.height = 800
            v.event = { id: "e1", subject: "Plan", is_organizer: true, organizer: "Ola", start_utc: "2026-12-28T10:00:00Z", end_utc: "2026-12-28T11:00:00Z", attendees: [] }
            v.detail = { body_html: "", attendees: [] }
            v.startEdit()
            verify(field(), "the attendees field")
            field().forceActiveFocus()
            for (const k of ["a", "n"]) keyClick(k)
            v.people = names.map(n => ({ name: n, mail: n.toLowerCase() + "@example.com", mri: "" }))
            tryVerify(() => !!openRow("Fay"), 2000, "six people suggested")
            waitForRendering(v)
        }
        /// Nobody picked, and the six suggested again: new rows, laid out.
        function suggestAgain() {
            v.fPeople = []
            field().text = "an"
            wait(0)
            tryVerify(() => { const f = openRow("Fay"); return !!f && f.y === 5 * 52 }, 2000, "six people suggested again")
        }
        /// What a click under the suggestions could change.
        function form() { return JSON.stringify([v.fStart.getTime(), v.fEnd.getTime(), v.fAllDay, v.fLocation, v.fTitle]) }

        function test_a_click_adds_that_person_only_data() { return names.map(n => ({ tag: n })) }
        function test_a_click_adds_that_person_only(row) {
            const before = form()
            // All over the row: some of these lie over the date, the times,
            // All day or the place, the others between them.
            for (const y of [8, 26, 44]) for (const x of [40, 230, 330, 430, 560]) {
                const at = "clicked at " + x + "," + y
                if (v.fPeople.length) suggestAgain()
                mouseClick(openRow(row.tag), x, y)
                compare(v.fPeople.map(p => p.name), [row.tag], "added, " + at)
                compare(form(), before, "nothing else changed, " + at)
                verify(field().activeFocus, "the field keeps the keyboard, " + at)
                verify(!top.Overlay.overlay.visible, "no calendar or list of times opened, " + at)
            }
        }

        function test_they_show_over_the_rows_below() {
            const first = openRow(names[0]), last = openRow(names[5])
            mouseMove(v, 2, 2)
            waitForRendering(v)
            const img = grabImage(top)
            const a = first.mapToItem(top, 0, 0), b = last.mapToItem(top, 0, 52)
            // Left of the pictures nothing of theirs is drawn: a line of
            // the fields below would show here.
            for (let y = a.y; y < b.y; ++y)
                verify(Qt.colorEqual(img.pixel(a.x + 6, y), top.theme.surface), "at " + (y - a.y) + ": " + img.pixel(a.x + 6, y))
        }

        // (In a low window they reach below its edge.)
        function test_the_page_scrolls_to_the_last_one() {
            v.height = 340
            const page = find(v, i => i.contentHeight !== undefined && i.contentItem !== undefined)
            const end = openRow("Fay").mapToItem(page.contentItem, 0, 52).y
            verify(end > page.height, "the last one is out of sight")
            page.contentY = page.contentHeight - page.height
            mouseClick(openRow("Fay"), 300, 40)
            compare(v.fPeople.map(p => p.name), ["Fay"])
        }

        function test_a_right_click_and_the_wheel_change_nothing() {
            const before = form(), it = openRow("Cat")
            mouseClick(it, 230, 26, Qt.RightButton)
            mouseWheel(it, 230, 26, 0, -120)
            compare(form(), before)
            compare(v.fPeople, [])
            verify(!!openRow("Cat"), "still shown")
        }
    }
}
