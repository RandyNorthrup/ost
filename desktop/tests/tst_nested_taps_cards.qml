// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Nested TapHandlers in cards and channel post bodies (TASK-1235):
// - CardResponseBar's Close inside HeroCard (Conversation, PostBody)
// - AdaptiveCard's inner actions and inputs inside a card, column set, column
//   or container that has an action itself (links in it still open)
// - UrlPreviewCard's Expand and Remove inside a clickable preview card
// - PostBody images/CodeCard and OdslCards inside ChannelPosts' cut-post expand
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ linkHref: u => u, regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
        Backends.files = filesBackend
    }

    QtObject {
        id: postHost
        property string editingId: ""
        property string chatId: "19:cards-nested@thread.tacv2"
        property string chatName: "General"
        property string teamId: "t1"
        property string teamName: "Contoso"
        property var quickReactions: ["like", "heart"]
        property var suggested: []
        property var openMenus: []
        function replyAttached(list, i) { return false }
        function dayLabel(t) { return "" }
        function conversationStamp(t) { return "" }
        function highlight(m) { return null }
        function menuOpenFor(id) { return false }
        function splitReactions(reactions) { return { main: reactions || [], overflow: [] } }
        function suggestedAction(m, act) { suggested = suggested.concat([act]) }
    }

    Component {
        id: heroWithResponseComp
        Ost.HeroCard {
            id: hc
            property int cardTaps: 0
            property int barDismisses: 0
            property bool hideOnDismiss: false
            x: 20; y: 20
            content: ({ title: "Lunch", text: "Pick one", tap: { type: "imBack", value: "card" } })
            bottomExtra: bar.visible ? 28.67 : 0
            onImBack: cardTaps++
            Ost.CardResponseBar {
                id: bar
                visible: true
                anchors.bottom: parent.bottom
                width: parent.width
                text: "Your response was sent to the app"
                onDismissed: { hc.barDismisses++; if (hc.hideOnDismiss) bar.visible = false }
            }
        }
    }

    Component {
        id: adaptiveComp
        Ost.AdaptiveCard {
            id: ac
            property var ran: []
            x: 20; y: 20
            cardWidth: 448
            content: ({
                type: "AdaptiveCard",
                version: "1.4",
                body: [{
                    type: "ColumnSet",
                    selectAction: { type: "Action.Submit", data: "set" },
                    columns: [
                        { type: "Column", width: "stretch", selectAction: { type: "Action.Submit", data: "col" }, items: [{ type: "TextBlock", text: "Column action" }] },
                        { type: "Column", width: "stretch", items: [{ type: "TextBlock", text: "Plain column" }] }
                    ]
                }]
            })
            onAction: a => ran = ran.concat([a.data])
        }
    }

    Component {
        id: anyCardComp
        Ost.AdaptiveCard {
            property var ran: []
            x: 20; y: 20
            cardWidth: 448
            onAction: a => ran = ran.concat([a.data])
        }
    }

    Component {
        id: urlPreviewComp
        Ost.UrlPreviewCard {
            property int expands: 0
            property int removes: 0
            x: 20; y: 20
            clickable: true
            removable: true
            expandable: true
            preview: ({ url: "https://example.invalid/spec", title: "Design spec", description: "Nested tap test" })
            onExpandRequested: expands++
            onRemoveRequested: removes++
        }
    }

    function msg(id, text, extra) {
        return Object.assign({ id: id, kind: "message", text: text, html: "<p>" + text + "</p>", sender: "OST Test 1",
                               sender_mri: "8:orgid:a", mine: false, time: "2026-12-20T10:00:00.000Z",
                               reactions: [], files: [] }, extra || {})
    }

    NestedTapCase {
        name: "NestedTapsCards"


        function test_card_response_bar_close_acts_once_inside_hero_card() {
            const hc = createTemporaryObject(heroWithResponseComp, top)
            verify(hc)
            waitForRendering(hc)
            const closeBtn = find(hc, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Close")
            verify(closeBtn, "CardResponseBar Close button")

            mouseClick(closeBtn, closeBtn.width / 2, closeBtn.height / 2)
            compare(hc.barDismisses, 1, "Close dismissed the bar")
            compare(hc.cardTaps, 0, "Close must not also run HeroCard tap")

            // Outer action still works right beside the control.
            mouseClick(hc, 20, 20)
            compare(hc.cardTaps, 1, "HeroCard tap still runs beside Close")
            compare(hc.barDismisses, 1, "HeroCard click did not dismiss")

            // Double click on Close does not trigger HeroCard tap.
            hc.barDismisses = 0; hc.cardTaps = 0
            mouseDoubleClickSequence(closeBtn, closeBtn.width / 2, closeBtn.height / 2)
            compare(hc.cardTaps, 0, "double-click on Close does not run HeroCard tap")

            // Long press does nothing extra.
            hc.barDismisses = 0; hc.cardTaps = 0
            longPress(closeBtn, closeBtn.width / 2, closeBtn.height / 2)
            compare(hc.barDismisses, 0, "long press on Close does not dismiss")
            compare(hc.cardTaps, 0, "long press on Close does not run HeroCard tap")

            // Press dragged away onto the card does nothing.
            dragAway(closeBtn, closeBtn.width / 2, closeBtn.height / 2, -60, -40)
            compare(hc.barDismisses, 0, "drag away does not dismiss")
            compare(hc.cardTaps, 0, "drag away does not run HeroCard tap")
        }

        function test_adaptive_card_column_select_action_acts_once_inside_column_set() {
            const ac = createTemporaryObject(adaptiveComp, top)
            verify(ac)
            let colText = null, plainText = null
            tryVerify(() => {
                colText = find(ac, i => i.visible && i.width > 0 && i.height > 0 && i.text && String(i.text).indexOf("Column action") >= 0)
                plainText = find(ac, i => i.visible && i.width > 0 && i.height > 0 && i.text && String(i.text).indexOf("Plain column") >= 0)
                return !!colText && !!plainText
            }, 2000, "columns rendered")
            waitForRendering(ac)

            mouseClick(colText, colText.width / 2, colText.height / 2)
            compare(ac.ran, ["col"], "column click runs column selectAction only, not ColumnSet's")

            // Outer ColumnSet action works right beside the column.
            ac.ran = []
            mouseClick(plainText, plainText.width / 2, plainText.height / 2)
            compare(ac.ran, ["set"], "clicking the plain column beside it runs ColumnSet selectAction")

            // Double click does not run ColumnSet action.
            ac.ran = []
            mouseDoubleClickSequence(colText, colText.width / 2, colText.height / 2)
            compare(ac.ran, ["col", "col"], "double-click runs no ColumnSet action")

            // Long press does nothing.
            ac.ran = []
            longPress(colText, colText.width / 2, colText.height / 2)
            compare(ac.ran, [], "long press runs nothing")

            // Drag away onto plain column does nothing.
            dragAway(colText, colText.width / 2, colText.height / 2, 240, 0)
            compare(ac.ran, [], "drag away runs nothing")
        }

        function submit(data) { return { type: "Action.Submit", data: data } }
        function block(text) { return { type: "TextBlock", wrap: true, text: text } }
        function textItem(scope, text) { return find(scope, i => i.visible && i.width > 0 && i.height > 0 && i.linkAt !== undefined && String(i.text).indexOf(text) >= 0) }

        // A card with an action of its own around everything a body can hold: the
        // card's action must not go out with (or instead of) the inner one.
        function test_inside_a_card_with_an_action_everything_acts_alone_data() {
            const inside = [block("Inner text")]
            return [
                { tag: "container", body: [{ type: "Container", selectAction: submit("inner"), items: inside }], ran: ["inner"] },
                { tag: "column set", body: [{ type: "ColumnSet", selectAction: submit("inner"), columns: [{ type: "Column", width: "stretch", items: inside }] }], ran: ["inner"] },
                { tag: "column", body: [{ type: "ColumnSet", columns: [{ type: "Column", width: "stretch", selectAction: submit("inner"), items: inside }] }], ran: ["inner"] },
                { tag: "container in a column", body: [{ type: "ColumnSet", columns: [{ type: "Column", width: "stretch", selectAction: submit("column"), items: [{ type: "Container", selectAction: submit("inner"), items: inside }] }] }], ran: ["inner"] },
                { tag: "image", body: [{ type: "Image", url: "https://example.invalid/a.png", width: "80px", height: "80px", selectAction: submit("inner") }], at: i => i.width === 80 && i.height === 80, ran: ["inner"] },
                { tag: "toggle", body: [{ type: "Input.Toggle", id: "in", title: "Inner text", value: "false" }], ran: [], value: "true" },
                { tag: "choice", body: [{ type: "Input.ChoiceSet", id: "in", style: "expanded", choices: [{ title: "Other", value: "o" }, { title: "Inner text", value: "i" }] }], ran: [], value: "i" },
                { tag: "carousel's arrow", body: [{ type: "Carousel", pages: [{ type: "CarouselPage", items: inside }, { type: "CarouselPage", items: [block("Second page")] }] }], at: i => i.Accessible.name === "Next page", ran: [] },
                { tag: "carousel's dot", body: [{ type: "Carousel", pages: [{ type: "CarouselPage", items: inside }, { type: "CarouselPage", items: [block("Second page")] }] }], at: i => i.Accessible.name === "Page 2 of 2", ran: [] },
                { tag: "carousel's page", body: [{ type: "Carousel", pages: [{ type: "CarouselPage", selectAction: submit("inner"), items: inside }] }], ran: ["inner"] },
                // (An icon without a name: nothing is fetched, its place takes the click.)
                { tag: "icon", body: [{ type: "Icon", name: "", selectAction: submit("inner") }], at: i => i.sourceSize !== undefined && i.width === 32 && i.height === 32, ran: ["inner"] },
                { tag: "dropdown", body: [{ type: "Input.ChoiceSet", id: "in", placeholder: "Inner text", choices: [{ title: "One", value: "1" }] }], ran: [] },
                { tag: "button", body: [{ type: "ActionSet", actions: [{ type: "Action.Submit", title: "Inner text", data: "inner" }] }], ran: ["inner"] },
                { tag: "plain text", body: inside, ran: ["card"] }
            ]
        }
        function test_inside_a_card_with_an_action_everything_acts_alone(row) {
            const ac = createTemporaryObject(anyCardComp, top, { content: { type: "AdaptiveCard", version: "1.6", selectAction: submit("card"), body: row.body } })
            verify(ac)
            let inner = null
            tryVerify(() => !!(inner = row.at ? find(ac, i => i.visible && row.at(i)) : find(ac, i => i.visible && i.width > 0 && i.height > 0 && String(i.text || "").indexOf("Inner text") >= 0)), 2000, row.tag)
            waitForRendering(ac)
            mouseClick(inner, 8, inner.height / 2)
            compare(ac.ran, row.ran)
            if (row.value) compare(ac.values["in"], row.value)
        }

        function test_a_link_in_a_card_with_an_action_still_opens_data() {
            const items = [block("See [the site](https://example.invalid/x) now")]
            return [
                { tag: "card", card: { selectAction: submit("card"), body: items } },
                { tag: "column", card: { body: [{ type: "ColumnSet", columns: [{ type: "Column", width: "stretch", selectAction: submit("column"), items: items }] }] } },
                { tag: "container", card: { body: [{ type: "Container", selectAction: submit("container"), items: items }] } }
            ]
        }
        function test_a_link_in_a_card_with_an_action_still_opens(row) {
            const ac = createTemporaryObject(anyCardComp, top, { content: Object.assign({ type: "AdaptiveCard", version: "1.5" }, row.card) })
            verify(ac)
            let t = null
            tryVerify(() => !!(t = textItem(ac, "the site")), 2000, "the text")
            // (The columns take their widths once drawn: only then is the link in its place.)
            waitForRendering(ac)
            let x = 0
            while (x < t.width && !t.linkAt(x, 10)) ++x
            verify(x < t.width, "the link")
            backend.mockCalls = []
            mouseClick(t, x + 4, 10)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").map(c => c[1]), ["https://example.invalid/x"])
            compare(ac.ran, [], "the action around it")
        }

        function test_url_preview_expand_and_remove_do_not_open_link() {
            const card = createTemporaryObject(urlPreviewComp, top)
            verify(card)
            waitForRendering(card)
            const expandBtn = find(card, i => i.visible && i.Accessible.name === "Expand preview")
            const removeBtn = find(card, i => i.visible && i.Accessible.name === "Remove URL Preview")
            verify(expandBtn && removeBtn, "Expand and Remove buttons")

            const opened = () => backend.mockCalls.filter(c => c[0] === "openExternal").length

            backend.mockCalls = []
            mouseClick(expandBtn, expandBtn.width / 2, expandBtn.height / 2)
            compare(card.expands, 1, "Expand requested once")
            compare(opened(), 0, "Expand must not also open link")

            backend.mockCalls = []
            mouseClick(removeBtn, removeBtn.width / 2, removeBtn.height / 2)
            compare(card.removes, 1, "Remove requested once")
            compare(opened(), 0, "Remove must not also open link")

            // Outer link opens right beside the controls.
            backend.mockCalls = []
            mouseClick(card, 140, 50)
            compare(opened(), 1, "clicking card body opens link once")
            compare(card.expands, 1); compare(card.removes, 1)

            // Double click, long press, drag away on Expand and Remove.
            for (const btn of [expandBtn, removeBtn]) {
                backend.mockCalls = []; card.expands = 0; card.removes = 0
                mouseDoubleClickSequence(btn, btn.width / 2, btn.height / 2)
                compare(opened(), 0, "double-click on " + btn.Accessible.name + " does not open link")

                backend.mockCalls = []; card.expands = 0; card.removes = 0
                longPress(btn, btn.width / 2, btn.height / 2)
                compare(card.expands, 0); compare(card.removes, 0); compare(opened(), 0)

                dragAway(btn, btn.width / 2, btn.height / 2, -100, 40)
                compare(card.expands, 0); compare(card.removes, 0); compare(opened(), 0)
            }
        }

        function test_cut_channel_post_image_does_not_expand_see_more() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelPosts.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const longPara = "Lead text " + "paragraph ".repeat(260)
            const messages = [
                msg("p1", "Post with image", {
                    flow: [{ pic: 0 }, { html: "<p>" + longPara + "</p>" }],
                    images: [{ url: "https://example.invalid/a.png", local_path: "", width: 120, height: 120 }]
                })
            ]
            const cp = createTemporaryObject(c, top, { width: 1000, height: 900, host: postHost, messages: messages })
            verify(cp)
            let openedImgs = 0
            cp.openImage.connect(() => openedImgs++)
            let pic = null
            tryVerify(() => {
                const slot = cp.postSlotForTest(0)
                pic = slot && find(slot, i => i.visible && i.Accessible.role === Accessible.Graphic && i.Accessible.name === "Image" && i.width > 0 && i.height > 0)
                return !!pic && !!cp.seeMoreFull["p1"] && cp.seeMoreFull["p1"] > 200
            }, 3000, "cut post image rendered")
            waitForRendering(cp)

            mouseClick(pic, pic.width / 2, pic.height / 2)
            compare(openedImgs, 1, "image opened once")
            verify(!cp.seeMoreOpen["p1"], "clicking image must not expand cut post")

            // Double click, long press, drag away on image do not expand.
            openedImgs = 0
            mouseDoubleClickSequence(pic, pic.width / 2, pic.height / 2)
            verify(!cp.seeMoreOpen["p1"], "double-click on image does not expand")
            openedImgs = 0
            longPress(pic, pic.width / 2, pic.height / 2)
            compare(openedImgs, 0); verify(!cp.seeMoreOpen["p1"])
            dragAway(pic, pic.width / 2, pic.height / 2, 200, 0)
            compare(openedImgs, 0); verify(!cp.seeMoreOpen["p1"])

            // Clicking cut post area beside image expands it.
            mouseClick(pic.parent, pic.x + pic.width + 40, pic.y + 10)
            verify(cp.seeMoreOpen["p1"] === true, "clicking beside image expands cut post")
        }

        function test_cut_channel_post_code_copy_does_not_expand_see_more() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelPosts.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const longPara = "Lead text " + "paragraph ".repeat(260)

            const cpCode = createTemporaryObject(c, top, {
                width: 1000, height: 900, host: postHost,
                messages: [msg("p2", "Post with code", {
                    flow: [{ code: { text: "const x = 1;", lang: "js", name: "JavaScript" } }, { html: "<p>" + longPara + "</p>" }]
                })]
            })
            verify(cpCode)
            let copyBtn = null
            tryVerify(() => {
                const slot = cpCode.postSlotForTest(0)
                copyBtn = slot && find(slot, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Copy code" && i.width > 0)
                return !!copyBtn && !!cpCode.seeMoreFull["p2"] && cpCode.seeMoreFull["p2"] > 200
            }, 3000, "CodeCard Copy code rendered")
            waitForRendering(cpCode)
            backend.mockCalls = []
            mouseClick(copyBtn, copyBtn.width / 2, copyBtn.height / 2)
            compare(backend.mockCalls.filter(x => x[0] === "copyText").length, 1, "code copied once")
            verify(!cpCode.seeMoreOpen["p2"], "clicking Copy code must not expand cut post")

            // Drag away & long press do nothing.
            backend.mockCalls = []
            longPress(copyBtn, copyBtn.width / 2, copyBtn.height / 2)
            compare(backend.mockCalls.filter(x => x[0] === "copyText").length, 0)
            verify(!cpCode.seeMoreOpen["p2"])
            dragAway(copyBtn, copyBtn.width / 2, copyBtn.height / 2, -60, 0)
            compare(backend.mockCalls.filter(x => x[0] === "copyText").length, 0)
            verify(!cpCode.seeMoreOpen["p2"])
        }

        function test_cut_channel_post_odsl_does_not_expand_see_more() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelPosts.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const planCmd = {
                kind: "plan",
                title: "Launch plan",
                hierarchical: true,
                tasks: [
                    { task_id: "t1", title: "Parent task", summary: true },
                    { task_id: "t2", title: "Subtask 1", parent: "t1" },
                    { task_id: "t3", title: "Subtask 2", parent: "t1" },
                    { task_id: "t4", title: "Subtask 3", parent: "t1" }
                ],
                strings: {}
            }
            const cpOdsl = createTemporaryObject(c, top, {
                width: 1000, height: 900, host: postHost,
                messages: [
                    msg("p3", "Lead", {
                        html: "<p>Lead</p>",
                        suggested: [{ kind: "odsl", statements: [{ raw: "plan", command: planCmd }] }]
                    })
                ]
            })
            verify(cpOdsl)
            let chevItem = null
            tryVerify(() => {
                const slot = cpOdsl.postSlotForTest(0)
                chevItem = slot && find(slot, i => i.visible && i.width === 16 && i.height === 20 && tapHandlers(i).some(h => h.parent === i))
                return !!chevItem && !!cpOdsl.seeMoreFull["p3"] && cpOdsl.seeMoreFull["p3"] > 200
            }, 3000, "ODSL plan chevron rendered in cut post")
            waitForRendering(cpOdsl)
            mouseClick(chevItem, chevItem.width / 2, chevItem.height / 2)
            verify(!cpOdsl.seeMoreOpen["p3"], "clicking ODSL chevron must not expand cut post")

            // Re-find chevron (Repeater rebuilds rows on collapse) for long press & drag away.
            chevItem = find(cpOdsl.postSlotForTest(0), i => i.visible && i.width === 16 && i.height === 20 && tapHandlers(i).some(h => h.parent === i))
            verify(chevItem, "rebuilt ODSL chevron")
            longPress(chevItem, chevItem.width / 2, chevItem.height / 2)
            verify(!cpOdsl.seeMoreOpen["p3"])
            dragAway(chevItem, chevItem.width / 2, chevItem.height / 2, 120, 0)
            verify(!cpOdsl.seeMoreOpen["p3"])

            // ODSL task card Text link inside cut post (inside ListView): clicking opens link
            // once without expanding cut post (guards against QQuickText grab cancellation in ListView).
            const tasksCmd = {
                kind: "tasks",
                tasks: [
                    { task_id: "tk1", title: "Ship release", status: "IN_PROGRESS", link: "https://example.invalid/task1" },
                    { task_id: "tk2", title: "Write notes", status: "NOT_STARTED", link: "https://example.invalid/task2" },
                    { task_id: "tk3", title: "Verify build", status: "NOT_STARTED", link: "https://example.invalid/task3" }
                ],
                strings: {}
            }
            const cpTasks = createTemporaryObject(c, top, {
                width: 1000, height: 900, host: postHost,
                messages: [
                    msg("p4", "Lead", {
                        html: "<p>Lead</p>",
                        suggested: [{ kind: "odsl", statements: [{ raw: "tasks", command: tasksCmd }] }]
                    })
                ]
            })
            verify(cpTasks)
            let taskLink = null
            tryVerify(() => {
                const slot = cpTasks.postSlotForTest(0)
                taskLink = slot && find(slot, i => i.visible && i.Accessible.role === Accessible.Link && i.Accessible.name === "Ship release" && i.width > 0)
                return !!taskLink && !!cpTasks.seeMoreFull["p4"] && cpTasks.seeMoreFull["p4"] > 200
            }, 3000, "ODSL task link rendered in cut post")
            waitForRendering(cpTasks)
            backend.mockCalls = []
            mouseClick(taskLink, taskLink.width / 2, taskLink.height / 2)
            compare(backend.mockCalls.filter(x => x[0] === "openExternal").length, 1, "ODSL task link opened once inside ListView")
            verify(!cpTasks.seeMoreOpen["p4"], "clicking ODSL task link must not expand cut post")
        }
    }
}
