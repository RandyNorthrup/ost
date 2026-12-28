// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// OneDrive's Shift+click and Ctrl+Shift+click range selection (TASK-1056):
// Shift+click selects every item from the last one clicked to the clicked one
// in the order shown on screen (folder list, Home list, Shared list, and
// tiles), Ctrl+Shift+click adds that range to the existing selection, and
// Ctrl+click / plain click keep their TASK-1053 behaviour.
// Offscreen (tools/ci/qml-tests.sh).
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
        name: "OneDriveShiftClick"
        when: windowShown

        // Mixed folders and files, unsorted, so list order differs from
        // sorted order and from Tiles' folders-first on-screen order.
        readonly property var mixedItems: [
            { id: "f1", name: "Budget.xlsx", kind: "xlsx", vis_type: "Excel", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", shared: "2026-12-24T10:00:00Z", drive_id: "d1", web_url: "" },
            { id: "d2", name: "Plans", kind: "folder", vis_type: "Folder", is_folder: true, child_count: 3, modified_text: "Dec 21", modified_by: "Bo", shared: "2026-12-23T10:00:00Z", drive_id: "d1", web_url: "" },
            { id: "f3", name: "Notes.docx", kind: "docx", vis_type: "Word", is_folder: false, size: 4096, modified_text: "Dec 22", modified_by: "Ada", shared: "2026-12-22T10:00:00Z", drive_id: "d1", web_url: "" },
            { id: "d4", name: "Archive", kind: "folder", vis_type: "Folder", is_folder: true, child_count: 1, modified_text: "Dec 23", modified_by: "Cy", shared: "2026-12-21T10:00:00Z", drive_id: "d1", web_url: "" },
            { id: "f5", name: "Slides.pptx", kind: "pptx", vis_type: "PowerPoint", is_folder: false, size: 8192, modified_text: "Dec 24", modified_by: "Bo", shared: "2026-12-20T10:00:00Z", drive_id: "d1", web_url: "" }
        ]

        // Vary the click x offset slightly so consecutive clicks on the same
        // item never fall inside Qt's double-click distance threshold (no
        // wall-clock wait needed).
        property int clickSeq: 0

        function view(open, data) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/OneDriveView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1200, height: 800 })
            verify(v)
            open(v)
            v.driveData = data
            waitForRendering(v)
            return v
        }

        function item(scope, name) {
            if (!scope.visible) return null
            if (scope.modelData && (scope.modelData.name === name || scope.modelData.title === name) && scope.sel !== undefined && scope.hot !== undefined) return scope
            for (const k of scope.children) { const f = item(k, name); if (f) return f }
            return null
        }

        function click(v, name, mods) {
            let it = null
            tryVerify(() => !!(it = item(v, name)), 2000, name + " drawn")
            const dx = (clickSeq++ % 3) * 24
            const x = it.width > 400 ? 420 + dx : Math.min(it.width - 20, it.width / 2 - 24 + dx)
            const y = it.height > 150 ? it.height - 30 : it.height / 2
            mouseClick(it, x, y, Qt.LeftButton, mods || Qt.NoModifier)
        }

        // The item's selection circle, which has its own handler.
        function clickCircle(v, name, mods) {
            let it = null
            tryVerify(() => !!(it = item(v, name)), 2000, name + " drawn")
            mouseMove(it, it.width / 2, it.height / 2)
            const box = Array.from(it.children).find(c => c.Accessible.role === Accessible.CheckBox)
            verify(box, name + " has a selection circle")
            tryVerify(() => box.visible, 1000, name + "'s circle shown")
            mouseClick(box, box.width / 2, box.height / 2, Qt.LeftButton, mods || Qt.NoModifier)
        }

        function inFolder(v) { v.open("myfiles"); v.openFolder("Work", "d1", "w") }
        function sortedIds(v) { return v.selectedIds.slice().sort() }

        // AC #1 & #2: Folder's list (forward, backward, re-anchoring,
        // Ctrl+Shift+click additive range, and sorted on-screen order).
        function test_folder_list_shift_and_ctrl_shift() {
            const v = view(inFolder, { view: "folder", drive_id: "d1", item_id: "w", items: mixedItems })
            // Unsorted order: f1, d2, f3, d4, f5.
            click(v, "Plans")
            compare(v.selectedIds, ["d2"])
            // Forward range from anchor d2 to d4.
            click(v, "Archive", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2", "f3", "d4"])
            // Adjust range backward from the same anchor d2 to f1.
            click(v, "Budget.xlsx", Qt.ShiftModifier)
            compare(v.selectedIds, ["f1", "d2"])
            // Adjust range forward again from the same anchor d2 to f5.
            click(v, "Slides.pptx", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2", "f3", "d4", "f5"])

            // Ctrl+Shift+click adds a second range to the existing selection.
            click(v, "Budget.xlsx")
            compare(v.selectedIds, ["f1"])
            click(v, "Notes.docx", Qt.ControlModifier)
            compare(sortedIds(v), ["f1", "f3"])
            click(v, "Slides.pptx", Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), ["d4", "f1", "f3", "f5"])

            // Sorted order (Name ascending: folders Archive, Plans first, then
            // files Budget.xlsx, Notes.docx, Slides.pptx).
            v.sortField = "name"
            v.sortAsc = true
            waitForRendering(v)
            click(v, "Plans")
            click(v, "Notes.docx", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2", "f1", "f3"])
            // Ctrl+click preserves TASK-1053 toggling.
            click(v, "Archive", Qt.ControlModifier)
            compare(sortedIds(v), ["d2", "d4", "f1", "f3"])
            click(v, "Plans", Qt.ControlModifier)
            compare(sortedIds(v), ["d4", "f1", "f3"])
        }

        // AC #1 & #2: Home's list (plain range, Ctrl+Shift+click additive
        // range, and filtered order where hidden items are not selected).
        function test_home_list_shift_and_ctrl_shift() {
            const v = view(v => v.open("recent"), { view: "recent", items: mixedItems })
            click(v, "Budget.xlsx")
            click(v, "Notes.docx", Qt.ShiftModifier)
            compare(v.selectedIds, ["f1", "d2", "f3"])

            // Reverse range from anchor d4 back to d2.
            click(v, "Archive")
            click(v, "Plans", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2", "f3", "d4"])

            // Ctrl+Shift+click adds range to existing selection.
            click(v, "Budget.xlsx")
            click(v, "Notes.docx", Qt.ControlModifier)
            click(v, "Slides.pptx", Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), ["d4", "f1", "f3", "f5"])

            // Filter by type pills (Excel + PowerPoint -> on screen: f1, f5).
            // Shift+click from f1 to f5 selects only the shown items, skipping
            // filtered-out d2, f3, d4.
            v.pills = ["Excel", "PowerPoint"]
            waitForRendering(v)
            click(v, "Budget.xlsx")
            click(v, "Slides.pptx", Qt.ShiftModifier)
            compare(v.selectedIds, ["f1", "f5"])
        }

        // AC #1 & #2: Shared's list (With you sorted by Name, and By you).
        function test_shared_list_shift_and_ctrl_shift() {
            const v = view(v => v.open("shared"), { view: "shared", items: mixedItems })
            // Sort Shared > With you by Name ascending:
            // Archive (d4), Budget.xlsx (f1), Notes.docx (f3), Plans (d2), Slides.pptx (f5).
            v.sharedSortField = "name"
            v.sharedSortAsc = true
            waitForRendering(v)

            click(v, "Budget.xlsx")
            click(v, "Plans", Qt.ShiftModifier)
            compare(v.selectedIds, ["f1", "f3", "d2"])

            // Ctrl+Shift+click adds another range in sorted Shared order.
            click(v, "Archive")
            click(v, "Notes.docx", Qt.ControlModifier)
            click(v, "Slides.pptx", Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), ["d2", "d4", "f3", "f5"])

            // Shared > By you: plain Shift+click and Ctrl+Shift+click.
            v.showSharedTab("by")
            v.driveData = { view: "shared_by_you", items: mixedItems }
            waitForRendering(v)
            click(v, "Plans")
            click(v, "Archive", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2", "f3", "d4"])
            click(v, "Budget.xlsx")
            click(v, "Notes.docx", Qt.ControlModifier)
            click(v, "Slides.pptx", Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), ["d4", "f1", "f3", "f5"])
        }

        // AC #1 & #2: Tiles view follows Tiles' folders-first on-screen order
        // (Plans d2, Archive d4, then Budget.xlsx f1, Notes.docx f3, Slides.pptx f5)
        // and Shift+click / Ctrl+Shift+click on a folder tile selects without
        // opening the folder.
        function test_tiles_shift_and_ctrl_shift() {
            const v = view(inFolder, { view: "folder", drive_id: "d1", item_id: "w", items: mixedItems })
            v.setViewForTest("tiles")
            tryVerify(() => v.tilesShown, 1000)
            waitForRendering(v)

            // File-to-file range in Tiles: f1..f5 must be [f1, f3, f5]
            // (not including folder d4 which sits between f3 and f5 in items).
            click(v, "Budget.xlsx")
            click(v, "Slides.pptx", Qt.ShiftModifier)
            compare(v.selectedIds, ["f1", "f3", "f5"])

            // Backward range from file f1 to folder d2 crosses the groups in
            // on-screen tile order [d2, d4, f1] and does NOT open folder d2.
            click(v, "Budget.xlsx")
            click(v, "Plans", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2", "d4", "f1"])
            compare(v.trail.length, 2, "Shift+click on folder tile did not open it")
            compare(v.trail[1].name, "Work")

            // Ctrl+Shift+click on tiles: select f5, Ctrl+click folder d2
            // (anchor d2, folder stays shut), Ctrl+Shift+click f1 -> adds
            // [d2, d4, f1] to [f5, d2].
            click(v, "Slides.pptx")
            click(v, "Plans", Qt.ControlModifier)
            compare(sortedIds(v), ["d2", "f5"])
            compare(v.trail.length, 2)
            click(v, "Budget.xlsx", Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), ["d2", "d4", "f1", "f5"])

            // Ctrl+Shift+click landing on a folder tile also keeps it shut.
            click(v, "Slides.pptx")
            click(v, "Budget.xlsx", Qt.ControlModifier)
            click(v, "Plans", Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), ["d2", "d4", "f1", "f5"])
            compare(v.trail.length, 2, "Ctrl+Shift+click on folder tile did not open it")
        }

        // Shift and Ctrl+Shift do the same on an item's selection circle as on
        // the item, on all three kinds of lists.
        function test_selection_circles_data() {
            const folder = { view: "folder", drive_id: "d1", item_id: "w", items: mixedItems }
            const list = { tiles: false, range: ["f1", "d2", "f3", "d4", "f5"], add: ["Budget.xlsx", "Notes.docx", "Slides.pptx"], both: ["d4", "f1", "f3", "f5"] }
            return [
                Object.assign({ tag: "folder", open: inFolder, data: folder }, list),
                Object.assign({ tag: "home", open: v => v.open("recent"), data: { view: "recent", items: mixedItems } }, list),
                { tag: "tiles", open: inFolder, data: folder, tiles: true, range: ["f1", "f3", "f5"], add: ["Slides.pptx", "Plans", "Budget.xlsx"], both: ["d2", "d4", "f1", "f5"] }
            ]
        }
        function test_selection_circles(row) {
            const v = view(row.open, row.data)
            if (row.tiles) {
                v.setViewForTest("tiles")
                tryVerify(() => v.tilesShown, 1000)
                waitForRendering(v)
            }
            click(v, "Budget.xlsx")
            clickCircle(v, "Slides.pptx", Qt.ShiftModifier)
            compare(v.selectedIds, row.range)

            // One item picked, a second added, then the range from the second.
            click(v, row.add[0])
            click(v, row.add[1], Qt.ControlModifier)
            clickCircle(v, row.add[2], Qt.ControlModifier | Qt.ShiftModifier)
            compare(sortedIds(v), row.both)
        }

        // Shift+click when nothing has been clicked yet selects just the
        // clicked item (and on a folder tile, without opening it).
        function test_shift_click_without_anchor() {
            const v = view(inFolder, { view: "folder", drive_id: "d1", item_id: "w", items: mixedItems })
            click(v, "Notes.docx", Qt.ShiftModifier)
            compare(v.selectedIds, ["f3"])
            // Clearing selection via Ctrl+click resets the anchor.
            click(v, "Notes.docx", Qt.ControlModifier)
            compare(v.selectedIds, [])
            click(v, "Slides.pptx", Qt.ShiftModifier)
            compare(v.selectedIds, ["f5"])

            // On tiles with no anchor, Shift+click on a folder selects it
            // without opening it.
            v.setViewForTest("tiles")
            tryVerify(() => v.tilesShown, 1000)
            v.selectedIds = []
            click(v, "Plans", Qt.ShiftModifier)
            compare(v.selectedIds, ["d2"])
            compare(v.trail.length, 2)
        }
    }
}
