// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A bot's hero card with a tap action of its own (TASK-1207 #3): one click
// on one of its buttons, or on its image, runs that button's or image's
// action once and not the card's as well; a click elsewhere on the card
// runs the card's. A press on a button that becomes a drag still scrolls
// the chat. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    property var sent: []
    readonly property var content: ({
        title: "Lunch order", subtitle: "Today", text: "Pick one",
        tap: { type: "imBack", value: "card" },
        images: [{ url: "", tap: { type: "imBack", value: "image" } }],
        buttons: [{ type: "imBack", title: "Pizza", value: "pizza" }, { type: "messageBack", title: "Salad", text: "salad", value: "salad" }]
    })

    Flickable {
        id: chat
        anchors.fill: parent
        contentHeight: 2000
        Ost.HeroCard {
            id: hero
            y: 20
            content: top.content
            onImBack: b => top.sent = top.sent.concat(["imBack:" + b.value])
            onMessageBack: b => top.sent = top.sent.concat(["messageBack:" + b.value])
        }
    }

    TestCase {
        name: "NestedTapsSends"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }
        function button(name) { return find(hero, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === name) }
        function init() { top.sent = []; chat.contentY = 0; wait(450) }

        function test_a_button_runs_its_own_action_only() {
            const b = button("Pizza")
            verify(b)
            mouseClick(b, b.width / 2, b.height / 2)
            compare(top.sent, ["imBack:pizza"])
            wait(450)
            const s = button("Salad")
            mouseClick(s, s.width / 2, s.height / 2)
            compare(top.sent, ["imBack:pizza", "messageBack:salad"])
        }
        function test_the_image_runs_its_own_action_only() {
            const img = find(hero, i => i.visible && i instanceof Image)
            verify(img)
            verify(img.height > 0, "the image has room")
            mouseClick(img, img.width / 2, img.height / 2)
            compare(top.sent, ["imBack:image"])
        }
        function test_the_card_elsewhere_runs_the_cards_action() {
            mouseClick(hero, hero.width - 8, 8)
            compare(top.sent, ["imBack:card"])
        }
        function test_a_press_on_a_button_that_drags_scrolls_the_chat() {
            const b = button("Pizza")
            const p = b.mapToItem(top, b.width / 2, b.height / 2)
            mousePress(top, p.x, p.y)
            for (let dy = 10; dy <= 120; dy += 10) mouseMove(top, p.x, p.y - dy, 16)
            mouseRelease(top, p.x, p.y - 120)
            verify(chat.contentY > 40, "the chat scrolled: " + chat.contentY)
            compare(top.sent, [], "nothing sent")
        }
    }
}
