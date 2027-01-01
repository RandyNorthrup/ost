// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A file's Details pane by keyboard (DetailsPane.qml, TASK-0857): every button
// and box is a Tab stop, in the order they read, a box's Cancel and Submit
// once there is something in it. The feed read again leaves the keyboard on its
// comment; a comment edited, answered or deleted never leaves it nowhere.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend; userName: "Me" }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }

    // The list's FileActions, as far as the pane uses it.
    QtObject {
        id: fileActions
        property var item: null
        property var asked: []
        function popup(it) { asked = asked.concat([["popup", it.name]]) }
        function act(label) { asked = asked.concat([["act", label]]) }
        function copy(url) { asked = asked.concat([["copy", url]]) }
    }
    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        x: 40; width: 304; height: 560
        sourceComponent: Ost.DetailsPane {
            actions: fileActions
            onDismissed: { item = null; folder = null; visible = false }
        }
    }
    Rectangle { id: after; objectName: "after"; y: 570; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "DetailsPaneKeys"
        scene: top
        readonly property var v: made.item

        function comment(id, author, mine, more) { return Object.assign({ kind: "comment", comment_id: id, author: author, mine: mine, text: "Text " + id, source: "Text " + id, time: "Just now", tip: "", group: "Today", replies: [] }, more || {}) }
        function details(activities) {
            return { people: [{ name: "Ann", oid: "a" }], links: true, thumbnail: "", oids: {}, direct_url: "https://example.com/f",
                     details: { activities: activities, notify: true, created: "1/1/2026", modified: "1/2/2026", type_text: "txt File", path: ["My files", "f.txt"], comments_disabled: false } }
        }
        readonly property var feed: [comment("1", "Me", true), comment("2", "Ann", false), { kind: "edit", text: "You edited <b>f.txt</b>", mine: false, time: "Just now", tip: "", group: "Today" }, comment("3", "Me", true)]
        /// The pane's requests so far, by what they ask.
        function asked(kind) { return filesBackend.mockCalls.filter(c => c[0] === "driveAction" && c[1].endsWith(kind)) }
        /// The answer to the newest one of `kind`.
        function answer(kind, result, err) {
            const all = asked(kind)
            verify(all.length > 0, kind + " was asked")
            filesBackend.driveActionDone(all[all.length - 1][1], JSON.stringify(result || {}), err || "")
        }
        function init() {
            // (Presence.qml is a singleton only in the app's own module; a used
            // MenuPopup's rows say "of null" as it is destroyed with its row.)
            guard(new RegExp("^(?![\\s\\S]*(Presence|MenuPopup\\.qml:[\\d:]+ TypeError: Cannot read property '\\w+' of null))[\\s\\S]*(" + faults.source + ")"))
            made.active = false
            made.active = true
            filesBackend.mockCalls = []
            backend.mockCalls = []
            v.item = { id: "f", name: "f.txt", kind: "txt", size: 3, web_url: "https://example.com/w" }
            answer("details", details(feed))
            waitForRendering(v)
            before.forceActiveFocus()
            fileActions.asked = []
        }
        readonly property string view: "Activity feed view options. Selected view option is All activity"
        readonly property string bell: "Notifications for item activity. Select to turn off notifications"
        readonly property var head: ["Options", "Dismiss", "Add people", "Shared via link, manage access", "Manage access", view, bell]
        function box() { keyClick(Qt.Key_Tab); onStop("Comment input") }
        function type(text) { for (const c of text) keyClick(c) }
        function toBox() { tabs(head); box() }
        /// The comment whose row the focus is in.
        function row() { for (let p = focused(); p; p = p.parent) if (p.rowKey !== undefined) return p.rowKey; return "" }

        function test_order() {
            toBox()
            compare(row(), "", "the box for a new one")
            tabs(["Show actions"])
            compare(row(), "c1")
            box()
            compare(row(), "c1")
            box()
            compare(row(), "c2", "somebody else's has no actions")
            tabs(["Show actions"])
            compare(row(), "c3")
            box()
            tabs(["Copy direct link"])
            const y = focused().mapToItem(v, 0, 0).y
            verify(y > 0 && y + focused().height <= v.height, "the pane scrolls along")
            keyClick(Qt.Key_Return)
            compare(fileActions.asked, [["copy", "https://example.com/f"]])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Copy direct link")
        }

        function test_header_and_access_once_each() {
            tabs(["Options"])
            keyClick(Qt.Key_Return)
            tabs(["Dismiss", "Add people"])
            keyClick(Qt.Key_Space)
            tabs(["Shared via link, manage access"])
            keyClick(Qt.Key_Return)
            tabs(["Manage access"])
            keyClick(Qt.Key_Space)
            compare(fileActions.asked, [["popup", "f.txt"], ["act", "Share"], ["act", "Manage access"], ["act", "Manage access"]])
        }

        function test_dismissed() {
            tabs(["Options", "Dismiss"])
            keyClick(Qt.Key_Space)
            verify(!v.visible)
            onStop("after", "on to what follows")
        }

        function test_view_and_bell() {
            tabs(head.slice(0, 6))
            keyClick(Qt.Key_Return)
            onStop("All activity")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.commentsOnly, true)
            on("Activity feed view options. Selected view option is Comments")
            tabs([bell])
            keyClick(Qt.Key_Space)
            compare(v.notify, false)
            compare(asked("notify").length, 1)
            on("Notifications for item activity. Select to turn on notifications")
        }

        function test_comment() {
            toBox()
            type("hi")
            tabs(["Cancel"])
            keyClick(Qt.Key_Return)
            onStop("Comment input", "emptied: back in the box")
            compare(focused().text, "")
            type("yo")
            tabs(["Cancel", "Submit comment"])
            keyClick(Qt.Key_Space)
            compare(asked("comment").length, 1)
            compare(JSON.parse(asked("comment")[0][3]).text, "yo")
            answer("comment")
            onStop("Comment input", "sent: back in the box")
            compare(row(), "")
        }

        function test_reply_and_the_feed_read_again() {
            toBox()
            tabs(["Show actions"])
            box()
            type("ok")
            v.load()
            answer("details", details([comment("9", "Ann", false)].concat(feed)))
            onStop("Comment input", "the feed came in again")
            compare(row(), "c1")
            compare(focused().text, "ok", "with what was typed")
            tabs(["Cancel", "Submit comment"])
            keyClick(Qt.Key_Return)
            compare(asked("reply_comment").length, 1)
            compare(JSON.parse(asked("reply_comment")[0][3]), { id: "1", text: "ok" })
            onStop("Comment input")
            compare(row(), "c1")
            answer("reply_comment")
            answer("details", details([comment("1", "Me", true, { replies: [{ id: "r", author: "You", author_email: "", mine: true, text: "ok", time: "Just now" }] })].concat(feed.slice(1))))
            onStop("Comment input")
            compare(row(), "c1", "still on its comment")
        }

        function startEdit() {
            toBox()
            tabs(["Show actions"])
            keyClick(Qt.Key_Return)
            onStop("Edit comment")
            keyClick(Qt.Key_Return)
            onStop("Comment input", "the edit box")
            compare(focused().text, "Text 1")
        }
        function test_edit() {
            startEdit()
            tabs(["Cancel"])
            keyClick(Qt.Key_Backtab)
            onStop("Comment input")
            compare(focused().text, "Text 1", "no tab typed")
            keyClick(Qt.Key_Escape)
            on("Show actions", "given up: on the comment's button")
            compare(row(), "c1")
            keyClick(Qt.Key_Space)
            onStop("Edit comment")
            keyClick(Qt.Key_Return)
            onStop("Comment input")
            type("a")
            tabs(["Cancel", "Submit comment"])
            keyClick(Qt.Key_Return)
            compare(JSON.parse(asked("edit_comment")[0][3]), { id: "1", text: "Text 1a" })
            compare(asked("edit_comment").length, 1)
            answer("edit_comment")
            answer("details", details([comment("1", "Me", true, { text: "Text 1a", source: "Text 1a", edited: true })].concat(feed.slice(1))))
            on("Show actions", "sent: on the comment's button")
            compare(row(), "c1")
        }

        function test_edit_cancelled() {
            startEdit()
            tabs(["Cancel"])
            keyClick(Qt.Key_Space)
            on("Show actions")
            compare(asked("edit_comment").length, 0)
        }

        function test_delete() {
            toBox()
            tabs(["Show actions"])
            const ask = () => {
                keyClick(Qt.Key_Return)
                onStop("Edit comment")
                keyClick(Qt.Key_Down)
                keyClick(Qt.Key_Return)
                on("Cancel", "the question, on its safe side")
            }
            ask()
            keyClick(Qt.Key_Return)
            on("Show actions")
            compare(asked("delete_comment").length, 0)
            ask()
            tabs(["Yes"])
            keyClick(Qt.Key_Return)
            compare(JSON.parse(asked("delete_comment")[0][3]), { id: "1" })
            on("Show actions")
            answer("delete_comment")
            answer("details", details(feed.slice(1)))
            onStop("Comment input", "its comment went")
            compare(row(), "")
        }

        // A click in a box that shows in part: the pane stays under the pointer.
        function test_a_press_scrolls_nothing() {
            toBox()
            tabs(["Show actions"])
            box()
            const reply = focused(), flick = v.children.find(c => c.contentItem)
            before.forceActiveFocus()
            const top = reply.mapToItem(flick.contentItem, 0, 0).y
            flick.contentY = Math.round(top - flick.height + 10)
            waitForRendering(v)
            const y = flick.contentY
            mousePress(reply, 10, 5)
            verify(reply.activeFocus)
            waitForRendering(v)
            wait(0)
            compare(flick.contentY, y)
            mouseRelease(reply, 10, 5)
            compare(flick.contentY, y)
        }

        function test_a_folder() {
            v.folder = { name: "Docs", drive_id: "d", item_id: "i" }
            v.item = null
            tabs(["Dismiss"])
            keyClick(Qt.Key_Tab)
            onStop("after", "only its name and activity")
        }
    }
}
