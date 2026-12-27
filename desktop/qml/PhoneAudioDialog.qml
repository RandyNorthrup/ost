// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Controls
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Teams' "Use phone for audio" dialog (pstn-dialog-manager, measured in
// Teams on the web as ost-test1, 2026-11-16): it opens by itself after
// joining with Phone audio, and from More ▸ Call me (Join info ▸ Call me
// with the new controls).
//
// - Over the call window a rgba(37, 36, 36, 0.75) overlay; the card is 400
//   wide, centred, radius 8, shadow 64, padding 27 32 32.
// - "Use phone for audio" 18/25.7 bold, Close (32 x 32, a 14 px dismiss)
//   24 from the right; the line under it 12/16.
// - Call me (when the meeting allows dial-out): "Enter your number and
//   we'll call you.", the number box (336 x 32, #F5F5F5, radius 4, text
//   12 in, focused at once), "Call me" (primary, 336 x 32, enabled once
//   your dial plan takes the number) 20 below, your favourite numbers,
//   then "Dial in manually" (an underlined transparent button).
// - Dial in: "Dial in with one of the following phone numbers.", the toll
//   number (a tel: link) " (Toll)", "Get local numbers", "Conference ID:
//   975 755 048 #", then "Call me back" when dial-out is allowed.
// - Calling: "We are calling your phone" with the number and "Calling...";
//   connected: "Meeting audio" with the number and Disconnect. A failed
//   call goes back to the box with Teams' message in red.
// - Without phone audio: "Phone audio isn't available" / "Unmute your mic
//   for meeting audio."
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// call_phone_json, parsed.
    property var phone: ({})
    /// "callMe", "dialIn" or "" (Teams' dialogContentState), chosen on open.
    property string view: ""
    property bool showing: false
    visible: showing
    z: 900

    readonly property string state_: phone.state || ""
    readonly property bool calling: state_ === "connecting"
    readonly property bool connected: state_ === "connected"
    readonly property bool failed: state_ === "failed"
    readonly property var dial: phone.dial || null

    /// Teams' openPstnDialog: Calling / connected first, then Call me when
    /// the meeting allows dial-out, else Dial in, else "not available".
    function open() {
        if (!keysIn()) before = root.Window.activeFocusItem
        if (calling || connected) view = ""
        else if (phone.available && phone.dialIn) view = phone.dialOut ? "callMe" : "dialIn"
        else view = "none"
        numberBox.text = ""
        showing = true
        if (view === "callMe") numberBox.forceActiveFocus()
        else card.forceActiveFocus(Qt.OtherFocusReason)
    }
    function close() {
        const keys = keysIn()
        showing = false
        if (!keys) return
        const to = before && before.visible ? before : root.Window.contentItem
        to.forceActiveFocus(Qt.OtherFocusReason)
    }
    // The keyboard (TASK-0857; Teams' order isn't measured: reading order).
    // The open dialog has the focus, on the number box or on its card
    // (nothing outlined), Tab and Shift+Tab go round in it, Esc closes it
    // and the focus is back on what had it. A button that goes with its view
    // leaves the focus on the card.
    property Item before: null
    function keysIn() { return FocusWithin.within(root.Window.activeFocusItem, root) }
    function hold(gone: Item) { if (showing && FocusWithin.within(root.Window.activeFocusItem, gone)) card.forceActiveFocus(Qt.OtherFocusReason) }
    function toFirst() { startGuard.nextItemInFocusChain(true).forceActiveFocus(Qt.TabFocusReason) }
    function toLast() { endGuard.nextItemInFocusChain(false).forceActiveFocus(Qt.BacktabFocusReason) }
    Keys.onEscapePressed: root.close()
    function dialInManually(byKeys: bool) {
        root.view = "dialIn"
        // (The dialog itself, not its first number: another Enter would
        // dial that.)
        if (byKeys) card.forceActiveFocus(Qt.OtherFocusReason)
    }
    function disconnect() { Backends.call.disconnectPhoneAudio(); root.close() }
    // Fluent's keyboard outline (strokeFocus2, 2 px), `out` round what has
    // the focus: only the keyboard gives it to a button or a link here. A
    // `filled` button's is #1AEBFF in High contrast, where its fill is white.
    component Ring: Rectangle {
        property real corner: 4
        property real out: 0
        /// What it is drawn on (Theme.focusRing): its item, or the page
        /// round it.
        property var over: out > 0 ? null : parent
        visible: parent.activeFocus
        anchors.fill: parent; anchors.margins: -out
        radius: corner + out; color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }
    // Teams re-chooses the view when the meeting's PSTN state arrives
    // while the dialog shows (its componentDidUpdate).
    onPhoneChanged: if (showing && view === "none" && phone.available && phone.dialIn) {
        view = phone.dialOut ? "callMe" : "dialIn"
        if (view === "callMe") numberBox.forceActiveFocus()
    }
    // --phone-audio-test: type into the number box, then leave it (Teams
    // formats it then); what Call me would do.
    function typeForTest(t) { numberBox.text = t; numberBox.forceActiveFocus() }
    function blurForTest() { numberBox.focus = false; card.forceActiveFocus() }
    function stateForTest() { return JSON.stringify({ view: view, header: header, subheader: subheader, number: numberBox.text, callMe: JSON.parse(Backends.call.phoneNumberCheck(numberBox.text)).enabled, favorites: favorites.length }) }
    function callMe() {
        const check = JSON.parse(Backends.call.phoneNumberCheck(numberBox.text))
        if (!check.enabled) return
        saveFavorite(check.display)
        Backends.call.callMeBack(numberBox.text)
    }
    // Teams keeps up to ten numbers you had it call (pstn_favorite_numbers).
    readonly property var favorites: {
        const v = Backends.settings.setting("phoneFavorites")
        return v ? v.split(",").filter(s => s.length > 0).slice(0, 10) : []
    }
    function saveFavorite(n) {
        const list = favorites
        if (!n || list.indexOf(n) >= 0) return
        Backends.settings.setSetting("phoneFavorites", list.concat([n]).join(","))
    }

    readonly property string header: calling ? qsTr("We are calling your phone")
        : connected ? qsTr("Meeting audio")
        : view === "none" ? qsTr("Phone audio isn't available") : qsTr("Use phone for audio")
    readonly property string subheader: calling || connected ? ""
        : view === "none" ? qsTr("Unmute your mic for meeting audio.")
        : view === "dialIn" ? qsTr("Dial in with one of the following phone numbers.")
        : failed ? (phone.error || qsTr("We could not complete the call. The user is unavailable at the moment."))
        : qsTr("Enter your number and we'll call you.")

    // The overlay closes the dialog on a click outside (closeOnOutsideClick).
    Rectangle {
        anchors.fill: parent
        color: root.th.pick(Qt.rgba(37 / 255, 36 / 255, 36 / 255, 0.75), Qt.rgba(0, 0, 0, 0.5), Qt.rgba(0, 0, 0, 0.75))
        // keyboard: Esc closes the dialog, as this click outside it does.
        TapHandler { onTapped: root.close() }
    }
    Item { id: startGuard; activeFocusOnTab: true; onActiveFocusChanged: if (activeFocus) root.toLast() }
    FluentSurface {
        id: card
        Keys.onTabPressed: root.toFirst()
        Keys.onBacktabPressed: root.toLast()
        Accessible.role: Accessible.Dialog
        Accessible.name: root.header
        width: 400
        height: content.implicitHeight + 27 + 32
        anchors.centerIn: parent
        radius: 8
        color: root.th.surface
        depth: 64
        TapHandler {}
        Column {
            id: content
            x: 32; y: 27; width: 336
            Item {
                width: parent.width; height: 25.7
                Text {
                    textFormat: Text.PlainText
                    text: root.header
                    font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold
                    lineHeight: 25.7; lineHeightMode: Text.FixedHeight
                    color: root.th.text
                    Accessible.role: Accessible.Heading
                    Accessible.name: text
                }
                Rectangle {
                    id: hcFill1
                    x: parent.width + 32 - 24 - 32; y: -3; width: 32; height: 32; radius: 4
                    color: closeHover.hovered ? root.th.menuHover : "transparent"
                    FluentIcon { anchors.centerIn: parent; name: "dismiss-16"; size: 14; color: root.th.onFill(hcFill1, root.th.text) }
                    HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.close() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.close() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.close() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.close() }
                    Accessible.onPressAction: root.close()
                    Ring {}
                    ToolTip.visible: closeHover.hovered || hcFill1.activeFocus
                    ToolTip.delay: 500
                    ToolTip.text: qsTr("Close")
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Close")
                }
            }
            Item { width: 1; height: 10; visible: root.subheader.length > 0 }
            Text {
                visible: root.subheader.length > 0
                width: parent.width
                textFormat: Text.PlainText
                text: root.subheader
                wrapMode: Text.Wrap
                font.family: root.th.font; font.pixelSize: 12
                lineHeight: 16; lineHeightMode: Text.FixedHeight
                color: root.failed && root.view === "callMe" ? root.th.redForeground1 : root.th.text
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }

            // Call me.
            Column {
                id: callMeView
                visible: root.view === "callMe" && !root.calling && !root.connected
                onVisibleChanged: if (!visible) root.hold(callMeView)
                width: parent.width
                spacing: 0
                Item { width: 1; height: 20 }
                Rectangle {
                    width: parent.width; height: 32; radius: 4
                    color: root.th.inputFilled
                    border.width: root.th.highContrast ? 1 : 0; border.color: root.th.stroke
                    TextInput {
                        id: numberBox
                        activeFocusOnTab: true
                        x: 12; width: parent.width - 24 - (root.failed ? 24 : 0)
                        anchors.verticalCenter: parent.verticalCenter
                        font.family: root.th.font; font.pixelSize: 14
                        color: root.th.text
                        selectByMouse: true
                        clip: true
                        // Teams formats the number once the box loses focus.
                        onActiveFocusChanged: if (!activeFocus && text.length > 0) text = JSON.parse(Backends.call.phoneNumberCheck(text)).display
                        onAccepted: root.callMe()
                        Text {
                            visible: !parent.text && !parent.preeditText
                            text: qsTr("Enter phone number")
                            font: parent.font
                            color: root.th.textSecondary
                        }
                        Accessible.role: Accessible.EditableText
                        Accessible.name: qsTr("Enter phone number")
                    }
                    FluentIcon {
                        visible: root.failed
                        anchors.right: parent.right; anchors.rightMargin: 10
                        anchors.verticalCenter: parent.verticalCenter
                        name: "error-circle-20-filled"; size: 16; color: root.th.redForeground1
                    }
                    // Fluent's focused input: a 2 px brand line under it.
                    Rectangle {
                        visible: numberBox.activeFocus
                        anchors.bottom: parent.bottom; width: parent.width; height: 2
                        color: root.th.brand
                        bottomLeftRadius: 4; bottomRightRadius: 4
                    }
                }
                Item { width: 1; height: 20 }
                Rectangle {
                    id: callMeButton
                    readonly property bool usable: JSON.parse(Backends.call.phoneNumberCheck(numberBox.text)).enabled
                    width: parent.width; height: 32; radius: 4
                    color: !usable ? root.th.bgDisabled : cmHover.hovered ? root.th.brandHover : root.th.brandFill
                    Text {
                        anchors.centerIn: parent
                        text: qsTr("Call me")
                        font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                        color: callMeButton.usable ? root.th.onFill(callMeButton, root.th.textOnBrand) : root.th.disabled
                    }
                    HoverHandler { id: cmHover; cursorShape: callMeButton.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    TapHandler { enabled: callMeButton.usable; onTapped: root.callMe() }
                    activeFocusOnTab: usable || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) if (callMeButton.usable) root.callMe() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) if (callMeButton.usable) root.callMe() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) if (callMeButton.usable) root.callMe() }
                    Accessible.onPressAction: if (callMeButton.usable) root.callMe()
                    Ring {}
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Call me")
                }
                // Favourites: numbers Teams called for you before.
                Column {
                    visible: root.favorites.length > 0
                    width: parent.width
                    Item { width: 1; height: 16 }
                    Text {
                        text: qsTr("Favorites")
                        font.family: root.th.font; font.pixelSize: 12
                        lineHeight: 16; lineHeightMode: Text.FixedHeight
                        color: root.th.text
                    }
                    Item { width: 1; height: 8 }
                    // (One Tab stop, Up / Down through the numbers.)
                    RovingColumn {
                        width: parent.width
                        items: [favoriteRows]
                        Repeater {
                            id: favoriteRows
                            model: root.favorites
                            Rectangle {
                                id: numberRow
                                required property string modelData
                                function call() { numberBox.text = numberRow.modelData; root.callMe() }
                                width: parent.width; height: 48; radius: 4
                                color: favHover.hovered ? root.th.menuHover : "transparent"
                                Avatar { x: 12; anchors.verticalCenter: parent.verticalCenter; size: 32; name: numberRow.modelData }
                                Column {
                                    x: 52; anchors.verticalCenter: parent.verticalCenter
                                    Text { textFormat: Text.PlainText; text: numberRow.modelData; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(numberRow, root.th.text) }
                                    Text { text: qsTr("Other"); font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(numberRow, root.th.textSecondary) }
                                }
                                HoverHandler { id: favHover; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: numberRow.call() }
                                Accessible.role: Accessible.Button
                                Accessible.name: modelData
                                Accessible.onPressAction: numberRow.call()
                                Ring {}
                            }
                        }
                    }
                }
                Item { width: 1; height: 15 }
                LinkButton { id: manual; label: qsTr("Dial in manually"); onClicked: root.dialInManually(manual.activeFocus) }
            }

            // Dial in.
            Column {
                id: dialInView
                visible: root.view === "dialIn" && !root.calling && !root.connected
                onVisibleChanged: if (!visible) root.hold(dialInView)
                width: parent.width
                Item { width: 1; height: 1 }
                Row {
                    visible: !!root.dial
                    Text {
                        id: tollLink
                        textFormat: Text.PlainText
                        text: root.dial ? root.dial.toll : ""
                        font.family: root.th.font; font.pixelSize: 14
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        font.underline: tollHover.hovered
                        color: root.th.brandLink
                        HoverHandler { id: tollHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: Backends.core.openExternal("tel:" + root.dial.toll) }
                        activeFocusOnTab: true
                        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal("tel:" + root.dial.toll) }
                        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal("tel:" + root.dial.toll) }
                        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal("tel:" + root.dial.toll) }
                        Accessible.onPressAction: Backends.core.openExternal("tel:" + root.dial.toll)
                        Ring { corner: 0; out: 2 }
                        Accessible.role: Accessible.Link
                        Accessible.name: root.dial ? root.dial.tollAria : ""
                    }
                    Text {
                        text: qsTr(" (Toll)")
                        font.family: root.th.font; font.pixelSize: 14
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        color: root.th.text
                    }
                }
                Row {
                    visible: !!root.dial && root.dial.tollFree.length > 0
                    Text {
                        textFormat: Text.PlainText
                        text: root.dial ? root.dial.tollFree : ""
                        font.family: root.th.font; font.pixelSize: 14
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        font.underline: tollFreeHover.hovered
                        color: root.th.brandLink
                        HoverHandler { id: tollFreeHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: Backends.core.openExternal("tel:" + root.dial.tollFree) }
                        activeFocusOnTab: true
                        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal("tel:" + root.dial.tollFree) }
                        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal("tel:" + root.dial.tollFree) }
                        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal("tel:" + root.dial.tollFree) }
                        Accessible.onPressAction: Backends.core.openExternal("tel:" + root.dial.tollFree)
                        Ring { corner: 0; out: 2 }
                        Accessible.role: Accessible.Link
                        Accessible.name: root.dial ? root.dial.tollFreeAria : ""
                    }
                    Text {
                        text: qsTr(" (Toll-Free)")
                        font.family: root.th.font; font.pixelSize: 14
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        color: root.th.text
                    }
                }
                Text {
                    visible: !!root.dial && root.dial.localNumbersUrl.length > 0
                    text: qsTr("Get local numbers")
                    font.family: root.th.font; font.pixelSize: 14
                    lineHeight: 20; lineHeightMode: Text.FixedHeight
                    font.underline: localHover.hovered
                    color: root.th.brandLink
                    HoverHandler { id: localHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: Backends.core.openExternal(root.dial.localNumbersUrl) }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal(root.dial.localNumbersUrl) }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal(root.dial.localNumbersUrl) }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) Backends.core.openExternal(root.dial.localNumbersUrl) }
                    Accessible.onPressAction: Backends.core.openExternal(root.dial.localNumbersUrl)
                    Ring { corner: 0; out: 2 }
                    Accessible.role: Accessible.Link
                    Accessible.name: text
                }
                Text {
                    visible: !!root.dial
                    textFormat: Text.PlainText
                    text: root.dial ? root.dial.conferenceText : ""
                    font.family: root.th.font; font.pixelSize: 14
                    lineHeight: 20; lineHeightMode: Text.FixedHeight
                    color: root.th.text
                }
                // Teams keeps the dial-in block at least 122 tall
                // (hasDialInMinHeight) with the button 75 in.
                Item { width: 1; height: 15 }
                LinkButton {
                    id: callBack
                    visible: !!root.phone.dialOut
                    label: qsTr("Call me back")
                    onClicked: { root.view = "callMe"; numberBox.forceActiveFocus() }
                }
                Item { width: 1; height: 15 }
            }

            // Calling or connected: your phone, with "Calling..." or
            // Disconnect (Teams' highlighted list item).
            Column {
                id: phoneView
                visible: root.calling || root.connected
                onVisibleChanged: if (!visible) root.hold(phoneView)
                width: parent.width
                Item { width: 1; height: 20 }
                Rectangle {
                    width: parent.width; height: 48; radius: 4
                    color: root.th.pane
                    Avatar { x: 12; anchors.verticalCenter: parent.verticalCenter; size: 32; name: root.phone.number || "" }
                    Text {
                        x: 52; anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: root.phone.number || ""
                        font.family: root.th.font; font.pixelSize: 14
                        color: root.th.text
                    }
                    Text {
                        visible: root.calling
                        anchors.right: parent.right; anchors.rightMargin: 12
                        anchors.verticalCenter: parent.verticalCenter
                        text: qsTr("Calling...")
                        font.family: root.th.font; font.pixelSize: 12
                        color: root.th.text
                    }
                    Rectangle {
                        id: hcFill2
                        visible: root.connected
                        anchors.right: parent.right; anchors.rightMargin: 8
                        anchors.verticalCenter: parent.verticalCenter
                        width: discText.implicitWidth + 24; height: 32; radius: 4
                        color: discHover.hovered ? root.th.menuHover : root.th.surface
                        border.color: root.th.stroke; border.width: 1
                        Text { id: discText; anchors.centerIn: parent; text: qsTr("Disconnect"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill2, root.th.text) }
                        HoverHandler { id: discHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.disconnect() }
                        onVisibleChanged: if (!visible) root.hold(hcFill2)
                        activeFocusOnTab: true
                        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.disconnect() }
                        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.disconnect() }
                        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.disconnect() }
                        Accessible.onPressAction: root.disconnect()
                        Ring {}
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Disconnect")
                    }
                }
            }
        }
    }

    Item { id: endGuard; activeFocusOnTab: true; onActiveFocusChanged: if (activeFocus) root.toFirst() }

    // Teams' inline transparent button: 14/20 semibold #424242,
    // underlined, 32 tall.
    component LinkButton: Item {
        id: lb
        property string label
        signal clicked()
        width: lbText.implicitWidth; height: 32
        Text {
            id: lbText
            anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: lb.label
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            font.underline: true
            color: lbHover.hovered ? root.th.text : root.th.textStrong
        }
        HoverHandler { id: lbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: lb.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) lb.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) lb.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) lb.clicked() }
        Accessible.onPressAction: lb.clicked()
        Ring { corner: 2; out: 2 }
        Accessible.role: Accessible.Button
        Accessible.name: label
    }
}
