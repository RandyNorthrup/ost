// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The emoji panel by keyboard (EmojiPanel.qml, TASK-0857) in the reaction
// picker: the emoticons of all sections are one stop with the arrows through
// them, the category tabs another; tones and a custom emoji's menu by the
// Menu key; made anew, the keyboard stays on its emoticon or goes to the
// search. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    // (Plain stand-ins: the generated ones record each call in a property,
    // which loops in a binding.)
    QtObject {
        id: backend
        property int emoticonsVersion: 0
        property string recentReactionsJson: ""
        property int skinTone: 0
        property string catalog: ""
        function emoticonCatalogJson() { return catalog }
        function emoticonCategoryIcon(id) { return "" }
        function emoticonName(key) { return key }
        function emoticonToned(key) { return key + "-tone2" }
        function emoticonUrl(key, size) { return "" }
        function emoticonSize(named, hidpi) { return 20 }
        function appPicture(url) { return "" }
    }
    QtObject {
        id: chatBackend
        property string customEmojiJson: ""
        property bool customEmojiCanAdd: true
        property bool customEmojiCanDelete: true
        property var deleted: []
        function loadCustomEmoji() {}
        function deleteCustomEmoji(id) { deleted = deleted.concat([id]) }
    }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.ReactionPicker { id: picker; x: 100; y: 100 }
    SignalSpy { id: picks; target: picker; signalName: "picked" }
    SignalSpy { id: customizes; target: picker; signalName: "customize" }
    SignalSpy { id: adds; target: picker; signalName: "addCustomEmoji" }

    KeyTestCase {
        id: t
        name: "EmojiPanelKeys"

        readonly property string searchName: "Search for emoji, GIFs or stickers"
        readonly property string cust: "Customize default reactions"
        function category(id, title, n, more) {
            return { id: id, title: title, emoticons: Array.from({ length: n }, (_, i) => Object.assign({ id: id + i, description: title + " " + i, diverse: false, keywords: [], shortcuts: [] }, more)) }
        }
        function org(names) { chatBackend.customEmojiJson = JSON.stringify(names.map(n => ({ id: n + ";d", shortcut: n, creator_name: "", created_on: 0 }))) }
        function start() {
            opener.forceActiveFocus()
            picker.open()
            tryVerify(() => picker.opened)
            onStop(searchName)
        }
        function inSight(it) {
            const y = it.mapToItem(picker.contentItem, 0, 0).y
            verify(y >= 55 && y + it.height <= 321, it.Accessible.name + " is in sight: " + y)
        }

        function init() {
            guard()
            backend.catalog = JSON.stringify([category("s", "Smileys", 40), category("h", "Hands", 9, { diverse: true }), category("a", "Animals", 70)])
            backend.recentReactionsJson = JSON.stringify(["s0", "s1"])
            org([])
            chatBackend.deleted = []
            picks.clear(); customizes.clear(); adds.clear()
        }
        function cleanup() {
            guarded()
            picker.close()
            tryVerify(() => !picker.visible)
        }

        function test_the_panel_in_order() {
            backend.recentReactionsJson = JSON.stringify(["x1", "x2"])
            start()
            tabs([cust, "x1", "Recent"])
            keyClick(Qt.Key_Tab); onStop(searchName, "round to the top")
            keyClick(Qt.Key_Backtab); on("Recent")
            keyClick(Qt.Key_Backtab); on("x1", "the emoticons are one stop")
            keyClick(Qt.Key_Backtab); on(cust)
            keyClick(Qt.Key_Return)
            compare(customizes.count, 1)
            tryVerify(() => !picker.visible)
        }

        function test_the_arrows_go_from_section_to_section() {
            backend.recentReactionsJson = JSON.stringify(["x1", "x2"])
            start()
            tabs([cust, "x1"])
            keyClick(Qt.Key_Right); on("x2")
            keyClick(Qt.Key_Down); on("Smileys 1", "the next section, the same column")
            keyClick(Qt.Key_Down); on("Smileys 7")
            keyClick(Qt.Key_Left)
            for (let i = 0; i < 5; i++) keyClick(Qt.Key_Down)
            on("Smileys 36"); inSight(focused())
            keyClick(Qt.Key_Down); on("Hands 0 with medium light skin tone"); inSight(focused())
            keyClick(Qt.Key_Up); on("Smileys 36")
            keyClick(Qt.Key_End); on("Add emoji", "the org's section has none yet: its button"); inSight(focused())
            keyClick(Qt.Key_Up); on("Animals 66"); inSight(focused())
            keyClick(Qt.Key_Home); on("x1"); inSight(focused())
            compare(picks.count, 0)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(picks.count, 1)
            compare(picks.signalArguments[0][0], "x2")
            tryVerify(() => !picker.visible)
            onStop("opener")
        }

        // Opened again it starts over.
        function test_opened_again() {
            start()
            tabs([cust, "Smileys 0"])
            keyClick(Qt.Key_End); on("Add emoji")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !picker.visible)
            start()
            tabs([cust, "Smileys 0"])
        }

        function test_the_tabs_go_to_their_section() {
            start()
            keyClick(Qt.Key_Backtab)
            on("Recent")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right); on("Hands")
            verify(named(picker.contentItem, "Hands").some(i => i.Accessible.selected === false), "an arrow only moves")
            keyClick(Qt.Key_Return)
            on("Hands")
            compare(focused().Accessible.selected, true)
            keyClick(Qt.Key_Backtab)
            on("Hands 0 with medium light skin tone", "back into the section it went to")
            inSight(focused())
            keyClick(Qt.Key_Tab); on("Hands")
        }

        function test_search_and_pick() {
            start()
            for (const c of "als 7") keyClick(c)
            tabs([cust, "Animals 7"])
            keyClick(Qt.Key_Space)
            compare(picks.signalArguments[0][0], "a7")
        }
        // Teams' catalogues in other languages have search words with capitals
        // and stray spaces (TASK-1387).
        function test_words_of_the_app_language() {
            backend.catalog = JSON.stringify([{ id: "s", title: "Gesichter", emoticons: [
                { id: "smile", description: "Lachen", diverse: false, keywords: [" Augen", "Fröhlich"], shortcuts: ["(smile)"] },
                { id: "dog", description: "Hund", diverse: false, keywords: ["Haustier"], shortcuts: ["(dogface)"] }] }])
            backend.recentReactionsJson = "[]"
            for (const [typed, found] of [["aug", "Lachen"], ["FRÖH", "Lachen"], ["hund", "Hund"], ["tier", "Hund"], ["dogf", "Hund"], ["smi", "Lachen"]]) {
                start()
                focused().text = typed
                tabs([cust, found])
                picker.close()
                tryVerify(() => !picker.visible)
            }
        }
        function test_nothing_found() {
            start()
            for (const c of "qqq") keyClick(c)
            tabs([cust])
            keyClick(Qt.Key_Tab); onStop(searchName, "no emoticons, no tabs: no stops")
        }

        // The list scrolled away by the scroll bar: the keyboard keeps its place.
        function test_scrolled_away_and_on() {
            start()
            tabs([cust, "Smileys 0"])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right); on("Smileys 1")
            const it = focused()
            let view = it
            while (view.contentY === undefined) view = view.parent
            view.contentY = view.contentHeight - view.height
            waitForPolish(top.Window.window)
            compare(focused(), it, "still made")
            verify(it.mapToItem(picker.contentItem, 0, 0).y < 0, "out of sight")
            keyClick(Qt.Key_Right)
            on("Smileys 2")
            inSight(focused())
        }

        function test_made_anew() {
            start()
            tabs([cust, "Smileys 0"])
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Up); on("Animals 66")
            const it = focused()
            backend.emoticonsVersion++
            compare(focused(), it, "a picture landing makes nothing anew")
            org(["cat"])
            on("Animals 66", "the org's emoji came in")
            inSight(focused())
            keyClick(Qt.Key_Down); on("Add emoji")
            keyClick(Qt.Key_Right); on("cat, has context menu")
            org(["dog"])
            onStop(searchName, "gone: not on the one in its place")
            compare(picks.count, 0)
        }
        function test_the_tabs_stay_as_emoji_come_in() {
            chatBackend.customEmojiCanAdd = true
            start()
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_End); on("Your org's emoji")
            org(["cat"])
            on("Your org's emoji")
        }

        function test_add_emoji() {
            start()
            tabs([cust, "Smileys 0"])
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            compare(adds.count, 1)
        }

        function test_skin_tones() {
            start()
            tabs([cust, "Smileys 0"])
            keyClick(Qt.Key_Menu)
            on("Smileys 0", "it has no tones")
            for (let i = 0; i < 8; i++) keyClick(Qt.Key_Down)
            on("Hands 0 with medium light skin tone")
            keyClick(Qt.Key_Menu)
            on("Hands 0 with medium light skin tone")
            verify(focused().toneId === "h0-tone2", "in the tones, on the one shown")
            keyClick(Qt.Key_Right); on("Hands 0 with medium skin tone")
            keyClick(Qt.Key_Escape)
            on("Hands 0 with medium light skin tone", "Esc closes the tones alone")
            verify(focused().toneId === undefined && picker.opened)
            keyClick(Qt.Key_F10, Qt.ShiftModifier)
            keyClick(Qt.Key_Home); on("Hands 0 with no skin tone")
            keyClick(Qt.Key_Space)
            compare(picks.count, 1)
            compare(picks.signalArguments[0][0], "h0")
            tryVerify(() => !picker.visible)
        }

        function test_deleting_a_custom_emoji() {
            org(["cat", "dog"])
            start()
            tabs([cust, "Smileys 0"])
            keyClick(Qt.Key_End); on("dog, has context menu")
            keyClick(Qt.Key_Menu)
            tryVerify(() => focusName() === "Delete emoji for org.")
            keyClick(Qt.Key_Return)
            on("Cancel", "it asks, on Cancel")
            keyClick(Qt.Key_Return)
            on("dog, has context menu", "Cancel: back on the emoji")
            compare(chatBackend.deleted, [])
            keyClick(Qt.Key_Menu)
            tryVerify(() => focusName() === "Delete emoji for org.")
            keyClick(Qt.Key_Space)
            on("Cancel")
            tabs(["Delete"])
            keyClick(Qt.Key_Return)
            compare(chatBackend.deleted, ["dog;d"])
            onStop(searchName, "not on an emoji a second Enter would send")
            org(["cat"])
            onStop(searchName)
            compare(picks.count, 0)
        }

        function test_by_mouse_nothing_moves() {
            org(["cat"])
            start()
            waitForPolish(top.Window.window)
            mouseClick(named(picker.contentItem, "Hands")[0])
            onStop(searchName)
            const hand = named(picker.contentItem, "Hands 1 with medium light skin tone")[0]
            waitForPolish(top.Window.window)
            mouseClick(hand, 20, 20, Qt.RightButton)
            tryVerify(() => named(top.Window.contentItem, "Hands 1 with dark skin tone").length === 1)
            onStop(searchName, "the tones opened by the mouse take no focus")
            mouseClick(named(top.Window.contentItem, "Hands 1 with dark skin tone")[0])
            compare(picks.signalArguments[0][0], "h1-tone5")
        }
    }
}
