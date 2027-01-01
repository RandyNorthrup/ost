// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The keyboard's outline in High contrast on what the panels fill with a
// light colour (TASK-0857): a primary button, a chosen place, day and
// weekday. White wouldn't be seen on those. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }
    Ost.Theme { id: theme; highContrast: true }

    Item { id: opener; objectName: "opener"; activeFocusOnTab: true }
    Component { id: toastC; Ost.LobbyToast { lobby: [{ id: "a", name: "Ann", suspected: false }] } }
    Component { id: pickerC; Ost.PersonalCloudPicker {} }
    Component { id: timesC; Ost.OutlookAcceptableTimes {} }
    // The event form, what the popover reads of it.
    Component {
        id: formC
        QtObject {
            property bool acceptSeries: false
            property var acceptDays: []
            property var acceptTimes: [[0, 720]]
            property var acceptWeekdays: []
            property var seriesWeekdays: [1]
            property date startAt: new Date(2030, 0, 1, 9, 0)
            function isoDay(d) { return Qt.formatDateTime(d, "yyyy-MM-dd") }
        }
    }

    KeyTestCase {
        name: "PanelsOutlineContrast"
        scene: top

        function tabTo(name) {
            for (let i = 0; i < 12 && focusName() !== name; i++) keyClick(Qt.Key_Tab)
            on(name)
        }
        function opened(component, props) {
            opener.forceActiveFocus()
            const p = createTemporaryObject(component, top, props)
            verify(p)
            p.open()
            tryCompare(p, "opened", true)
            return p
        }

        function test_a_primary_button() {
            const t = createTemporaryObject(toastC, top)
            verify(t)
            waitForRendering(t)
            opener.forceActiveFocus()
            tabTo("Admit")
            verify(focused().color.a === 1)
            ringSeenOn(focused().color)
            tabTo("Deny")
            ringSeenOn("#000000")
        }

        function test_the_picker() {
            const p = opened(pickerC)
            filesBackend.driveActionDone(p.tag + "personal_picker", JSON.stringify({ place: p.place, folder: "", items: [
                { id: "a", name: "a.txt", is_folder: false, size: 0, time: "", kind: "txt", modified_by: "", drive_id: "d", web_url: "" }] }), "")
            tabTo("Recent")
            ringSeenOn(focused().color)
            keyClick(Qt.Key_Up)
            on("My files")
            ringSeenOn("#000000")
            tabTo("a.txt")
            keyClick(Qt.Key_Space)
            compare(p.pickedItems.length, 1)
            ringSeenOn(focused().color)
            tabTo("Attach")
            ringSeenOn(focused().color)
        }

        function test_a_picked_day_and_the_next() {
            const form = createTemporaryObject(formC, top), now = new Date()
            // (A month on: today's own mark isn't in the way.)
            const day = n => new Date(now.getFullYear(), now.getMonth() + 1, n)
            form.acceptDays = [form.isoDay(day(10))]
            opened(timesC, { form: form })
            tabTo("Go to next month")
            keyClick(Qt.Key_Return)
            tabTo(theme.fmtDate(day(10), "d, MMMM, yyyy"))
            verify(focused().picked)
            ringSeenOn("#1AEBFF")
            keyClick(Qt.Key_Right)
            verify(!focused().picked)
            ringSeenOn("#000000")
        }

        function test_a_picked_weekday() {
            const form = createTemporaryObject(formC, top)
            form.acceptSeries = true
            opened(timesC, { form: form })
            tabTo("Sunday")
            ringSeenOn("#000000")
            keyClick(Qt.Key_Space)
            compare(form.acceptWeekdays, [0])
            ringSeenOn(focused().color)
        }
    }
}
