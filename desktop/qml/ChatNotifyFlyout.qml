import QtQuick
import QtQuick.Controls.Basic

// A group chat's Manage notifications ▸ flyout (Teams' conversation
// notification settings popover), as the chat list's row menu has it, for
// the conversation header's More chat options (TASK-0613): "Select what
// content notifies you", All new messages and Mute ("Customized" after the
// current one when you changed its parts), a line, Customize.
Popup {
    id: chatNotifyFlyout
    /// The group chat (an id) and whether it's muted.
    property string chatId
    property bool muted: false
    /// A choice made: close the menu it came from.
    signal done()
    /// Customize: the chat's notification dialog.
    signal customize()
    padding: 4
    width: 290 + 8
    background: FluentSurface { depth: 16; radius: 4; color: theme.surface }
    property var state_: null
    function load() { state_ = null; chatBackend.channelAction("chat-notify-load", "", chatNotifyFlyout.chatId, "") }
    Connections {
        target: chatBackend
        enabled: chatNotifyFlyout.visible
        function onChannelActionResultChanged() {
            const r = JSON.parse(chatBackend.channelActionResult || "{}")
            if (r.op === "chat-notify-load" && r.channel === chatNotifyFlyout.chatId && r.ok) chatNotifyFlyout.state_ = r.data
        }
    }
    readonly property string current: state_ ? state_.preset : (chatNotifyFlyout.muted ? "mute" : "all")
    readonly property var choices: [
        { mode: "all", icon: "alert-on-20", label: qsTr("All new messages"), hint: qsTr("New messages, all @mentions, and replies to followed threads") },
        { mode: "mute", icon: "alert-off-20", label: qsTr("Mute"), hint: qsTr("You'll still be notified for personal mentions and replies to followed threads") }
    ]
    contentItem: Column {
        spacing: 2
        Text {
            width: 290; height: 32
            leftPadding: 8; rightPadding: 8
            verticalAlignment: Text.AlignVCenter
            text: qsTr("Select what content notifies you")
            font.family: theme.font; font.pixelSize: 12; font.weight: Font.DemiBold
            color: theme.textSecondary
        }
        Repeater {
            model: chatNotifyFlyout.choices
            Rectangle {
                id: nChoice
                required property var modelData
                readonly property bool current: chatNotifyFlyout.current === modelData.mode
                width: 290; height: 64; radius: 4
                color: nHover.hovered ? theme.menuHover : "transparent"
                FluentIcon { visible: nChoice.current; x: 4; y: 8; size: 16; name: "checkmark-16"; color: theme.onFill(nChoice, theme.textStrong) }
                FluentIcon { x: 24; y: 6; size: 20; name: nChoice.modelData.icon; color: theme.onFill(nChoice, nHover.hovered ? theme.text : theme.textStrong) }
                Column {
                    x: 50; y: 6; width: 232
                    Row {
                        spacing: 4
                        Text { textFormat: Text.PlainText; text: nChoice.modelData.label; font.family: theme.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: theme.onFill(nChoice, nHover.hovered ? theme.text : theme.textStrong) }
                        // Teams' "Customized" label after the
                        // current preset.
                        Rectangle {
                            visible: nChoice.current && !!chatNotifyFlyout.state_ && chatNotifyFlyout.state_.customized
                            anchors.verticalCenter: parent.verticalCenter
                            width: custText.implicitWidth + 8; height: 18; radius: 4
                            color: "transparent"; border.color: theme.divider; border.width: 0.67
                            Text { id: custText; anchors.centerIn: parent; text: qsTr("Customized"); font.family: theme.font; font.pixelSize: 12; color: theme.textSecondary }
                        }
                    }
                    Text { width: 232; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: nChoice.modelData.hint; font.family: theme.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight; color: theme.onFill(nChoice, theme.textSecondary) }
                }
                HoverHandler { id: nHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { chatNotifyFlyout.close(); chatNotifyFlyout.done(); if (!nChoice.current) chatBackend.channelAction("chat-notify", "", chatNotifyFlyout.chatId, nChoice.modelData.mode) } }
                Accessible.role: Accessible.RadioButton
                Accessible.checked: nChoice.current
                Accessible.name: modelData.label
            }
        }
        Item {
            width: 290; height: 5
            Rectangle { anchors.verticalCenter: parent.verticalCenter; x: -5; width: 300; height: 0.67; color: theme.divider }
        }
        Rectangle {
            id: nCustom
            width: 290; height: 32; radius: 4
            color: nCustomHover.hovered ? theme.menuHover : "transparent"
            FluentIcon { x: 24; anchors.verticalCenter: parent.verticalCenter; size: 20; name: "options-20"; color: theme.onFill(nCustom, nCustomHover.hovered ? theme.text : theme.textStrong) }
            Text { x: 48; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Customize"); font.family: theme.font; font.pixelSize: 14; color: theme.onFill(nCustom, nCustomHover.hovered ? theme.text : theme.textStrong) }
            HoverHandler { id: nCustomHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: { chatNotifyFlyout.close(); chatNotifyFlyout.done(); chatNotifyFlyout.customize() } }
            Accessible.role: Accessible.MenuItem
            Accessible.name: qsTr("Customize")
        }
    }
}
