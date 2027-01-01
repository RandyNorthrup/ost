// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The event page's dialogs by keyboard, beyond what the dialogs' table test
// presses (tst_meeting_form_dialogs.qml): Upload to's folders, and
// Acceptable times from its button on the page (TASK-0857.03; Email reminder:
// tst_outlook_email_reminder_keys.qml). Offscreen (tools/ci/qml-tests.sh).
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

    // (The dialogs' shared control, on its own.)
    Ost.KeyStop { id: lone; th: theme; label: "Lone"; width: 20; height: 20 }
    SignalSpy { id: loneSpy; target: lone; signalName: "clicked" }

    TestCase {
        name: "OutlookDialogsKeys"
        when: windowShown

        function focused() { return root.Window.activeFocusItem }
        function name() { return focused() ? String(focused().Accessible.name) : "nothing" }
        function press(key, mods) { keyClick(key, mods || Qt.NoModifier); wait(20) }
        function tabTo(what) {
            for (let i = 0; i < 40 && name() !== what; i++) press(Qt.Key_Tab)
            compare(name(), what)
        }
        function day(on) { const d = new Date(); d.setHours(10, 0, 0, 0); d.setDate(d.getDate() + on); return d }

        property var open: null
        function show(id) {
            const s = day(1)
            form.openEvent({
                id: "outlook-dialogs", subject: "OST-TEST dialogs", event_type: "singleInstance",
                start_utc: s.toISOString(), end_utc: new Date(s.getTime() + 1800000).toISOString(),
                is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "organizer", response_requested: true, is_cancelled: false, attendees: []
            }, true)
            wait(50)
            open = form.dialogForTest(id)
            return open
        }
        function cleanup() {
            for (let i = 0; i < 3 && open && open.opened; i++) { open.close(); wait(50) }
            open = null
            form.copilot = false
        }

        function test_a_stop_turned_off_with_the_focus() {
            lone.enabledState = true
            lone.forceActiveFocus(Qt.TabFocusReason)
            loneSpy.clear()
            for (const key of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) press(key)
            compare(loneSpy.count, 3, "each once")
            lone.enabledState = false
            for (const key of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) press(key)
            mouseClick(lone)
            compare(loneSpy.count, 3, "off: neither key nor click")
            form.forceActiveFocus(Qt.TabFocusReason)
            compare(lone.activeFocusOnTab, false, "no stop once the focus left")
        }

        // ── Acceptable times ────────────────────────────────────────

        // From its button on the page and back.
        function test_the_times_open_from_the_page() {
            const d = show("acceptPop")
            form.copilot = true
            wait(20)
            const b = d.parent
            verify(b.visible, "the row shows with Copilot")
            compare(b.Accessible.name, "Acceptable times")
            verify(b.enabledState && b.activeFocusOnTab, "a Tab stop")
            b.forceActiveFocus(Qt.TabFocusReason)
            press(Qt.Key_Return)
            tryVerify(() => d.opened)
            press(Qt.Key_Tab)
            verify(name() !== "nothing" && focused() !== b, "Tab goes into it, on " + name())
            press(Qt.Key_Escape)
            tryVerify(() => focused() === b, 1000, "Esc: back on the button, now " + name())
        }

        // ── Upload to ───────────────────────────────────────────────
        function folders(d, id, names) { d.answer("driveFolders", { folderId: id, folders: names.map(n => ({ id: n, name: "OST-TEST folder " + n })) }, "") }
        function test_folders_by_keyboard() {
            const d = show("uploadTo")
            d.openFor("/nowhere/OST-TEST.txt")
            tryVerify(() => d.opened)
            tabTo("Change location")
            press(Qt.Key_Return)
            verify(d.browsing)
            folders(d, "root", ["A", "B"])
            tryVerify(() => name() === "OST-TEST folder A", 1000, "on the first folder, now " + name())
            press(Qt.Key_Down)
            compare(name(), "OST-TEST folder B")
            press(Qt.Key_Home)
            compare(name(), "OST-TEST folder A")
            press(Qt.Key_End)
            press(Qt.Key_Return)
            compare(d.here.id, "B")
            folders(d, "B", ["C"])
            tryVerify(() => name() === "OST-TEST folder C", 1000, "in it, on its first, now " + name())
            press(Qt.Key_Space)
            folders(d, "C", [])
            tryVerify(() => name() === "Create new folder", 1000, "an empty one: on Create new folder, now " + name())
            press(Qt.Key_Return)
            compare(name(), "Enter your folder name")
            press(Qt.Key_Escape)
            compare(name(), "Create new folder", "Esc leaves the name alone")
            verify(d.opened)
            tabTo("Parent folders")
            press(Qt.Key_Return)
            tryVerify(() => name() !== "Parent folders", 1000)
            press(Qt.Key_End)
            press(Qt.Key_Return)
            compare(d.here.id, "root")
            tryVerify(() => name() === "OST-TEST folder A", 1000, "up again, on its first folder, now " + name())
            // Moved on while a folder loads: the answer doesn't pull it back.
            press(Qt.Key_Return)
            compare(d.here.id, "A")
            compare(name(), "OST-TEST folder A", "it waits on the list, which has the folder's name")
            compare(focused().Accessible.role, Accessible.List)
            tabTo("Cancel")
            folders(d, "A", ["D"])
            wait(50)
            compare(name(), "Cancel", "the folders have come: it stays")
        }

        // An answer with an error doesn't leave the keyboard nowhere.
        function test_folders_that_dont_come() {
            const d = show("uploadTo")
            d.folders = ({})
            d.openFor("/nowhere/OST-TEST.txt")
            tryVerify(() => d.opened)
            tabTo("Change location")
            press(Qt.Key_Return)
            d.answer("driveFolders", {}, "no")
            compare(name(), "Create new folder")
            // Nor does it come back for the error once it was moved on.
            d.browseByKey({ id: "E", name: "OST-TEST folder E" }, true)
            tabTo("Cancel")
            d.answer("driveFolders", {}, "no")
            wait(50)
            compare(name(), "Cancel")
        }
    }
}
