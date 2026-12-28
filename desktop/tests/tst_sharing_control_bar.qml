// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Sharing control bar's menus draw their real rows (its delegates are
// Bound, TASK-0782): Layout's four modes in Teams' order with the current
// one checked, a mode's tap choosing it; Give control's people who can take
// control, a person's tap giving it to them; and its Dragger (an inline
// component given the bar as its host) moving the bar. On KWin the menus open
// in a window of their own that is gone once the menu is (TASK-1148).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 200

    Ost.Theme { id: theme }
    // The bar prepares and places its window through Backends.call: the
    // stand-in registry's member is this test's, set before the bar is made
    // (its Component.onCompleted reads it).
    CallBackend { id: callBackend }
    // Give control's rows draw Avatars, which read Main's `backend` by name.
    Backend { id: backend }

    // The call window's state and actions the bar reads.
    QtObject {
        id: fakeCall
        property var presentingState: ({ mode: "ContentOnly", optimize: false, control: { controllable: ["8:orgid:ann", "8:orgid:ben"], state: "" } })
        property var roster: [{ id: "8:orgid:ann", name: "Ann Lee" }, { id: "8:orgid:ben", name: "Ben Ito" }]
        property bool cameraOn: true
        property bool canVideo: true
        property bool hasAudio: true
        property bool muted: true
        property bool shareIncludeSound: false
        property bool annotating: false
        property bool annotationBusy: false
        property bool annotationFailedNotice: false
        property string controlAlert: ""
        property int seconds: 5
        property var modes: []
        property var gave: null
        property string sidePane: ""
        property int micClicks: 0
        property bool answeredMeeting: false
        function clock(s) { return "00:05" }
        function setPresenterMode(k) { modes = modes.concat([k]) }
        function screenControl(action, id) { gave = [action, id] }
        function pressMic(fromBar) { micClicks++ }
        function toggleCamera() {}
        function setShareOptimize(on) {}
        function showSidePane(which) { sidePane = which }
        function toggleAnnotation() {}
        function toggleShare() {}
    }

    property var bar: null
    Component { id: barMaker; Ost.SharingControlBar { call: fakeCall; pinned: true } }
    // As on KWin: the native side (WindowTool's stand-in) makes the menus' surface.
    Component { id: kwinBarMaker; Ost.SharingControlBar { call: fakeCall; pinned: true; menuWindowTool.mockReturns: ({ layerMenuPrepare: true }) } }
    Component { id: otherWindowMaker; Window { width: 200; height: 120 } }

    TestCase {
        name: "SharingControlBar"
        when: windowShown

        function find(item, pred, out) {
            if (pred(item)) out.push(item)
            for (let i = 0; i < item.children.length; i++) find(item.children[i], pred, out)
            return out
        }
        // A menu's rows, once its column has placed them (a click before
        // that lands on whatever row is still at the top).
        function rows(pred, win) {
            let r = []
            tryVerify(() => { r = find((win || root.bar).contentItem, pred, []); return r.length > 0 })
            tryVerify(() => !isPolishScheduled(r[0].parent))
            for (let i = 1; i < r.length; i++) verify(r[i].y > r[i - 1].y, "row " + i + " below row " + (i - 1))
            return r
        }
        function initTestCase() {
            Backends.core = backend
            Backends.call = callBackend
            root.bar = barMaker.createObject(root)
            tryCompare(root.bar, "visible", true)
        }

        function test_layout_rows() {
            root.bar.openLayoutMenuForTest()
            const r = rows(it => it.modelData !== undefined && it.modelData.key !== undefined)
            compare(r.map(x => x.modelData.label), ["Content only", "Standout", "Side-by-side", "Reporter"])
            const checked = r.filter(x => find(x, c => c.name === "view-check-16" && c.visible, []).length > 0)
            compare(checked.map(x => x.modelData.key), ["ContentOnly"])
            mouseClick(r[1])
            tryCompare(fakeCall, "modes", ["Weatherperson"])
        }

        function test_give_control_rows() {
            const give = find(root.bar.contentItem, it => it.icon === "scb-give-control" && it.label === "Give control", [])
            compare(give.length, 1)
            verify(give[0].enabled, "people can take control")
            mouseClick(give[0])
            const r = rows(it => it.modelData !== undefined && it.modelData.name !== undefined && it.modelData.key === undefined)
            compare(r.map(x => x.modelData.name), ["Ann Lee", "Ben Ito"])
            mouseClick(r[1])
            tryCompare(fakeCall, "gave", ["give", "8:orgid:ben"])
        }

        // Mic and Camera are named by their action, as on the call bar
        // (TASK-1186); their visible labels stay "Mic" and "Camera", and
        // the others keep their label as their name.
        function barItem(label) {
            const b = find(root.bar.contentItem, it => it.label === label && it.icon !== undefined, [])
            compare(b.length, 1, label)
            return b[0]
        }
        function test_mic_and_camera_named_by_their_action() {
            const mic = barItem("Mic"), cam = barItem("Camera")
            fakeCall.hasAudio = true; fakeCall.muted = true; fakeCall.cameraOn = true
            compare(mic.Accessible.name, "Unmute mic")
            compare(mic.Accessible.description, "")
            compare(cam.Accessible.name, "Turn camera off")
            fakeCall.muted = false
            compare(mic.Accessible.name, "Mute mic")
            fakeCall.hasAudio = false
            compare(mic.Accessible.name, "Turn audio on")
            fakeCall.cameraOn = false
            compare(cam.Accessible.name, "Turn camera on")
            fakeCall.canVideo = false
            verify(!cam.enabled, "no video: disabled")
            compare(cam.Accessible.name, "Turn camera on")
            fakeCall.canVideo = true; fakeCall.cameraOn = true; fakeCall.hasAudio = true; fakeCall.muted = true
        }
        // A meeting that called us in takes a plain screen or window share:
        // no presenter layouts, no annotation (Codex on #1131).
        function test_an_answered_meeting_has_no_layout_or_annotate() {
            const layout = barItem("Layout"), annotate = barItem("Annotate")
            verify(layout.visible && annotate.visible)
            fakeCall.answeredMeeting = true
            verify(!layout.visible && !annotate.visible)
            verify(barItem("Give control").visible && barItem("Stop sharing").visible)
            fakeCall.answeredMeeting = false
            verify(layout.visible && annotate.visible)
        }
        function test_others_keep_their_label() {
            const give = barItem("Give control")
            compare(give.Accessible.name, "Give control")
        }

        function test_the_dragger_moves_the_bar() {
            const d = find(root.bar.contentItem, it => it.leftRadius === true && it.visible, [])
            compare(d.length, 1)
            compare(root.bar.dragX, -1)
            mouseDrag(d[0], d[0].width / 2, d[0].height / 2, 40, 0)
            tryVerify(() => root.bar.dragX >= 0, 2000, "dragged")
        }

        // Annotate's board couldn't load (TASK-1151): Teams' content error
        // hangs under the bar, where Annotate was pressed, the bar expanded
        // and its window taller, until dismissed.
        function texts(item, out) {
            if (!item || item.visible === false) return out
            if (typeof item.text === "string" && item.text !== "") out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }
        function test_annotates_error_hangs_under_the_bar() {
            root.bar.expanded = false
            const before = root.bar.height
            verify(texts(root.bar.contentItem, []).indexOf("Can’t display content") < 0)
            fakeCall.annotationFailedNotice = true
            verify(root.bar.expanded, "expanded to show it")
            const shown = texts(root.bar.contentItem, [])
            verify(shown.indexOf("Can’t display content") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("There was a problem displaying the content.") >= 0)
            verify(root.bar.height >= 56 + 41, "the window grows under the bar: " + root.bar.height)
            const dismiss = find(root.bar.contentItem, it => it.visible && it.Accessible && it.Accessible.name === "Dismiss", [])
            verify(dismiss.length > 0, "its Dismiss")
            mouseClick(dismiss[dismiss.length - 1])
            tryCompare(fakeCall, "annotationFailedNotice", false)
            compare(root.bar.height, 56)
            verify(before <= 56)
        }

        function cleanup() {
            root.bar.dragX = -1; root.bar.dragY = -1
            callBackend.mockReturns = {}; fakeCall.modes = []; fakeCall.gave = null; fakeCall.sidePane = ""
        }
        // Dragged, it stays on its screen: dragX and dragY count from that
        // screen's corner. On a second screen it jumped to the first. (CI
        // has one screen, so the bar is asked about another.)
        function test_the_dragged_bar_stays_on_its_screen() {
            const b = root.bar, two = { virtualX: 1280, virtualY: -200, width: 1024, height: 576 }
            b.expanded = true
            b.dragX = -1; b.dragY = -1
            compare(b.placeOn(two), Qt.point(1280 + (1024 - b.width) / 2, -192))
            b.dragX = 33; b.dragY = 120
            compare(b.placeOn(two), Qt.point(1313, -80))
            compare([b.x, b.y], [b.screen.virtualX + 33, b.screen.virtualY + 120])
        }

        // ---- KWin: the menus' own window (TASK-1148) ----
        // KWin leaves the keyboard with a surface that asks for none, and
        // gives it back once the surface is gone: so the bar's own window
        // never holds a menu there, and the menus' window hides with its menu.
        function kwinBar() {
            callBackend.mockReturns = { prepareSharingBar: true }
            const b = createTemporaryObject(kwinBarMaker, root)
            verify(b)
            tryCompare(b, "visible", true)
            compare(b.separateMenu, true)
            compare(b.menuWindow.visible, false)
            return b
        }
        function buttonOf(b, label) {
            const f = find(b.contentItem, it => it.label === label && it.icon !== undefined, [])
            compare(f.length, 1, label)
            return f[0]
        }
        // Open `label`'s menu as KWin would show it: the window has the keyboard.
        function openIn(b, label) {
            mouseClick(buttonOf(b, label))
            tryCompare(b.menuWindow, "visible", true)
            compare(b.height, 56, "the bar's own window doesn't grow")
            b.menuWindow.requestActivate()
            tryCompare(b.menuWindow, "active", true)
        }
        function placed(b) { return b.menuWindowTool.mockCalls.filter(c => c[0] === "layerPlace") }

        function test_kwin_menu_window_is_the_layer_shells() {
            const b = kwinBar(), w = b.menuWindow
            compare(b.menuWindowTool.mockCalls[0], ["layerMenuPrepare", "ost-sharing-control-bar-menu"])
            compare(w.transientParent, null, "a surface of its own")
        }
        // Qt puts a window that shows on the screen its position is on,
        // whichever `screen` says: with the bar on a second screen the menu
        // came up on the first. (CI has one screen: there the place counts.)
        function test_kwin_menu_window_is_on_the_bars_screen() {
            const b = kwinBar(), w = b.menuWindow
            const last = Qt.application.screens[Qt.application.screens.length - 1]
            b.visible = false
            b.screen = last
            b.visible = true
            openIn(b, "Layout")
            compare([w.screen.name, w.x, w.y], [last.name, b.x, b.y + 46])
            verify(w.x > 0, "not a window without a place: " + w.x)
            b.closeMenus()
            b.dragX = 33; b.dragY = 60
            tryCompare(w, "x", last.virtualX + 33) // (Qt tells it with the next event)
            openIn(b, "Layout")
            compare([w.screen.name, w.x, w.y], [last.name, last.virtualX + 33, last.virtualY + 106])
        }
        function test_kwin_escape_hides_the_menus_window_data() {
            return [{ tag: "Give control" }, { tag: "Layout" }, { tag: "More" }]
        }
        function test_kwin_escape_hides_the_menus_window(d) {
            const b = kwinBar(), w = b.menuWindow
            openIn(b, d.tag)
            compare(w.title, d.tag, "what a screen reader says")
            keyClick(Qt.Key_Escape)
            tryCompare(w, "visible", false)
            // And again: the window is good for the next menu.
            openIn(b, d.tag)
            keyClick(Qt.Key_Escape)
            tryCompare(w, "visible", false)
        }
        function test_kwin_a_choice_hides_the_menus_window() {
            const b = kwinBar(), w = b.menuWindow
            openIn(b, "Give control")
            const field = find(w.contentItem, it => it.placeholderText === "Give control of your screen to", [])
            compare(field.length, 1)
            mouseClick(field[0])
            for (const k of ["b", "e", "n"]) keyClick(k)
            compare(field[0].text, "ben")
            const people = rows(it => it.modelData !== undefined && it.modelData.name !== undefined && it.modelData.key === undefined, w)
            compare(people.map(x => x.modelData.name), ["Ben Ito"])
            mouseClick(people[0])
            compare(fakeCall.gave, ["give", "8:orgid:ben"])
            tryCompare(w, "visible", false)

            openIn(b, "Layout")
            mouseClick(rows(it => it.modelData !== undefined && it.modelData.key !== undefined, w)[2])
            compare(fakeCall.modes, ["SideBySide"])
            tryCompare(w, "visible", false)

            openIn(b, "More")
            mouseClick(find(w.contentItem, it => it.text === "Chat" && it.visible, [])[0])
            compare(fakeCall.sidePane, "chat")
            tryCompare(w, "visible", false)
        }
        function test_kwin_a_click_elsewhere_hides_the_menus_window() {
            const b = kwinBar(), w = b.menuWindow
            openIn(b, "Give control")
            const other = createTemporaryObject(otherWindowMaker, root)
            other.show()
            other.requestActivate()
            tryCompare(w, "visible", false)
            // The empty part of the menus' window.
            openIn(b, "Give control")
            mouseClick(w.contentItem, 5, w.height - 5)
            tryCompare(w, "visible", false)
            // The bar: another button (which still does its work), the card,
            // and the menu's own button (its click closes the menu).
            openIn(b, "Give control")
            const clicks = fakeCall.micClicks
            mouseClick(buttonOf(b, "Mic"))
            compare(fakeCall.micClicks, clicks + 1)
            tryCompare(w, "visible", false)
            openIn(b, "Layout")
            mouseClick(b.contentItem, 60, 40)
            tryCompare(w, "visible", false)
            openIn(b, "Layout")
            mouseClick(buttonOf(b, "Layout"))
            tryCompare(w, "visible", false)
            wait(50)
            compare(w.visible, false, "not opened again")
            // Another menu's button: that menu, alone.
            openIn(b, "Layout")
            mouseClick(buttonOf(b, "More"))
            tryCompare(w, "title", "More")
            tryCompare(w, "visible", true)
            compare(find(w.contentItem, it => it.modelData !== undefined && it.modelData.key === "ContentOnly" && it.visible, []).length, 0)
            // The bar goes (the share ends): its menu goes too.
            b.visible = false
            tryCompare(w, "visible", false)
        }
        // Under its button, wherever the bar is.
        function test_kwin_menu_stands_under_its_button() {
            const b = kwinBar(), w = b.menuWindow
            for (const [label, isMenu] of [["Give control", it => it.placeholderText !== undefined], ["Layout", it => it.modelData !== undefined && it.modelData.key === "ContentOnly"], ["More", it => it.text === "Chat"]]) {
                openIn(b, label)
                compare(placed(b).pop(), ["layerPlace", 1, 0, 8 + 46, 0, 0], "centred, as the bar")
                compare(w.width, b.width, "so both are centred alike")
                const button = buttonOf(b, label), at = button.mapToItem(null, 0, button.height)
                const inside = find(w.contentItem, isMenu, [])[0].mapToItem(null, 0, 0)
                verify(inside.x > at.x && inside.x < at.x + 40, label + ": " + inside.x + " at " + at.x)
                verify(inside.y + 46 > at.y && inside.y + 46 < at.y + 40, label + ": " + inside.y + " at " + at.y)
                keyClick(Qt.Key_Escape)
                tryCompare(w, "visible", false)
            }
            b.dragX = 33; b.dragY = 120
            openIn(b, "Layout")
            compare(placed(b).pop(), ["layerPlace", 5, 33, 120 + 46, 0, 0], "dragged, as the bar")
        }
        // Everyone who can take control can be seen and clicked, within the screen.
        function test_kwin_menus_window_is_as_tall_as_its_menu() {
            const b = kwinBar(), w = b.menuWindow
            openIn(b, "Layout")
            compare(w.height, 202, "the bar's 248 with a menu")
            openIn(b, "Give control")
            const was = fakeCall.presentingState
            const some = n => Array.from({ length: n }, (x, i) => "8:orgid:p" + i)
            fakeCall.presentingState = { mode: "ContentOnly", optimize: false, control: { controllable: some(5), state: "" } }
            const people = rows(it => it.modelData !== undefined && it.modelData.name !== undefined && it.modelData.key === undefined, w)
            compare(people.length, 5)
            tryVerify(() => people[4].mapToItem(null, 0, 48).y < w.height, 2000, "the last one is in the window")
            fakeCall.presentingState = { mode: "ContentOnly", optimize: false, control: { controllable: some(60), state: "" } }
            tryCompare(w, "height", b.screen.height - 8 - 46)
            fakeCall.presentingState = was
        }
        // sway, Hyprland (a layer shell that isn't KWin's), X11 and GNOME
        // (none): the menus stay in the bar's own window.
        function test_elsewhere_the_menus_stay_in_the_bar_data() {
            return [{ tag: "sway", layers: true }, { tag: "X11", layers: false }]
        }
        function test_elsewhere_the_menus_stay_in_the_bar(d) {
            callBackend.mockReturns = { prepareSharingBar: d.layers }
            const b = createTemporaryObject(barMaker, root)
            tryCompare(b, "visible", true)
            compare(b.layered, d.layers)
            compare(b.separateMenu, false)
            mouseClick(buttonOf(b, "Layout"))
            tryCompare(b, "height", 230)
            compare(b.menuWindow.visible, false)
            verify(find(b.contentItem, it => it.modelData !== undefined && it.modelData.key === "ContentOnly", []).length > 0)
            compare(placed(b), [])
            b.closeMenusForTest()
            tryCompare(b, "height", 56)
        }
    }
}
