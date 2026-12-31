// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import com.ost.desktop

// Teams' question for our agreement to being recorded, "Do you agree to the
// use of your audio and video?" (Fluent dialog, 600 wide, padding 32:
// measured with RecordingConsent.qml's), asked in the meeting
// (RecordingConsent.qml) and in the pre-join (PreJoin.qml, TASK-1258). Yes
// and No are the only answers: closing it any other way is none. Its texts
// are the question's unless its maker gives others.
Popup {
    id: dlg
    /// The window's theme (its creator passes it in).
    required property Theme th
    property string title: qsTr("Do you agree to the use of your audio and video?")
    property string text: qsTr("By unmuting, turning on your camera, or sharing your screen, you agree to allow your content to be processed for features like recording, transcription and Copilot.")
    property string confirmText: qsTr("Yes")
    property string cancelText: qsTr("No")
    /// The second button's name for screen readers.
    property string cancelName: qsTr("No. Reject to be recorded and transcribed.")
    signal confirmed()
    signal cancelled()
    /// The tenant's privacy statement, else Teams' default for recording.
    readonly property string privacyUrl: !Backends.call.callPrivacyUrl || Backends.call.callPrivacyUrl === "https://go.microsoft.com/fwlink/p/?linkid=857875"
                                         ? "https://aka.ms/teamsprivacy" : Backends.call.callPrivacyUrl
    /// A press on Yes (`agree`) or No, for the tests and the harness.
    function answer(agree) { dlg.close(); if (agree) dlg.confirmed(); else dlg.cancelled() }

    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    // (Narrower in a narrow pre-join, so the text and buttons stay in it.)
    width: Math.min(600, parent ? parent.width - 32 : 600); height: buttons.y + 33 + 32
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: dlg.th.surface }
    Overlay.modal: Rectangle { color: dlg.th.dialogScrim }
    Text {
        id: heading
        x: 32; y: 26; width: dlg.width - 64
        wrapMode: Text.Wrap
        lineHeight: 28; lineHeightMode: Text.FixedHeight
        textFormat: Text.PlainText
        text: dlg.title
        font.family: dlg.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
        color: dlg.th.text
    }
    Text {
        id: dlgBody
        x: 32; y: heading.y + heading.height + 6; width: dlg.width - 64
        wrapMode: Text.Wrap
        lineHeight: 20; lineHeightMode: Text.FixedHeight
        textFormat: Text.RichText
        text: dlg.th.linkCss(dlg.th.brandLink, true) + dlg.text
              + " <a href=\"" + dlg.th.esc(dlg.privacyUrl) + "\">" + qsTr("Privacy policy", "calling:k6tsx7gnk") + "</a>"
        onLinkActivated: link => Backends.core.openExternal(link)
        HoverHandler { cursorShape: dlgBody.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
        font.family: dlg.th.font; font.pixelSize: 14
        color: dlg.th.text
    }
    Row {
        id: buttons
        x: dlg.width - 32 - width
        y: dlgBody.y + dlgBody.height + 20
        spacing: 8
        Repeater {
            model: [{ label: dlg.cancelText, name: dlg.cancelName, primary: false }, { label: dlg.confirmText, name: dlg.confirmText, primary: true }]
            delegate: Rectangle {
                id: btn
                required property var modelData
                width: Math.max(96, btnText.implicitWidth + 24); height: 33; radius: 4
                color: modelData.primary ? (btnHover.hovered ? dlg.th.brandHover : dlg.th.brandFill)
                                         : (btnHover.hovered ? dlg.th.menuHover : dlg.th.surface)
                border.color: modelData.primary ? "transparent" : dlg.th.stroke; border.width: 0.67
                function activate() { dlg.answer(btn.modelData.primary) }
                // Keyboard: Tab between No and Yes, Enter or Space
                // answers; the focused one shows Fluent's focus ring.
                activeFocusOnTab: true
                focus: modelData.primary
                Keys.onReturnPressed: activate()
                Keys.onEnterPressed: activate()
                Keys.onSpacePressed: activate()
                Rectangle {
                    visible: btn.activeFocus
                    anchors.fill: parent; anchors.margins: -2
                    radius: 6; color: "transparent"
                    border.width: 2; border.color: dlg.th.text
                }
                Text {
                    id: btnText
                    anchors.centerIn: parent
                    textFormat: Text.PlainText
                    text: btn.modelData.label
                    font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                    color: dlg.th.onFill(btn, btn.modelData.primary ? dlg.th.textOnBrand : dlg.th.text)
                }
                HoverHandler { id: btnHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: btn.activate() }
                Accessible.role: Accessible.Button
                Accessible.name: btn.modelData.name
                Accessible.focusable: true
                Accessible.onPressAction: btn.activate()
            }
        }
    }
}
