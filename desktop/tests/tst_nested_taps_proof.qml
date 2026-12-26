// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Nested taps that a code review could not settle (TASK-1207 #3): a check
// box inside a OneDrive row or tile whose own tap selects or opens. One
// click on the check must only toggle that item: checks build a selection
// of several, and a folder tile's check selects the folder without opening
// it. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }

    TestCase {
        name: "NestedTapsProof"
        when: windowShown

        readonly property var files: [
            { id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", drive_id: "d1", web_url: "" },
            { id: "f2", name: "Plans", kind: "folder", is_folder: true, child_count: 3, modified_text: "Dec 21", modified_by: "Bo", drive_id: "d1", web_url: "" },
            { id: "f3", name: "Notes.docx", kind: "docx", is_folder: false, size: 4096, modified_text: "Dec 22", modified_by: "Ada", drive_id: "d1", web_url: "" }
        ]

        function view(open, data) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/OneDriveView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1200, height: 800 })
            verify(v)
            open(v)
            v.driveData = data
            return v
        }
        function item(scope, name) {
            if (!scope.visible) return null
            if (scope.modelData && scope.modelData.name === name && scope.sel !== undefined && scope.hot !== undefined) return scope
            for (const k of scope.children) { const f = item(k, name); if (f) return f }
            return null
        }
        function check(scope) {
            if (!scope.visible) return null
            if (scope.Accessible.role === Accessible.CheckBox) return scope
            for (const k of scope.children) { const f = check(k); if (f) return f }
            return null
        }
        // Hover the row or tile (its check shows on hover), then click the
        // check's middle once.
        function clickCheck(v, name) {
            let it = null
            tryVerify(() => !!(it = item(v, name)), 2000, name + " drawn")
            mouseMove(it, it.width / 2, it.height / 2)
            let c = null
            tryVerify(() => !!(c = check(it)), 2000, name + "'s check shown")
            mouseClick(c, c.width / 2, c.height / 2)
            wait(450)
        }

        function test_home_list_checks_build_a_selection() {
            const v = view(v => v.open("recent"), { view: "recent", items: files })
            clickCheck(v, "Budget.xlsx")
            compare(v.selectedIds, ["f1"])
            clickCheck(v, "Notes.docx")
            compare(v.selectedIds.slice().sort(), ["f1", "f3"])
            clickCheck(v, "Budget.xlsx")
            compare(v.selectedIds, ["f3"])
        }

        function test_folder_tile_check_selects_without_opening() {
            const v = view(v => { v.open("myfiles"); v.openFolder("Work", "d1", "w") }, { view: "folder", drive_id: "d1", item_id: "w", items: files })
            v.setViewForTest("tiles")
            tryVerify(() => v.tilesShown, 1000)
            clickCheck(v, "Plans")
            compare(v.selectedIds, ["f2"])
            compare(v.trail.length, 2)
            compare(v.trail[1].name, "Work")
            clickCheck(v, "Budget.xlsx")
            compare(v.selectedIds.slice().sort(), ["f1", "f2"])
        }
    }
}
