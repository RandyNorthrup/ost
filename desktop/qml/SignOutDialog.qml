// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// Teams 26334's sign-out dialog (its signoutdialog, read from Teams' code;
// TASK-1212), asked before every sign-out: "Sign out of Teams", or "End
// call and sign out?" in a call; that the offline data goes ("…, including
// message drafts." where drafts don't roam, Teams' enableRoamMessageDraft)
// and Learn more; out of a call (and unless the organization turned it off,
// disableAddAccountWhenSigningOut) the multiple accounts tip and "Add
// another account" at the start of the buttons; then Cancel and Sign out,
// Sign out with the focus. A Fluent dialog: 600 wide, radius 8, padding 24,
// over a 40 % black backdrop.
// Signing out is the caller's (`confirmed`); a call ends on the way out,
// with OST's own teardown, never here.
Popup {
    id: root
    /// The window's theme.
    required property Theme th
    /// The call's state as the call backend has it, live ("", "ringing",
    /// "calling", "connecting", "lobby", "connected", "parked", "ended").
    property string callState: ""
    /// The calls on hold (the call backend's callHeldCallsJson; "" for none).
    property string heldCallsJson: ""
    /// In a call, as Teams 26334 counts it for its clientState VeryActive
    /// (its checkUserActivity: a call in EarlyMedia, InLobby, Connected,
    /// LocalHold, RemoteHold or Staging; not one still Connecting, nor an
    /// incoming one only ringing): OST's lobby or connected call, or any
    /// call on hold. Live: a call taken or ended while the question is open
    /// changes its words.
    readonly property bool inCall: root.callState === "lobby" || root.callState === "connected"
        || (root.heldCallsJson !== "" && root.heldCallsJson !== "[]")
    /// Drafts roam to the chat service (then they aren't lost here).
    property bool draftsRoam: false
    /// "Add another account" offered (Teams: not in a call, and not
    /// turned off by disableAddAccountWhenSigningOut).
    property bool addAccountAllowed: true
    /// Teams' signoutLearnMoreLink, or its own fwlink.
    property string learnMoreLink: "https://go.microsoft.com/fwlink/?linkid=2163993"
    readonly property bool addAccountShown: root.addAccountAllowed && !root.inCall
    signal confirmed()
    signal cancelled()
    signal addAccount()
    signal learnMore(string link)
    /// How it closed: "signOut", "addAccount", or "" (Cancel, Escape).
    property string answer: ""
    function ask() { root.answer = ""; root.open() }
    function pick(a) { root.answer = a; root.close() }
    parent: Overlay.overlay
    modal: true; dim: true; focus: true
    x: Math.round((parent.width - width) / 2); y: Math.round((parent.height - height) / 2)
    width: 600; height: buttons.y + buttons.height + 24; padding: 0
    closePolicy: Popup.CloseOnEscape
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    onOpened: signOutButton.forceActiveFocus(Qt.PopupFocusReason)
    onClosed: {
        const a = root.answer
        root.answer = ""
        if (a === "signOut") root.confirmed()
        else if (a === "addAccount") root.addAccount()
        else root.cancelled()
    }

    readonly property string title: root.inCall
        ? qsTr("End call and sign out?", "auth:kbflmkjra")
        : qsTr("Sign out of OST", "auth:k7pedd1z7")
    readonly property string body: root.draftsRoam
        ? (root.inCall ? qsTr("We'll end your current call or meeting, sign you out, and remove any offline data.", "auth:kdgtq4yd1")
                       : qsTr("We'll sign you out and remove any offline data.", "auth:k2ho0aria"))
        : (root.inCall ? qsTr("We'll end your current call or meeting, sign you out, and remove any offline data, including message drafts.", "auth:kaplin8y3")
                       : qsTr("We'll sign you out and remove any offline data, including message drafts.", "auth:k757h3k1e"))
    readonly property string learnMoreText: qsTr("Learn more", "auth:kam895gjx")

    contentItem: Item {
        Accessible.role: Accessible.Dialog
        Accessible.name: root.title
        Text {
            id: titleText
            objectName: "signOutTitle"
            x: 24; y: 24; width: root.width - 48
            wrapMode: Text.Wrap
            lineHeight: 28; lineHeightMode: Text.FixedHeight
            textFormat: Text.PlainText
            text: root.title
            font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
            color: root.th.text
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
        // The text, then Learn more in the same line (Teams' `${text} `
        // and its link).
        Text {
            id: bodyText
            objectName: "signOutBody"
            x: 24; y: titleText.y + titleText.height + 8; width: root.width - 48
            wrapMode: Text.Wrap
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            textFormat: Text.StyledText
            text: root.th.esc(root.body) + " <a href=\"learn-more\">" + root.th.esc(root.learnMoreText) + "</a>"
            linkColor: root.th.brandForeground1
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.text
            onLinkActivated: root.learnMore(root.learnMoreLink)
            HoverHandler { cursorShape: bodyText.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
            Accessible.role: Accessible.StaticText
            Accessible.name: root.body
            // Where its last line ends (Learn more's end): Text has no
            // positionToRectangle.
            property real lastEnd: 0
            property real lastY: 0
            // (Lines are lineHeight apart, FixedHeight: line.y here is the
            // font's own spacing, before that's applied.)
            onLineLaidOut: line => { bodyText.lastEnd = line.x + line.implicitWidth; bodyText.lastY = line.number * bodyText.lineHeight }
            TextMetrics { id: learnMoreWidth; font: bodyText.font; text: root.learnMoreText }
            // Learn more as a Tab stop of its own, over the link's words
            // (on the last line; only its last word's part if it wrapped).
            Item {
                id: learnMoreStop
                objectName: "signOutLearnMore"
                x: Math.max(0, bodyText.lastEnd - learnMoreWidth.advanceWidth); y: bodyText.lastY
                width: Math.max(1, bodyText.lastEnd - x); height: bodyText.lineHeight
                activeFocusOnTab: true
                Keys.onReturnPressed: root.learnMore(root.learnMoreLink)
                Keys.onEnterPressed: root.learnMore(root.learnMoreLink)
                Keys.onSpacePressed: root.learnMore(root.learnMoreLink)
                Rectangle { visible: learnMoreStop.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 2; color: "transparent"; border.width: 2; border.color: root.th.text }
                Accessible.role: Accessible.Link
                Accessible.name: root.learnMoreText
                Accessible.onPressAction: root.learnMore(root.learnMoreLink)
            }
        }
        // Teams' tip, its "Tip:" bold (StyledText reads <strong>).
        Text {
            id: tipText
            objectName: "signOutTip"
            visible: root.addAccountShown
            x: 24; y: bodyText.y + bodyText.height + 12; width: root.width - 48
            wrapMode: Text.Wrap
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            textFormat: Text.StyledText
            text: qsTr("<strong>Tip:</strong> OST now supports multiple accounts, which means you won’t have to sign out to move between your accounts.", "auth:k3zqen0rm")
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.text
        }
        DialogButton {
            id: addAccountButton
            objectName: "signOutAddAccount"
            visible: root.addAccountShown
            x: 24; y: buttons.y
            label: qsTr("Add another account", "auth:k9tizcm7v")
            onClicked: root.pick("addAccount")
        }
        Row {
            id: buttons
            anchors.right: parent.right; anchors.rightMargin: 24
            y: (tipText.visible ? tipText.y + tipText.height : bodyText.y + bodyText.height) + 24
            spacing: 8
            DialogButton { id: cancelButton; objectName: "signOutCancel"; label: qsTr("Cancel", "auth:k8pmti1y7"); onClicked: root.pick("") }
            DialogButton { id: signOutButton; objectName: "signOutConfirm"; label: qsTr("Sign out", "auth:k6ak3v8wp"); primary: true; onClicked: root.pick("signOut") }
        }
    }

    // A Fluent button: a Tab stop, Enter or Space presses it, a 2 px ring
    // while it has the focus.
    component DialogButton: Rectangle {
        id: btn
        property string label
        property bool primary: false
        signal clicked()
        width: Math.max(96, Math.ceil(btnText.implicitWidth) + 24); height: 32; radius: 4
        color: primary ? (btnHover.hovered ? root.th.brandHover : root.th.brandFill)
            : (btnHover.hovered ? root.th.rowHover : root.th.surface)
        border.color: primary ? "transparent" : root.th.stroke
        Text {
            id: btnText
            anchors.centerIn: parent
            textFormat: Text.PlainText
            text: btn.label
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: root.th.onFill(btn, btn.primary ? root.th.textOnBrand : root.th.text)
        }
        HoverHandler { id: btnHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: btn.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: clicked()
        Keys.onEnterPressed: clicked()
        Keys.onSpacePressed: clicked()
        Rectangle { visible: btn.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: btn.radius + 2; color: "transparent"; border.width: 2; border.color: root.th.text }
        Accessible.role: Accessible.Button
        Accessible.name: btn.label
        Accessible.onPressAction: btn.clicked()
    }
}
