// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// In High contrast an open row, or one under the pointer, is light blue, and
// what lies on it has to turn black (Theme.onFill, TASK-1305): rows whose
// ground stands beside their texts instead of around them (Activity, Saved,
// the mentions, a profile card's contacts, "See all your teams"), and the
// buttons on them. Each is drawn lit and what shows is measured in the picture
// (InkTestCase.qml).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme; dark: true; highContrast: true }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    QtObject { id: window; function showToast(t) {} }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }

    InkTestCase {
        name: "ListsInHighContrast"
        stage: top
        when: windowShown

        readonly property string iso: "2026-12-23T10:00:00Z"
        function init() { mouseMove(top, top.width - 1, top.height - 1) }
        /// The row around the text `words`: what `key` is a property of.
        function row(root, words, key) {
            let it = text(root, words)
            while (it && it[key] === undefined) it = it.parent
            verify(it)
            return it
        }

        function test_an_activity() {
            const v = make("ActivityView.qml", { width: 900, height: 700, items: [
                { id: "a1", kind: "mention", title: "Ada Lovelace", preview: "OST ships today", time: iso, unread: true, context: "OST chat", channel: "General", emoji: "" }] })
            const it = row(v, "Ada Lovelace", "moreShown"), all = ["Ada Lovelace", "OST ships today", "OST chat", "General", "icon chevron-right-12"]
            readable(it, [...all, "icon more-20"], 200, 6)
            // Open, with the pointer elsewhere.
            v.selectedId = "a1"
            init()
            tryCompare(it, "moreShown", false)
            waitForRendering(top, 200)
            compare(drawnFills(it).indexOf("#1aebff") >= 0, true)
            compare(faint(it, all), "")
        }
        function test_a_saved_message() {
            const v = make("QuickListView.qml", { width: 900, height: 700, kind: "saved" })
            v.loaded = true
            v.items = [{ thread_id: "19:a@thread.v2", message_id: "1", topic: "Plans", sender: "Ada Lovelace", sender_mri: "8:orgid:a", preview: "OST ships today", time: iso }]
            const it = row(v, "Plans", "sel")
            v.selectedKey = v.key(it.modelData)
            readable(it, ["Plans", "icon bookmark-20-filled", "icon more-horizontal-20"], 200, 6)
        }
        function test_a_reminder() {
            const v = make("QuickListView.qml", { width: 900, height: 700, kind: "reminders" })
            chatBackend.remindersJson = JSON.stringify([{ thread_id: "19:a@thread.v2", message_id: "1", sender: "Ada Lovelace", sender_mri: "8:orgid:a", preview: "OST ships today", time: iso, due: 1798020000000, completed: 0 }])
            const it = row(v, "Ada Lovelace", "sel")
            v.selectedKey = v.key(it.modelData)
            readable(it, ["Ada Lovelace", "icon checkmark-circle-20", "icon more-horizontal-20"], 200, 6)
        }
        function test_a_mention() {
            const v = make("MentionsView.qml", { width: 900, height: 700, loaded: true, selectedId: "r1", records: [
                { record_id: "r1", thread_id: "19:a@thread.v2", message_id: "1", topic: "Plans", channel: false, sender: "Ada Lovelace", sender_mri: "8:orgid:a", preview: "OST ships today", time: iso, unread: true, saved: false }] })
            readable(row(v, "Plans", "sel"), ["Plans", "icon bookmark-20", "icon more-horizontal-20"], 200, 6)
        }
        function test_see_all_your_teams() {
            const v = make("ChatList.qml", { width: 420, height: 700, teams: [
                { id: "t1", name: "OST Team", thread_id: "19:t1@thread.tacv2", channels: [{ id: "19:ch1@thread.tacv2", name: "General", unread: false, shown: true }] }] })
            v.yourTeamsOpen = true
            tryVerify(() => !!v.rowsForTest["seeAllTeams"])
            const it = v.rowsForTest["seeAllTeams"]
            waitForRendering(top, 200)
            compare(drawnFills(it).indexOf("#1aebff") >= 0, true)
            compare(faint(it, ["See all your teams"]), "")
        }
        function test_a_contact_on_a_profile_card() {
            const card = make("ProfileCard.qml", {}), who = "8:orgid:4287e791-1b98-4963-8b94-281c50472683"
            card.request(who, "Ann Lee", "")
            backend.profileCardJson = JSON.stringify({ for: who, id: who.slice(8), displayName: "Ann Lee", mail: "ann@example.com", businessPhones: ["555 0100"] })
            tryCompare(card, "opened", true)
            readable(row(card.contentItem, "ann@example.com", "link"), ["Email", "ann@example.com", "icon mail-20", "icon copy-20"], 200, 26)
            card.close()
        }
        // A split row's two halves light on their own.
        function test_a_split_menu_row() {
            const m = make("MenuPopup.qml", { items: [{ label: "Mark all as read", icon: "checkmark-20", split: true, submenu: [{ label: "Chats" }] }] })
            m.open()
            tryCompare(m, "opened", true)
            waitForRendering(top, 200)
            const it = row(m.contentItem, "Mark all as read", "chevronItem"), label = text(m.contentItem, "Mark all as read"), chevron = find(it, i => i.name !== undefined && String(i.name).indexOf("chevron-right-") === 0)
            verify(chevron)
            mouseMove(it, 1, 1)
            mouseMove(it, 60, it.height / 2)
            waitForRendering(top, 200)
            const over = () => { const img = grabImage(top); return [label, chevron].map(i => drawn(img, top, i) >= 4.5) }
            tryVerify(() => String(over()) === "true,true", 1000, "on the label")
            compare(String(label.color), "#000000")
            compare(String(chevron.color), "#ffffff")
            mouseMove(it, it.width - 12, it.height / 2)
            tryVerify(() => String(chevron.color) === "#000000" && String(label.color) === "#ffffff", 1000, "on the chevron")
            compare(String(over()), "true,true")
            m.close()
        }
    }
}
