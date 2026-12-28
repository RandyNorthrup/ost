// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A card whose whole body is a button takes the press at once (TASK-1235). In a
// message list the list must still get a drag that starts on it, by mouse and by
// touch, and then nothing in the card runs; a click or tap that stays runs it
// once, and the post around it does nothing.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: board
    width: 700
    height: 600
    /// What ran, in order.
    property var ran: []
    function did(what) { ran = ran.concat([what]) }

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ linkHref: u => u }) }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHostBackend }

    // An adaptive card with these elements; `own`: the whole card is an action.
    component Adaptive: Ost.AdaptiveCard {
        property bool own: false
        property var elements: []
        cardWidth: 448
        content: Object.assign({ type: "AdaptiveCard", version: "1.5", body: elements }, own ? { selectAction: { type: "Action.Submit", data: "act" } } : {})
        onAction: a => board.did(a.data)
    }
    readonly property var press: ({ type: "Action.Submit", data: "act" })
    readonly property var words: [{ type: "TextBlock", text: "Open the report" }]

    Component { id: heroComp; Ost.HeroCard { content: ({ title: "Lunch", text: "Open the report", tap: { type: "imBack", value: "act" } }); onImBack: b => board.did(b.value) } }
    Component { id: listComp; Ost.ListCard { content: ({ title: "Files", items: [{ type: "resultItem", title: "Open the report", subtitle: "Edited today", tap: { type: "imBack", value: "act" } }] }); onImBack: b => board.did(b.value) } }
    Component { id: wholeComp; Adaptive { own: true; elements: board.words } }
    Component { id: containerComp; Adaptive { elements: [{ type: "Container", selectAction: board.press, items: board.words }] } }
    Component { id: columnComp; Adaptive { elements: [{ type: "ColumnSet", columns: [{ type: "Column", width: "stretch", selectAction: board.press, items: board.words }] }] } }
    Component { id: columnSetComp; Adaptive { elements: [{ type: "ColumnSet", selectAction: board.press, columns: [{ type: "Column", width: "stretch", items: board.words }] }] } }
    Component { id: buttonComp; Adaptive { elements: [{ type: "ActionSet", actions: [{ type: "Action.Submit", title: "Open the report", data: "act" }] }] } }
    Component {
        id: taskComp
        Ost.OdslCards {
            width: 600
            message: ({ id: "m1", suggested: [{ kind: "odsl", statements: [
                { raw: "s0", command: { kind: "tasks", strings: {}, tasks: [{ task_id: "t1", title: "Open the report", status: "IN_PROGRESS", link: "https://example.invalid/t" }] } }] }] })
        }
    }
    Component { id: loopComp; Ost.LoopCard { width: 600; mode: "embed"; live: false; webWarm: []; name: "Open the report"; componentUrl: "https://example.invalid/loop" } }

    Component { id: clipComp; Ost.VideoClipCard { videoClip: ({ id: "clip-1", duration: 60, url: "https://example.invalid/clip" }); onState_Changed: board.did("act") } }

    Component {
        id: chatComp
        ListView {
            id: messages
            property Component card
            width: 700; height: 600
            model: 12
            delegate: Item {
                width: 700; height: 300
                TapHandler { onTapped: board.did("post") }
                Loader { x: 20; y: 20; sourceComponent: messages.card }
            }
        }
    }

    NestedTapCase {
        name: "NestedTapsDrags"

        function kinds() {
            return [
                { tag: "hero card", card: heroComp }, { tag: "list card's item", card: listComp },
                { tag: "adaptive card", card: wholeComp }, { tag: "container", card: containerComp },
                { tag: "column", card: columnComp }, { tag: "column set", card: columnSetComp },
                { tag: "adaptive card's button", card: buttonComp },
                { tag: "Loop page's name", card: loopComp }, { tag: "task card's link", card: taskComp },
                { tag: "video clip", card: clipComp }
            ]
        }
        function init() { board.ran = []; backend.mockCalls = [] }
        /// What ran: the actions, and "act" for a link that was opened.
        function acts() { return board.ran.concat(backend.mockCalls.filter(c => c[0] === "openExternal").map(() => "act")).join() }
        /// The list, in its middle, and the point on the card's text at its top.
        function chat(row) {
            const list = createTemporaryObject(chatComp, board, { card: row.card })
            list.contentY = 1200
            waitForRendering(list)
            const post = list.itemAtIndex(4)
            const text = find(post, i => i.visible && i.width > 0 && (String(i.text || "").indexOf("Open the report") >= 0 || String(i.Accessible.name).startsWith("Play video.")))
            verify(text, "the card's text, or a clip's Play")
            const at = text.mapToItem(board, 8, text.height / 2)
            verify(at.y > 0 && at.y < 300, "in view at " + at.y)
            return { list: list, x: at.x, y: at.y }
        }

        function test_a_drag_from_a_card_scrolls_the_list_data() {
            const by = touch => kinds().map(k => Object.assign({}, k, { tag: k.tag + (touch ? ", touch" : ", mouse"), touch: touch }))
            return by(false).concat(by(true))
        }
        function test_a_drag_from_a_card_scrolls_the_list(row) {
            const c = chat(row), steps = 12
            if (row.touch) {
                const t = touchEvent(board)
                t.press(0, board, c.x, c.y).commit()
                for (let i = 1; i <= steps; ++i) t.move(0, board, c.x, c.y + 10 * i).commit()
                t.release(0, board, c.x, c.y + 10 * steps).commit()
            } else {
                mousePress(board, c.x, c.y)
                for (let i = 1; i <= steps; ++i) mouseMove(board, c.x, c.y + 10 * i)
                mouseRelease(board, c.x, c.y + 10 * steps)
            }
            tryVerify(() => !c.list.moving, 5000, "the list came to rest")
            verify(1200 - c.list.contentY >= 60, "the list moved " + (1200 - c.list.contentY))
            compare(acts(), "", "and nothing ran")
        }

        function test_a_click_in_the_list_still_runs_it_once_data() { return test_a_drag_from_a_card_scrolls_the_list_data() }
        function test_a_click_in_the_list_still_runs_it_once(row) {
            const c = chat(row)
            if (row.touch) touchTap(board, c.x, c.y)
            else mouseClick(board, c.x, c.y)
            compare(acts(), "act")
            compare(c.list.contentY, 1200, "the list stays")
        }
    }
}
