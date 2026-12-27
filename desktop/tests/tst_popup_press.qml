// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import "../qml" as Ost

// A press in an open popup is the popup's alone (TASK-1288): Close in a dialog
// opened the card beneath it as well, and scrolling a dialog's list moved the
// chat beneath. Every kind of press on every kind of thing in a popup, over
// every kind of thing that could take it: dimmed or not, by mouse and finger.
// What is in the popup does all it did. (PopupShield, in FluentSurface and in
// PopupStart; AppDrag. That every popup has the first and every drag is the
// second is tools/lint/qml_keyboard.py's to see.)
Item {
    id: stage
    width: 500
    height: 420

    Ost.Theme { id: theme }

    // What lies beneath: `under` says which. It fills the page.
    property string under: ""
    property var hits: []
    function hit(what) { if (!hits.includes(what)) hits.push(what) }
    component Under: Loader { property string kind; anchors.fill: parent; active: stage.under === kind }
    Under { kind: "tap"; sourceComponent: Item {
        TapHandler { onTapped: stage.hit("tapped"); onLongPressed: stage.hit("long pressed"); onPressedChanged: if (pressed) stage.hit("pressed") }
    } }
    Under { kind: "right tap"; sourceComponent: Item { TapHandler { acceptedButtons: Qt.RightButton; onTapped: stage.hit("tapped") } } }
    Under { kind: "held tap"; sourceComponent: Item { TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: stage.hit("tapped") } } }
    Under { kind: "drag"; sourceComponent: Item { Ost.AppDrag { target: null; onActiveChanged: if (active) stage.hit("dragged") } } }
    // (The title bar's, and a column's edge.)
    Under { kind: "greedy drag"; sourceComponent: Item {
        Ost.AppDrag { target: null; grabPermissions: PointerHandler.CanTakeOverFromAnything; onActiveChanged: if (active) stage.hit("dragged") }
    } }
    Under { kind: "edge drag"; sourceComponent: Item { Ost.AppDrag { target: null; dragThreshold: 2; yAxis.enabled: false; onActiveChanged: if (active) stage.hit("dragged") } } }
    Under { kind: "list"; sourceComponent: Flickable { contentHeight: 3000; contentY: 500; onContentYChanged: if (contentY !== 500) stage.hit("scrolled") } }
    Under { kind: "area"; sourceComponent: MouseArea { acceptedButtons: Qt.AllButtons; onPressed: stage.hit("pressed"); onWheel: stage.hit("wheel") } }
    Under { kind: "text"; sourceComponent: TextEdit { text: "some words here\n".repeat(30); selectByMouse: true; onCursorPositionChanged: stage.hit("caret"); onSelectedTextChanged: stage.hit("selected") } }
    Under { kind: "hover"; sourceComponent: Item { HoverHandler { cursorShape: Qt.PointingHandCursor; onPointChanged: if (hovered) stage.hit("hovered") } } }
    Under { kind: "wheel"; sourceComponent: Item { WheelHandler { onWheel: stage.hit("wheel") } } }

    // A popup with one of each in it; `did` is what they did.
    component Pop: Popup {
        id: pop
        property var did: []
        parent: Overlay.overlay
        x: 100; y: 60; width: 300; height: 300; padding: 0
        focus: true
        closePolicy: Popup.CloseOnEscape
        background: Ost.FluentSurface {}
        contentItem: Item {
            Item { objectName: "button"; width: 60; height: 30; TapHandler { onTapped: pop.did.push("button") } }
            Item { objectName: "holding button"; x: 80; width: 60; height: 30; TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: pop.did.push("holding button") } }
            Item { objectName: "right button"; x: 160; width: 60; height: 30; TapHandler { acceptedButtons: Qt.RightButton; onTapped: pop.did.push("menu") } }
            TextInput { objectName: "field"; x: 230; width: 60; height: 30; text: "a field"; selectByMouse: true; onSelectedTextChanged: if (selectedText) pop.did.push("selected") }
            Text { objectName: "label"; y: 50; width: 60; height: 30; text: "label" }
            Item { objectName: "bare"; x: 80; y: 50; width: 60; height: 30 }
            Text { objectName: "link"; x: 160; y: 50; width: 60; height: 30; text: "<a href='x'>a long link</a>"; onLinkActivated: pop.did.push("link") }
            MouseArea { objectName: "area"; x: 230; y: 50; width: 60; height: 30; onClicked: pop.did.push("area") }
            Flickable {
                objectName: "list"
                y: 100; width: 140; height: 90; contentHeight: 900; clip: true
                onMovementStarted: pop.did.push("scrolled")
                Item { objectName: "row"; width: 140; height: 90; TapHandler { onTapped: pop.did.push("row") } }
            }
            TextEdit { objectName: "text"; x: 160; y: 100; width: 130; height: 80; text: "words to select here"; selectByMouse: true; onSelectedTextChanged: if (selectedText) pop.did.push("selected") }
            Slider { objectName: "slider"; y: 200; width: 140; height: 30; onMoved: pop.did.push("slid") }
            Item { objectName: "handle"; x: 160; y: 200; width: 60; height: 30; Ost.AppDrag { target: null; onActiveChanged: if (active) pop.did.push("dragged") } }
            Item { objectName: "scrubber"; x: 230; y: 200; width: 60; height: 30; Ost.AppDrag { target: null; xAxis.enabled: false; onActiveChanged: if (active) pop.did.push("dragged") } }
            Item { objectName: "card"; y: 240; width: 140; height: 50; TapHandler { onTapped: pop.did.push("card"); onLongPressed: pop.did.push("card's menu") }
                Item { objectName: "card's button"; x: 80; width: 60; height: 30; TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: pop.did.push("card's button") } } }
            Button { objectName: "control"; x: 160; y: 240; width: 60; height: 30; text: "ok"; onClicked: pop.did.push("control") }
        }
    }
    Pop { id: dimmed; modal: true }
    Pop { id: flyout }
    // One with a background of its own, as WebApp's or the emoji picker's.
    Pop { id: ownBackground; background: Rectangle { Ost.PopupStart {} } }
    // One over them.
    Popup {
        id: over
        property int taps: 0
        parent: Overlay.overlay
        x: 100; y: 60; width: 200; height: 200; padding: 0
        closePolicy: Popup.CloseOnEscape
        background: Ost.FluentSurface {}
        contentItem: Item { Item { width: 60; height: 30; TapHandler { onTapped: over.taps++ } } }
    }
    // One that its own press closes.
    Component { id: closing; Popup {
        id: c
        parent: Overlay.overlay
        x: 100; y: 60; width: 200; height: 200; padding: 0
        background: Ost.FluentSurface {}
        contentItem: Item {
            Item { width: 60; height: 30; TapHandler { onTapped: c.close() } }
            Button { x: 80; width: 60; height: 30; onPressed: c.close() }
        }
    } }
    // One with a card in it, shown while there is something to suggest.
    Component { id: suggesting; Popup {
        id: sg
        property var picked: null
        property var found: []
        readonly property var options: [].concat(found)
        property Item card: suggestions
        contentItem: Item { Ost.FluentSurface { id: suggestions; visible: !sg.picked && sg.options.length > 0; width: 50; height: 20 } }
    } }
    Component { id: opensItself; Popup {
        id: o
        property int taps: 0
        parent: Overlay.overlay
        x: 100; y: 60; width: 200; height: 200; padding: 0
        background: Ost.FluentSurface {}
        contentItem: Item { Item { width: 60; height: 30; TapHandler { onTapped: o.taps++ } } }
        Component.onCompleted: open()
    } }
    // Qt's own menu and choice list, in the app's look-alikes, and its tooltip.
    Ost.PlainMenu { id: menu; property int picked: 0; MenuItem { text: "One"; onTriggered: menu.picked++ } MenuItem { text: "Two" } }
    Ost.PlainComboBox { id: choice; x: 200; y: 5; width: 100; model: ["One", "Two", "Three", "Four"] }
    Menu { id: qtMenu }
    ComboBox { id: qtChoice; visible: false }
    Ost.PlainTip { id: tip; parent: stage; x: 100; y: 100; text: "a hint" }
    ToolTip { id: qtTip }
    // (As the chat's: made as its button is hovered.)
    Component { id: lateTip; ToolTip { visible: true; delay: 20; parent: stage; x: 100; y: 100; padding: 8; background: Ost.FluentSurface {} contentItem: Item { implicitWidth: 80; implicitHeight: 60 } } }
    // A card in a page, on the same surface: no popup, its own tap stays.
    Item { id: card; property int taps: 0; x: 420; width: 60; height: 40; TapHandler { onTapped: card.taps++ } Ost.FluentSurface { anchors.fill: parent } }

    TestCase {
        id: test
        name: "PopupPress"
        when: windowShown

        readonly property var things: ["button", "holding button", "right button", "field", "label", "bare", "link", "area", "list", "row", "text", "slider", "handle", "scrubber", "card", "card's button", "control"]
        readonly property var acts: ({
            "click": it => mouseClick(it, 10, 10),
            "right click": it => mouseClick(it, 10, 10, Qt.RightButton),
            "double click": it => mouseDoubleClickSequence(it, 10, 10),
            "long press": it => { mousePress(it, 10, 10); wait(Application.styleHints.mousePressAndHoldInterval + 60); mouseRelease(it, 10, 10) },
            "drag": it => { mousePress(it, 10, 10); for (let i = 1; i < 8; i++) mouseMove(it, 10 + i * 5, 10 + i * 5, 2, Qt.LeftButton); mouseRelease(it, 45, 45) },
            "touch": it => { const te = touchEvent(it); te.press(0, it, 10, 10).commit(); te.release(0, it, 10, 10).commit() },
            "finger drag": it => { const te = touchEvent(it); te.press(0, it, 10, 25).commit(); for (let i = 1; i < 8; i++) { te.move(0, it, 10 + i * 5, 25 - i * 5).commit(); wait(2) } te.release(0, it, 45, -10).commit() },
            "wheel": it => mouseWheel(it, 10, 10, 0, -120),
            "hover": it => { mouseMove(it, 10, 10); mouseMove(it, 14, 14) }
        })
        function item(from, name) {
            if (from.objectName === name) return from
            for (const c of from.children) { const r = item(c, name); if (r) return r }
            return null
        }
        function named(pop, name) { const it = item(pop.contentItem, name); verify(it, name); return it }
        function start(pop) {
            mouseMove(stage, 5, 415)
            pop.open()
            tryVerify(() => pop.opened)
            named(pop, "list").contentY = 0
            named(pop, "text").deselect()
            named(pop, "field").deselect()
            stage.hits = []
            pop.did = []
        }
        function shut(pop) { pop.close(); tryVerify(() => !pop.visible) }
        function cleanup() { for (const p of [dimmed, flyout, ownBackground, over]) if (p.visible) shut(p); stage.under = "" }

        // (That what lies beneath takes such a press at all.)
        function test_beneath_takes_it_data() {
            return [["tap", "click", "pressed, tapped"], ["tap", "double click", "pressed, tapped"], ["tap", "touch", "pressed, tapped"], ["tap", "long press", "pressed, long pressed"], ["right tap", "right click", "tapped"], ["held tap", "click", "tapped"], ["drag", "drag", "dragged"], ["drag", "finger drag", "dragged"], ["greedy drag", "drag", "dragged"], ["edge drag", "finger drag", "dragged"], ["list", "drag", "scrolled"], ["area", "click", "pressed"], ["area", "wheel", "wheel"], ["text", "click", "caret"], ["hover", "hover", "hovered"], ["wheel", "wheel", "wheel"]]
                .map(r => ({ tag: r[0] + ", " + r[1], under: r[0], act: r[1], hits: r[2] }))
        }
        function test_beneath_takes_it(row) {
            stage.under = row.under
            mouseMove(stage, 5, 415)
            wait(0)
            stage.hits = []
            acts[row.act](spot)
            for (const h of row.hits.split(", ")) tryVerify(() => stage.hits.includes(h), 1000, h)
        }

        function test_nothing_goes_through_data() {
            const taps = ["click", "right click", "double click", "touch"], drags = ["drag", "finger drag"], rows = []
            const all = { "tap": taps.concat("long press"), "right tap": ["right click"], "held tap": ["click", "double click"], "drag": drags, "greedy drag": drags, "edge drag": drags, "list": drags.concat("wheel"), "area": taps.concat("wheel"), "text": ["click", "double click", "drag", "touch"], "hover": ["hover"], "wheel": ["wheel"] }
            for (const under in all) for (const act of all[under]) for (const pop of ["dimmed", "flyout", "ownBackground"]) {
                // (The slow one, and the third popup: once each.)
                if (pop === "ownBackground" && !(under === "tap" && act === "click" || under === "drag" && act === "drag")) continue
                if (act === "long press" && pop !== "flyout") continue
                rows.push({ tag: act + " over " + under + ", " + pop, under: under, act: act, pop: pop })
            }
            return rows
        }
        function test_nothing_goes_through(row) {
            const pop = { dimmed: dimmed, flyout: flyout, ownBackground: ownBackground }[row.pop], through = []
            stage.under = row.under
            for (const t of row.act === "long press" ? ["button", "card", "bare"] : things) {
                start(pop)
                acts[row.act](named(pop, t))
                wait(0)
                if (stage.hits.length) through.push(t + ": " + stage.hits.join(" "))
                shut(pop)
            }
            compare(through.join(", "), "")
        }

        // What each does with the press, as it did before there was a shield.
        function test_all_in_it_works_data() {
            const own = { "button": "button", "holding button": "holding button", "link": "link", "area": "area", "list": "row", "row": "row", "card": "card", "card's button": "card's button", "control": "control" }
            const dragged = { "field": "selected", "list": "scrolled", "row": "scrolled", "text": "selected", "slider": "slid", "handle": "dragged", "scrubber": "dragged" }
            const did = {
                "click": own,
                "right click": { "right button": "menu" },
                "double click": Object.assign({ "field": "selected", "text": "selected" }, own),
                "touch": Object.assign({ "right button": "menu" }, own),
                "drag": dragged,
                // (A finger doesn't select.)
                "finger drag": Object.assign({}, dragged, { "field": undefined, "text": undefined }),
                "wheel": { "list": "scrolled", "row": "scrolled" }
            }
            const rows = []
            for (const act in did) for (const pop of ["dimmed", "flyout"]) rows.push({ tag: act + ", " + pop, act: act, pop: pop, did: did[act] })
            return rows
        }
        function test_all_in_it_works(row) {
            const pop = row.pop === "dimmed" ? dimmed : flyout
            stage.under = "tap"
            for (const t of things) {
                start(pop)
                acts[row.act](named(pop, t))
                wait(0)
                compare([...new Set(pop.did)].join(" "), row.did[t] || "", t)
                shut(pop)
            }
        }
        function test_long_press_and_a_late_drag() {
            stage.under = "drag"
            start(flyout)
            acts["long press"](named(flyout, "card"))
            compare(flyout.did.join(" "), "card's menu")
            shut(flyout)
            // (Sideways first, then along the axis it has.)
            start(flyout)
            const it = named(flyout, "scrubber")
            mousePress(it, 5, 5)
            for (let i = 1; i < 6; i++) mouseMove(it, 5 + i * 8, 5, 2, Qt.LeftButton)
            compare(flyout.did.length, 0)
            for (let i = 1; i < 6; i++) mouseMove(it, 45, 5 + i * 8, 2, Qt.LeftButton)
            mouseRelease(it, 45, 45)
            compare(flyout.did.join(" "), "dragged")
            compare(stage.hits.length, 0)
        }
        // A click whose pointer isn't held quite still is one: what could be
        // dragged beneath took it from the button.
        function test_an_unsteady_click() {
            stage.under = "drag"
            for (const pop of [dimmed, flyout]) for (const t of ["holding button", "area", "card's button", "control"]) {
                start(pop)
                const it = named(pop, t)
                mousePress(it, 8, 10)
                for (let i = 1; i < 11; i++) mouseMove(it, 8 + i * 4, 10 + i, 2, Qt.LeftButton)
                mouseRelease(it, 48, 20)
                compare(pop.did.join(" "), t)
                compare(stage.hits.join(" "), "")
                shut(pop)
            }
        }
        // A press on a button or on nothing leaves the focus where it is.
        function test_the_focus_stays() {
            for (const pop of [dimmed, flyout]) {
                start(pop)
                const f = named(pop, "field")
                for (const t of ["button", "label", "bare", "row"]) { f.forceActiveFocus(); acts["click"](named(pop, t)); verify(f.activeFocus, t) }
                shut(pop)
            }
        }

        function test_a_popup_over_a_popup() {
            for (const modal of [true, false]) {
                stage.under = "drag"
                over.modal = modal
                start(flyout)
                over.open()
                tryVerify(() => over.opened)
                const taps = over.taps
                acts["click"](over.contentItem)
                compare(over.taps, taps + 1)
                acts["drag"](over.contentItem)
                // (Beneath these: a label, the list and its row.)
                mouseClick(over.contentItem, 10, 60)
                mouseClick(over.contentItem, 10, 110)
                compare(flyout.did.join(" "), "")
                compare(stage.hits.join(" "), "")
                // The one beneath, pressed beside the other: its own drag is its own.
                if (!modal) { acts["drag"](named(flyout, "scrubber")); compare(flyout.did.join(" "), "dragged"); compare(stage.hits.join(" "), "") }
                shut(over)
                shut(flyout)
            }
        }

        // After a stall a press, its moves and the next press come in one go,
        // before anything set for later runs: a drag in the popup is the
        // popup's as it is otherwise, and the press after it is not.
        function atOnce(it, x, y) { mousePress(it, x, y); for (let i = 1; i < 8; i++) mouseMove(it, x + i * 5, y + i * 5, 0, Qt.LeftButton); mouseRelease(it, x + 40, y + 40) }
        function test_after_a_stall() {
            stage.under = "drag"
            start(flyout)
            atOnce(named(flyout, "scrubber"), 10, 10)
            compare(flyout.did.join(" "), "dragged", "in it")
            compare(stage.hits.join(" "), "")
            atOnce(stage, 420, 330)
            compare(stage.hits.join(" "), "dragged", "beside it")
            shut(flyout)
            // (It closes in its own click.)
            const c = closing.createObject(stage)
            c.open()
            tryVerify(() => c.opened)
            stage.hits = []
            mouseClick(c.contentItem.children[0])
            atOnce(stage, 420, 330)
            compare(stage.hits.join(" "), "dragged", "once it closed")
            c.destroy()
        }

        // Opened by a key while the pointer rests over a row of the page: the
        // first press, without a move before it, is the popup's already.
        function test_opened_under_a_resting_pointer_data() {
            return [{ tag: "click, dimmed", pop: "dimmed", under: "tap", act: "click", did: "button" }, { tag: "click", pop: "flyout", under: "tap", act: "click", did: "button" },
                    { tag: "drag, dimmed", pop: "dimmed", under: "drag", act: "drag", did: "" }, { tag: "drag", pop: "flyout", under: "drag", act: "drag", did: "" }]
        }
        function test_opened_under_a_resting_pointer(row) {
            const pop = row.pop === "dimmed" ? dimmed : flyout
            stage.under = row.under
            wait(0)
            mouseMove(stage, 110, 70)
            opener.shows = pop
            opener.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => pop.opened)
            stage.hits = []
            pop.did = []
            acts[row.act](named(pop, "button"))
            compare(pop.did.join(" "), row.did)
            compare(stage.hits.join(" "), "")
        }

        // Two open, and the lower one goes first: the other still keeps its
        // presses, and once both are gone the page has them again.
        function test_the_lower_of_two_goes_first() {
            for (const how of ["closed", "destroyed"]) for (const under of ["tap", "drag"]) {
                stage.under = under
                const low = closing.createObject(stage)
                low.open()
                tryVerify(() => low.opened)
                over.modal = false
                over.open()
                tryVerify(() => over.opened)
                if (how === "closed") { low.close(); tryVerify(() => !low.visible) } else { low.destroy(); wait(20) }
                stage.hits = []
                const taps = over.taps
                acts[under === "tap" ? "click" : "drag"](over.contentItem)
                compare(over.taps, taps + (under === "tap" ? 1 : 0))
                mouseClick(over.contentItem, 150, 150)
                compare(stage.hits.join(" "), "", how)
                shut(over)
                wait(0)
                acts[under === "tap" ? "click" : "drag"](spot)
                verify(stage.hits.includes(under === "tap" ? "tapped" : "dragged"), how)
                if (how === "closed") low.destroy()
            }
        }

        // One that opens as it is made, before the window has drawn it once.
        function test_one_that_opens_as_it_is_made() {
            stage.under = "tap"
            const p = opensItself.createObject(stage)
            tryVerify(() => p.opened)
            stage.hits = []
            mouseClick(p.contentItem, 10, 10)
            compare(p.taps, 1)
            compare(stage.hits.join(" "), "")
            p.destroy()
        }

        // The page's drags work again, however the press in the popup ends: a
        // state left behind would switch every drag of the app off.
        function test_the_page_drags_again_data() {
            return [
                { tag: "closed as it is let go", end: p => mouseClick(p.contentItem, 10, 10) },
                { tag: "closed as it is pressed", end: p => mouseClick(p.contentItem, 90, 10) },
                { tag: "closed in the press", end: p => { mousePress(p.contentItem, 10, 60); p.close(); mouseRelease(stage, 110, 120) } },
                { tag: "destroyed in the press", end: p => { mousePress(p.contentItem, 10, 60); p.destroy(); wait(20); mouseRelease(stage, 110, 120) } },
                // (What a window that loses the pointer looks like from here.)
                { tag: "never let go", end: p => { mousePress(p.contentItem, 10, 60); wait(0); p.close() } }
            ]
        }
        function test_the_page_drags_again(row) {
            stage.under = "drag"
            stage.hits = []
            const p = closing.createObject(stage)
            p.open()
            tryVerify(() => p.opened)
            row.end(p)
            compare(stage.hits.join(" "), "")
            // (A turn of the event loop, as there is between two real presses.)
            wait(0)
            acts["drag"](spot)
            compare(stage.hits.join(" "), "dragged")
            if (row.tag !== "destroyed in the press") p.destroy()
        }
        // Beside a popup nothing has changed: a dimmed page takes no press, any
        // other does, also the one that closes the popup.
        function test_beside_it_data() {
            const rows = []
            for (const modal of [true, false]) for (const closes of [true, false]) for (const act of ["click", "drag"])
                rows.push({ tag: act + (modal ? ", dimmed" : ", not dimmed") + (closes ? ", closes" : ", stays"), modal: modal, closes: closes, act: act })
            return rows
        }
        function test_beside_it(row) {
            const pop = row.modal ? dimmed : flyout
            stage.under = row.act === "click" ? "held tap" : "drag"
            pop.closePolicy = row.closes ? Popup.CloseOnEscape | Popup.CloseOnPressOutside : Popup.CloseOnEscape
            start(pop)
            acts[row.act](spot)
            compare(stage.hits.join(" "), row.modal ? "" : row.act === "click" ? "tapped" : "dragged")
            tryCompare(pop, "visible", !row.closes)
            pop.closePolicy = Popup.CloseOnEscape
        }

        // Qt's own: a row's press is the menu's, and they look as Qt's do.
        function test_qts_own_menu_list_and_tip() {
            stage.under = "drag"
            menu.popup(stage, 100, 100)
            tryVerify(() => menu.opened)
            stage.hits = []
            acts["drag"](menu.itemAt(1))
            compare(stage.hits.join(" "), "")
            tryVerify(() => menu.opened || !menu.visible)
            if (!menu.visible) { menu.popup(stage, 100, 100); tryVerify(() => menu.opened) }
            mouseClick(menu.itemAt(0))
            compare(menu.picked, 1)
            tryVerify(() => !menu.visible)
            mouseClick(choice)
            tryVerify(() => choice.popup.opened)
            stage.hits = []
            const row = choice.popup.contentItem
            mousePress(row, 30, 60)
            for (let i = 1; i < 9; i++) mouseMove(row, 30 + i * 5, 60 + i * 5, 2, Qt.LeftButton)
            mouseRelease(row, 70, 100)
            compare(stage.hits.join(" "), "")
            choice.popup.close()
            tryVerify(() => !choice.popup.visible)
            tip.open()
            tryVerify(() => tip.opened)
            stage.hits = []
            acts["drag"](tip.contentItem)
            compare(stage.hits.join(" "), "")
            tip.close()
            const late = lateTip.createObject(stage)
            tryVerify(() => late.opened)
            stage.hits = []
            acts["drag"](late.contentItem)
            compare(stage.hits.join(" "), "")
            late.destroy()
            for (const [ours, qts] of [[menu.background, qtMenu.background], [choice.popup.background, qtChoice.popup.background], [tip.background, qtTip.background]])
                for (const look of ["color", "border.color", "border.width", "radius", "implicitWidth", "implicitHeight"])
                    compare(String(look.split(".").reduce((o, k) => o[k], ours)), String(look.split(".").reduce((o, k) => o[k], qts)), look)
        }

        // (Made in a hidden dialog, it hears of that before its own `visible`
        // was ever worked out: asking for it then is a binding loop.)
        function test_a_card_shown_by_a_binding() {
            failOnWarning(/Binding loop/)
            const pop = createTemporaryObject(suggesting, stage)
            pop.open()
            tryCompare(pop, "opened", true)
            compare(pop.card.visible, false)
            pop.found = ["a name"]
            compare(pop.card.visible, true)
            pop.close()
        }
        function test_a_card_is_no_popup() { mouseClick(card, 5, 5); compare(card.taps, 1) }
    }
    Item { id: opener; property Popup shows: null; Keys.onReturnPressed: opener.shows.open() }
    Item { id: spot; x: 10; y: 10; width: 60; height: 60 }
}
