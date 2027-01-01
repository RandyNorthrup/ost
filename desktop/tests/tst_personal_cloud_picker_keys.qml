// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The personal OneDrive picker by keyboard (PersonalCloudPicker.qml,
// TASK-0857): the places, the folders above and the files are one Tab stop
// each, with arrows; the list keeps the focus while a folder loads; Attach is
// a stop once a file is picked; Esc closes and the focus is back where it was.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }
    Ost.Theme { id: theme }

    FilesBackend { id: filesBackend }
    Item { id: opener; objectName: "opener"; activeFocusOnTab: true }
    Component { id: pickerC; Ost.PersonalCloudPicker { property var got: []; onAttached: files => got = got.concat([files.map(f => f.name)]) } }

    TestCase {
        name: "PersonalCloudPickerKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        function make() {
            opener.forceActiveFocus()
            const p = createTemporaryObject(pickerC, top)
            verify(p)
            p.open()
            tryCompare(p, "opened", true)
            return p
        }
        function file(name, folder) { return { id: "id-" + name, name: name, is_folder: !!folder, size: 0, time: "", kind: folder ? "" : "txt", modified_by: "", drive_id: "d", web_url: "" } }
        /// The backend's answer for the folder shown.
        function answer(p, items) {
            filesBackend.driveActionDone(p.tag + "personal_picker", JSON.stringify({ place: p.place, folder: p.path.length ? p.path[p.path.length - 1].id : "", items: items }), "")
            compare(p.items.length, items.length)
        }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }

        function test_places() {
            const p = make()
            answer(p, [file("a.txt")])
            keyClick(Qt.Key_Tab)
            on("Recent", "the place shown")
            keyClick(Qt.Key_Up)
            on("My files")
            keyClick(Qt.Key_Return)
            compare(p.place, "myfiles")
            on("My files")
            keyClick(Qt.Key_End)
            on("Shared")
            keyClick(Qt.Key_Space)
            compare(p.place, "shared")
            keyClick(Qt.Key_Escape)
            tryCompare(p, "visible", false)
            on("opener")
        }
        function test_files_and_attach() {
            const p = make()
            answer(p, [file("a.txt"), file("b.txt"), file("c.txt")])
            tabs(2)
            on("a.txt")
            keyClick(Qt.Key_Tab)
            on("Cancel", "Attach is off: no stop")
            keyClick(Qt.Key_Backtab)
            on("a.txt")
            keyClick(Qt.Key_Down)
            on("b.txt")
            keyClick(Qt.Key_Space)
            compare(p.stateForTest().picked, ["b.txt"])
            verify(focused().Accessible.selected)
            keyClick(Qt.Key_End)
            on("c.txt")
            keyClick(Qt.Key_Return)
            compare(p.stateForTest().picked, ["b.txt", "c.txt"])
            keyClick(Qt.Key_Home)
            on("a.txt")
            tabs(1)
            on("Attach")
            keyClick(Qt.Key_Return)
            compare(p.got, [["b.txt", "c.txt"]])
            tryCompare(p, "visible", false)
            on("opener")
        }
        // A folder by Enter: the list keeps the focus while it loads, then
        // its first file has it; the folder above by its name.
        function test_folders_and_the_way_back() {
            const p = make()
            answer(p, [file("x.txt"), file("Plans", true)])
            tabs(2)
            keyClick(Qt.Key_Down)
            on("Plans")
            keyClick(Qt.Key_Return)
            compare(p.stateForTest().path, ["Plans"])
            compare(p.items.length, 0)
            answer(p, [file("Old", true), file("one.txt")])
            on("Old")
            keyClick(Qt.Key_Return)
            answer(p, [file("deep.txt")])
            on("deep.txt")
            keyClick(Qt.Key_Backtab)
            on("Recent")
            keyClick(Qt.Key_Right)
            on("Plans")
            keyClick(Qt.Key_Right)
            on("Plans", "the folder shown is no stop")
            keyClick(Qt.Key_Return)
            compare(p.stateForTest().path, ["Plans"])
            answer(p, [file("Old", true), file("one.txt")])
            on("Old")
            keyClick(Qt.Key_Backtab)
            on("Recent")
            keyClick(Qt.Key_Space)
            compare(p.stateForTest().path, [])
            answer(p, [file("x.txt")])
            on("x.txt")
            keyClick(Qt.Key_Backtab)
            on("Recent")
            verify(focused().Accessible.role === Accessible.PageTab, "nothing above: straight to the places")
        }
        function test_cancel() {
            const p = make()
            answer(p, [])
            keyClick(Qt.Key_Backtab)
            on("Cancel")
            keyClick(Qt.Key_Space)
            tryCompare(p, "visible", false)
            on("opener")
        }
    }
}
