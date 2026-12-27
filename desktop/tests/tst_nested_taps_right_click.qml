// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Right-click nested TapHandlers that opened two menus at once (TASK-1235):
// - ReactionSummary pill right-click inside ChannelPosts,
//   PostThread, and DiscoverView
// - ComposeBox ToolButton32 right-click inside ChannelPosts,
//   PostThread, and a right-clickable container
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 900

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({
            regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }),
            picture: "",
            numericDate: ""
        })
    }
    ChatBackend { id: chatBackend; mockReturns: ({ sendRefusal: "" }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: window; property bool slackShortcuts: false }
    QtObject { id: chatStore; property var list: [] }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.calendar = calendarBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }

    QtObject {
        id: postHost
        property string editingId: ""
        property string chatId: "19:rc-nested@thread.tacv2"
        property string chatName: "General"
        property string teamId: "t1"
        property string teamName: "Contoso"
        property var quickReactions: ["like", "heart"]
        property var whoCalls: []
        property var menuCalls: []
        property int emojiOpens: 0
        function replyAttached(list, i) { return false }
        function dayLabel(t) { return "" }
        function conversationStamp(t) { return "" }
        function highlight(m) { return null }
        function menuOpenFor(id) { return false }
        function splitReactions(reactions) { return { main: reactions || [], overflow: [] } }
        function hoverWhoReacted() {}
        function leaveWhoReacted() {}
        function openWhoReacted(anchor, mid, rx) { whoCalls = whoCalls.concat([mid]) }
        function openMessageMenu(m, item, isPost, x, y, ctx) { menuCalls = menuCalls.concat([[m.id, ctx]]) }
        function openEmojiFor() { emojiOpens++ }
        function pillLabel(r) { return (r.key || "like") + " " + (r.count || 1) }
        function react() {}
    }

    Component {
        id: composeInRightClickComp
        Rectangle {
            id: wrap
            property int outerMenus: 0
            width: 800; height: 220
            TapHandler { acceptedButtons: Qt.RightButton; onTapped: wrap.outerMenus++ }
            Ost.ComposeBox {
                id: box
                anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom
                chatId: "19:rc-box@thread.tacv2"
                scheduleAllowed: true
                editing: false
                onSubmit: {}
            }
        }
    }

    function msg(id, text, extra) {
        return Object.assign({
            id: id, kind: "message", text: text, html: "<p>" + text + "</p>",
            sender: "OST Test 2", sender_mri: "8:orgid:me", mine: true,
            time: "2026-12-20T10:00:0" + (Number(id) % 10) + ".000Z",
            reactions: [{ key: "like", count: 2, mine: true, my_key: "like", users: ["8:orgid:me", "8:orgid:b"] }],
            files: []
        }, extra || {})
    }

    NestedTapCase {
        name: "NestedTapsRightClick"

        function find(scope, pred, seen) {
            if (!scope) return null
            const s = seen || new Set()
            if (s.has(scope)) return null
            s.add(scope)
            if (pred(scope)) return scope
            const kids = scope.children || []
            for (let i = 0; i < kids.length; ++i) {
                const f = find(kids[i], pred, s)
                if (f) return f
            }
            if (scope.contentItem && scope.contentItem !== scope) {
                const f = find(scope.contentItem, pred, s)
                if (f) return f
            }
            return null
        }
        function findAll(scope, pred, out) {
            if (!scope) return out
            if (pred(scope)) out.push(scope)
            const kids = scope.children || []
            for (let i = 0; i < kids.length; ++i) findAll(kids[i], pred, out)
            return out
        }

        function test_channel_posts_reaction_pill_right_click_opens_who_only() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelPosts.qml"))
            compare(c.status, Component.Ready, c.errorString())
            postHost.editingId = ""
            const cp = createTemporaryObject(c, top, {
                width: 1000, height: 900, host: postHost,
                messages: [msg("100", "Post body"), msg("101", "Reply body", { root_id: "100" })]
            })
            verify(cp)
            let pills = []
            tryVerify(() => {
                const slot = cp.postSlotForTest(0)
                pills = slot ? findAll(slot, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "like 2" && i.width > 0, []) : []
                return pills.length >= 2
            }, 3000, "post and reply reaction pills rendered")
            waitForRendering(cp)

            // Both the post pill and reply pill open WhoReacted only.
            for (let idx = 0; idx < 2; ++idx) {
                const pill = pills[idx]
                postHost.whoCalls = []; postHost.menuCalls = []
                mouseClick(pill, pill.width / 2, pill.height / 2, Qt.RightButton)
                compare(postHost.whoCalls.length, 1, "pill " + idx + " opened WhoReacted once")
                compare(postHost.menuCalls.length, 0, "pill " + idx + " right-click must not also open message menu")

                // Right double click, long press, drag away do not open message menu.
                postHost.whoCalls = []; postHost.menuCalls = []
                mouseDoubleClickSequence(pill, pill.width / 2, pill.height / 2, Qt.RightButton)
                compare(postHost.menuCalls.length, 0, "right double-click on pill must not open message menu")

                postHost.whoCalls = []; postHost.menuCalls = []
                longPress(pill, pill.width / 2, pill.height / 2, Qt.RightButton)
                compare(postHost.whoCalls.length, 0)
                compare(postHost.menuCalls.length, 0)

                dragAway(pill, pill.width / 2, pill.height / 2, 120, 0, Qt.RightButton)
                compare(postHost.whoCalls.length, 0)
                compare(postHost.menuCalls.length, 0)

                // Right-clicking right beside the pill opens the message menu once.
                mouseClick(pill.parent, pill.x + pill.width + 60, pill.y + pill.height / 2, Qt.RightButton)
                compare(postHost.menuCalls.length, 1, "right-clicking beside pill " + idx + " opens message menu once")
                compare(postHost.whoCalls.length, 0)
            }
        }

        function test_post_thread_reaction_pill_right_click_opens_who_only() {
            const ch = "19:pt-rc@thread.tacv2"
            const all = {}
            all[ch + ";messageid=200"] = [
                msg("200", "Thread post", { root_id: "200" }),
                msg("201", "Thread reply", { root_id: "200" })
            ]
            chatBackend.setWindowScheduledJson("[]")
            chatBackend.setScheduledJson("[]")
            chatBackend.setThreadWindowsJson(JSON.stringify(all))
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PostThread.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const pt = createTemporaryObject(c, top, { width: 900, height: 800, channelId: ch, rootId: "200" })
            verify(pt)
            let pills = []
            tryVerify(() => {
                pills = findAll(pt, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.checkable && i.width > 0 && i.height === 26, [])
                return pills.length >= 2
            }, 3000, "PostThread post and reply pills rendered")
            waitForRendering(pt)

            for (let idx = 0; idx < 2; ++idx) {
                const pill = pills[idx]
                // Locate the enclosing right-click TapHandler on the post/reply item.
                const outerR = tapHandlers(pill.parent).find(h => h.acceptedButtons === Qt.RightButton)
                verify(outerR, "outer right-click TapHandler on PostThread item " + idx)
                let outerCount = 0
                const onOuter = () => outerCount++
                outerR.tapped.connect(onOuter)
                try {
                    mouseClick(pill, pill.width / 2, pill.height / 2, Qt.RightButton)
                    compare(outerCount, 0, "PostThread pill " + idx + " right-click must not also fire outer message menu")
                    keyClick(Qt.Key_Escape)

                    // Right-clicking beside the pill fires the outer message menu once.
                    mouseClick(pill.parent, pill.x + pill.width + 60, pill.y + pill.height / 2, Qt.RightButton)
                    compare(outerCount, 1, "right-clicking beside PostThread pill " + idx + " opens message menu once")
                    keyClick(Qt.Key_Escape)
                } finally {
                    outerR.tapped.disconnect(onOuter)
                }
            }
        }

        function test_discover_view_reaction_pill_right_click_opens_who_only() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/DiscoverView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const dv = createTemporaryObject(c, top, { width: 1100, height: 900, visible: false })
            verify(dv)
            dv.visible = true
            tryVerify(() => dv.loading, 2000, "Discover loads")
            const post = msg("p1", "Discover post", { root_id: "p1" })
            chatBackend.setThreadWindowsJson(JSON.stringify({ "19:d1@thread.tacv2;messageid=p1": [post] }))
            chatBackend.channelActionResult = JSON.stringify({
                op: "discover-feed", req: dv.feedReq, ok: true,
                data: { req: dv.feedReq, items: [{
                    feedback_id: "f1", channel_id: "19:d1@thread.tacv2", post_id: "p1",
                    team_thread: "", team_group_id: ""
                }] }
            })
            let pill = null
            tryVerify(() => !!(pill = find(dv, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.checkable && i.width > 0 && i.height === 26)), 3000, "Discover reaction pill")
            waitForRendering(dv)

            const outerR = tapHandlers(pill.parent).find(h => h.acceptedButtons === Qt.RightButton)
            verify(outerR, "outer right-click TapHandler on Discover card")
            let outerCount = 0
            outerR.tapped.connect(() => outerCount++)

            mouseClick(pill, pill.width / 2, pill.height / 2, Qt.RightButton)
            compare(outerCount, 0, "Discover pill right-click must not also open message menu")
            keyClick(Qt.Key_Escape)

            mouseClick(pill.parent, pill.x + pill.width + 60, pill.y + pill.height / 2, Qt.RightButton)
            compare(outerCount, 1, "right-clicking beside Discover pill opens message menu once")
            keyClick(Qt.Key_Escape)
        }

        function test_compose_tool_button_right_click_does_not_open_outer_menu() {
            // 1. Standalone ComposeBox inside a right-clickable parent: right-clicking Send
            // opens Schedule send without firing the parent's right-click handler.
            const wrap = createTemporaryObject(composeInRightClickComp, top)
            verify(wrap)
            let sendBtn = null
            tryVerify(() => !!(sendBtn = find(wrap, i => i.visible && i.Accessible.role === Accessible.Button && String(i.Accessible.name).indexOf("Send") === 0 && i.width === 32)), 3000, "Send ToolButton32")
            waitForRendering(wrap)

            wrap.outerMenus = 0
            mouseClick(sendBtn, sendBtn.width / 2, sendBtn.height / 2, Qt.RightButton)
            compare(wrap.outerMenus, 0, "right-clicking Send must not also fire outer right-click menu")
            mouseClick(wrap, 2, 2)

            // Right double-click, long press, drag away do not fire outer right-click.
            wrap.outerMenus = 0
            mouseDoubleClickSequence(sendBtn, sendBtn.width / 2, sendBtn.height / 2, Qt.RightButton)
            compare(wrap.outerMenus, 0)
            mouseClick(wrap, 2, 2)
            longPress(sendBtn, sendBtn.width / 2, sendBtn.height / 2, Qt.RightButton)
            compare(wrap.outerMenus, 0)
            dragAway(sendBtn, sendBtn.width / 2, sendBtn.height / 2, -100, -40, Qt.RightButton)
            compare(wrap.outerMenus, 0)

            // Right-clicking outside the compose box fires the outer menu once.
            mouseClick(wrap, 20, 20, Qt.RightButton)
            compare(wrap.outerMenus, 1, "right-clicking beside compose box opens outer menu once")

            // 2. In-place edit box inside ChannelPosts: right-clicking a ToolButton32 (Cancel)
            // does not open the underlying message's context menu, while Space runs Cancel once.
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelPosts.qml"))
            compare(c.status, Component.Ready, c.errorString())
            postHost.editingId = "301"
            postHost.menuCalls = []
            const cp = createTemporaryObject(c, top, {
                width: 1000, height: 900, host: postHost,
                messages: [
                    msg("300", "Parent post", { mine: true }),
                    msg("301", "Editable reply", { root_id: "300", mine: true })
                ]
            })
            verify(cp)
            let cancelBtn = null
            tryVerify(() => {
                const slot = cp.postSlotForTest(0)
                cancelBtn = slot && find(slot, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Cancel" && i.width === 32)
                return !!cancelBtn
            }, 3000, "ChannelPosts edit box Cancel ToolButton32")
            waitForRendering(cp)

            postHost.menuCalls = []
            mouseClick(cancelBtn, cancelBtn.width / 2, cancelBtn.height / 2, Qt.RightButton)
            compare(postHost.menuCalls.length, 0, "right-clicking edit ToolButton32 must not open post message menu")

            // Right-clicking the post header beside the edit box still opens the message menu once.
            const slot = cp.postSlotForTest(0)
            mouseClick(slot, 120, 20, Qt.RightButton)
            compare(postHost.menuCalls.length, 1, "right-clicking post header beside edit box opens message menu once")

            // Keyboard (Return/Space) on a toolbar button in RovingRow runs its single action
            // without opening the message context menu.
            const emojiBtn = find(slot, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Emoji, GIFs and Stickers" && i.width === 32)
            verify(emojiBtn, "Emoji ToolButton32 in edit toolbar")
            postHost.emojiOpens = 0
            postHost.menuCalls = []
            emojiBtn.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(postHost.emojiOpens, 1, "Return on Emoji button ran its single action")
            compare(postHost.menuCalls.length, 0, "Return did not open message menu")
            keyClick(Qt.Key_Space)
            compare(postHost.emojiOpens, 2, "Space on Emoji button ran its single action")
            compare(postHost.menuCalls.length, 0, "Space did not open message menu")
        }
    }
}
