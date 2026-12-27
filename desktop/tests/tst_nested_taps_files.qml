// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Nested TapHandlers in OneDrive and file views (TASK-1235):
// - OneDriveView folder list: selection circle, name link,
//   RowTool More/Share/Favorite inside row selectOnly
// - OneDriveView shared list: name, location, RowTool More
//   inside row selectOnly
// - OneDriveView people row: FileChips +N inside person row
// - SearchView file grid card: More inside openFile
// - ChannelFiles folder row: More inside open folder
// - FileActions folder search result: Location inside enter folder
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }

    NestedTapCase {
        name: "NestedTapsFiles"

        readonly property var folderFiles: [
            { id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", drive_id: "d1", web_url: "https://example.invalid/budget", sp_item: "sp1" },
            { id: "f2", name: "Plans", kind: "folder", is_folder: true, child_count: 3, modified_text: "Dec 21", modified_by: "Bo", drive_id: "d1", web_url: "https://example.invalid/plans", sp_item: "sp2" },
            { id: "f3", name: "Notes.docx", kind: "docx", is_folder: false, size: 4096, modified_text: "Dec 22", modified_by: "Ada", drive_id: "d1", web_url: "https://example.invalid/notes", sp_item: "sp3" }
        ]

        function makeOneDrive(openFn, data) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/OneDriveView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1200, height: 800 })
            verify(v)
            openFn(v)
            v.driveData = data
            return v
        }
        function rowNamed(scope, name) {
            return find(scope, i => i.visible && i.modelData && i.modelData.name === name && i.sel !== undefined && i.hot !== undefined && i.width > 0)
        }

        function test_onedrive_folder_list_circle_builds_selection_and_tools_keep_it() {
            const v = makeOneDrive(v => { v.open("myfiles"); v.openFolder("Work", "d1", "w") },
                { view: "folder", drive_id: "d1", item_id: "w", items: folderFiles })
            let r1 = null, r2 = null, r3 = null
            tryVerify(() => {
                r1 = rowNamed(v, "Budget.xlsx")
                r2 = rowNamed(v, "Plans")
                r3 = rowNamed(v, "Notes.docx")
                return !!r1 && !!r2 && !!r3
            }, 3000, "folder rows rendered")
            waitForRendering(v)

            // 1. Selection circle builds a multi-selection without selectOnly clearing it.
            mouseMove(r1, r1.width / 2, r1.height / 2)
            let c1 = null
            tryVerify(() => !!(c1 = find(r1, i => i.visible && i.Accessible.role === Accessible.CheckBox)), 2000, "r1 check")
            mouseClick(c1, c1.width / 2, c1.height / 2)
            compare(v.selectedIds, ["f1"], "first circle selects f1")

            mouseMove(r3, r3.width / 2, r3.height / 2)
            let c3 = null
            tryVerify(() => !!(c3 = find(r3, i => i.visible && i.Accessible.role === Accessible.CheckBox)), 2000, "r3 check")
            mouseClick(c3, c3.width / 2, c3.height / 2)
            compare(v.selectedIds.slice().sort(), ["f1", "f3"], "second circle adds f3 without selectOnly wiping f1")

            // Double click on folder's circle does not open the folder (onDoubleTapped on row).
            mouseMove(r2, r2.width / 2, r2.height / 2)
            let c2 = null
            tryVerify(() => !!(c2 = find(r2, i => i.visible && i.Accessible.role === Accessible.CheckBox)), 2000, "r2 check")
            const trailBefore = v.trail.length
            mouseDoubleClickSequence(c2, c2.width / 2, c2.height / 2)
            compare(v.trail.length, trailBefore, "double-clicking circle must not open folder")

            // Long press and drag away on circle do not change selection.
            const selBefore = v.selectedIds.slice().sort()
            longPress(c1, c1.width / 2, c1.height / 2)
            compare(v.selectedIds.slice().sort(), selBefore, "long press on circle does nothing")
            dragAway(c1, c1.width / 2, c1.height / 2, 120, 0)
            compare(v.selectedIds.slice().sort(), selBefore, "drag away from circle does nothing")

            // 2. RowTool More Actions, Share, Favorite keep existing selection ["f1", "f3"].
            mouseMove(r2, r2.width / 2, r2.height / 2)
            let moreBtn = null, favBtn = null
            tryVerify(() => {
                moreBtn = find(r2, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "More Actions")
                favBtn = find(r2, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Add this item to Favorites")
                return !!moreBtn && !!favBtn
            }, 2000, "RowTools shown on r2")
            mouseClick(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(v.selectedIds.slice().sort(), ["f1", "f3"], "More Actions must not reset selection to f2")
            // Close the popup menu before clicking Favorite.
            keyClick(Qt.Key_Escape)

            mouseMove(r2, r2.width / 2, r2.height / 2)
            filesBackend.mockCalls = []
            mouseClick(favBtn, favBtn.width / 2, favBtn.height / 2)
            compare(v.selectedIds.slice().sort(), ["f1", "f3"], "Favorite must not reset selection to f2")

            // 3. Name link opens file without resetting multi-selection.
            const nameLink = find(r2, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "Plans")
            verify(nameLink, "name link on r2")
            mouseClick(nameLink, nameLink.width / 2, nameLink.height / 2)
            compare(v.trail[v.trail.length - 1].name, "Plans", "name link opened folder")
            compare(v.selectedIds.slice().sort(), ["f1", "f3"], "name link must not run selectOnly on r2")

            // 4. Outer row click right beside controls selects only that row.
            mouseClick(r3, r3.width - 80, r3.height / 2)
            compare(v.selectedIds, ["f3"], "clicking row beside controls selects only r3")
        }

        // The name's handler takes the press at once: the list must still be able
        // to take a drag over from it, and the name stays a link to a reader.
        function test_dragging_from_a_name_scrolls_the_list_and_opens_nothing_data() {
            return [{ tag: "mouse", touch: false }, { tag: "touch", touch: true }]
        }
        function test_dragging_from_a_name_scrolls_the_list_and_opens_nothing(row) {
            const many = []
            for (let i = 0; i < 60; ++i) many.push(Object.assign({}, folderFiles[0], { id: "m" + i, name: "Doc " + i + ".docx" }))
            const v = makeOneDrive(v => { v.open("myfiles"); v.openFolder("Work", "d1", "w") }, { view: "folder", drive_id: "d1", item_id: "w", items: many })
            let r = null
            tryVerify(() => !!(r = rowNamed(v, "Doc 8.docx")), 3000, "row rendered")
            waitForRendering(v)
            const link = find(r, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "Doc 8.docx")
            verify(link, "the name is a link")
            verify(Array.from(link.resources).some(h => h instanceof HoverHandler && h.cursorShape === Qt.PointingHandCursor), "with the pointing hand")
            let list = r
            while (list && list.contentY === undefined) list = list.parent
            const from = list.contentY, p = link.mapToItem(top, 10, link.height / 2)
            filesBackend.mockCalls = []
            const steps = 12
            if (row.touch) {
                const t = touchEvent(top)
                t.press(0, top, p.x, p.y).commit()
                for (let i = 1; i <= steps; ++i) t.move(0, top, p.x, p.y - 10 * i).commit()
                t.release(0, top, p.x, p.y - 10 * steps).commit()
            } else {
                mousePress(top, p.x, p.y)
                for (let i = 1; i <= steps; ++i) mouseMove(top, p.x, p.y - 10 * i)
                mouseRelease(top, p.x, p.y - 10 * steps)
            }
            tryVerify(() => !list.moving, 5000, "the list came to rest")
            verify(list.contentY - from >= 60, "the list moved " + (list.contentY - from))
            compare(filesBackend.mockCalls.filter(c => c[0] === "openFile").length, 0, "nothing opened")
            compare(v.selectedIds, [], "nothing selected")
        }

        function test_onedrive_shared_row_links_and_more_keep_selection() {
            const shared = [
                { id: "s1", name: "Deck.pptx", title: "Deck.pptx", kind: "pptx", is_folder: false, drive_id: "d1", parent_id: "p1", location: "Marketing", web_url: "https://example.invalid/deck", modified_text: "Dec 20", modified_by: "Ada" },
                { id: "s2", name: "Specs.docx", title: "Specs.docx", kind: "docx", is_folder: false, drive_id: "d1", parent_id: "p2", location: "Eng", web_url: "https://example.invalid/specs", modified_text: "Dec 21", modified_by: "Bo" }
            ]
            const v = makeOneDrive(v => v.open("shared"), { view: "shared", items: shared })
            let s1 = null, s2 = null
            tryVerify(() => {
                s1 = rowNamed(v, "Deck.pptx")
                s2 = rowNamed(v, "Specs.docx")
                return !!s1 && !!s2
            }, 3000, "shared rows rendered")
            waitForRendering(v)

            // Select s1 by clicking outer row beside controls.
            mouseClick(s1, s1.width - 80, s1.height / 2)
            compare(v.selectedIds, ["s1"], "outer click selects s1")

            // Clicking s2's name link opens file without selecting s2.
            const nameLink = find(s2, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "Specs.docx")
            verify(nameLink, "shared name link")
            filesBackend.mockCalls = []
            mouseClick(nameLink, nameLink.width / 2, nameLink.height / 2)
            compare(filesBackend.mockCalls.filter(x => x[0] === "openFile").length, 1, "shared file opened once")
            compare(v.selectedIds, ["s1"], "shared name link must not run row selectOnly")

            // Clicking s2's location link opens place without selecting s2.
            const locLink = find(s2, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "Location: Eng")
            verify(locLink, "shared location link")
            mouseClick(locLink, locLink.width / 2, locLink.height / 2)
            compare([v.view, v.trail.length, v.trail[0].item_id], ["folder", 1, "p2"], "the file's folder opened once")
            compare(v.selectedIds, ["s1"], "shared location link must not run row selectOnly")

            // Re-open shared view to test RowTool More Actions.
            const v2 = makeOneDrive(v => v.open("shared"), { view: "shared", items: shared })
            tryVerify(() => {
                s1 = rowNamed(v2, "Deck.pptx")
                s2 = rowNamed(v2, "Specs.docx")
                return !!s1 && !!s2
            }, 3000, "shared rows rendered (v2)")
            waitForRendering(v2)
            mouseClick(s1, s1.width - 80, s1.height / 2)
            compare(v2.selectedIds, ["s1"])
            mouseMove(s2, s2.width / 2, s2.height / 2)
            let srMore = null
            tryVerify(() => !!(srMore = find(s2, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "More Actions")), 2000, "srMore shown")
            mouseClick(srMore, srMore.width / 2, srMore.height / 2)
            compare(v2.selectedIds, ["s1"], "shared RowTool More must not run row selectOnly")
            keyClick(Qt.Key_Escape)
        }

        function test_onedrive_people_filechips_plus_n_does_not_also_fire_person_row() {
            const many = []
            for (let i = 0; i < 8; ++i) {
                many.push({ id: "pf" + i, name: "Quarterly Report Number " + i + ".docx", kind: "docx", shared_day: "Dec 20", web_url: "https://example.invalid/r" + i })
            }
            const v = makeOneDrive(v => v.open("people"), {
                view: "people",
                people: [{ id: "u1", name: "Ada Lovelace", files: many }]
            })
            let plusBtn = null, prow = null
            tryVerify(() => {
                prow = find(v, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Files from Ada Lovelace" && i.width > 0)
                plusBtn = prow && find(prow, i => i.visible && i.Accessible.role === Accessible.Button && String(i.Accessible.name).indexOf("See ") === 0 && i.width > 0)
                return !!prow && !!plusBtn
            }, 3000, "FileChips +N rendered")
            waitForRendering(v)

            const rowTap = tapHandlers(prow).find(h => h.parent === prow)
            verify(rowTap, "person row outer TapHandler")
            let outerTaps = 0
            rowTap.tapped.connect(() => outerTaps++)

            mouseClick(plusBtn, plusBtn.width / 2, plusBtn.height / 2)
            compare(v.person, "Ada Lovelace", "+N opened person's files")
            compare(outerTaps, 0, "+N must not also fire enclosing person row TapHandler")
        }

        function test_search_file_grid_more_opens_menu_without_opening_file() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SearchView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1200, height: 800, query: "plan", tab: "files", fileLayout: "grid" })
            verify(v)
            chatBackend.searchPageJson = JSON.stringify({
                key: v.key,
                page: {
                    terms: ["plan"],
                    messages: { hits: [] }, people: [], chats: [], channels: [], events: [],
                    files: { hits: [{ url: "https://example.invalid/plan.docx", file_url: "https://example.invalid/plan.docx", file_name: "Plan.docx", file_type: "docx", file_by: "Ada Lovelace" }] }
                }
            })
            let moreBtn = null
            tryVerify(() => !!(moreBtn = find(v, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "More attachment options" && i.width > 0)), 3000, "grid card More button")
            waitForRendering(v)
            const gcard = moreBtn.parent
            verify(gcard, "grid card")

            filesBackend.mockCalls = []
            mouseClick(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(filesBackend.mockCalls.filter(x => x[0] === "openFile").length, 0, "More must not also open the file")
            keyClick(Qt.Key_Escape)

            // Double click, long press, drag away on More do not open the file.
            filesBackend.mockCalls = []
            mouseDoubleClickSequence(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(filesBackend.mockCalls.filter(x => x[0] === "openFile").length, 0, "double-click on More must not open file")
            keyClick(Qt.Key_Escape)
            filesBackend.mockCalls = []
            longPress(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(filesBackend.mockCalls.filter(x => x[0] === "openFile").length, 0)
            dragAway(moreBtn, moreBtn.width / 2, moreBtn.height / 2, -80, -40)
            compare(filesBackend.mockCalls.filter(x => x[0] === "openFile").length, 0)

            // Clicking the card beside More opens the file once.
            filesBackend.mockCalls = []
            mouseClick(gcard, 40, 40)
            compare(filesBackend.mockCalls.filter(x => x[0] === "openFile").length, 1, "clicking card beside More opens file once")
        }

        function test_channel_files_folder_more_opens_menu_without_opening_folder() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelFiles.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const cf = createTemporaryObject(c, top, {
                width: 1000, height: 600,
                teamId: "t1", channelId: "19:cf@thread.tacv2", channelName: "General"
            })
            verify(cf)
            let loads = []
            cf.load.connect((t, ch, d, i) => loads.push([d, i]))
            cf.reply = {
                channel: "19:cf@thread.tacv2",
                root: { name: "General", drive_id: "d1", id: "r0", web_url: "" },
                items: [{ id: "dir1", name: "Reports", is_folder: true, drive_id: "d1", modified: "", modified_by: "Ada", web_url: "" }]
            }
            let row = null
            tryVerify(() => !!(row = find(cf, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Folder Reports" && i.width > 0)), 3000, "folder row")
            waitForRendering(cf)
            mouseMove(row, row.width / 2, row.height / 2)
            let moreBtn = null
            tryVerify(() => !!(moreBtn = find(row, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "More options for Reports")), 2000, "folder More button")

            loads = []
            mouseClick(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(loads.length, 0, "More must not also open folder")
            compare(cf.trail.length, 1, "trail stayed in root folder")
            keyClick(Qt.Key_Escape)

            // Double click, long press, drag away on More do not open folder.
            mouseMove(row, row.width / 2, row.height / 2)
            loads = []
            mouseDoubleClickSequence(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(loads.length, 0, "double-click on More must not open folder")
            keyClick(Qt.Key_Escape)
            mouseMove(row, row.width / 2, row.height / 2)
            longPress(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(loads.length, 0)
            dragAway(moreBtn, moreBtn.width / 2, moreBtn.height / 2, -120, 0)
            compare(loads.length, 0)

            // Clicking the folder row beside More opens the folder once.
            mouseClick(row, 100, row.height / 2)
            compare(loads.length, 1, "clicking row beside More opens folder once")
            compare(cf.trail.length, 2)
        }

        function test_file_actions_folder_search_location_does_not_enter_folder() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/FileActions.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const fa = createTemporaryObject(c, top, { width: 1200, height: 800, tag: "test:" })
            verify(fa)
            const pk = fa.needPicker()
            verify(pk)
            pk.target = { id: "target1", name: "Doc.docx", drive_id: "d1" }
            pk.trail = [{ name: "My files", drive_id: "", item_id: "" }]
            pk.open()
            tryCompare(pk, "opened", true)
            pk.searching = true
            pk.shown = {
                drive_id: "", item_id: "", search: true,
                items: [{
                    id: "sub1", parent_id: "parent1", drive_id: "d1", name: "Invoices",
                    same_site: true, location: ["My files", "Finance"],
                    modified_text: "Dec 20", modified_by: "Ada"
                }]
            }
            let locLink = null, row = null
            tryVerify(() => {
                row = find(pk.contentItem, i => i.visible && i.Accessible.role === Accessible.Row && i.Accessible.name === "Folder Invoices" && i.width > 0)
                locLink = row && find(row, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "My files" && i.width > 0)
                return !!row && !!locLink
            }, 3000, "search result row and Location link")
            waitForRendering(pk.contentItem)

            // Pressing Location and sliding just past its edge (within drag threshold)
            // must do nothing rather than firing the outer row's pk.into().
            filesBackend.mockCalls = []
            mousePress(locLink, 2, locLink.height / 2)
            mouseMove(locLink, -3, locLink.height / 2)
            mouseRelease(locLink, -3, locLink.height / 2)
            compare(filesBackend.mockCalls.filter(x => x[0] === "driveAction" && String(x[1]).indexOf("folders") >= 0).length, 0,
                    "sliding off Location must not enter the folder via the outer row")
            verify(pk.searching, "sliding off Location keeps search open")

            filesBackend.mockCalls = []
            mouseClick(locLink, locLink.width / 2, locLink.height / 2)
            const folderLoads = filesBackend.mockCalls.filter(x => x[0] === "driveAction" && String(x[1]).indexOf("folders") >= 0)
            compare(folderLoads.length, 1, "Location must load only the parent location, not also enter the folder")
            compare(pk.trail[pk.trail.length - 1].item_id, "parent1", "trail ended at parent location, not sub1")

            // Reset search state and verify drag away & long press do nothing, while clicking row beside Location enters sub1.
            pk.searching = true
            pk.shown = {
                drive_id: "", item_id: "", search: true,
                items: [{
                    id: "sub1", parent_id: "parent1", drive_id: "d1", name: "Invoices",
                    same_site: true, location: ["My files", "Finance"],
                    modified_text: "Dec 20", modified_by: "Ada"
                }]
            }
            tryVerify(() => {
                row = find(pk.contentItem, i => i.visible && i.Accessible.role === Accessible.Row && i.Accessible.name === "Folder Invoices" && i.width > 0)
                locLink = row && find(row, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "My files" && i.width > 0)
                return !!row && !!locLink
            }, 3000, "search result restored")
            waitForRendering(pk.contentItem)

            filesBackend.mockCalls = []
            longPress(locLink, locLink.width / 2, locLink.height / 2)
            compare(filesBackend.mockCalls.filter(x => x[0] === "driveAction" && String(x[1]).indexOf("folders") >= 0).length, 0)
            dragAway(locLink, locLink.width / 2, locLink.height / 2, -200, 0)
            compare(filesBackend.mockCalls.filter(x => x[0] === "driveAction" && String(x[1]).indexOf("folders") >= 0).length, 0)

            mouseClick(row, 100, row.height / 2)
            compare(pk.trail[pk.trail.length - 1].item_id, "sub1", "clicking row beside Location enters the folder")
            pk.close()
        }
    }
}
