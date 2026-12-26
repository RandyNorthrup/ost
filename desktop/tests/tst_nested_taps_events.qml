// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Events' cards (TASK-1207 #3): a button on a card (Join, Copy event page
// link, More, Edit...) acts once and doesn't open the event as well; a
// click elsewhere on the card opens it; and a press on a card's button
// that becomes a drag still scrolls the list. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1300
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    ChatBackend { id: chatBackend }
    // (A context property in the app: the web apps' profile.)
    QtObject { id: webAppsProfile }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend; Backends.chat = chatBackend }

    // (540 tall: the cards are a little taller than the page, which scrolls.)
    Component { id: eventsComponent; Ost.EventsView { width: 1300; height: 540 } }
    Component { id: spyComponent; SignalSpy {} }

    TestCase {
        name: "NestedTapsEvents"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (const k of item.children) { const f = find(k, pred); if (f) return f }
            return null
        }
        function card(i) {
            const now = Date.now()
            return { id: "ev" + i, title: "Town hall " + i, state: "Published", role: "Attendee",
                     start: new Date(now - 60000).toISOString(), end: new Date(now + 3600000).toISOString(),
                     join_url: "https://teams.microsoft.com/l/meetup-join/ev" + i, site_url: "https://events.example/ev" + i }
        }
        function make() {
            const v = createTemporaryObject(eventsComponent, top)
            verify(v)
            v.welcome = false
            v.tab = "discover"
            const list = []
            for (let i = 0; i < 12; i++) list.push(card(i))
            v.discoverData = { filtered: list }
            return v
        }
        // The first card's Join (a Btn: its text).
        function joinOf(v) {
            let t = null
            // (One in the page's view, not under its bottom edge.)
            const shown = i => { const p = i.mapToItem(v, 0, 0); return p.y > 60 && p.y + i.height < v.height - 4 }
            tryVerify(() => !!(t = find(v, i => i.visible && i.text === "Join" && i.clicked !== undefined && i.usable !== undefined && shown(i))), 3000, "a card's Join in view")
            return t
        }

        function test_join_on_an_event_card_joins_only() {
            const v = make()
            const joins = createTemporaryObject(spyComponent, top, { target: v, signalName: "joinEvent" })
            const j = joinOf(v)
            mouseClick(j, j.width / 2, j.height / 2)
            compare(joins.count, 1, "joined once")
            wait(200)
            compare(v.page, "", "the event's page doesn't open too")
        }
        function test_copy_link_on_an_event_card_copies_only() {
            const v = make()
            const j = joinOf(v)
            const copy = find(j.parent, i => i.visible && i.Accessible.name === "Copy event page link")
            verify(copy)
            mouseClick(copy, copy.width / 2, copy.height / 2)
            wait(200)
            compare(v.page, "", "the event's page doesn't open")
        }
        function test_the_card_elsewhere_opens_the_event() {
            const v = make()
            const j = joinOf(v)
            let c = j
            while (c && c.joinable === undefined) c = c.parent
            verify(c, "the card")
            mouseClick(c, c.width / 2, 20)
            tryCompare(v, "page", "event")
        }
        function test_a_press_on_join_that_drags_scrolls_the_list() {
            const v = make()
            const joins = createTemporaryObject(spyComponent, top, { target: v, signalName: "joinEvent" })
            const j = joinOf(v)
            let f = j
            while (f && f.contentY === undefined) f = f.parent
            verify(f, "the list's Flickable")
            verify(f.contentHeight > f.height, "the list scrolls: " + f.contentHeight + " in " + f.height + ", wide " + f.contentWidth + " in " + f.width)
            const y0 = f.contentY
            const p = j.mapToItem(top, j.width / 2, j.height / 2)
            mousePress(top, p.x, p.y)
            for (let dy = 10; dy <= 150; dy += 10) mouseMove(top, p.x, p.y - dy, 16)
            mouseRelease(top, p.x, p.y - 150)
            verify(f.contentY > y0 + 20, "the list scrolled: " + y0 + " -> " + f.contentY)
            compare(joins.count, 0, "not joined")
            compare(v.page, "")
        }
    }
}
