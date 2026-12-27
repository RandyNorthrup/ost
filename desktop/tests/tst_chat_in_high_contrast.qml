// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// In High contrast what is under the pointer, or checked, is light blue, and
// what lies on it has to turn black (Theme.onFill, TASK-1305): the chat's and
// the search's rows and buttons that kept white icons and texts there. Each is
// drawn with the pointer on it and what shows is measured in the picture
// (InkTestCase.qml). In light and dark onFill gives the usual colour. Which
// icons and texts don't ask it is what tools/lint/qml_ink.py counts.
Item {
    id: top
    width: 760
    height: 700

    Ost.Theme { id: theme; dark: true; highContrast: true }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    QtObject { id: window; property bool slackShortcuts: false }
    QtObject {
        id: mainApi
        property int emoticonsVersion: 0
        function picture(id) { return "" }
    }
    // What a search page gives its cards.
    QtObject {
        id: page
        property var th: theme
        function bold(t) { return t }
        function isMe(mri) { return false }
        function presenceOf(mri) { return "" }
        function membersLine(c) { return "OST Test 3 and OST" }
        function chatDate(iso) { return "8:40 PM" }
    }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }

    InkTestCase {
        name: "ChatInHighContrast"
        when: windowShown

        function make(file, props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + file))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, props)
            verify(v)
            return v
        }
        function text(root, words) {
            const it = find(root, i => i.font !== undefined && typeof i.text === "string" && i.text.replace(/<[^>]*>/g, "") === words)
            verify(it, "\"" + words + "\" shows")
            return it
        }
        /// Nothing that shows in `it` is faint with the pointer on it.
        function readable(it, expected, x, y) {
            mouseMove(it, 1, 1)
            mouseMove(it, x === undefined ? it.width / 2 : x, y === undefined ? it.height / 2 : y)
            waitForRendering(top, 200)
            verify(drawnFills(it).indexOf(String(theme.hcHighlight)) >= 0, "the pointer lights it: " + drawnFills(it))
            compare(faint(it, expected), "", (expected || []).join(", ") + " under the pointer")
        }
        /// The fills a row draws, itself and beside its texts.
        function drawnFills(it) { return [it, ...it.children].filter(i => i.visible && i.color !== undefined && i.radius !== undefined).map(i => String(i.color)) }
        function init() { mouseMove(top, top.width - 1, top.height - 1) }

        function test_search_suggestions() {
            const now = Date.now(), iso = ms => new Date(now + ms * 60000).toISOString()
            const s = make("SearchSuggest.qml", { width: 664, maxHeight: 690, query: "ost", local: [
                { id: "MESSAGES", title: "Recent messages", items: [
                    { kind: "message", title: "OST is here", sender: "Bo", sender_mri: "8:orgid:b", thread: "19:a@thread.v2", time: "2026-12-23T10:00:00Z", topic: "Plans", channel: "", icons: ["attach"] }] },
                { id: "MEETINGS", title: "Meetings", items: [
                    { kind: "event", title: "OST sync", who: "Ada", start: iso(-5), end: iso(25), recurring: true }] },
                { id: "SLASH", title: "", items: [{ kind: "moreapps", title: "More apps" }] }] })
            waitForRendering(s)
            const line = words => { let it = text(s, words); while (it.it === undefined && it.parent) it = it.parent; return it }
            readable(line("OST sync"), ["icon arrow-repeat-all-16"])
            readable(line("OST is here"), [])
            readable(line("More apps"), ["More apps"])
        }

        function test_people_in_the_search() {
            const s = make("SearchSuggest.qml", { width: 664, maxHeight: 690, local: [
                { id: "PEOPLE", title: "People", items: [{ kind: "person", name: "Ada Lovelace", plain_name: "Ada Lovelace", mri: "8:orgid:a" }] }] })
            waitForRendering(s)
            readable(text(s, "Ada").parent, ["Ada", "Lovelace"], 40, 70)
        }

        function test_the_cards_chevron() {
            const people = []
            for (let i = 0; i < 9; i++) people.push({ name: "OST Test " + i, mri: "8:orgid:" + i, mail: "ost-test" + i + "@example.com" })
            const c = make("SearchCarousel.qml", { width: 740, view: page, row: { kind: "people", title: "People", first: true, items: people } })
            waitForRendering(c)
            readable(find(c, i => i.objectName.indexOf("carousel-") === 0 && i.can), [])
        }

        function test_close() {
            const b = make("PopupCloseButton.qml", { th: theme, x: 20, y: 20 })
            mouseMove(b, 5, 5); mouseMove(b, 16, 16)
            tryCompare(b, "hovered", true)
            compare(faint(b, ["icon dismiss-20"]), "")
        }

        // (Selecting messages to forward: the box of one that is picked.)
        function test_a_picked_message() {
            const c = make("SelectCheck.qml", { width: 100, height: 40, message: { id: "1" },
                selection: { selecting: true, selectedIds: ["1"], reason: m => "" } })
            compare(faint(c, ["icon checkmark-12"]), "")
        }

        function test_a_dialogs_leading_button() {
            const d = make("ConfirmDialog.qml", { leadingText: "Learn more", leadingIcon: "info-16" })
            d.open()
            tryCompare(d, "opened", true)
            readable(button(d.contentItem, "Learn more"), ["Learn more", "icon info-16"])
            d.close()
            tryCompare(d, "visible", false)
        }

        function test_the_compose_boxs_bars() {
            const b = make("ComposeBox.qml", { width: 700, y: 100, storageFull: true })
            waitForRendering(b)
            readable(button(b, "Manage"), ["Manage"])
            readable(button(b, "Get more storage"), ["Get more storage"])
        }

        function test_the_shared_tab() {
            const link = { kind: "link", url: "https://example.com/a", name: "OST's plan", host: "example.com", shared: "2026-12-23T10:00:00Z", by_name: "Ada Lovelace", preview: "", ams: "" }
            const s = make("ChatSharedTab.qml", { width: 760, height: 400, ui: theme, mainApi: mainApi, items: [link], shown: true })
            s.selected = ({ [link.url + link.ams]: link })
            waitForRendering(s)
            let it = text(s, "OST's plan")
            while (it.picked === undefined && it.parent) it = it.parent
            verify(it.picked, "its row is picked")
            readable(it, ["OST's plan", "example.com", "Ada Lovelace", "icon link-20"])
        }

        // (Its two buttons show only while the pointer is on their row.)
        function test_a_downloads_buttons() {
            filesBackend.downloadsJson = JSON.stringify([{ name: "Budget.xlsx", path: "/nonexistent/Budget.xlsx", exists: true }])
            const d = make("DownloadsFlyout.qml", {})
            d.open()
            tryCompare(d, "opened", true)
            const name = text(d.contentItem, "Budget.xlsx")
            readable(name.parent, ["Budget.xlsx", "Open file", "icon folder-20", "icon delete-20"], 200)
            d.close()
            tryCompare(d, "visible", false)
        }

        function test_people_to_invite() {
            const p = make("PeoplePane.qml", { width: 360, height: 400, canInvite: true })
            waitForRendering(p)
            const field = find(p, i => i.Accessible && i.Accessible.role === Accessible.EditableText && i.Accessible.name === p.invitePlaceholder)
            field.forceActiveFocus()
            keyClick("d"); keyClick("e")
            const picker = (function look(i) { if (i.markedMri !== undefined) return i; for (const c of i.children) { const r = look(c); if (r) return r } return null })(p)
            backend.eventsReply(picker.tag, JSON.stringify({ q: "de", people: [{ mri: "8:orgid:d", name: "Dee Park", detail: "DEE" }] }))
            tryVerify(() => find(p, i => i.lit !== undefined) !== null, 2000, "the suggestions show")
            readable(find(p, i => i.lit !== undefined), ["<b>De</b>e Park"])
        }
    }
}
