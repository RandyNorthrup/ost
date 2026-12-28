// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Clicking a search suggestion in TitleBar's SearchSuggest dropdown must act
// only on the dropdown and never click through to content beneath it
// (TASK-1005): OneDrive's "For you" cards (title, Open button, right-click,
// hover), OneDrive Home's file list and filter box, the chat list's rows, and
// a conversation's header tabs and message file cards — for mouse press and
// release, touch, right-click, wheel, and Enter on a highlighted suggestion.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1280
    height: 800

    Ost.Theme { id: theme }
    Backend {
        id: backend
        userMri: "8:orgid:me"
        mockReturns: ({
            regionalFormatsJson: JSON.stringify({
                shortTime: "h:mm AP", longTime: "h:mm:ss AP",
                shortDate: "M/d/yyyy", shortDateNoYear: "M/d",
                longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d"
            })
        })
    }
    ChatBackend { id: chatBackend; currentChatId: "19:open@thread.v2" }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }

    Ost.QuickMessageSender {
        id: sender
        chats: chatBackend
        me: "8:orgid:me"
    }

    // Main.qml mounts TitleBar at z: 10 over the views (z: 0).
    Ost.TitleBar {
        id: bar
        width: root.width
        z: 10
        quickSender: sender
    }

    Item {
        id: host
        x: 0
        y: bar.height
        width: root.width
        height: root.height - bar.height
    }

    // Something else that takes the focus, outside the dropdown.
    TextInput { id: elsewhere; x: 8; y: root.height - 40; width: 50; height: 24 }

    Component { id: spyComponent; SignalSpy {} }

    TestCase {
        name: "SearchSuggestClickThrough"
        when: windowShown

        function init() {
            root.width = 1280
            bar.width = root.width
            bar.keepSuggestionsOpen = false
            bar.setSearchText("")
            bar.searchFieldItem.focus = false
            chatBackend.suggestJson = ""
            backend.mockCalls = []
            chatBackend.mockCalls = []
            filesBackend.mockCalls = []
        }

        function find(scope, pred) {
            if (!scope) return null
            if (pred(scope)) return scope
            for (let i = 0; i < scope.children.length; ++i) {
                const f = find(scope.children[i], pred)
                if (f) return f
            }
            return null
        }

        function findAll(scope, pred, out) {
            const list = out || []
            if (!scope) return list
            if (pred(scope)) list.push(scope)
            for (let i = 0; i < scope.children.length; ++i)
                findAll(scope.children[i], pred, list)
            return list
        }

        function suggestItem() {
            return find(bar, it => it.groups !== undefined && it.options !== undefined && it.showPills !== undefined)
        }

        function rectInRoot(it) {
            const p = it.mapToItem(root, 0, 0)
            return { x: p.x, y: p.y, w: it.width, h: it.height }
        }

        function overlapRects(ra, rb) {
            const x1 = Math.max(ra.x, rb.x), x2 = Math.min(ra.x + ra.w, rb.x + rb.w)
            const y1 = Math.max(ra.y, rb.y), y2 = Math.min(ra.y + ra.h, rb.y + rb.h)
            if (x2 - x1 < 4 || y2 - y1 < 4) return null
            return { x: x1, y: y1, w: x2 - x1, h: y2 - y1 }
        }

        function overlapPoint(a, b) {
            const o = overlapRects(rectInRoot(a), rectInRoot(b))
            return o ? Qt.point(o.x + o.w / 2, o.y + o.h / 2) : null
        }

        function suggestFlick(s) {
            return find(s, it => it.visible && it.contentHeight !== undefined && it.height > 60)
        }

        function overlapVisibleRow(s, row, target) {
            const fl = suggestFlick(s)
            const visibleRow = fl ? overlapRects(rectInRoot(row), rectInRoot(fl)) : rectInRoot(row)
            if (!visibleRow) return null
            const o = overlapRects(visibleRow, rectInRoot(target))
            return o ? Qt.point(o.x + o.w / 2, o.y + o.h / 2) : null
        }

        function openSuggestions(query, groups) {
            const s = suggestItem()
            verify(s, "SearchSuggest exists inside TitleBar")
            bar.setSearchText(query)
            chatBackend.suggestJson = JSON.stringify({ query: query, groups: groups })
            bar.searchFieldItem.forceActiveFocus()
            tryVerify(() => s.visible && s.options.length > 0 && s.height > 80, 2000, "suggestions dropdown visible")
            waitForRendering(s)
            return s
        }

        function closeSuggestions(s) {
            bar.searchFieldItem.focus = false
            tryCompare(s, "visible", false, 1000, "dropdown closed")
            waitForRendering(root, 200)
        }

        function suggestionRows(s) {
            return findAll(s, it => it.visible && it.it !== undefined && it.it.kind !== undefined && it.width > 100 && it.height >= 30 && it.Accessible.role === Accessible.ListItem)
        }

        function fileSuggestions(n) {
            const items = []
            for (let i = 0; i < (n || 6); ++i) {
                items.push({
                    kind: "file",
                    title: "Weekly team sync " + i + ".docx",
                    ext: "docx",
                    sub: "Shared > Documents",
                    url: "https://example.invalid/suggest-" + i + ".docx"
                })
            }
            return [{ id: "FILES", title: "Files", items: items }]
        }

        function forYouCardData() {
            return [
                {
                    title: "Team budget",
                    file_name: "Team budget.xlsx",
                    kind: "xlsx",
                    actor: "Ada Lovelace",
                    rest: "edited this",
                    reason: "Ada Lovelace edited this",
                    time_text: "Yesterday",
                    icon: "edit",
                    item: {
                        id: "card-budget",
                        name: "Team budget.xlsx",
                        kind: "xlsx",
                        is_folder: false,
                        drive_id: "d1",
                        web_url: "https://example.invalid/for-you-team-budget.xlsx"
                    }
                },
                {
                    title: "Project plan",
                    file_name: "Project plan.docx",
                    kind: "docx",
                    actor: "Bo",
                    rest: "shared this",
                    reason: "Bo shared this",
                    time_text: "Dec 20",
                    icon: "share",
                    item: {
                        id: "card-plan",
                        name: "Project plan.docx",
                        kind: "docx",
                        is_folder: false,
                        drive_id: "d1",
                        web_url: "https://example.invalid/for-you-project-plan.docx"
                    }
                }
            ]
        }

        function homeFiles() {
            const out = []
            for (let i = 0; i < 16; ++i) {
                out.push({
                    id: "hf" + i,
                    name: "Home file " + i + ".docx",
                    kind: "docx",
                    is_folder: false,
                    size: 1024,
                    modified_text: "Dec 21",
                    modified_by: "Ada",
                    drive_id: "d1",
                    web_url: "https://example.invalid/home-file-" + i + ".docx"
                })
            }
            return out
        }

        function openedFileUrls() {
            return filesBackend.mockCalls.filter(c => c[0] === "openFile").map(c => c[1])
        }

        function mountOneDrive(data) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/OneDriveView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, host, { x: 68, y: 0, width: host.width - 68, height: host.height })
            verify(v)
            v.open("recent")
            v.driveData = data
            waitForRendering(v)
            return v
        }

        // AC #1 & #4: Mouse press+release on a search suggestion over a
        // OneDrive "For you" card opens only the suggestion, never the card
        // (title link, Open button or dead space).
        function test_onedrive_for_you_mouse_click_through() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            let cardTitle = null, openBtn = null
            tryVerify(() => {
                cardTitle = find(od, it => it.visible && it.text === "Team budget")
                openBtn = find(od, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name === "Open")
                return !!cardTitle && !!openBtn
            }, 2000, "For you card title and Open button drawn")

            // 1. Suggestion directly over the For you card's title link.
            let s = openSuggestions("budget", fileSuggestions(6))
            let rows = suggestionRows(s)
            let hitRow = null, pt = null
            for (const r of rows) {
                const p = overlapPoint(r, cardTitle)
                if (p) { hitRow = r; pt = p; break }
            }
            verify(pt !== null, "a suggestion row lies over the For you card title")
            const wantUrl = hitRow.it.url
            filesBackend.mockCalls = []
            mousePress(root, pt.x, pt.y, Qt.LeftButton)
            mouseRelease(root, pt.x, pt.y, Qt.LeftButton)
            tryCompare(s, "visible", false, 1000, "dropdown closes after picking suggestion")
            compare(openedFileUrls(), [wantUrl], "clicking suggestion over card title opens only the suggestion")

            // 2. Suggestion directly over the For you card's Open button.
            s = openSuggestions("budget", fileSuggestions(6))
            rows = suggestionRows(s)
            hitRow = null; pt = null
            for (const r of rows) {
                const p = overlapPoint(r, openBtn)
                if (p) { hitRow = r; pt = p; break }
            }
            verify(pt !== null, "a suggestion row lies over the For you card Open button")
            const wantBtnUrl = hitRow.it.url
            filesBackend.mockCalls = []
            mousePress(root, pt.x, pt.y, Qt.LeftButton)
            mouseRelease(root, pt.x, pt.y, Qt.LeftButton)
            tryCompare(s, "visible", false, 1000, "dropdown closes after picking suggestion over Open")
            compare(openedFileUrls(), [wantBtnUrl], "clicking suggestion over card Open button opens only the suggestion")

            // 3. Click on non-interactive dropdown space (the "Files" heading)
            // positioned over the card header does not open the card.
            s = openSuggestions("budget", fileSuggestions(6))
            const heading = find(s, it => it.visible && it.text === "Files" && it.height < 30)
            verify(heading, "Files group heading")
            const hp = rectInRoot(heading)
            filesBackend.mockCalls = []
            mouseClick(root, hp.x + 10, hp.y + 4, Qt.LeftButton)
            compare(openedFileUrls(), [], "clicking dropdown heading opens nothing underneath")
            verify(s.visible, "a click on the dropdown's empty space leaves it open")
        }

        // AC #1: Touch press+release on a search suggestion AND on the
        // dropdown's footer ("Press Enter", outside Flickable) over a
        // OneDrive "For you" card acts only on the dropdown, never the card.
        function test_onedrive_for_you_touch_click_through() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            let cardTitle = null, openBtn = null
            tryVerify(() => {
                cardTitle = find(od, it => it.visible && it.text === "Team budget")
                openBtn = find(od, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name === "Open")
                return !!cardTitle && !!openBtn
            }, 2000, "For you card title and Open button drawn")

            for (const target of [cardTitle, openBtn]) {
                const s = openSuggestions("budget", fileSuggestions(6))
                const rows = suggestionRows(s)
                let hitRow = null, pt = null
                for (const r of rows) {
                    const p = overlapPoint(r, target)
                    if (p) { hitRow = r; pt = p; break }
                }
                verify(pt !== null, "a suggestion row lies over " + (target === cardTitle ? "card title" : "Open button"))
                const wantUrl = hitRow.it.url
                filesBackend.mockCalls = []
                const te = touchEvent(root)
                te.press(0, root, pt.x, pt.y).commit()
                te.release(0, root, pt.x, pt.y).commit()
                tryCompare(s, "visible", false, 1000, "dropdown closes after touch tap")
                compare(openedFileUrls(), [wantUrl], "touch tap opens only the suggestion, not the card below")
            }

            // Touch on the dropdown's "Press Enter" footer (which sits outside
            // Flickable) positioned directly over the For you card's Open button.
            let s = openSuggestions("budget", fileSuggestions(3))
            const enterBtn = find(s, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name.indexOf("Enter") >= 0)
            verify(enterBtn, "Press Enter footer button")
            const submitted = createTemporaryObject(spyComponent, root, { target: bar, signalName: "searchSubmitted" })
            let pt = overlapPoint(enterBtn, openBtn)
            verify(pt !== null, "Press Enter footer lies over the For you card Open button")
            filesBackend.mockCalls = []
            let te = touchEvent(root)
            te.press(0, root, pt.x, pt.y).commit()
            te.release(0, root, pt.x, pt.y).commit()
            tryCompare(s, "visible", false, 1000, "dropdown closes after touch on Press Enter")
            compare(submitted.count, 1, "touch on Press Enter submitted the search")
            compare(openedFileUrls(), [], "touch on Press Enter over Open button did not open the card below")

            // Touch on non-interactive dropdown dead space (the "Send feedback"
            // footer band, outside Flickable) over the Open button does not
            // open the card beneath.
            s = openSuggestions("budget", fileSuggestions(2))
            const fbRow = find(s, it => it.visible && it.text === "Send feedback")
            verify(fbRow, "Send feedback label")
            const fbBand = fbRow.parent.parent
            pt = overlapPoint(fbBand, openBtn)
            verify(pt !== null, "Send feedback footer band lies over the For you card Open button")
            filesBackend.mockCalls = []
            te = touchEvent(root)
            te.press(0, root, pt.x, pt.y).commit()
            te.release(0, root, pt.x, pt.y).commit()
            compare(openedFileUrls(), [], "touch on dropdown dead space over Open button did not open the card below")
            mouseClick(root, pt.x, pt.y, Qt.LeftButton)
            compare(openedFileUrls(), [], "a click on dropdown dead space over Open button did not open the card below")
            verify(s.visible, "the dropdown stays open")
        }

        // AC #1: Enter on a highlighted suggestion over the OneDrive view
        // opens only that suggestion.
        function test_onedrive_for_you_enter_highlighted_suggestion() {
            mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            const s = openSuggestions("budget", fileSuggestions(4))
            filesBackend.mockCalls = []
            keyClick(Qt.Key_Down)
            compare(s.current, 0, "first suggestion highlighted")
            keyClick(Qt.Key_Return)
            tryCompare(s, "visible", false, 1000, "dropdown closes on Enter")
            compare(openedFileUrls(), ["https://example.invalid/suggest-0.docx"], "Enter opens only the highlighted suggestion")
        }

        // AC #2: Over OneDrive Home's file list, filter input, and scrollable
        // page: clicking a suggestion doesn't select/open the row below,
        // doesn't let the filter input steal focus on press, and wheel over
        // the dropdown doesn't scroll Home underneath.
        function test_onedrive_home_list_and_filter_click_through() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            // Scroll Home so the filter input and Home file 0 sit in the top
            // half under SearchSuggest.
            od.homeScrollForTest(250)
            waitForRendering(od)
            let homeRow = null, homeLink = null, filterInput = null
            tryVerify(() => {
                homeRow = find(od, it => it.visible && it.modelData && it.modelData.name === "Home file 0.docx" && it.sel !== undefined)
                homeLink = find(od, it => it.visible && it.text === "Home file 0.docx")
                filterInput = find(od, it => it.visible && it.Accessible.role === Accessible.EditableText)
                return !!homeRow && !!homeLink && !!filterInput
            }, 2000, "Home list row, link and filter input drawn")

            // 1. Suggestion over the Home list file name link.
            let s = openSuggestions("sync", fileSuggestions(8))
            let rows = suggestionRows(s)
            let hitRow = null, pt = null
            for (const r of rows) {
                const p = overlapPoint(r, homeLink)
                if (p) { hitRow = r; pt = p; break }
            }
            verify(pt !== null, "a suggestion row lies over Home file 0 link")
            filesBackend.mockCalls = []
            mousePress(root, pt.x, pt.y, Qt.LeftButton)
            mouseRelease(root, pt.x, pt.y, Qt.LeftButton)
            tryCompare(s, "visible", false, 1000)
            compare(openedFileUrls(), [hitRow.it.url], "only suggestion opened over Home list link")
            compare(od.selectedIds, [], "Home list row under suggestion was not selected")

            // 2. Suggestion over the Home list row body (selects on click).
            s = openSuggestions("sync", fileSuggestions(8))
            rows = suggestionRows(s)
            hitRow = null; pt = null
            for (const r of rows) {
                const rr = rectInRoot(r), hr = rectInRoot(homeRow)
                const y1 = Math.max(rr.y, hr.y), y2 = Math.min(rr.y + rr.h, hr.y + hr.h)
                if (y2 - y1 >= 6) { hitRow = r; pt = Qt.point(Math.min(rr.x + rr.w - 60, hr.x + 420), (y1 + y2) / 2); break }
            }
            verify(pt !== null, "a suggestion row lies over Home file 0 row body")
            filesBackend.mockCalls = []
            mousePress(root, pt.x, pt.y, Qt.LeftButton)
            mouseRelease(root, pt.x, pt.y, Qt.LeftButton)
            tryCompare(s, "visible", false, 1000)
            compare(openedFileUrls(), [hitRow.it.url], "only suggestion opened over Home row body")
            compare(od.selectedIds, [], "Home row body under suggestion was not selected")

            // 3. Dropdown over the Home filter TextInput (would steal focus on
            // mouse press and dismiss the dropdown before release).
            root.width = 800
            bar.width = 800
            od.width = root.width - 68
            od.homeScrollForTest(220)
            waitForRendering(od)
            s = openSuggestions("sync", fileSuggestions(6))
            rows = suggestionRows(s)
            hitRow = null; pt = null
            for (const r of rows) {
                const p = overlapVisibleRow(s, r, filterInput)
                if (p) { hitRow = r; pt = p; break }
            }
            if (!pt) pt = overlapPoint(s, filterInput)
            verify(pt !== null, "dropdown overlaps Home filter input")
            filesBackend.mockCalls = []
            mousePress(root, pt.x, pt.y, Qt.LeftButton)
            verify(!filterInput.activeFocus, "filter input underneath did not steal focus on press")
            verify(s.visible, "dropdown stayed visible through mouse press over filter input")
            mouseRelease(root, pt.x, pt.y, Qt.LeftButton)
            if (hitRow) {
                tryCompare(s, "visible", false, 1000)
                compare(openedFileUrls(), [hitRow.it.url], "suggestion over filter input opened")
            }
        }

        // What no row, button or list of the dropdown takes: right-click, hover
        // and wheel. Each does reach OneDrive at that place once the dropdown
        // is closed.
        function test_right_click_stays_on_the_dropdown() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            const actions = find(od, it => it.menuOpen !== undefined && it.popupForTest !== undefined)
            verify(actions, "OneDrive's file menu")
            let cardTitle = null
            tryVerify(() => !!(cardTitle = find(od, it => it.visible && it.text === "Team budget")), 2000, "For you card title drawn")
            const s = openSuggestions("budget", fileSuggestions(6))
            const pt = overlapPoint(s, cardTitle)
            verify(pt !== null, "the dropdown lies over the For you card")
            mouseClick(root, pt.x, pt.y, Qt.RightButton)
            verify(!actions.menuOpen, "a right-click on the dropdown opens no card menu")
            verify(s.visible, "a right-click on the dropdown leaves it open")
            closeSuggestions(s)
            mouseClick(root, pt.x, pt.y, Qt.RightButton)
            tryVerify(() => actions.menuOpen, 1000, "without the dropdown a right-click there opens the card's menu")
        }

        function test_hover_stays_on_the_dropdown() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            let openBtn = null
            tryVerify(() => !!(openBtn = find(od, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name === "Open")), 2000, "For you card's Open button drawn")
            const plain = String(openBtn.color)
            let s = null, pt = null
            // Six suggestions: a row lies over the button; two: the empty
            // band under the list does.
            for (const n of [6, 2]) {
                s = openSuggestions("budget", fileSuggestions(n))
                pt = overlapPoint(s, openBtn)
                verify(pt !== null, "the dropdown lies over the card's Open button")
                mouseMove(root, pt.x - 2, pt.y)
                mouseMove(root, pt.x, pt.y)
                wait(100)
                compare(String(openBtn.color), plain, "the dropdown keeps the hover from the Open button, " + n + " suggestions")
            }
            closeSuggestions(s)
            mouseMove(root, pt.x - 2, pt.y)
            mouseMove(root, pt.x, pt.y)
            tryVerify(() => String(openBtn.color) !== plain, 1000, "without the dropdown the Open button shows the hover")
        }

        function test_wheel_stays_on_the_dropdown() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            const home = od.homeScrollForTest(0)
            verify(home.h > home.view + 200, "OneDrive Home can scroll")
            const homeFlick = find(od, it => it.visible && it.contentHeight === home.h && it.height === home.view)
            verify(homeFlick, "Home page flickable")
            // Two suggestions: the dropdown's own list has nothing to scroll.
            const s = openSuggestions("sync", fileSuggestions(2))
            const pt = overlapPoint(s, homeFlick)
            verify(pt !== null, "the dropdown lies over Home")
            mouseWheel(root, pt.x, pt.y, 0, -240)
            wait(300)
            compare(homeFlick.contentY, 0, "the wheel on the dropdown doesn't scroll Home")
            closeSuggestions(s)
            mouseWheel(root, pt.x, pt.y, 0, -240)
            tryVerify(() => homeFlick.contentY > 0, 1000, "without the dropdown the wheel there scrolls Home")
        }

        // AC #2: Over the chat list: mouse press+release, touch, dead-space
        // click and right-click on the dropdown do not select a chat row or
        // open its menu underneath.
        function test_chat_list_click_through() {
            root.width = 960
            bar.width = 960
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChatList.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const chats = []
            for (let i = 1; i <= 12; ++i)
                chats.push({ id: "19:c" + i + "@thread.v2", name: "Chat " + i, title: "Chat " + i, kind: "group", time: "2026-12-23T10:00:00Z", preview: "Hi " + i })
            const cl = createTemporaryObject(c, host, { x: 68, y: 0, width: 320, height: host.height, chats: chats })
            verify(cl)
            waitForRendering(cl)
            const pickedChats = createTemporaryObject(spyComponent, root, { target: cl, signalName: "chatSelected" })
            tryVerify(() => !!cl.rowsForTest["19:c1@thread.v2"], 2000, "chat rows drawn")

            function findOverlappingChatRow(s) {
                const rows = suggestionRows(s)
                for (const id of Object.keys(cl.rowsForTest)) {
                    if (!id.startsWith("19:c")) continue
                    const cr = cl.rowsForTest[id]
                    if (!cr || !cr.visible) continue
                    for (const r of rows) {
                        const p = overlapVisibleRow(s, r, cr)
                        if (p) return { row: r, chatRow: cr, pt: p }
                    }
                }
                return null
            }

            // Mouse press + release over a chat row.
            let s = openSuggestions("sync", fileSuggestions(6))
            let hit = findOverlappingChatRow(s)
            verify(hit !== null, "a suggestion row lies over a chat list row")
            filesBackend.mockCalls = []
            pickedChats.clear()
            mousePress(root, hit.pt.x, hit.pt.y, Qt.LeftButton)
            mouseRelease(root, hit.pt.x, hit.pt.y, Qt.LeftButton)
            tryCompare(s, "visible", false, 1000)
            compare(openedFileUrls(), [hit.row.it.url], "only the suggestion opened")
            compare(pickedChats.count, 0, "chat row underneath was not selected by mouse click")

            // Touch over a chat row (on Press Enter footer outside Flickable).
            let touchPt = null
            for (let count = 2; count <= 8 && !touchPt; ++count) {
                s = openSuggestions("sync", fileSuggestions(count))
                const enterBtn = find(s, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name.indexOf("Enter") >= 0)
                if (!enterBtn) continue
                for (const id of Object.keys(cl.rowsForTest)) {
                    if (!id.startsWith("19:c")) continue
                    const cr = cl.rowsForTest[id]
                    if (!cr || !cr.visible) continue
                    const p = overlapPoint(enterBtn, cr)
                    if (p) { touchPt = p; break }
                }
            }
            verify(touchPt !== null, "Press Enter footer lies over a chat row")
            pickedChats.clear()
            const te = touchEvent(root)
            te.press(0, root, touchPt.x, touchPt.y).commit()
            te.release(0, root, touchPt.x, touchPt.y).commit()
            tryCompare(s, "visible", false, 1000)
            compare(pickedChats.count, 0, "chat row underneath was not selected by touch on footer")

            // Right-click over a chat row; without the dropdown it opens the
            // row's menu there.
            s = openSuggestions("sync", fileSuggestions(6))
            hit = findOverlappingChatRow(s)
            verify(hit !== null)
            const rowMenu = hit.chatRow.menu()
            mouseClick(root, hit.pt.x, hit.pt.y, Qt.RightButton)
            verify(!rowMenu.opened, "right-clicking dropdown over chat row opens no chat menu")
            closeSuggestions(s)
            mouseClick(root, hit.pt.x, hit.pt.y, Qt.RightButton)
            tryVerify(() => rowMenu.opened, 1000, "without the dropdown a right-click there opens the chat's menu")
            rowMenu.close()
        }

        // AC #2: Over a chat (Conversation): clicking/touching the dropdown
        // over header tabs or a clickable message file card triggers only the
        // dropdown, never the tab or message underneath.
        function test_conversation_click_through() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const msgs = []
            for (let i = 1; i <= 12; ++i) {
                msgs.push({
                    id: "17979000000" + (i < 10 ? "0" + i : i),
                    kind: "message",
                    text: "See attached " + i,
                    html: "<p>See attached " + i + "</p>",
                    sender: "OST Test 2",
                    sender_mri: "8:orgid:b",
                    mine: false,
                    time: "2026-12-20T10:00:" + (i < 10 ? "0" + i : i) + ".000Z",
                    reactions: [],
                    cards: [],
                    files: [{ name: "ChatSpec " + i + ".docx", url: "https://example.invalid/chat-spec-" + i + ".docx", id: "cf" + i, file_type: "docx" }]
                })
            }
            const conv = createTemporaryObject(c, host, {
                x: 388, y: 0, width: host.width - 388, height: host.height,
                chatId: "19:open@thread.v2", chatName: "Release chat", isGroup: true, messages: msgs
            })
            verify(conv)
            waitForRendering(conv)

            // 1. Scope pills / dropdown top over a conversation header tab ("Shared").
            let sharedTab = null
            tryVerify(() => !!(sharedTab = find(conv, it => it.visible && it.objectName === "conversationTab_Shared")), 2000, "Shared header tab")
            let s = openSuggestions("sync", fileSuggestions(6))
            const tabPt = overlapPoint(s, sharedTab)
            verify(tabPt !== null, "dropdown overlaps Conversation's Shared tab")
            mousePress(root, tabPt.x, tabPt.y, Qt.LeftButton)
            mouseRelease(root, tabPt.x, tabPt.y, Qt.LeftButton)
            compare(conv.tab, "", "clicking dropdown over Shared tab did not switch Conversation's tab")

            // Touch over the Shared tab under the dropdown.
            s = openSuggestions("sync", fileSuggestions(6))
            const te = touchEvent(root)
            te.press(0, root, tabPt.x, tabPt.y).commit()
            te.release(0, root, tabPt.x, tabPt.y).commit()
            compare(conv.tab, "", "touching dropdown over Shared tab did not switch Conversation's tab")

            // 2. Suggestion row over a clickable message FileCard in Conversation.
            let fileCards = []
            tryVerify(() => {
                fileCards = findAll(conv, it => it.visible && it.text !== undefined && String(it.text).indexOf("ChatSpec ") === 0)
                return fileCards.length > 0
            }, 2000, "ChatSpec file cards drawn")
            s = openSuggestions("sync", fileSuggestions(8))
            const rows = suggestionRows(s)
            let hitRow = null, pt = null
            for (const fc of fileCards) {
                for (const r of rows) {
                    const p = overlapVisibleRow(s, r, fc)
                    if (p) { hitRow = r; pt = p; break }
                }
                if (pt) break
            }
            verify(pt !== null, "a visible suggestion row lies over a Conversation message FileCard")
            filesBackend.mockCalls = []
            backend.mockCalls = []
            mousePress(root, pt.x, pt.y, Qt.LeftButton)
            mouseRelease(root, pt.x, pt.y, Qt.LeftButton)
            tryCompare(s, "visible", false, 1000)
            compare(openedFileUrls(), [hitRow.it.url], "clicking suggestion over chat file card opens only the suggestion")
            compare(backend.mockCalls.filter(x => x[0] === "openExternal"), [], "chat file card under suggestion did not open")
        }

        // Verify the fix at SearchSuggest keeps its own controls working:
        // scope pills keep search focused, secondary row action ("Copy link")
        // fires only the action without activating the row or content beneath,
        // and dragging in a scrollable suggestion list still scrolls it.
        function test_search_suggest_controls_still_work() {
            const od = mountOneDrive({ view: "recent", for_you: forYouCardData(), items: homeFiles() })
            let cardTitle = null
            tryVerify(() => !!(cardTitle = find(od, it => it.visible && it.text === "Team budget")), 2000)

            // Scope pill click updates the box and keeps focus without clicking through.
            let s = openSuggestions("budget", fileSuggestions(4))
            const filesPill = find(s, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name === "Files")
            verify(filesPill, "Files scope pill")
            const pp = rectInRoot(filesPill)
            filesBackend.mockCalls = []
            mouseClick(root, pp.x + pp.w / 2, pp.y + pp.h / 2, Qt.LeftButton)
            verify(bar.boxForTest().indexOf("is:Files") >= 0, "Files pill added is:Files: " + bar.boxForTest())
            verify(bar.searchFieldItem.activeFocus, "search field stayed focused after pill click")
            compare(openedFileUrls(), [], "pill click opened nothing underneath")

            // Secondary row action ("Copy link") copies only, doesn't open the
            // suggestion row or the card beneath.
            s = openSuggestions("budget", fileSuggestions(4))
            const rows = suggestionRows(s)
            verify(rows.length > 0)
            const r0 = rows[0]
            const r0r = rectInRoot(r0)
            mouseMove(root, r0r.x + 40, r0r.y + r0r.h / 2)
            let copyBtn = null
            tryVerify(() => !!(copyBtn = find(r0, it => it.visible && it.Accessible.role === Accessible.Button && it.Accessible.name === "Copy link")), 2000, "Copy link button on hovered row")
            const cp = rectInRoot(copyBtn)
            backend.mockCalls = []
            filesBackend.mockCalls = []
            mouseClick(root, cp.x + cp.w / 2, cp.y + cp.h / 2, Qt.LeftButton)
            compare(backend.mockCalls.filter(c => c[0] === "copyText").map(c => c[1]), [r0.it.url], "Copy link copied the suggestion URL")
            compare(openedFileUrls(), [], "Copy link opened neither the suggestion nor the card beneath")

            // Dragging inside a scrollable SearchSuggest still scrolls its list.
            s = openSuggestions("budget", fileSuggestions(20))
            const flick = find(s, it => it.visible && it.contentHeight !== undefined && it.contentHeight > it.height && it.height > 100)
            verify(flick, "scrollable suggestions list")
            const y0 = flick.contentY
            const fr = rectInRoot(flick)
            filesBackend.mockCalls = []
            mousePress(root, fr.x + fr.w / 2, fr.y + fr.h - 40, Qt.LeftButton)
            for (let dy = 10; dy <= 160; dy += 10)
                mouseMove(root, fr.x + fr.w / 2, fr.y + fr.h - 40 - dy)
            mouseRelease(root, fr.x + fr.w / 2, fr.y + fr.h - 200, Qt.LeftButton)
            verify(flick.contentY > y0 + 20, "dragging scrolled the suggestions list: " + y0 + " -> " + flick.contentY)
            compare(openedFileUrls(), [], "dragging to scroll opened neither a suggestion nor a card")

            // The same with a finger.
            flick.contentY = 0
            const tx = fr.x + fr.w / 2, ty = fr.y + fr.h - 40
            const te = touchEvent(root)
            te.press(0, root, tx, ty).commit()
            for (let dy = 10; dy <= 160; dy += 10)
                te.move(0, root, tx, ty - dy).commit()
            te.release(0, root, tx, ty - 160).commit()
            verify(flick.contentY > 20, "a finger scrolled the suggestions list: " + flick.contentY)
            compare(openedFileUrls(), [], "a finger's drag opened neither a suggestion nor a card")
        }

        // A click outside the dropdown still closes it.
        function test_click_outside_closes() {
            const s = openSuggestions("budget", fileSuggestions(4))
            verify(!overlapRects(rectInRoot(s), rectInRoot(elsewhere)), "the other field lies outside the dropdown")
            mouseClick(elsewhere)
            tryCompare(s, "visible", false, 1000, "dropdown closes on a click outside")
        }
    }
}
