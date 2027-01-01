// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// OneDrive's selection circles (TASK-1244): a click on one adds that item to
// the selection or takes it out, in a folder's list, in Home's list and on
// the tiles, and the row or tile under it doesn't act on the same click.
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    // (Its Copilot pane still reads Main.qml's appHostBackend by name.)
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }

    TestCase {
        name: "OneDriveCircleClick"
        when: windowShown

        readonly property var files: [
            { id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", drive_id: "d1", web_url: "" },
            { id: "f2", name: "Plans", kind: "folder", is_folder: true, child_count: 3, modified_text: "Dec 21", modified_by: "Bo", drive_id: "d1", web_url: "" },
            { id: "f3", name: "Notes.docx", kind: "docx", is_folder: false, size: 4096, modified_text: "Dec 22", modified_by: "Ada", drive_id: "d1", web_url: "" }
        ]

        function view(place) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/OneDriveView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1200, height: 800 })
            verify(v)
            if (place === "home") {
                v.open("recent")
                v.driveData = { view: "recent", items: files }
            } else {
                v.open("myfiles"); v.openFolder("Work", "d1", "w")
                v.driveData = { view: "folder", drive_id: "d1", item_id: "w", items: files }
                if (place === "tiles") { v.setViewForTest("tiles"); tryVerify(() => v.tilesShown, 1000) }
            }
            return v
        }
        /// The shown selection circle of the file named `name`.
        function circle(scope, name) {
            if (!scope.visible) return null
            if (scope.width === 18 && scope.Accessible.role === Accessible.CheckBox && scope.Accessible.name === name) return scope
            for (const k of scope.children) { const f = circle(k, name); if (f) return f }
            return null
        }
        /// The drawn row or tile of the file named `name`.
        function item(scope, name) {
            if (!scope.visible) return null
            if (scope.modelData && scope.modelData.name === name && scope.sel !== undefined && scope.hot !== undefined) return scope
            for (const k of scope.children) { const f = item(k, name); if (f) return f }
            return null
        }
        function clickCircle(v, name, mods) {
            let it = null, c = null
            tryVerify(() => !!(it = item(v, name)), 2000, name + " drawn")
            // (It shows with the pointer over its row.)
            mouseMove(it, it.width / 2, it.height / 2)
            tryVerify(() => !!(c = circle(it, name)), 2000, name + "'s circle shown")
            mouseClick(c, 9, 9, Qt.LeftButton, mods || Qt.NoModifier)
            // (Past the double click's time, so the next click is its own.)
            wait(450)
        }

        function test_circles_add_and_remove_data() {
            return [{ tag: "a folder's list", place: "folder" }, { tag: "Home's list", place: "home" }, { tag: "tiles", place: "tiles" }]
        }
        function test_circles_add_and_remove(row) {
            const v = view(row.place)
            clickCircle(v, "Budget.xlsx")
            compare(v.selectedIds, ["f1"])
            clickCircle(v, "Notes.docx")
            compare(v.selectedIds.slice().sort(), ["f1", "f3"], "the second is added")
            clickCircle(v, "Budget.xlsx")
            compare(v.selectedIds, ["f3"], "a filled one is taken out")
            clickCircle(v, "Notes.docx")
            compare(v.selectedIds, [], "the last one too")
        }

        function test_shift_on_a_circle_selects_the_range() {
            const v = view("folder")
            clickCircle(v, "Budget.xlsx")
            clickCircle(v, "Notes.docx", Qt.ShiftModifier)
            compare(v.selectedIds.slice().sort(), ["f1", "f2", "f3"])
        }
    }
}
