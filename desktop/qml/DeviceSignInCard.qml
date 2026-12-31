// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import "device_sign_in.mjs" as DeviceSignIn

// The sign-in finished in the user's own browser (issue #402): a passkey
// kept in the browser or a password manager can't reach OST's web view,
// so WebAuthDialog's "Use a passkey from your browser or password
// manager" starts Microsoft's device-code sign-in (backend
// beginDeviceSignIn). This card covers Microsoft's page in OST while it
// runs: the code to enter at Microsoft's page, Open browser, Copy code,
// and Sign in here instead (back to Microsoft's page, which stays
// underneath); then why it stopped, if it did. It sits in SignInWeb.qml,
// so it is made with the web view, not at start-up (TASK-0492).
Rectangle {
    id: card
    /// The backend (deviceSignInJson, beginDeviceSignIn,
    /// cancelDeviceSignIn, copyText) and the window's theme.
    required property var backend
    required property Theme th
    /// What the card shows (device_sign_in.mjs's view), null when hidden.
    readonly property var sign: DeviceSignIn.view(card.backend.deviceSignInJson)
    /// The code was just copied (Copy code says so until the next code).
    property bool copied: false
    onSignChanged: card.copied = false
    visible: card.sign !== null
    color: card.th.pane

    readonly property string title: {
        const v = card.sign
        if (!v) return ""
        switch (v.failure) {
        case "declined": return qsTr("The sign-in was declined")
        case "expired": return qsTr("The code expired")
        case "blocked": return qsTr("Your organization doesn't allow this")
        case "failed": return qsTr("Couldn't sign in with your browser")
        default: return qsTr("Sign in with your browser")
        }
    }
    readonly property string body: {
        const v = card.sign
        if (!v) return ""
        switch (v.failure) {
        case "declined": return qsTr("The sign-in was declined in your browser. Try again, or sign in here instead.")
        case "expired": return qsTr("The code ran out before the sign-in finished. Try again with a new code.")
        case "blocked": return qsTr("Your organization doesn't allow signing in with a code. Sign in here instead, with another way to sign in.")
        case "failed": return v.detail ? qsTr("Something went wrong: %1").arg(v.detail) : qsTr("Something went wrong. Try again, or sign in here instead.")
        default:
            return v.step === "waiting"
                ? qsTr("To use a passkey from your browser or password manager, go to %1 in your browser and enter this code. When Microsoft asks you to approve signing in to Microsoft Teams on another device, that's OST.").arg(v.url)
                : qsTr("Getting a code…")
        }
    }

    // OST's sign-in card (as SignIn.qml's).
    Rectangle {
        anchors.centerIn: parent
        width: Math.min(440, card.width - 32)
        height: content.implicitHeight + 88
        radius: 8
        color: card.th.surface
        border.color: card.th.dividerSoft
        Column {
            id: content
            x: 44; y: 44
            width: parent.width - 88
            spacing: 16
            Image {
                source: "../assets/logo.png"
                width: 56; height: 56
                fillMode: Image.PreserveAspectFit
                smooth: true
            }
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: card.title
                font.family: card.th.font; font.pixelSize: 24; font.weight: Font.DemiBold
                color: card.th.text
                Accessible.role: Accessible.Heading
                Accessible.name: text
            }
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                lineHeight: 20; lineHeightMode: Text.FixedHeight
                textFormat: Text.PlainText
                text: card.body
                font.family: card.th.font; font.pixelSize: card.th.base
                color: card.sign && card.sign.step === "failed" ? card.th.danger : card.th.text
                Accessible.role: card.sign && card.sign.step === "failed" ? Accessible.AlertMessage : Accessible.StaticText
                Accessible.name: text
            }
            // The code, to type at Microsoft's page.
            Row {
                visible: !!card.sign && card.sign.copy
                spacing: 12
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    textFormat: Text.PlainText
                    text: card.sign ? card.sign.code : ""
                    font.family: card.th.font; font.pixelSize: 28; font.weight: Font.DemiBold; font.letterSpacing: 2
                    color: card.th.text
                    Accessible.role: Accessible.StaticText
                    Accessible.name: qsTr("Code %1").arg(text.split("").join(" "))
                }
                CardButton {
                    anchors.verticalCenter: parent.verticalCenter
                    label: card.copied ? qsTr("Copied") : qsTr("Copy code")
                    onActivated: { card.backend.copyText(card.sign.code); card.copied = true }
                }
            }
            Text {
                visible: !!card.sign && card.sign.step === "waiting"
                width: parent.width
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: qsTr("Waiting for you to finish signing in in your browser…")
                font.family: card.th.font; font.pixelSize: card.th.small
                color: card.th.textSecondary
            }
            Row {
                spacing: 8
                CardButton {
                    id: primaryButton
                    visible: !!card.sign && card.sign.primary !== ""
                    primary: true
                    label: card.sign && card.sign.primary === "retry" ? qsTr("Try again") : qsTr("Open browser")
                    onActivated: {
                        if (card.sign.primary === "retry") card.backend.beginDeviceSignIn()
                        else card.backend.openExternal(card.sign.url)
                    }
                }
                CardButton {
                    label: qsTr("Sign in here instead")
                    onActivated: card.backend.cancelDeviceSignIn()
                }
            }
        }
    }

    // A Fluent button that works without a mouse: Tab focus with a 2 px
    // ring, Return and Space, and a screen-reader press action.
    component CardButton: Rectangle {
        id: cb
        property string label
        property bool primary: false
        signal activated()
        width: Math.max(96, cbText.implicitWidth + 24); height: 32; radius: card.th.radius
        color: cb.primary ? (cbHover.hovered ? card.th.brandHover : card.th.brandFill) : (cbHover.hovered ? card.th.menuHover : card.th.surface)
        border.color: cb.activeFocus ? card.th.onFill(cb, card.th.text) : cb.primary ? "transparent" : card.th.stroke
        border.width: cb.activeFocus ? 2 : cb.primary ? 0 : 0.67
        activeFocusOnTab: true
        Keys.onReturnPressed: cb.activated()
        Keys.onSpacePressed: cb.activated()
        Text {
            id: cbText
            anchors.centerIn: parent
            textFormat: Text.PlainText
            text: cb.label
            font.family: card.th.font; font.pixelSize: card.th.base; font.weight: Font.DemiBold
            color: card.th.onFill(cb, cb.primary ? card.th.textOnBrand : card.th.text)
        }
        HoverHandler { id: cbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: cb.activated() }
        Accessible.role: Accessible.Button
        Accessible.name: cb.label
        Accessible.onPressAction: cb.activated()
    }

    // The primary action has the keyboard when the card appears or changes.
    onVisibleChanged: if (card.visible) Qt.callLater(() => { if (primaryButton.visible) primaryButton.forceActiveFocus() })
}
