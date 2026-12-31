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
    // Teams' box (26334): 500 px wide, 24 px round it with Add another
    // account; without it 27 px above and 32 px round, 224 px high.
    readonly property real fullWidth: Math.min(500, parent.width - 16)
    readonly property int pad: root.addAccountShown ? 24 : 32
    width: root.fullWidth; padding: 0
    height: root.addAccountShown ? buttons.y + buttons.height + root.pad
                                 : Math.max(224, buttons.y + buttons.height + root.pad)
    closePolicy: Popup.CloseOnEscape
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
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
            x: root.pad; y: root.addAccountShown ? 24 : 27; width: root.width - 2 * root.pad
            wrapMode: Text.Wrap
            lineHeight: 32; lineHeightMode: Text.FixedHeight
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
            // (Teams' text starts 2 px left of its title.)
            x: root.pad - 2; y: titleText.y + titleText.height + (root.addAccountShown ? 20 : 26); width: root.width - 2 * x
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
            // Where its last two lines end (Learn more's end, and the line
            // before, where its first words are when it wraps): Text has no
            // positionToRectangle.
            property real lastEnd: 0
            property real prevEnd: 0
            property real lastY: 0
            // (Lines are lineHeight apart, FixedHeight: line.y here is the
            // font's own spacing, before that's applied.)
            onLineLaidOut: line => {
                bodyText.prevEnd = line.number === 0 ? 0 : bodyText.lastEnd
                bodyText.lastEnd = line.x + line.implicitWidth
                bodyText.lastY = line.number * bodyText.lineHeight
            }
            FontMetrics { id: bodyMetrics; font: bodyText.font }
            // The link's part on the last line: the shortest end of its text
            // that is as wide as that line, or narrower; all of it unless it
            // wrapped. What comes before is on the line above (Text.Wrap
            // breaks at a space, or in a word too long for a line).
            readonly property int linkSplit: {
                const t = root.learnMoreText, end = bodyText.lastEnd + 0.5
                for (let i = 0; i < t.length; i++)
                    if (bodyMetrics.advanceWidth(t.slice(i)) <= end) return i
                return t.length
            }
            readonly property string linkHead: root.learnMoreText.slice(0, linkSplit).trim()
            readonly property real tailWidth: bodyMetrics.advanceWidth(root.learnMoreText.slice(linkSplit).trim())
            readonly property real headWidth: linkHead === "" ? 0 : bodyMetrics.advanceWidth(linkHead)
            // Learn more as a Tab stop of its own, over all of the link's
            // words: on the last line, and on the line before when it
            // wrapped (its place for a screen reader is the box round both,
            // as a browser gives a wrapped link's; a ring round each part).
            Item {
                id: learnMoreStop
                objectName: "signOutLearnMore"
                readonly property real tailX: Math.max(0, bodyText.lastEnd - bodyText.tailWidth)
                readonly property real headX: Math.max(0, bodyText.prevEnd - bodyText.headWidth)
                readonly property bool wrapped: bodyText.linkHead !== "" && bodyText.lastY > 0
                x: wrapped ? Math.min(headX, tailX) : tailX
                y: wrapped ? bodyText.lastY - bodyText.lineHeight : bodyText.lastY
                width: Math.max(1, (wrapped ? Math.max(bodyText.prevEnd, bodyText.lastEnd) : bodyText.lastEnd) - x)
                height: wrapped ? 2 * bodyText.lineHeight : bodyText.lineHeight
                activeFocusOnTab: true
                Keys.onReturnPressed: root.learnMore(root.learnMoreLink)
                Keys.onEnterPressed: root.learnMore(root.learnMoreLink)
                Keys.onSpacePressed: root.learnMore(root.learnMoreLink)
                Rectangle {
                    objectName: "signOutLearnMoreRing"
                    visible: learnMoreStop.activeFocus
                    x: learnMoreStop.tailX - learnMoreStop.x - 2
                    y: learnMoreStop.height - bodyText.lineHeight - 2
                    width: Math.max(1, bodyText.lastEnd - learnMoreStop.tailX) + 4; height: bodyText.lineHeight + 4
                    radius: 2; color: "transparent"; border.width: 2; border.color: root.th.text
                }
                Rectangle {
                    objectName: "signOutLearnMoreRingAbove"
                    visible: learnMoreStop.activeFocus && learnMoreStop.wrapped
                    x: learnMoreStop.headX - learnMoreStop.x - 2; y: -2
                    width: Math.max(1, bodyText.prevEnd - learnMoreStop.headX) + 4; height: bodyText.lineHeight + 4
                    radius: 2; color: "transparent"; border.width: 2; border.color: root.th.text
                }
                Accessible.role: Accessible.Link
                Accessible.name: root.learnMoreText
                Accessible.onPressAction: root.learnMore(root.learnMoreLink)
            }
        }
        // Teams' tip, its "Tip:" bold (StyledText reads <strong>), in the
        // middle of a 57 px line 12 px under the text.
        Text {
            id: tipText
            objectName: "signOutTip"
            visible: root.addAccountShown
            readonly property real room: Math.max(57, height)
            readonly property real end: bodyText.y + bodyText.height + 12 + room
            x: bodyText.x; y: end - (room + height) / 2; width: bodyText.width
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
            // In a language whose three buttons don't fit side by side it
            // has a line of its own, as in Teams' narrow window.
            readonly property bool ownLine: width + 8 + buttons.width > root.width - 2 * root.pad
            x: root.pad; y: tipText.end + 12
            label: qsTr("Add another account", "auth:k9tizcm7v")
            onClicked: root.pick("addAccount")
        }
        Row {
            id: buttons
            anchors.right: parent.right; anchors.rightMargin: root.pad
            y: root.addAccountShown ? addAccountButton.y + (addAccountButton.ownLine ? 40 : 0)
                                    : Math.max(160, bodyText.y + bodyText.height + 18)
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
