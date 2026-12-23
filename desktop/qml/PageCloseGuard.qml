// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick

// A hosted form's Close (TASK-0740), as Teams 26334's New event closes:
// a form nobody has typed in closes at once; one with changes asks
// Outlook's "Discard event" first (OK closes it, Cancel keeps it as it
// is). The page (a WebApp with asksBeforeClose) says which, as a closing
// browser tab does: its beforeunload asks only once it holds changes
// and has been typed in. A page that neither answers nor asks in time
// (hung) is closed anyway.
Item {
    id: root
    /// The page (WebApp): requestPageClose, then pageCloseAllowed or
    /// pageLeaveAsked(request). Null: Close closes at once.
    property var page: null
    /// The window's theme (the dialog's).
    required property Theme th
    /// How long a page has to answer.
    property int answerMs: 5000
    /// The page may go: its holder hides it.
    signal closed()
    property bool closing: false
    property var leaveRequest: null
    readonly property bool asking: discard.visible
    function requestClose() {
        if (root.closing || discard.visible) return
        if (!root.page) { root.closed(); return }
        root.closing = true
        wait.restart()
        root.page.requestPageClose()
    }
    /// The page is gone another way (its own Save): any Close in hand ends.
    function reset() {
        wait.stop()
        root.closing = false
        root.leaveRequest = null
        discard.close()
    }
    function allowed() {
        wait.stop()
        root.closing = false
        root.closed()
    }
    function leaveAsked(req) {
        wait.stop()
        // (Only a Close asks here: a page leaving for itself stays.)
        if (!root.closing) { req.dialogReject(); return }
        root.leaveRequest = req
        discard.open()
    }
    Connections {
        target: root.page
        ignoreUnknownSignals: true
        function onPageCloseAllowed() { root.allowed() }
        function onPageLeaveAsked(req) { root.leaveAsked(req) }
    }
    Timer {
        id: wait
        interval: root.answerMs
        onTriggered: root.allowed()
    }
    DiscardEventDialog {
        id: discard
        th: root.th
        onDiscarded: {
            const r = root.leaveRequest
            root.leaveRequest = null
            wait.restart()
            if (r) r.dialogAccept()
        }
        onDismissed: {
            const r = root.leaveRequest
            root.leaveRequest = null
            root.closing = false
            if (r) r.dialogReject()
        }
    }
    function okForTest() { discard.ok() }
    function cancelForTest() { discard.close() }
    function dialogForTest() { return discard }
}
