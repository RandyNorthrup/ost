// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "focus_onward.mjs" as FocusOnward
import "focus_within.mjs" as FocusWithin

// A search result opened beside the results (Teams' preview pane, measured
// on winpc 2026-11-10): 40% of the page (484.8 of 1212), a 0.67 px #E0E0E0
// line on its left, a 61 px white header with a line under it:
// - a chat: its 32 px picture (20.7 in) and name (18/700, 64.7 in), More
//   chat options (··· : Go to chat, Open in new window, Mark as unread,
//   Copy link) and Close, 32 apart from 41.8 from the right; the whole chat
//   under it, at the message, with its terms marked, and its compose box;
// - a channel post: the team's square picture, the channel (14/600) and
//   the post's subject (12), Go to channel, Open in new window, ··· and
//   Close; the post's thread under it with "Send to: thread only".
// By keyboard (TASK-0857) the header's buttons are one Tab stop, as a chat
// header's actions are, Left and Right along them, before the conversation.
// Closed, the keyboard is back where it was when the result was opened.
Rectangle {
    id: searchPreview
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property var hit: null
    property var terms: []
    /// Where it was said (SearchView.channelOf), and the chat's name.
    property var place: null
    property string chatName: ""
    signal closed()
    signal goTo()
    signal popOut()
    color: searchPreview.th.surface
    readonly property bool channel: !!place
    readonly property string thread: hit ? hit.thread : ""
    readonly property string rootId: channel && hit ? (hit.parent_id || hit.id) : ""
    readonly property string key: !hit ? "" : channel ? thread + ";messageid=" + rootId : "win:" + thread
    readonly property var messages: {
        if (!key) return []
        const all = Backends.chat.threadWindowsJson ? JSON.parse(Backends.chat.threadWindowsJson) : {}
        return all[key] || []
    }
    // The backend keeps the opened conversation loaded and live.
    property string openedKey: ""
    property bool openedChannel: false
    property string openedThread: ""
    property string openedRoot: ""
    property bool marked: false
    function release() {
        if (!openedKey) return
        if (openedChannel) Backends.chat.closeThreadWindow(openedThread, openedRoot)
        else Backends.chat.closeChatWindow(openedThread)
        openedKey = ""
    }
    /// What had the keyboard as the preview opened (a result, the search box).
    property Item opener: null
    function noteOpener() {
        const f = searchPreview.Window.activeFocusItem
        if (f && f.activeFocusOnTab && !FocusWithin.within(f, searchPreview)) opener = f
    }
    onVisibleChanged: if (visible) noteOpener(); else Qt.callLater(searchPreview.leave)
    // (Another result: the header's first button again.)
    onHitChanged: { actions.current = null; actions.lastIndex = -1 }
    function leave() {
        const f = searchPreview.Window.activeFocusItem
        if (searchPreview.visible || !FocusWithin.within(f, searchPreview)) return
        if (opener && opener.visible) opener.forceActiveFocus(Qt.OtherFocusReason)
        else FocusOnward.leave(searchPreview, f)
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: searchPreview.th.focusRing(over)
    }
    onKeyChanged: {
        release()
        marked = false
        if (!key) return
        openedKey = key; openedChannel = channel; openedThread = thread; openedRoot = rootId
        if (channel) Backends.chat.openThreadWindow(thread, rootId)
        else Backends.chat.openChatWindow(thread)
    }
    Component.onDestruction: release()
    onMessagesChanged: if (!marked && messages.length && hit) { marked = true; Qt.callLater(() => { if (conv) conv.showFound(hit.id, terms, "") }) }

    Rectangle { z: 3; width: searchPreview.th.tableBorder; height: parent.height; color: searchPreview.th.pick("#E0E0E0", "#3D3D3D", "#000000") }

    // The header (over the conversation's own; made before it, so that Tab
    // comes to it first).
    Rectangle {
        z: 2
        x: 0.67; width: parent.width - 0.67; height: searchPreview.th.headerHeight
        color: searchPreview.th.surface
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: searchPreview.th.tableBorder; color: searchPreview.th.pick("#E0E0E0", "#3D3D3D", "#000000") }
        Avatar {
            x: 20.7 - 0.67; anchors.verticalCenter: parent.verticalCenter; size: 32
            name: searchPreview.channel ? (searchPreview.place ? searchPreview.place.team.name : "") : searchPreview.chatName
            square: searchPreview.channel; squareRadius: 4
            photoId: searchPreview.channel ? (searchPreview.place ? "team:" + searchPreview.place.team.id : "") : (String(searchPreview.thread).startsWith("48:") ? Backends.core.userMri : "")
            group: !searchPreview.channel && Backends.chat.isGroupThread(searchPreview.thread)
        }
        Column {
            x: 64.7 - 0.67; anchors.verticalCenter: parent.verticalCenter
            width: parent.width - x - actions.width - 16
            Text {
                width: parent.width; elide: Text.ElideRight
                textFormat: Text.PlainText
                text: searchPreview.channel ? (searchPreview.place ? searchPreview.place.channel.name : "") : searchPreview.chatName
                font.family: searchPreview.th.font; font.pixelSize: searchPreview.channel ? 14 : 18; font.weight: searchPreview.channel ? Font.DemiBold : Font.Bold; color: searchPreview.th.text
                Accessible.role: Accessible.Heading
            }
            Text {
                visible: searchPreview.channel
                width: parent.width; elide: Text.ElideRight
                textFormat: Text.PlainText
                text: searchPreview.hit ? (searchPreview.hit.subject || searchPreview.hit.text || "") : ""
                font.family: searchPreview.th.font; font.pixelSize: 12; color: searchPreview.th.textSecondary
            }
        }
        RovingRow {
            id: actions
            items: [hcFill1, windowButton, moreButton, closeButton]
            anchors.right: parent.right; anchors.rightMargin: 9.8; anchors.verticalCenter: parent.verticalCenter
            spacing: 8
            Rectangle {
                id: hcFill1
                visible: searchPreview.channel
                width: gtText.implicitWidth + 24; height: 32; radius: 4
                color: gth.hovered ? searchPreview.th.hover : "transparent"
                Text { id: gtText; anchors.centerIn: parent; text: qsTr("Go to channel"); font.family: searchPreview.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: searchPreview.th.onFill(hcFill1, searchPreview.th.text) }
                HoverHandler { id: gth; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: searchPreview.goTo() }
                FocusOutline {}
                Accessible.onPressAction: searchPreview.goTo()
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Go to channel")
            }
            component HeadButton: Rectangle {
                id: hb
                property string icon
                property string label
                signal clicked()
                width: 32; height: 31.3; radius: 4
                color: hbh.hovered ? searchPreview.th.hover : "transparent"
                FluentIcon { anchors.centerIn: parent; name: hb.icon; size: 20; color: searchPreview.th.onFill(hb, searchPreview.th.textStrong) }
                HoverHandler { id: hbh; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: hb.clicked() }
                FocusOutline {}
                Accessible.onPressAction: hb.clicked()
                ToolTip.visible: hbh.hovered; ToolTip.delay: 500; ToolTip.text: hb.label
                Accessible.role: Accessible.Button
                Accessible.name: hb.label
            }
            HeadButton { id: windowButton; visible: searchPreview.channel; icon: "open-window-20"; label: qsTr("Open in new window"); onClicked: searchPreview.popOut() }
            HeadButton {
                id: moreButton
                icon: "more-horizontal-20"; label: searchPreview.channel ? qsTr("More options") : qsTr("More chat options")
                // (By keyboard the button has the focus: the menu's outline shows.)
                onClicked: { const keys = activeFocus; moreMenu.open(); moreMenu.focusRing = keys }
                MenuPopup {
                    id: moreMenu
                    x: parent.width - width; y: parent.height + 4
                    items: searchPreview.channel
                        ? [{ act: "goto", label: qsTr("Go to channel"), icon: "channel-20" }, { act: "popout", label: qsTr("Open in new window"), icon: "open-window-20" }, { act: "copy", label: qsTr("Copy link"), icon: "link-20" }]
                        : [{ act: "goto", label: qsTr("Go to chat"), icon: "chat-20" }, { act: "popout", label: qsTr("Open in new window"), icon: "open-window-20", keys: "Ctrl+O" }, { act: "unread", label: qsTr("Mark as unread"), icon: "mail-unread-20" }, { separator: true }, { act: "copy", label: qsTr("Copy link"), icon: "link-20" }]
                    onPicked: i => {
                        close()
                        const l = items[i].act
                        if (l === "goto") searchPreview.goTo()
                        else if (l === "popout") searchPreview.popOut()
                        else if (l === "unread") Backends.chat.setChatUnread(searchPreview.thread, true)
                        else if (l === "copy") Backends.core.copyText(searchPreview.channel
                            ? "https://teams.microsoft.com/l/message/" + encodeURIComponent(searchPreview.thread) + "/" + searchPreview.hit.id + "?parentMessageId=" + searchPreview.rootId
                            : "https://teams.microsoft.com/l/message/" + encodeURIComponent(searchPreview.thread) + "/" + searchPreview.hit.id + "?context=%7B%22contextType%22%3A%22chat%22%7D")
                    }
                }
            }
            HeadButton { id: closeButton; icon: "dismiss-20"; label: qsTr("Close"); onClicked: searchPreview.closed() }
        }
    }

    // (Made the first time a result is previewed: a Conversation is
    // thousands of objects; TASK-0484.)
    readonly property var conv: convLoader.item
    Loader {
        id: convLoader
        readonly property bool wanted: !!searchPreview.key
        property bool made: false
        onWantedChanged: if (wanted) made = true
        active: made || wanted
        anchors.fill: parent
        anchors.leftMargin: 0.67
        sourceComponent: Component {
            Conversation {
                id: conv
                anchors.fill: parent
                pane: true
                popout: !searchPreview.channel
                threadPane: searchPreview.channel
                paneTitle: ""
                chatName: searchPreview.channel ? (searchPreview.place ? searchPreview.place.channel.name : "") : searchPreview.chatName
                chatId: searchPreview.channel ? searchPreview.key : searchPreview.thread
                threadRoot: searchPreview.rootId
                threadChannel: searchPreview.channel ? searchPreview.thread : ""
                isGroup: searchPreview.channel || Backends.chat.isGroupThread(searchPreview.thread)
                teamId: searchPreview.place ? searchPreview.place.team.id : ""; teamName: searchPreview.place ? searchPreview.place.team.name : ""
                myName: Backends.core.userName
                messages: searchPreview.messages
                onClosePane: searchPreview.closed()
                onReact: (id, key, on) => Backends.chat.toggleReaction(id, key, on)
                onDeleteMessage: id => Backends.chat.deleteMessage(id)
                onEditMessage: (id, text) => Backends.chat.editMessage(id, text)
            }
        }
    }
}
