// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// OneDrive's picker for a work account by keyboard (CloudPicker.qml,
// TASK-0857.05): the places, the trail, a folder's commands and the files are
// one Tab stop each with arrows; a folder opened by a key puts the focus on
// its first file; Attach is a stop once a file is picked; Esc closes and the
// focus is back where it was. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1400
    height: 900

    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend; Backends.files = filesBackend }
    Ost.Theme { id: theme }

    Item { id: opener; objectName: "opener"; activeFocusOnTab: true }
    Component { id: pickerC; Ost.CloudPicker { property var got: []; onAttached: files => got = got.concat([files.map(f => f.name)]) } }

    TestCase {
        name: "CloudPickerKeys"
        when: windowShown

        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }
        function folder(name) { return { id: "id-" + name, name: name, is_folder: true, child_count: 1, drive_id: "d", web_url: "u/" + name } }
        function file(name, more) { return Object.assign({ id: "id-" + name, name: name, is_folder: false, kind: "txt", size: 5, drive_id: "d", web_url: "u/" + name }, more || {}) }
        /// The backend's answer to what the picker asked last.
        function answer(p, op, v) {
            filesBackend.driveActionDone(p.tag + (op === "quick_access" ? "" : p.seq + ":") + op, JSON.stringify(v), "")
            wait(0)
        }
        function make() {
            opener.forceActiveFocus()
            const p = createTemporaryObject(pickerC, top)
            verify(p)
            p.open()
            tryCompare(p, "opened", true)
            answer(p, "quick_access", [{ drive_id: "q1", label: "Team one", acronym: "TO", color: "" }])
            answer(p, "attach_recent", { items: [file("a.txt"), file("b.txt")] })
            return p
        }
        /// My files, opened with the mouse's own call; the keyboard on its list.
        function myFiles(items) {
            const p = make()
            p.openPlace("myfiles")
            answer(p, "folders", { items: items })
            return p
        }
        function tabs(n) { for (let i = 0; i < Math.abs(n); i++) keyClick(n < 0 ? Qt.Key_Backtab : Qt.Key_Tab) }
        /// The Tab stops from here round to `last`.
        function walk(last) {
            const out = []
            for (let i = 0; i < 30; i++) { keyClick(Qt.Key_Tab); out.push(nameOf(focused())); if (out[out.length - 1] === last) break }
            return out
        }

        function test_the_stops_in_their_order() {
            const p = myFiles([folder("Plans"), file("a.txt")])
            compare(walk("Cancel"), ["Navigation Pane, collapsed", "My files", "People", "Team one", "New folder", "Toggle selection for all items", "Plans", "Cancel"])
            tabs(1)
            on("Navigation Pane, collapsed", "round")
            tabs(-1)
            on("Cancel", "and back")
            p.toggle(p.rows[1])
            compare(walk("Cancel"), ["Navigation Pane, collapsed", "My files", "People", "Team one", "New folder", "Toggle selection for all items", "Plans", "Clear selected items", "Attach", "Cancel"])
        }

        function test_the_files() {
            const p = myFiles([folder("Plans"), file("apple.txt"), file("banana.txt"), file("apricot.txt")])
            const picked = () => p.stateForTest().selected
            tabs(7)
            on("Plans")
            keyClick(Qt.Key_End); on("apricot.txt")
            compare(picked(), ["apricot.txt"], "a file is picked by going to it")
            keyClick(Qt.Key_Space)
            compare(picked(), [])
            keyClick(Qt.Key_Down); on("apricot.txt", "it stops at the end")
            compare(picked(), [], "and picks nothing without going anywhere")
            keyClick(Qt.Key_Up); on("banana.txt")
            compare(picked(), ["banana.txt"])
            verify(focused().Accessible.checked)
            keyClick(Qt.Key_Up); on("apple.txt")
            compare(picked(), ["apple.txt"], "in place of the last one")
            keyClick(Qt.Key_Return)
            compare(picked(), ["apple.txt"], "Enter doesn't give it back")
            keyClick(Qt.Key_Home); on("Plans")
            compare(picked(), [], "a folder isn't picked")
            keyClick(Qt.Key_A); on("Plans", "letters do nothing (not read in Teams)")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Space); keyClick(Qt.Key_Enter)
            compare(picked(), ["apple.txt"], "it picks")
            tabs(1); on("Clear selected items")
            tabs(1); on("Attach")
            keyClick(Qt.Key_Return)
            compare(p.got, [["apple.txt"]])
            tryCompare(p, "visible", false)
            on("opener")
        }
        // As in Teams on 2026-12-31, key by key.
        function test_several_files() {
            const p = myFiles([folder("alpha"), file("apple"), file("apricot"), file("banana"), file("cherry"), file("date")])
            const picked = () => p.stateForTest().selected
            tabs(7)
            keyClick(Qt.Key_Down); on("apple")
            keyClick(Qt.Key_Down, Qt.ControlModifier); on("apricot")
            compare(picked(), ["apple"], "Ctrl moves the focus only")
            keyClick(Qt.Key_Space, Qt.ControlModifier)
            compare(picked(), ["apple", "apricot"])
            keyClick(Qt.Key_Down, Qt.ControlModifier); on("banana")
            keyClick(Qt.Key_Down, Qt.ShiftModifier); on("cherry")
            compare(picked(), ["banana", "cherry"], "from where Shift was pressed")
            keyClick(Qt.Key_Down, Qt.ShiftModifier); on("date")
            compare(picked(), ["banana", "cherry", "date"])
            keyClick(Qt.Key_Up, Qt.ShiftModifier)
            compare(picked(), ["banana", "cherry"], "and back")
            keyClick(Qt.Key_Home, Qt.ShiftModifier); on("alpha")
            compare(picked(), ["apple", "apricot", "banana"])
            keyClick(Qt.Key_A, Qt.ControlModifier); on("alpha")
            compare(picked(), ["apple", "apricot", "banana", "cherry", "date"])
            keyClick(Qt.Key_Escape)
            compare(picked(), [], "Esc gives them up first")
            verify(p.visible)
            on("alpha", "the focus stays")
            keyClick(Qt.Key_Escape)
            tryCompare(p, "visible", false)
            on("opener")
        }
        function test_what_was_picked_elsewhere_stays() {
            const p = myFiles([folder("Plans"), file("a.txt")])
            tabs(7); keyClick(Qt.Key_Down); keyClick(Qt.Key_Up, Qt.ControlModifier)
            on("Plans"); keyClick(Qt.Key_Return)
            answer(p, "folders", { items: [file("b.txt"), file("c.txt")] })
            on("b.txt")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Up)
            compare(p.stateForTest().selected, ["a.txt", "b.txt"])
            keyClick(Qt.Key_Down, Qt.ShiftModifier)
            compare(p.stateForTest().selected, ["a.txt", "b.txt", "c.txt"])
        }
        function test_after_a_click_the_arrows_go_on_from_there() {
            const p = myFiles([file("a.txt"), file("b.txt"), file("c.txt")])
            const at = (name) => { const r = findRow(p, name); mouseClick(r, r.width / 2, r.height / 2) }
            at("b.txt")
            compare(p.stateForTest().selected, ["b.txt"])
            tabs(7); on("b.txt")
            keyClick(Qt.Key_Down, Qt.ShiftModifier); on("c.txt")
            compare(p.stateForTest().selected, ["b.txt", "c.txt"])
        }
        function findRow(p, name) {
            const seek = i => { if (i.modelData && i.modelData.name === name && i.sel !== undefined) return i
                                for (const c of i.children) { const f = seek(c); if (f) return f }
                                return null }
            return seek(p.contentItem)
        }
        function test_all_and_none() {
            const p = myFiles([folder("Plans"), file("a.txt"), file("b.txt")])
            tabs(6); on("Toggle selection for all items")
            keyClick(Qt.Key_Space)
            compare(p.stateForTest().selected, ["a.txt", "b.txt"])
            verify(focused().Accessible.checked)
            tabs(1); on("Plans")
            tabs(1); on("Clear selected items")
            keyClick(Qt.Key_Return)
            compare(p.stateForTest().selected, [])
            on("Plans", "the button is gone: the files have it")
            tabs(1); on("Cancel", "Attach is off: no stop")
        }
        function test_one_file_at_a_time() {
            const p = make()
            p.single = true
            compare(walk("Cancel"), ["Navigation Pane, collapsed", "Home", "People", "Team one", "a.txt", "Cancel"], "nothing to pick them all by")
            tabs(-1); keyClick(Qt.Key_Down, Qt.ShiftModifier); on("b.txt")
            compare(p.stateForTest().selected, ["b.txt"])
            keyClick(Qt.Key_Up); keyClick(Qt.Key_A, Qt.ControlModifier)
            compare(p.stateForTest().selected, ["a.txt"])
        }

        // A folder by Enter: the picker waits with the keyboard, then its
        // first file has it; the folder above by its name.
        function test_folders_and_the_way_back() {
            const p = myFiles([file("x.txt"), folder("Plans")])
            tabs(7); keyClick(Qt.Key_Down); on("Plans")
            keyClick(Qt.Key_Return)
            compare(p.stateForTest().trail, ["My files", "Plans"])
            compare(nameOf(focused()), "Loading…")
            answer(p, "folders", { items: [folder("Old"), file("one.txt")] })
            on("Old")
            keyClick(Qt.Key_Space)
            answer(p, "folders", { items: [file("deep.txt")] })
            on("deep.txt")
            compare(p.stateForTest().trail, ["My files", "Plans", "Old"])
            tabs(-3); on("My files")
            verify(focused().Accessible.role === Accessible.Link)
            keyClick(Qt.Key_Right); on("Plans")
            keyClick(Qt.Key_Right); on("Plans", "the folder shown is no stop")
            keyClick(Qt.Key_Return)
            compare(p.stateForTest().trail, ["My files", "Plans"])
            answer(p, "folders", { items: [] })
            on("My files", "an empty folder: the one above it")
            keyClick(Qt.Key_Space)
            compare(p.stateForTest().trail, ["My files"])
            answer(p, "folders", { items: [file("x.txt")] })
            on("x.txt")
        }
        function test_what_is_left_while_it_loads_stays_left() {
            const p = myFiles([folder("Plans"), folder("Notes")])
            tabs(7); keyClick(Qt.Key_Return)
            tabs(1); on("Cancel")
            answer(p, "folders", { items: [file("one.txt")] })
            on("Cancel", "the focus isn't taken back")
            tabs(-1); on("one.txt")
            // The mouse on a place, the keyboard in the list that goes.
            p.openPlace("shared")
            compare(nameOf(focused()), "Loading…")
            keyClick(Qt.Key_Escape)
            tryCompare(p, "visible", false)
            on("opener")
        }

        // Three lists, a stop each.
        function test_the_places() {
            const p = make()
            tabs(2); on("Home", "the place shown")
            keyClick(Qt.Key_Down); on("My files")
            compare(p.place, "home", "the arrows open nothing")
            keyClick(Qt.Key_Right); on("My files", "nor do Left and Right go along it")
            keyClick(Qt.Key_Return)
            compare(p.place, "myfiles")
            answer(p, "folders", { items: [file("x.txt")] })
            on("My files", "the focus stays on the place")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); on("Favorites", "the list's end")
            tabs(1); on("People")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Return)
            compare(p.place, "meetings")
            answer(p, "attach_place", { items: [file("m.txt")] })
            tabs(1); on("Team one")
            tabs(-1); on("Meetings", "the one shown")
            tabs(1); keyClick(Qt.Key_Space)
            compare(p.place, "lib:q1")
            answer(p, "folders", { items: [] })
            on("Team one")
            keyClick(Qt.Key_Down); on("More places...")
            keyClick(Qt.Key_Return)
            compare(p.place, "more")
            answer(p, "libraries", [{ drive_id: "l1", name: "Site", site: "Site" }])
            on("More places...")
            tabs(-3); on("Navigation Pane, collapsed")
            keyClick(Qt.Key_Return)
            verify(p.navOpen)
            on("Navigation Pane, expanded")
            keyClick(Qt.Key_Space)
            verify(!p.navOpen)
        }
        function test_a_library_by_its_row() {
            const p = make()
            p.openPlace("more")
            answer(p, "libraries", [{ drive_id: "l1", name: "Site", site: "Site" }])
            tabs(6); on("Site")
            keyClick(Qt.Key_A, Qt.ControlModifier)
            compare(p.stateForTest().selected, [], "a library is no file")
            keyClick(Qt.Key_Return)
            compare(p.place, "lib:l1")
            answer(p, "folders", { items: [file("x.txt")] })
            on("x.txt")
        }

        function test_the_commands() {
            const p = myFiles([file("x.txt")])
            tabs(5); on("New folder")
            keyClick(Qt.Key_Right); on("Upload")
            keyClick(Qt.Key_Right); on("View options")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_End); keyClick(Qt.Key_Return)
            compare(p.view, "tiles")
            tryVerify(() => nameOf(focused()) === "View options", 1000, "the menu gives the focus back")
            keyClick(Qt.Key_Home); on("New folder")
            tabs(1); on("x.txt", "no header to select all in the tiles")
        }
        function test_the_tiles() {
            const p = myFiles([folder("Plans")].concat(Array.from({ length: 12 }, (_, i) => file("f" + i + ".txt"))))
            p.view = "tiles"
            tabs(6); on("Plans")
            keyClick(Qt.Key_Right); on("f0.txt")
            keyClick(Qt.Key_Down)
            const below = focused()
            verify(below.y > 0 && nameOf(below) !== "f0.txt", "a row down")
            keyClick(Qt.Key_Up); on("f0.txt")
            compare(p.stateForTest().selected, ["f0.txt"])
            keyClick(Qt.Key_Home); on("Plans")
        }

        function test_a_new_folder() {
            const p = myFiles([file("x.txt")])
            tabs(5); on("New folder")
            keyClick(Qt.Key_Return)
            tryVerify(() => nameOf(focused()) === "Name")
            tabs(1); on("Yellow")
            keyClick(Qt.Key_Right)
            const picked = nameOf(focused())
            verify(picked !== "Yellow")
            verify(focused().Accessible.checked, "the arrows choose")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Up)
            compare(nameOf(focused()), picked)
            tabs(1); on("Cancel", "Create is off without a name")
            tabs(1); on("Close")
            tabs(1); compare(nameOf(focused()), "Name")
            tabs(1); compare(nameOf(focused()), picked, "Tab lands on the colour chosen")
            keyClick(Qt.Key_Escape)
            tryVerify(() => nameOf(focused()) === "New folder", 1000, "Esc closes this dialog only")
            verify(p.visible)
            keyClick(Qt.Key_Space)
            tryVerify(() => nameOf(focused()) === "Name")
            keyClick(Qt.Key_N)
            tabs(2); on("Create")
            keyClick(Qt.Key_Return)
            verify(p.loading)
            tryVerify(() => nameOf(focused()) === "New folder")
        }

        function test_people() {
            const p = make()
            p.openPlace("people")
            answer(p, "attach_place", { items: [], people: [{ name: "Ann", items: [file("a.txt"), file("b.txt")] }, { name: "Ben", items: [file("c.txt")] }] })
            tabs(5); on("a.txt")
            keyClick(Qt.Key_Right); on("b.txt")
            keyClick(Qt.Key_Space)
            compare(p.stateForTest().selected, ["b.txt"])
            verify(focused().Accessible.checked)
            tabs(1); on("c.txt")
        }

        function picture(i, w, h) { const m = 11 - Math.floor(i / 4); return file("p" + i + ".jpg", { kind: "jpg", w: w, h: h, taken: "2026-" + (m < 10 ? "0" : "") + m + "-10T12:00:00Z" }) }
        function media() {
            const p = make()
            p.openPlace("media")
            answer(p, "attach_place", { items: Array.from({ length: 24 }, (_, i) => picture(i, 400, 300)) })
            return p
        }
        function test_the_pictures() {
            const p = media()
            tabs(5); on("Select layout")
            tabs(1); on("Toggle Compact View")
            keyClick(Qt.Key_Return); verify(!p.mediaCompact)
            tabs(1); on("Zoom controls")
            tabs(1); on("p0.jpg")
            keyClick(Qt.Key_Right); on("p1.jpg")
            keyClick(Qt.Key_Down)
            verify(focused().y > 0)
            keyClick(Qt.Key_Up); on("p1.jpg")
            keyClick(Qt.Key_Space)
            compare(p.stateForTest().selected, ["p1.jpg"])
            keyClick(Qt.Key_End); on("p23.jpg")
            verify(p.mediaForTest("", 0).contentY > 0, "it's scrolled into view")
        }
        function test_the_zoom() {
            const p = media()
            p.setZoom(200)
            tabs(7); on("Zoom controls")
            keyClick(Qt.Key_Return)
            tryVerify(() => nameOf(focused()) === "Photo zoom level")
            keyClick(Qt.Key_Right)
            compare(p.mediaZoom, 225)
            tabs(1); on("Zoom in")
            keyClick(Qt.Key_Space)
            compare(p.mediaZoom, 250)
            keyClick(Qt.Key_Escape)
            tryVerify(() => nameOf(focused()) === "Zoom controls", 1000, "Esc closes the popover only")
            verify(p.visible)
        }
        function test_the_timeline() {
            const p = media()
            tabs(9); on("Timeline")
            const first = () => p.mediaForTest("", 0).first.split(" ")[0]
            compare(first(), "p0.jpg")
            keyClick(Qt.Key_Down); const a = p.mediaForTest("", 0).contentY
            verify(a > 0)
            keyClick(Qt.Key_Up)
            compare(p.mediaForTest("", 0).contentY, 0)
            keyClick(Qt.Key_End)
            verify(p.mediaForTest("", 0).contentY > a)
            keyClick(Qt.Key_Home)
            compare(p.mediaForTest("", 0).contentY, 0)
        }
        /// Months that share a row: each press goes on to the next one.
        function test_the_timeline_month_by_month_data() {
            return [
                { tag: "four pictures a month, three a row", months: [11, 11, 11, 11, 10, 10, 10, 10, 9, 9, 9, 9, 8, 8, 8, 8, 7, 7, 7, 7] },
                { tag: "three months in the first row", months: [11, 10, 9, 9, 9, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 7, 7, 7] },
            ]
        }
        function test_the_timeline_month_by_month(d) {
            const p = make()
            p.openPlace("media")
            answer(p, "attach_place", { items: d.months.map((m, i) => file("p" + i + ".jpg", { kind: "jpg", w: 400, h: 300, taken: "2026-" + (m < 10 ? "0" : "") + m + "-10T12:00:00Z" })) })
            tabs(9); on("Timeline")
            const month = m => new Date(2026, m - 1, 10).toLocaleDateString(Qt.locale(), "MMMM yyyy")
            const walk = (key, months) => { for (const m of months) { keyClick(key); compare(p.mediaForTest("", 0).month, month(m)); compare(focused().Accessible.description, month(m)) } }
            walk(Qt.Key_Down, [10, 9, 8, 7, 7])
            walk(Qt.Key_Up, [8, 9, 10, 11, 11])
            compare(p.mediaForTest("", 0).contentY, 0)
            walk(Qt.Key_Down, [10])
            walk(Qt.Key_Home, [11])
            walk(Qt.Key_End, [7])
            walk(Qt.Key_Up, [8])
        }

        function test_cancel() {
            const p = make()
            keyClick(Qt.Key_Backtab)
            on("Cancel")
            keyClick(Qt.Key_Space)
            tryCompare(p, "visible", false)
            on("opener")
        }
    }
}
