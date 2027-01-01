// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Add to playlist by keyboard (PlaylistPicker.qml, TASK-0857): the places are
// one Tab stop, the lists another, the arrows along them and Enter or Space
// choosing; the search box and the tray's buttons a stop each. New playlist's
// form goes through its fields. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }

    // FileActions, as the picker reads it.
    QtObject {
        id: actions
        property string tag: "t:"
        property var quickAccess: []
        property var notices: []
        function notice(kind) { notices.push(kind) }
    }
    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.PlaylistPicker { id: pk; actions: actions }

    KeyTestCase {
        name: "PlaylistPickerKeys"

        readonly property var three: ["Alpha", "Beta", "Gamma"].map(t => ({ title: t, url: "https://example.invalid/" + t, when: "" }))
        function sites() { return [{ list_id: "s1", site_title: "Design" }, { list_id: "s2", site_title: "Ops" }] }
        function asked(op) { return filesBackend.mockCalls.filter(c => c[0] === "driveAction" && c[1] === "t:" + op).map(c => JSON.parse(c[3])) }
        function start() {
            actions.quickAccess = sites()
            opener.forceActiveFocus()
            pk.openFor({ id: "video" })
            tryVerify(() => pk.opened)
            pk.reply("playlists", { place: "mine", lists: three }, "")
            filesBackend.mockCalls = []
        }
        function toLists() {
            keyClick(Qt.Key_Tab)
            on("My lists")
            keyClick(Qt.Key_Tab)
            onStop("Search")
            tabs(["Alpha"])
        }
        function cleanup() { guarded(); theme.highContrast = false; pk.close(); tryVerify(() => !pk.visible) }

        function test_tab_order() {
            start()
            toLists()
            tabs(["New playlist", "Cancel", "My lists"])
            keyClick(Qt.Key_Backtab)
            on("Cancel", "Done is off: no stop")
        }

        function test_the_places_move_then_open() {
            start()
            tabs(["My lists"])
            keyClick(Qt.Key_Down)
            on("Recent lists")
            compare(pk.place, "mine", "the arrows only move: a place loads at once")
            compare(asked("playlists").length, 0)
            keyClick(Qt.Key_Return)
            compare(pk.place, "recent")
            compare(asked("playlists"), [{ place: "recent" }])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            on("Design")
            keyClick(Qt.Key_Space)
            compare(pk.site.list_id, "s1")
            actions.quickAccess = sites().map(s => Object.assign({ color: "#123456" }, s))
            on("Design", "the sites read again")
            keyClick(Qt.Key_End)
            on("More places...")
            keyClick(Qt.Key_Return)
            compare(pk.place, "more")
            keyClick(Qt.Key_Home)
            on("My lists")
            compare(asked("playlists").length, 1)
        }

        function test_a_list_picked_and_done() {
            start()
            toLists()
            keyClick(Qt.Key_Down)
            on("Beta")
            compare(pk.picked, null, "the arrows only move")
            keyClick(Qt.Key_Space)
            compare(pk.picked.title, "Beta")
            compare(focused().Accessible.selected, true)
            keyClick(Qt.Key_Return)
            compare(pk.picked, null, "pressed again it's let go, as a click does")
            keyClick(Qt.Key_Return)
            tabs(["New playlist", "Done"])
            keyClick(Qt.Key_Return)
            tryVerify(() => !pk.visible)
            compare(asked("playlist_add").map(a => a.list.title), ["Beta"])
            tryVerify(() => opener.activeFocus)
        }

        function test_the_lists_come_anew() {
            start()
            toLists()
            keyClick(Qt.Key_Down)
            pk.reply("playlists", { place: "mine", lists: [{ title: "New", url: "https://example.invalid/new" }].concat(three) }, "")
            on("Beta", "with its list")
            pk.reply("playlists", { place: "mine", lists: three.filter(l => l.title !== "Beta") }, "")
            on("Gamma", "gone: the one in its place")
            pk.reply("playlists", { place: "mine", lists: [] }, "")
            onStop("Search", "none left")
        }

        function test_new_playlist() {
            start()
            toLists()
            tabs(["New playlist"])
            keyClick(Qt.Key_Space)
            onStop("Name")
            compare(pk.stateForTest().newOpen, true)
            keyClick(Qt.Key_X)
            keyClick(Qt.Key_Tab)
            onStop("Description")
            tabs(["Create", "Cancel", "Close"])
            keyClick(Qt.Key_Space)
            on("New playlist", "back where it was opened")
            keyClick(Qt.Key_Return)
            onStop("Name")
            keyClick(Qt.Key_Escape)
            on("New playlist", "Esc closes the form only")
            verify(pk.opened)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Delete)
            keyClick(Qt.Key_Return)
            compare(asked("playlist_create").length, 0, "no name: nothing")
            keyClick(Qt.Key_X)
            keyClick(Qt.Key_Return)
            compare(asked("playlist_create"), [{ name: "x", description: "" }])
            tryVerify(() => opener.activeFocus, 1000, "the form and the picker are closed")
            compare(pk.stateForTest().newOpen, false)
        }

        function test_opened_again_it_starts_over() {
            start()
            toLists()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !pk.visible)
            tryVerify(() => opener.activeFocus)
            start()
            toLists()
        }

        // High contrast marks the open place in a light blue: a black outline.
        function test_the_outline_in_high_contrast() {
            theme.highContrast = true
            start()
            tabs(["My lists"])
            verify(Qt.colorEqual(outline(focused()).border.color, "#000000"))
            keyClick(Qt.Key_Down)
            verify(Qt.colorEqual(outline(focused()).border.color, "#FFFFFF"))
        }

        function test_the_mouse_takes_no_focus() {
            start()
            tryVerify(() => named(pk.contentItem, "Gamma").length === 1)
            const row = named(pk.contentItem, "Gamma")[0]
            mouseClick(row, 200, 20)
            compare(pk.picked.title, "Gamma")
            verify(!row.activeFocus)
        }
    }
}
