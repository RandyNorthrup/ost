// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// Teams 26334's join team dialog (its teams-and-channels-join-dialog, read
// from Teams' code; TASK-0797), which a private team's code opens: it looks
// the team up by its group id ("Looking for the team"), then shows its
// picture, name, member count, Private with the lock (or Public) and
// description, and Join; or "Hmmm... can't find that team". Join asks the
// owners and becomes "Request sent"; refused, it is Join again, as Teams
// has it. A team whose members come from a rule has no Join but says an
// admin is needed. A Fluent dialog: 300 wide (30rem), radius 8, padding 24,
// over a 40 % black backdrop; Escape, a click outside and Close close it.
// What goes to Teams is the caller's (`lookUp`, `join`).
Popup {
    id: root
    /// The window's theme.
    required property Theme th
    /// The team asked about, and its thread.
    property string groupId: ""
    property string threadId: ""
    /// "loading", "failed" or "team".
    property string phase: "loading"
    /// The team as the engine's JoinInfo has it ("team" only).
    property var team: null
    /// "NotJoined", "Joining" or "Pending".
    property string joinStatus: "NotJoined"
    signal lookUp(string groupId)
    signal join(string groupId)
    /// You're in the team already, or Join let you in (a public one).
    signal joined(string groupId, string threadId)

    /// Opens for a team; one without a group id can't be found.
    function look(groupId, threadId) {
        root.groupId = groupId; root.threadId = threadId
        root.team = null; root.joinStatus = "NotJoined"
        root.phase = groupId ? "loading" : "failed"
        root.open()
        if (groupId) root.lookUp(groupId)
    }
    /// The team looked up (null: it couldn't be had). An answer about
    /// another team, or one after it closed, is nothing.
    function found(groupId, info) {
        if (!root.visible || groupId !== root.groupId || root.phase !== "loading") return
        if (info && info.status === "Joined") { root.goIn(); return }
        root.team = info
        root.phase = info ? "team" : "failed"
        if (info && info.status === "Pending") root.joinStatus = "Pending"
    }
    /// Join's answer; whether it was this dialog's.
    function answered(groupId, ok) {
        if (groupId !== root.groupId || root.joinStatus !== "Joining") return false
        if (ok && root.team && !root.team.private) root.goIn()
        else root.joinStatus = ok ? "Pending" : "NotJoined"
        return true
    }
    function goIn() {
        root.joinStatus = "NotJoined"
        root.close()
        root.joined(root.groupId, root.threadId)
    }
    function ask() {
        if (root.phase !== "team" || root.team.dynamic || root.joinStatus !== "NotJoined") return
        root.joinStatus = "Joining"
        root.join(root.groupId)
    }

    parent: Overlay.overlay
    modal: true; dim: true; focus: true
    x: Math.round((parent.width - width) / 2); y: Math.round((parent.height - height) / 2)
    width: 300; padding: 24
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    onOpened: closeButton.forceActiveFocus(Qt.PopupFocusReason)

    component Line: Text {
        width: parent ? parent.width : 0
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font.family: root.th.font; font.pixelSize: 14
        lineHeight: 20; lineHeightMode: Text.FixedHeight
        color: root.th.text
    }

    contentItem: Column {
        id: body
        readonly property bool shown: root.phase === "team" && !!root.team
        spacing: 8
        Accessible.role: Accessible.Dialog
        Accessible.name: body.shown ? teamName.text : root.phase === "failed" ? failedTitle.text : lookingText.text
        Item {
            width: parent.width; height: 32
            PopupCloseButton {
                id: closeButton
                objectName: "joinTeamClose"
                anchors.right: parent.right
                th: root.th
                onClicked: root.close()
            }
        }
        // While it looks, and when there's no such team: at least 240 high
        // (24rem), the words in the middle.
        Item {
            visible: !body.shown
            width: parent.width; height: Math.max(240, words.height)
            Column {
                id: words
                width: parent.width; spacing: 15
                y: root.phase === "failed" ? Math.round((parent.height - height) / 2) : parent.height - height
                Line { id: lookingText; objectName: "joinTeamLooking"; visible: root.phase === "loading"; text: qsTr("Looking for the team", "teamsAndChannels:k4iu335sh") }
                Line {
                    id: failedTitle
                    objectName: "joinTeamFailed"
                    visible: root.phase === "failed"
                    text: qsTr("Hmmm... can't find that team", "teamsAndChannels:kaxexxuer")
                    font.pixelSize: 18; font.weight: Font.Bold; lineHeight: 24
                    Accessible.role: Accessible.Heading; Accessible.name: text
                }
                Line { visible: root.phase === "failed"; text: qsTr("Looks like the team or channel you are looking for doesn't exist. Please contact the team owner, or try again later.", "teamsAndChannels:k8jvp5r8b") }
            }
        }
        Column {
            visible: body.shown
            width: parent.width; spacing: 15
            Avatar {
                objectName: "joinTeamPicture"
                anchors.horizontalCenter: parent.horizontalCenter
                size: 64; square: true; squareRadius: 4
                name: teamName.text
                initialsText: teamName.text.split(/\s+/).filter(w => w).slice(0, 2).map(w => w[0]).join("").toUpperCase()
                photoId: body.shown ? "team:" + root.team.group_id : ""
            }
            Line {
                id: teamName
                objectName: "joinTeamName"
                text: body.shown ? root.team.name : ""
                maximumLineCount: 2; elide: Text.ElideRight
                font.pixelSize: 18; font.weight: Font.Bold; lineHeight: 24
                Accessible.role: Accessible.Heading; Accessible.name: text
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                topPadding: 10; spacing: 8
                Line { objectName: "joinTeamMembers"; width: implicitWidth; text: qsTr("%1 members", "teamsAndChannels:kc86rrxt5").arg(body.shown ? root.team.members : 0) }
                Rectangle { width: 1; height: 20; color: root.th.divider }
                FluentIcon { objectName: "joinTeamLock"; visible: body.shown && root.team.private; anchors.verticalCenter: access.verticalCenter; name: "lock-closed-16"; size: 16; color: root.th.text }
                Line {
                    id: access
                    objectName: "joinTeamAccess"
                    width: implicitWidth
                    text: body.shown && root.team.private ? qsTr("Private", "teamsAndChannels:kakvyeum8") : qsTr("Public", "teamsAndChannels:kc35kjhm4")
                }
            }
            Rectangle { width: parent.width; height: 1; color: root.th.divider }
            Line {
                objectName: "joinTeamDescription"
                visible: text !== ""
                text: body.shown ? root.team.description : ""
                maximumLineCount: 2; elide: Text.ElideRight
            }
            Line {
                objectName: "joinTeamDynamic"
                visible: body.shown && root.team.dynamic
                text: qsTr("You'll need to contact an admin to join this team.", "teamsAndChannels:kctgsfx13")
            }
            // Teams' primary button: a Tab stop, Enter or Space presses it.
            Rectangle {
                id: joinButton
                objectName: "joinTeamJoin"
                readonly property string label: root.joinStatus === "Pending" ? qsTr("Request sent", "teamsAndChannels:kdi8gh6lr")
                    : root.joinStatus === "Joining" ? qsTr("Loading", "teamsAndChannels:kjxr2q9h")
                    : qsTr("Join", "teamsAndChannels:k6kynjoo0")
                visible: body.shown && !root.team.dynamic
                enabled: root.joinStatus === "NotJoined"
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.max(96, Math.ceil(joinText.implicitWidth) + 24); height: 32; radius: 4
                color: !enabled ? root.th.bgDisabled : joinHover.hovered ? root.th.brandHover : root.th.brandFill
                Text {
                    id: joinText
                    anchors.centerIn: parent
                    textFormat: Text.PlainText
                    text: joinButton.label
                    font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                    color: root.th.onFill(joinButton, joinButton.enabled ? root.th.textOnBrand : root.th.disabled)
                }
                HoverHandler { id: joinHover; enabled: joinButton.enabled; cursorShape: Qt.PointingHandCursor }
                TapHandler { enabled: joinButton.enabled; onTapped: root.ask() }
                activeFocusOnTab: true
                Keys.onReturnPressed: root.ask()
                Keys.onEnterPressed: root.ask()
                Keys.onSpacePressed: root.ask()
                Rectangle { visible: joinButton.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: joinButton.radius + 2; color: "transparent"; border.width: 2; border.color: root.th.text }
                Accessible.role: Accessible.Button
                Accessible.name: joinButton.label
                Accessible.onPressAction: root.ask()
            }
        }
    }
}
