// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic

// A shared channel's Manage channel ▸ Members ▸ Share with people ▾
// (TASK-0087; Teams measured on winpc 2026-11-20):
// - "team" (Share with a team), 600 x 599: "Share the {channel} channel.
//   Start by sending an invite to a team owner." (20/28 semibold, wrapping),
//   "This person will accept the invite on behalf of their team. If the
//   person is outside your org, type their email address." with "What's
//   shared with the invite?" (14/20), the filled picker (525 x 32, "Type a
//   name or email of a team owner") and Cancel / Send invite (96 x 31) at
//   the bottom right. Send invite: provisioning createShareWithTeamInvitations;
//   the owner accepts it in Manage teams ▸ Pending invites for one of their
//   teams.
// - "own" (Share with a team you own): your other teams that don't have it
//   yet ("Select a team", Share: linkChannelWithTeam); with none, 600 x 162
//   "The {channel} channel is already shared with all the teams you own."
//   and Close.
Popup {
    id: dlg
    // (No meeting's people: a channel's sharing; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string mode: "team"
    property var channel: ({})
    property string teamId: ""
    property string teamThread: ""
    /// The teams it's already shared with (group ids).
    property var sharedTeamIds: []
    property var picked: null
    property var results: []
    /// The person in the list that Enter takes (the arrows move it).
    property int at: 0
    readonly property var offered: picked ? [] : results.slice(0, 6)
    onOfferedChanged: at = 0
    function pick(p) { picked = p; results = []; picker.text = p ? p.name : ""; picker.forceActiveFocus() }
    property string ownTeam: ""
    property bool busy: false
    property string error: ""
    function start(m, ch, tid, thread) {
        mode = m; channel = ch; teamId = tid; teamThread = thread
        picked = null; results = []; ownTeam = ""; busy = false; error = ""
        picker.text = ""
        open()
        if (mode === "team") picker.forceActiveFocus()
    }
    readonly property var ownTeams: (Backends.chat.teamsJson ? JSON.parse(Backends.chat.teamsJson) : [])
        .filter(t => t.owner === true && !t.archived && t.id !== dlg.teamId && dlg.sharedTeamIds.indexOf(t.id) < 0)
    readonly property bool allShared: mode === "own" && ownTeams.length === 0
    function send() {
        busy = true; error = ""
        if (mode === "team") Backends.chat.channelAction("share-team-owner", teamId, channel.id, JSON.stringify({ users: [picked.mri] }))
        else { const t = ownTeams.find(t => t.id === ownTeam); Backends.chat.channelAction("share-own-team", teamId, channel.id, JSON.stringify({ team: t.id, thread: t.thread_id })) }
    }
    Timer {
        id: debounce
        interval: 300
        onTriggered: if (picker.text.trim()) Backends.chat.channelAction("add-member-search", dlg.teamId, dlg.teamThread, picker.text.trim())
    }
    Connections {
        target: Backends.chat
        function onChannelActionResultChanged() {
            if (!dlg.opened) return
            const r = JSON.parse(Backends.chat.channelActionResult || "{}")
            if (r.op === "add-member-search" && r.ok && r.data.query.trim() === picker.text.trim())
                dlg.results = (r.data.people || []).filter(p => !p.group && p.mri)
            else if (r.op === "share-team-owner" || r.op === "share-own-team") {
                dlg.busy = false
                if (!r.ok) { dlg.error = qsTr("We couldn't send the invite. Try sending it again later."); return }
                const errs = (r.data && r.data.errors) || []
                if (errs.length) { dlg.error = qsTr("%n invites couldn't be sent", "", errs.length); return }
                dlg.close()
            }
        }
    }
    parent: Overlay.overlay
    anchors.centerIn: Overlay.overlay
    modal: true; focus: true; width: 600; padding: 24
    height: allShared ? 162 : mode === "team" ? 599 : 300
    background: FluentSurface { depth: 64; radius: 8; color: dlg.th.surface }
    Overlay.modal: Rectangle { color: dlg.th.dialogScrim }
    contentItem: Item {
        Text {
            id: heading
            x: 1; y: dlg.allShared ? 3 : 1; width: 551; wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: dlg.allShared ? qsTr("The %1 channel is already shared with all the teams you own.").arg(dlg.channel.name || "")
                : dlg.mode === "team" ? qsTr("Share the %1 channel. Start by sending an invite to a team owner.").arg(dlg.channel.name || "")
                : qsTr("Share the %1 channel").arg(dlg.channel.name || "")
            font.family: dlg.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; lineHeight: 28; lineHeightMode: Text.FixedHeight
            color: dlg.th.text
        }
        Text {
            id: guidance
            visible: dlg.mode === "team"
            x: 1; y: heading.y + heading.height + 8; width: 550; wrapMode: Text.Wrap
            textFormat: Text.StyledText
            text: qsTr("This person will accept the invite on behalf of their team. If the person is outside your org, type their email address.") + " <a href=\"https://go.microsoft.com/fwlink/?linkid=2201215\">" + qsTr("What’s shared with the invite?") + "</a>"
            linkColor: dlg.th.brandForeground1
            font.family: dlg.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: dlg.th.text
            onLinkActivated: l => Backends.core.openExternal(l)
            LinkStop { th: dlg.th; label: qsTr("What’s shared with the invite?"); onFollowed: Backends.core.openExternal("https://go.microsoft.com/fwlink/?linkid=2201215") }
            HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
        }
        // The team owner: Teams' filled picker.
        Column {
            visible: dlg.mode === "team"
            x: 1; y: guidance.y + guidance.height + 12; width: 551; spacing: 4
            Rectangle {
                width: parent.width; height: 32; radius: 4
                color: dlg.th.pick("#F0F0F0", "#141414", "#000000")
                Rectangle { visible: picker.activeFocus; anchors.bottom: parent.bottom; width: parent.width; height: 2; radius: 1; color: dlg.th.brand }
                FieldLine {
                    id: picker
                    th: dlg.th; label: qsTr("Type a name or email of a team owner"); hint: label; hintColor: dlg.th.textSecondary
                    x: 12; width: parent.width - 40; anchors.verticalCenter: parent.verticalCenter
                    readOnly: !!dlg.picked
                    onTextEdited: { dlg.results = []; debounce.restart() }
                    Keys.onUpPressed: dlg.at = Math.max(0, dlg.at - 1)
                    Keys.onDownPressed: dlg.at = Math.min(dlg.offered.length - 1, dlg.at + 1)
                    Keys.onReturnPressed: if (dlg.offered[dlg.at]) dlg.pick(dlg.offered[dlg.at])
                    Keys.onEnterPressed: if (dlg.offered[dlg.at]) dlg.pick(dlg.offered[dlg.at])
                }
                KeyStop {
                    visible: !!dlg.picked
                    th: dlg.th; label: qsTr("Remove %1").arg(dlg.picked ? dlg.picked.name : "")
                    anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
                    width: 16; height: 16; radius: 4
                    onClicked: dlg.pick(null)
                    FluentIcon { anchors.centerIn: parent; size: 16; name: "dismiss-20"; color: dlg.th.textSecondary }
                }
            }
            Repeater {
                model: dlg.offered
                Rectangle {
                    id: row
                    required property var modelData
                    required property int index
                    width: parent.width; height: 50; radius: 4
                    color: rh.hovered || (picker.activeFocus && dlg.at === index) ? dlg.th.menuHover : "transparent"
                    Avatar { x: 12; anchors.verticalCenter: parent.verticalCenter; size: 32; name: row.modelData.name || ""; photoId: row.modelData.mri || "" }
                    Column {
                        x: 60; anchors.verticalCenter: parent.verticalCenter
                        Text { textFormat: Text.PlainText; text: row.modelData.name || ""; font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.onFill(row, dlg.th.text) }
                        Text { textFormat: Text.PlainText; text: row.modelData.detail || row.modelData.mail || ""; font.family: dlg.th.font; font.pixelSize: 12; color: dlg.th.onFill(row, dlg.th.textSecondary) }
                    }
                    HoverHandler { id: rh; cursorShape: Qt.PointingHandCursor }
                    // keyboard: the field's: Up and Down choose the row, Enter takes it
                    TapHandler { onTapped: dlg.pick(row.modelData) }
                    Accessible.role: Accessible.ListItem
                    Accessible.name: row.modelData.name || ""
                    Accessible.selected: dlg.at === index
                    Accessible.onPressAction: dlg.pick(row.modelData)
                }
            }
        }
        Dropdown {
            visible: dlg.mode === "own" && !dlg.allShared
            x: 1; y: heading.y + heading.height + 16; width: 551
            label: (dlg.ownTeams.find(t => t.id === dlg.ownTeam) || {}).name || qsTr("Select a team")
            options: dlg.ownTeams.map(t => [t.id, t.name])
            accessibleName: qsTr("Select a team")
            onPicked: code => dlg.ownTeam = code
        }
        Text { visible: !!dlg.error; anchors.bottom: buttons.top; anchors.bottomMargin: 8; x: 1; width: 551; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: dlg.error; font.family: dlg.th.font; font.pixelSize: 12; color: dlg.th.redForeground3 }
        Row {
            id: buttons
            anchors.right: parent.right; anchors.bottom: parent.bottom
            spacing: 8
            DialogStop { th: dlg.th; height: 31.3; label: dlg.allShared ? qsTr("Close") : qsTr("Cancel"); onClicked: dlg.close() }
            DialogStop {
                visible: !dlg.allShared
                th: dlg.th; height: 31.3
                label: dlg.mode === "team" ? qsTr("Send invite") : qsTr("Share"); primary: true
                enabledState: !dlg.busy && (dlg.mode === "team" ? !!dlg.picked : dlg.ownTeam.length > 0)
                onClicked: dlg.send()
            }
        }
    }
    function stateForTest() { return { mode: mode, allShared: allShared, heading: heading.text, ownTeams: ownTeams.map(t => t.name), picked: picked ? picked.name : "" } }
}
