// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The Store by keyboard (StoreView.qml, TASK-0857): the header's tabs are one
// Tab stop with their menus, its two buttons another; each collection's See
// all and its cards one each, the arrows from card to card; a page's Back goes
// to the See all it came from; the filter, its pills, the devices and Manage
// your apps. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1300
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ appPicture: "", picture: "", cardImage: "" }) }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: "" }) }
    AppHostBackend { id: appHostBackend }
    ChatBackend { id: chatBackend }
    // Main.qml's chat list, which the Store's dialogs read.
    QtObject { id: chatStore; property var list: [] }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
        Backends.chat = chatBackend
        made.active = true
    }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1300; height: 800
        sourceComponent: Ost.StoreView {}
    }
    Rectangle { id: after; objectName: "after"; y: 860; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "StoreKeys"
        scene: top
        readonly property var v: made.item

        function app(id, features) { return { id: id, name: id, short: "", icon: "", count: 0, features: features || [] } }
        function apps(letter, n, features) { return Array.from({ length: n }, (_, i) => app(letter + i, features)) }
        /// A card's name.
        function card(id) { return id + ". " }
        function asked(op) { return appHostBackend.mockCalls.filter(c => c[0] === op).map(c => c[1]) }
        function requested(op) { return appHostBackend.mockCalls.filter(c => c[0] === "storeRequest" && c[1] === op) }
        function init() {
            guard()
            theme.highContrast = false
            made.active = false
            appHostBackend.storePageJson = ""
            appHostBackend.storeSearchJson = ""
            made.active = true
            before.forceActiveFocus()
            v.reply = {
                feed: [{ id: "f1", title: "First", apps: apps("A", 5) }, { id: "f2", title: "Second", apps: apps("B", 9) }],
                featured: [[{ id: "top", title: "Top picks" }], [{ id: "new", title: "New this week" }, { id: "org", title: "Built for your org" }]],
                categories: [{ id: "prod", title: "Productivity" }]
            }
            waitForRendering(v)
            appHostBackend.mockCalls = []
        }
        /// Tab, over the header and the search box, to the first collection.
        function toFeed() {
            tabs(["Home", "Your agents and apps"])
            keyClick(Qt.Key_Tab)
            onStop("Search agents and apps")
            tabs(["See all First"])
        }
        /// The page a See all or a menu opens, come in.
        function page(id, more) { appHostBackend.storePageJson = JSON.stringify(Object.assign({ id: id, title: id }, more)); waitForRendering(v) }
        function seen() { const y = focused().mapToItem(v, 0, 0).y; return y >= 60 && y + focused().height <= v.height }

        function test_tab_order() {
            toFeed()
            tabs([card("A0"), "See all Second", card("B0")])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on(card("B0"))
        }

        function test_the_cards_arrows_and_enter() {
            toFeed()
            tabs([card("A0")])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            on(card("A2"))
            keyClick(Qt.Key_Down)
            on(card("A4"), "a short last row: its last card")
            keyClick(Qt.Key_Up)
            on(card("A1"))
            tabs(["See all Second", card("B0")])
            keyClick(Qt.Key_End)
            on(card("B8"))
            verify(seen(), "scrolled to")
            keyClick(Qt.Key_Return)
            compare(asked("appDetailsLoad"), ["B8"], "its details, once")
            keyClick(Qt.Key_Escape)
            on(card("B8"), "the details closed")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on(card("A1"), "back on the card left")
        }

        function test_see_all_and_back() {
            toFeed()
            tabs([card("A0"), "See all Second"])
            keyClick(Qt.Key_Return)
            compare(asked("storePageLoad"), ["f2"])
            on("Back")
            page("f2", { apps: apps("C", 20, ["Free"]) })
            tabs(["Filter (0), 0 filter applied", card("C0")])
            keyClick(Qt.Key_End)
            on(card("C19"))
            verify(seen(), "scrolled to")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("Back")
            verify(seen())
            keyClick(Qt.Key_Space)
            compare(v.page, "")
            on("See all Second", "back where it was opened")
            verify(seen())
        }

        function test_a_groups_page_and_its_see_all() {
            toFeed()
            keyClick(Qt.Key_Return)
            on("Back")
            page("f1", { sections: [{ id: "s1", title: "Sub", apps: apps("D", 2) }] })
            tabs(["See all Sub"])
            keyClick(Qt.Key_Space)
            on("Back")
            compare(v.page, "s1")
            keyClick(Qt.Key_Return)
            on("See all First")
        }

        function test_the_header_and_its_menus() {
            tabs(["Home"])
            keyClick(Qt.Key_Right)
            on("Featured")
            compare(v.tab, "home", "the arrows only move")
            keyClick(Qt.Key_Return)
            on("Top picks", "the menu, on its first entry")
            keyClick(Qt.Key_Down)
            on("New this week", "over the groups' line")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            on("Built for your org", "round")
            keyClick(Qt.Key_Escape)
            on("Featured")
            keyClick(Qt.Key_Space)
            on("Top picks")
            keyClick(Qt.Key_Tab)
            on("Featured", "Tab closes it")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            compare(asked("storePageLoad"), ["org"])
            compare(v.tab, "featured")
            on("Featured")
            keyClick(Qt.Key_Tab)
            onStop("Store Search")
            tabs(["Your agents and apps", "Back"])
            keyClick(Qt.Key_Return)
            on("Home", "opened by a menu: the header")
            keyClick(Qt.Key_End)
            on("Devices")
            keyClick(Qt.Key_Return)
            on("Featured", "the devices' first")
            keyClick(Qt.Key_Escape)
            on("Devices")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Return)
            compare(v.tab, "home")
        }

        function test_your_agents_and_apps() {
            tabs(["Home", "Your agents and apps"])
            keyClick(Qt.Key_Return)
            compare(v.page, "yours")
            compare(requested("manageApps").length, 1)
            appHostBackend.storeReply(v.yoursCall, JSON.stringify({ apps: ["Y0", "Y1"].map(id => ({ id: id, name: id, personal: true, source: id === "Y0" ? "you" : "org" })) }))
            waitForRendering(v)
            tabs(["Back", "Added by you"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            on("Added by your org")
            compare(v.yourChip, "", "the arrows only move")
            keyClick(Qt.Key_Space)
            compare(v.yourChip, "org")
            compare(focused().Accessible.checked, true)
            tabs([card("Y1")])
            keyClick(Qt.Key_Backtab)
            on("Added by your org")
            keyClick(Qt.Key_Return)
            compare(v.yourChip, "")
        }

        function test_the_filter_and_its_pills() {
            toFeed()
            keyClick(Qt.Key_Return)
            page("f1", { apps: [app("E0", ["Free", "Bot"]), app("E1", ["Paid"]), app("E2", ["Bot"])] })
            tabs(["Filter (0), 0 filter applied"])
            keyClick(Qt.Key_Return)
            on("Pricing checkbox, press spacebar to select all.")
            keyClick(Qt.Key_Down)
            on("Free to add")
            keyClick(Qt.Key_Space)
            compare(v.picked, ["Free"])
            on("Free to add")
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_End)
            on("Bot", "the other column's last")
            keyClick(Qt.Key_Return)
            compare(v.picked, ["Free", "Bot"])
            tabs(["Clear"])
            tabs(["Bot"])
            keyClick(Qt.Key_Escape)
            on("Filter (2), 2 filters applied")
            const pill = n => "Applied filter, " + n + ", button, use backspace to remove the filter"
            keyClick(Qt.Key_Backtab)
            on(pill("Free to add"))
            keyClick(Qt.Key_Right)
            on(pill("Bot"))
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Backspace)
            compare(v.picked, ["Bot"])
            on(pill("Bot"), "the next one")
            keyClick(Qt.Key_Return)
            compare(v.picked, [])
            on("Filter (0), 0 filter applied", "none left")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Space)
            compare(v.picked, ["Free", "Paid"], "a group's title takes all of it")
            tabs(["Clear"])
            keyClick(Qt.Key_Return)
            compare(v.picked, [])
            on("Clear", "off now, it keeps the focus")
        }

        function test_typing_goes_on_in_the_headers_box() {
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Tab)
            onStop("Search agents and apps")
            for (const c of "pol") keyClick(c)
            tryCompare(v, "page", "search")
            onStop("Store Search")
            compare(focused().text, "pol")
            keyClick(Qt.Key_L)
            compare(v.query, "poll")
            tryVerify(() => asked("storeSearch").indexOf("poll") >= 0)
            appHostBackend.storeSearchJson = JSON.stringify({ query: "poll", results: apps("R", 3) })
            waitForRendering(v)
            tabs(["Your agents and apps", "Back", "Filter (0), 0 filter applied", card("R0")])
            keyClick(Qt.Key_Right)
            appHostBackend.storeSearchJson = JSON.stringify({ query: "poll", results: [app("R1")] })
            on(card("R1"), "with its app")
            appHostBackend.storeSearchJson = JSON.stringify({ query: "poll", results: [] })
            on("Back", "none left")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            onStop("Store Search")
            keyClick(Qt.Key_Escape)
            tryCompare(v, "page", "")
            onStop("Search agents and apps", "home again, in its box")
        }

        function test_the_devices() {
            tabs(["Home"])
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.devicePage, "headsets")
            const device = i => ({ id: i, name: "D" + i, maker: "M", price_text: "$1", price: 1, short: "", image: "" })
            appHostBackend.storeReply(v.deviceCall, JSON.stringify({ key: "headsets", title: "Headsets", devices: Array.from({ length: 40 }, (_, i) => device(i)) }))
            waitForRendering(v)
            on("Devices")
            keyClick(Qt.Key_Tab)
            onStop("Store Search")
            const tile = i => "D" + i + ", M, $1"
            tabs(["Your agents and apps", "USA", "Cart with total item quantity 0", "Back", "Filter (0), 0 filter applied", tile(0)])
            keyClick(Qt.Key_Down)
            on(tile(4), "four to a row")
            keyClick(Qt.Key_End)
            on(tile(23), "the last shown")
            tryCompare(v, "deviceShown", 48, 1000, "and more come")
            on(tile(23), "with its device")
            verify(seen(), "in sight")
            keyClick(Qt.Key_Right)
            on(tile(24))
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            on("App features checkbox, press spacebar to select all.")
            keyClick(Qt.Key_Escape)
            on("Filter (0), 0 filter applied")
            keyClick(Qt.Key_Backtab)
            on("Back")
            keyClick(Qt.Key_Return)
            compare(v.devicePage, "")
            on("Home")
        }

        // High contrast fills a button, a chip and a device under the mouse
        // with #1AEBFF, where their icons and texts were white (1.5 to 1,
        // TASK-1280).
        function test_icons_and_texts_under_the_mouse_in_high_contrast() {
            theme.highContrast = true
            const faint = []
            const look = name => {
                const it = named(v, name)[0]
                verify(it, name + " shows")
                mouseMove(it, 10, it.height / 2)
                wait(30)
                for (const ink of faintInk(it)) faint.push(name + ": " + ink)
            }
            look("Your agents and apps")
            look("Manage your apps")
            tabs(["Home", "Your agents and apps"])
            keyClick(Qt.Key_Return)
            appHostBackend.storeReply(v.yoursCall, JSON.stringify({ apps: [{ id: "Y0", name: "Y0", personal: true, source: "you" }] }))
            waitForRendering(v)
            look("Back")
            look("Added by you")
            v.openPage("f1")
            page("f1", { apps: [app("E0", ["Free", "Bot"]), app("E1", ["Paid"])] })
            look("Filter (0), 0 filter applied")
            v.openDevices("headsets")
            appHostBackend.storeReply(v.deviceCall, JSON.stringify({ key: "headsets", title: "Headsets", devices: [{ id: 0, name: "D0", maker: "M", price_text: "$1", price: 1, short: "Good", image: "" }] }))
            waitForRendering(v)
            look("Back")
            look("Filter (0), 0 filter applied")
            look("D0, M, $1")
            compare(faint, [], "under 3 to 1")
        }

        function test_manage_your_apps_and_back() {
            tabs(["Home", "Your agents and apps"])
            keyClick(Qt.Key_Right)
            on("Manage your apps")
            keyClick(Qt.Key_Return)
            compare(v.manageForTest().visible, true)
            on("Back")
            for (let i = 0; i < 5; i++) keyClick(Qt.Key_Tab)
            onStop("after", "nothing of the Store under it")
            keyClick(Qt.Key_Backtab)
            onStop("Find by name")
            for (let i = 0; i < 4; i++) keyClick(Qt.Key_Backtab)
            on("Back")
            keyClick(Qt.Key_Return)
            compare(v.manageForTest().visible, false)
            on("Manage your apps", "back where it was opened")
        }

        // The home's search box, half of it scrolled away: the page follows
        // the keyboard, not the mouse.
        function test_a_press_on_the_half_hidden_search_box() {
            toFeed()
            keyClick(Qt.Key_Backtab)
            const box = focused()
            let page = box
            while (page.contentY === undefined) page = page.parent
            before.forceActiveFocus()
            // (A whole pixel, as Qt's Flickable goes to one on a press.)
            const half = Math.round(box.mapToItem(page.contentItem, 0, box.height / 2).y)
            page.contentY = half
            mouseClick(box, 40, box.height - 4)
            onStop("Search agents and apps")
            compare(page.contentY, half, "it stays put under the pointer")
            tabs(["See all First"])
            keyClick(Qt.Key_Backtab)
            verify(seen(), "the keyboard brings it into sight")
        }

        function test_the_mouse_takes_no_focus() {
            const link = named(v, "See all First")[0]
            mouseClick(link)
            compare(v.page, "f1")
            onStop("before")
            const back = named(v, "Back")[0]
            mouseClick(back)
            compare(v.page, "")
            onStop("before")
            mouseClick(named(v, "Featured")[0])
            onStop("before")
            v.closeMenuForTest()
        }
    }
}
