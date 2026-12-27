// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Teams' caption settings menu by keyboard (CaptionsSettingsMenu.qml,
// TASK-0857): a menu (the first row, Up and Down round, Enter or Space
// pressing once, Esc and Tab out), its two lists submenus (Enter or Right in,
// on the chosen one; Left or Esc back on the row). Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: opener; objectName: "opener"; x: 500; width: 20; height: 20; activeFocusOnTab: true }
    Rectangle { id: after; objectName: "after"; x: 860; width: 20; height: 20; activeFocusOnTab: true }
    Ost.CaptionsSettingsMenu {
        id: menu
        parent: opener
        y: 24
        languages: Array.from({ length: 20 }, (_, i) => ({ code: "l" + i, name: "Language " + i }))
        language: "l3"
        languageName: "Language 3"
        onLanguagePicked: c => t.asked.push(c)
        onCaptionStyles: t.asked.push("styles")
        onPositionPicked: p => t.asked.push(p)
        onAlwaysOnToggled: on => { t.asked.push("always " + on); alwaysOn = on }
        onFilterProfanityToggled: on => { t.asked.push("filter " + on); filterProfanity = on }
    }

    KeyTestCase {
        id: t
        name: "CaptionsSettingsMenuKeys"
        scene: top
        property var asked: []
        readonly property string language: "Meeting spoken language, Language 3"
        readonly property string position: "Position, At bottom"

        function init() {
            guard()
            asked = []
            menu.alwaysOn = false
            opener.forceActiveFocus()
            menu.open()
            tryVerify(() => menu.opened)
        }
        function cleanup() {
            guarded()
            menu.close()
            tryVerify(() => !menu.visible)
            // (The pointer off the menu's place, for the next one.)
            mouseMove(top, 5, 590)
        }

        function test_the_rows_go_round() {
            on(language, "opened by keyboard: outlined")
            for (const n of ["Caption styles", position, "Always turn on captions", "Filter profane words", language]) {
                keyClick(Qt.Key_Down)
                on(n)
            }
            keyClick(Qt.Key_Up)
            on("Filter profane words")
            compare(asked, [])
            keyClick(Qt.Key_Escape)
            tryVerify(() => !menu.visible)
            onStop("opener")
        }

        function test_the_switches_flip_once_and_the_menu_stays() {
            on(language)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Up)
            on("Always turn on captions")
            keyClick(Qt.Key_Space)
            compare(asked, ["always true"])
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Return)
            compare(asked, ["always true", "always false"])
            verify(menu.opened)
            keyClick(Qt.Key_Right)
            on("Always turn on captions", "no list, nothing")
        }

        function test_caption_styles() {
            on(language)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(asked, ["styles"])
            tryVerify(() => !menu.visible)
            onStop("opener")
        }

        function test_the_languages() {
            on(language)
            keyClick(Qt.Key_Right)
            on("Language 3", "on the chosen one")
            // (Laid out, as before anyone can press the next key.)
            waitForRendering(focused())
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Down)
            on("Language 0")
            keyClick(Qt.Key_End)
            on("Language 19")
            let list = focused()
            while (list.contentY === undefined) list = list.parent
            const y = focused().mapToItem(list, 0, 0).y
            verify(list.contentY > 0 && y >= 0 && y + focused().height <= list.height, "scrolled along: " + y)
            keyClick(Qt.Key_Down)
            on("Language 3", "round")
            keyClick(Qt.Key_Left)
            on(language, "Left: back on its row")
            verify(menu.opened)
            keyClick(Qt.Key_Return)
            on("Language 3")
            keyClick(Qt.Key_Escape)
            on(language, "Esc too")
            verify(menu.opened)
            compare(asked, [], "the arrows pick nothing")
            keyClick(Qt.Key_Space)
            on("Language 3")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(asked, ["l1"], "picked once")
            tryVerify(() => !menu.visible)
            onStop("opener")
        }

        function test_the_position() {
            on(language)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            on("At bottom")
            keyClick(Qt.Key_Up)
            on("At top")
            keyClick(Qt.Key_Space)
            compare(asked, ["Top"])
            tryVerify(() => !menu.visible)
        }

        function test_tab_leaves_data() {
            return [{ tag: "from the menu", list: false }, { tag: "from a list", list: true }]
        }
        function test_tab_leaves(d) {
            on(language)
            if (d.list) { keyClick(Qt.Key_Return); on("Language 3") }
            keyClick(Qt.Key_Tab)
            tryVerify(() => !menu.visible)
            onStop("after", "on past what opened it")
        }

        // The pointer comes over the row whose list the keyboard is in.
        function test_the_pointer_leaves_the_keyboard_in_the_list() {
            on(language)
            keyClick(Qt.Key_Return)
            on("Language 3")
            keyClick(Qt.Key_Down)
            const row = focused()
            on("Language 0")
            mouseMove(named(menu.contentItem, language)[0], 20, 10)
            wait(0)
            verify(focused() === row, "the same row")
        }

        // Opened by the mouse: the keys work, the outline only once used; a
        // list the pointer opened leaves the keyboard on the menu.
        function test_opened_by_the_mouse() {
            menu.close()
            after.forceActiveFocus()
            menu.open()
            tryVerify(() => focusName() === language)
            verify(!outline(focused()).visible)
            mouseMove(named(menu.contentItem, position)[0], 20, 10)
            tryVerify(() => named(menu.contentItem.Window.contentItem, "At top").length > 0)
            compare(focusName(), language)
            keyClick(Qt.Key_Down)
            on("Caption styles")
            keyClick(Qt.Key_Escape)
            onStop("after")
        }
    }
}
