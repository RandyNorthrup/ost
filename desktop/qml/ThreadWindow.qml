// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Window
import com.ost.desktop

// A channel post's conversation in a window of its own: Teams' "Open
// conversation in new window" (measured on winpc, 2026-11-09, in OST Test
// Team > General): 588 x 493, titled "<team> | <channel>", with Teams'
// child-window title row over the post view (PostThread).
Window {
    id: win
    /// The window's theme, typed: read it as win.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property string channelId: ""
    property string rootId: ""
    property string teamId: ""
    property string teamName: ""
    property string channelName: ""
    property string myName: ""
    property bool pinned: false
    signal agentStoreRequested(string channelId)
    signal joinMeeting(string url, string title)
    signal openMeetingDetails(string url, string start)
    readonly property alias post: view.post
    readonly property alias thread: view.thread
    readonly property alias replies: view.replies
    function send() { view.send() }
    function toggleFind() { view.toggleFind() }
    title: teamName + " | " + channelName
    width: 588; height: 493
    color: win.th.channelPage
    flags: Qt.Window | (pinned ? Qt.WindowStaysOnTopHint : 0)

    // Test hooks.
    function composeForTest() { return view.composeForTest() }
    function hostForTest() { return view.hostForTest() }
    function postItemForTest() { return view.postItemForTest() }
    function flickForTest() { return view.flickForTest() }
    function findPaneForTest() { return view.findPaneForTest() }
    function moreMenuForTest() { view.moreMenuForTest() }
    function viewForTest() { return view }

    ChildWindowTitleBar {
        id: titleRow
        title: win.title
        pinned: win.pinned
        onTogglePin: win.pinned = !win.pinned
    }
    // Another account signed in here (Codex on #976): the thread is the
    // account before's; the window closes, its reply box with it.
    Connections { target: Backends.chat; function onAccountGone() { win.close() } }
    PostThread {
        id: view
        anchors { top: titleRow.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        channelId: win.channelId; rootId: win.rootId
        teamId: win.teamId; teamName: win.teamName
        channelName: win.channelName; myName: win.myName
        onAgentStoreRequested: id => win.agentStoreRequested(id)
        onJoinMeeting: (url, title) => win.joinMeeting(url, title)
        onOpenMeetingDetails: (url, start) => win.openMeetingDetails(url, start)
        // A file card opens Teams' viewer over this window.
        canOpenFiles: true
        onOpenFileRequested: f => fileViewer.show(f)
    }
    FileViewer {
        id: fileViewer
        z: 50
        anchors { top: titleRow.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        onMenuRequested: (f, anchor) => viewerMenu.openFor(f, anchor)
    }
    FileCardMenu { id: viewerMenu }
}
