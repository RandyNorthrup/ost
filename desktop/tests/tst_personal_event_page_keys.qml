// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A personal account's event page by keyboard (PersonalEventPage.qml,
// TASK-0857): the header's actions are one Tab stop, the arrows along them;
// the card's links a stop each; edited, the fields, the attendees' chips (one
// stop), the people found (Up, Down, Enter, Esc from the field), the times'
// lists and All day. Tab leaves the details instead of typing a tab. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1300
    height: 900

    Backend { id: backend; userMri: "8:live:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    CalendarBackend { id: calendarBackend }
    // (The theme reads the regional formats once: after the backend.)
    property Ost.Theme theme: null
    Component { id: themeC; Ost.Theme {} }
    Component.onCompleted: { Backends.core = backend; Backends.calendar = calendarBackend; theme = themeC.createObject(top) }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1200; height: 800
        sourceComponent: Ost.PersonalEventPage {}
    }
    Rectangle { id: after; objectName: "after"; y: 860; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "PersonalEventPageKeys"
        scene: top
        when: windowShown && top.theme !== null
        readonly property var v: made.item
        property var asked: []
        Connections {
            target: t.v
            function onBack() { t.asked = t.asked.concat(["back"]) }
            function onJoin() { t.asked = t.asked.concat(["join"]) }
            function onOpenChat() { t.asked = t.asked.concat(["chat"]) }
            function onRespond(r) { t.asked = t.asked.concat([r]) }
            function onSave(form) { t.asked = t.asked.concat(["save"]) }
            function onCalendarCall(op, args) { t.asked = t.asked.concat([op]) }
        }

        readonly property var links: ["Click here to join the meeting", "Download Teams", "Join on the web", "Learn More", "Meeting options"]
        function show(organizer) {
            made.active = false
            made.active = true
            v.event = { id: "e1", subject: "Plan", is_organizer: organizer, organizer: "Ola", start_utc: "2026-12-28T10:00:00Z", end_utc: "2026-12-28T11:00:00Z",
                        join_url: "https://example.com/meet/12345678901234?p=x", attendees: [] }
            v.detail = { body_html: "<p>Notes</p>", attendees: ["Ann", "Bob", "Cat"].map(n => ({ name: n, address: n.toLowerCase() + "@example.com", kind: "required" })) }
            waitForRendering(v)
            before.forceActiveFocus()
            asked = []
            backend.mockCalls = []
        }
        function edit() {
            show(true)
            v.editForTest()
            waitForRendering(v)
        }
        /// Tab until the focus is on `name`.
        function reach(name) {
            for (let i = 0; i < 30 && focusName() !== name; i++) keyClick(Qt.Key_Tab)
            onStop(name)
        }
        /// On the chip that removes `name`, and the chip shows it.
        function onChip(name, why) {
            onStop("Remove " + name, why)
            verify(outline(focused().parent.parent).visible, "the chip shows the focus outline")
        }

        function test_the_organizers_page() {
            show(true)
            tabs(["Return to list", "Join"].concat(links))
            keyClick(Qt.Key_Tab)
            onStop("after")
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Backtab)
            on("Join")
            keyClick(Qt.Key_Right)
            on("Cancel meeting")
            keyClick(Qt.Key_Right)
            on("Share", "the actions that show")
            keyClick(Qt.Key_Right)
            on("Share", "no round")
            keyClick(Qt.Key_Return)
            tryVerify(() => v.shareDialogForTest().opened)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !v.shareDialogForTest().visible)
            on("Share", "Esc: back")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Space)
            compare(asked, ["join"], "once")
            keyClick(Qt.Key_Backtab)
            on("Return to list")
            keyClick(Qt.Key_Return)
            compare(asked, ["join", "back"])
        }

        function test_links_open_once() {
            show(true)
            reach("Click here to join the meeting")
            keyClick(Qt.Key_Space)
            compare(asked, ["join"])
            tabs(["Download Teams"])
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").length, 1)
        }

        function test_an_invitees_answer() {
            show(false)
            tabs(["Return to list", "Join"])
            keyClick(Qt.Key_Right)
            on("RSVP")
            keyClick(Qt.Key_Space)
            onStop("Accept", "its menu, on the first row")
            keyClick(Qt.Key_Escape)
            on("RSVP")
            keyClick(Qt.Key_Return)
            onStop("Accept")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(asked, ["Tentative"])
            on("RSVP")
            keyClick(Qt.Key_Right)
            on("Open meeting chat")
            keyClick(Qt.Key_Space)
            compare(asked, ["Tentative", "chat"])
        }

        function test_the_fields_in_order() {
            edit()
            tabs(["Return to list", "Join"])
            keyClick(Qt.Key_Tab)
            onStop("Add a title")
            keyClick(Qt.Key_Tab)
            onChip("Ann")
            keyClick(Qt.Key_Tab)
            onStop("Enter name or e-mail", "the chips are one stop")
            tabs(["Date, " + theme.fmtDate(v.fStart, "ddd MMM d yyyy"), "Start time", "End time"])
            keyClick(Qt.Key_Tab)
            onStop("All day")
            keyClick(Qt.Key_Tab)
            onStop("Add a location")
            tabs(["Meeting options"])
            keyClick(Qt.Key_Tab)
            onStop("Details")
            const text = v.fDetails
            keyClick(Qt.Key_Tab)
            on(links[0], "Tab leaves the details")
            compare(v.fDetails, text, "and types nothing")
            keyClick(Qt.Key_Backtab)
            onStop("Details")
            keyClick(Qt.Key_Backtab)
            on("Meeting options")
            keyClick(Qt.Key_Return)
            compare(asked, ["personalMeetingOptions"])
        }

        function test_chips_removed_by_keyboard() {
            edit()
            reach("Remove Ann")
            keyClick(Qt.Key_Right)
            onChip("Bob")
            keyClick(Qt.Key_Space)
            compare(v.fPeople.map(p => p.name), ["Ann", "Cat"], "one")
            onChip("Cat", "removed: on to the next")
            keyClick(Qt.Key_Return)
            onChip("Ann", "the last gone: the one before")
            // (Teams' details that come after Edit fill untouched fields only.)
            v.detail = Object.assign({}, v.detail)
            onChip("Ann")
            keyClick(Qt.Key_Return)
            onStop("Enter name or e-mail", "none left: the field")
            keyClick(Qt.Key_Backtab)
            onStop("Add a title", "no chips, no stop")
        }

        function test_the_details_coming_in_keep_the_chip() {
            edit()
            reach("Remove Ann")
            keyClick(Qt.Key_Right)
            onChip("Bob")
            v.detail = Object.assign({}, v.detail, { attendees: v.detail.attendees.map(a => a.name === "Bob" ? Object.assign({}, a, { name: "Bobby" }) : a) })
            onChip("Bobby", "the chips made anew: on the same person's")
        }

        // Added before the event's own people were in (TASK-1256): they come
        // before the one added, and the keyboard stays on that one's chip.
        function test_people_coming_in_late_keep_the_chip() {
            show(true)
            const late = v.detail
            v.detail = {}
            v.editForTest()
            reach("Enter name or e-mail")
            for (const c of "de") keyClick(c)
            v.people = [{ name: "Dee", mail: "dee@example.com" }]
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            onChip("Dee")
            v.detail = late
            compare(v.fPeople.map(p => p.name), ["Ann", "Bob", "Cat", "Dee"])
            onChip("Dee", "three came in before her")
        }

        function test_people_found() {
            edit()
            reach("Enter name or e-mail")
            for (const c of "de") keyClick(c)
            v.people = [{ name: "Dee", mail: "dee@example.com" }, { name: "Dev", mail: "dev@example.com" }]
            const rows = () => named(v, "Dee").concat(named(v, "Dev")).filter(r => r.current !== undefined)
            compare(rows().map(r => r.current), [false, false])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(rows().map(r => r.current), [false, true])
            verify(outline(rows()[1]).visible)
            onStop("Enter name or e-mail", "the field keeps the focus")
            keyClick(Qt.Key_Escape)
            compare(rows().length, 0, "Esc closes them")
            keyClick(Qt.Key_Return)
            compare(v.fPeople.length, 3, "and Enter adds none of them")
            for (const c of "v") keyClick(c)
            compare(rows().length, 2, "until more is typed")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.fPeople.map(p => p.name), ["Ann", "Bob", "Cat", "Dev"], "Enter adds the one shown")
            onStop("Enter name or e-mail")
            for (const c of "de") keyClick(c)
            keyClick(Qt.Key_Return)
            compare(v.fPeople.length, 5, "none chosen: the first, as before")
            compare(v.fPeople[4].name, "Dee")
        }

        // The search answers again while Down is on somebody: Enter adds the
        // person announced or nobody, never who took their place.
        function test_people_found_anew() {
            edit()
            reach("Enter name or e-mail")
            for (const c of "de") keyClick(c)
            const dee = { name: "Dee", mail: "dee@example.com", mri: "8:live:dee" }, dev = { name: "Dev", mail: "dev@example.com" }, ada = { name: "Ada De", mail: "ada@example.com" }
            v.people = [dee, dev]
            const shown = () => ["Ada De", "Dee", "Dev"].filter(n => named(v, n).some(r => r.current === true))
            keyClick(Qt.Key_Down)
            compare(shown(), ["Dee"])
            v.people = [ada, dee, dev]
            compare(shown(), ["Dee"], "still on her, a row further down")
            keyClick(Qt.Key_Return)
            compare(v.fPeople.map(p => p.name), ["Ann", "Bob", "Cat", "Dee"])
            for (const c of "de") keyClick(c)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(shown(), ["Dev"])
            v.people = [ada]
            compare(shown(), [], "he isn't in this answer")
            keyClick(Qt.Key_Return)
            compare(v.fPeople.length, 4, "Enter adds nobody")
            compare(shown(), ["Ada De"], "but goes to the first")
            keyClick(Qt.Key_Return)
            compare(v.fPeople[4].name, "Ada De", "and adds her, now announced")
        }

        function test_a_times_list() {
            edit()
            reach("Start time")
            const was = v.fStart.getTime()
            const at = d => theme.time(new Date(was + d * 60000))
            keyClick(Qt.Key_Return)
            on(at(0), "on the time it has")
            keyClick(Qt.Key_Down)
            on(at(30))
            keyClick(Qt.Key_Escape)
            on("Start time")
            compare(v.fStart.getTime(), was)
            keyClick(Qt.Key_Down)
            on(at(0))
            keyClick(Qt.Key_Up)
            on(at(-30))
            keyClick(Qt.Key_Space)
            on("Start time")
            compare(v.fStart.getTime(), was - 30 * 60000)
            keyClick(Qt.Key_Space)
            on(at(-30))
            keyClick(Qt.Key_Tab)
            on("Start time", "Tab closes the list")
        }

        function test_all_day_once() {
            edit()
            reach("All day")
            const box = focused()
            let ring = null
            const go = it => { for (const c of it.children) { if (c.border && c.border.width === 2) ring = c; go(c) } }
            go(box)
            verify(ring && ring.visible, "the outline")
            const p = ring.mapToItem(box, 0, 0)
            compare([p.x, p.y, ring.width, ring.height], [-4, -4, box.width + 8, box.height + 8], "around it all")
            keyClick(Qt.Key_Space)
            compare(v.fAllDay, true)
            keyClick(Qt.Key_Backtab)
            verify(focusName() !== "End time", "no times")
            keyClick(Qt.Key_Tab)
            onStop("All day")
            keyClick(Qt.Key_Return)
            compare(v.fAllDay, false)
        }

        function test_save_goes_with_the_form() {
            edit()
            reach("Add a title")
            for (const c of "x") keyClick(c)
            compare(v.dirty, true)
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Home)
            on("Save")
            keyClick(Qt.Key_Return)
            compare(asked, ["save"])
            on("Join", "saved, the button went: the first that shows")
        }

        function test_a_low_window_scrolls_along() {
            show(true)
            v.height = 300
            reach("Meeting options")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 61 && y + focused().height <= v.height, "in sight: " + y)
        }
    }
}
