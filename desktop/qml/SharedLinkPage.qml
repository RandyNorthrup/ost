// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "key_press.mjs" as KeyPress

// One sharing link's own settings: what OneDrive's Manage Access opens for a
// link's gear (More link options), in its code of 2026-11-06 (TASK-1298).
// The link itself with Copy and Remove, then what can be changed on it:
// - the role, for a link that names its people; any other link keeps its
//   role ("This setting can't be changed. …");
// - the expiration date, for an Anyone link;
// - a new password, for a link that has one (left empty, it keeps it).
// Who the link works for never changes here. Apply asks first, then changes
// this link and makes no other; going Back with a change asks as well.
Item {
    id: root
    required property Theme th
    /// The link, as SharePoint told it (shared_link.rs): who it works for,
    /// role, expiration, password and its id.
    property var link: null
    /// The organisation's name.
    property string tenant: ""
    /// The change is on its way, or what SharePoint said against it.
    property bool busy: false
    property string error: ""
    property color ink: th.text
    property color soft: th.textSecondary
    property color accent: th.brand
    property color rule: th.divider

    /// Back to where the gear was.
    signal back()
    signal closeRequested()
    signal removeRequested()
    /// Something to ask first: {title, text, ok, run, other?: {label, run}}.
    signal asked(var question)
    /// The link with what was changed on it, for the service.
    signal changed(var link)

    // What is chosen here, until Apply.
    property int role: 1
    property string expiration: ""
    property string password: ""

    readonly property bool anyone: !!link && link.scope === 0
    /// Only a link that names its people can get another role.
    readonly property bool roleOpen: !!link && link.scope === 2 && (link.role === 1 || link.role === 2)
    readonly property bool dirty: !!link && (role !== link.role || expiration !== link.expiration || password.length > 0)

    onLinkChanged: reset()
    function reset() {
        role = link ? link.role : 1
        expiration = link ? link.expiration : ""
        password = ""
    }
    function roleName(r) {
        return r === 2 ? qsTr("Can edit") : r === 6 ? qsTr("Can review") : r === 7 ? qsTr("Can view but can't download")
            : r === 8 ? qsTr("Can upload") : r === 9 ? qsTr("Can edit list") : qsTr("Can view")
    }
    /// What a link does ("Anyone with the link can edit").
    function sentence(l) {
        if (!l) return ""
        if (l.scope === 0 && l.requires_password) return l.edit ? qsTr("Anyone with the link and password can edit") : qsTr("Anyone with the link and password can view")
        if (l.scope === 0) return l.edit ? qsTr("Anyone with the link can edit") : qsTr("Anyone with the link can view")
        if (l.scope === 1) return (l.edit ? qsTr("People in %1 with the link can edit") : qsTr("People in %1 with the link can view")).arg(tenant)
        return l.edit ? qsTr("Only the people you specified can edit") : qsTr("Only the people you specified can view")
    }
    function apply() {
        if (dirty && !busy) asked({ title: qsTr("Change the link setting?"), text: qsTr("This will affect everyone who uses the link."), ok: qsTr("Change"), run: () => root.send() })
    }
    function send() {
        changed({
            share_id: link.share_id, kind: link.kind, scope: link.scope, role: role, expiration: expiration,
            requires_password: link.requires_password, sign_in: link.sign_in, description: link.description, password: password
        })
    }
    function goBack() {
        if (dirty && !busy) asked({ title: qsTr("Do you want to save the changes you made before leaving?"), text: "", ok: qsTr("Save"), run: () => root.send(), other: { label: qsTr("Discard"), run: () => root.back() } })
        else back()
    }
    // The end of the day, as Link settings sets it.
    function endOf(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate(), 23, 59, 59).toISOString() }
    /// A day from today (OneDrive takes tomorrow to 730 days ahead).
    function daysAhead(n) { const d = new Date(); return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n) }

    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }
    // A button that is only an icon (32 px).
    component IconButton: Rectangle {
        id: ib
        property string icon
        property string label
        property int glyph: 16
        signal clicked()
        width: 32; height: 32; radius: 2
        color: ibh.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: ib.icon; size: ib.glyph; color: root.th.onFill(ib, root.soft) }
        HoverHandler { id: ibh; cursorShape: Qt.PointingHandCursor }
        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: ib.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        FocusOutline {}
        ToolTip.visible: ibh.hovered; ToolTip.delay: 600; ToolTip.text: label
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: ib.clicked()
    }
    // A button with words: primary, or white with an edge.
    component TextButton: Rectangle {
        id: tb
        property string label
        property bool primary: false
        property bool on: true
        property real least: 96
        signal clicked()
        height: 32; radius: 3
        width: Math.max(least, tbt.implicitWidth + 32)
        color: !on ? root.th.pick("#F3F2F1", "#323130", "#000000") : primary ? (tbh.hovered ? root.th.pick("#4F52B2", "#9297F7", "#1AEBFF") : root.accent) : (tbh.hovered ? root.th.menuHover : root.th.surface)
        border.width: primary || !on ? 0 : 0.67; border.color: root.th.pick("#8A8886", "#8A8886", "#FFFFFF")
        Text { id: tbt; anchors.centerIn: parent; textFormat: Text.PlainText; text: tb.label; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(tb, !tb.on ? root.th.pick("#B6B4B4", "#797775", "#FFFFFF") : tb.primary ? "white" : root.ink) }
        HoverHandler { id: tbh; cursorShape: tb.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
        TapHandler { enabled: tb.on; gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: tb.clicked() }
        activeFocusOnTab: on || activeFocus
        Keys.onReturnPressed: e => { if (KeyPress.acts(e, tb.on)) tb.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e, tb.on)) tb.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e, tb.on)) tb.clicked() }
        FocusOutline {}
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: if (tb.on) tb.clicked()
    }
    component Underline: Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: root.th.tableBorder; color: root.rule }

    IconButton { objectName: "link-back"; x: 24; y: 24; icon: "arrow-left-20"; label: qsTr("Back"); onClicked: root.goBack() }
    Text {
        x: 65; y: 26.67; text: qsTr("Manage access")
        font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.ink
        Accessible.role: Accessible.Heading; Accessible.name: text
    }
    IconButton { objectName: "link-close"; x: 424; y: 24; icon: "dismiss-20"; label: qsTr("Close"); onClicked: root.closeRequested() }

    // The link: its address with Copy and Remove, and what it does.
    LinkScopeBadge { x: 24; y: 84; size: 32; th: root.th; scope: root.link ? root.link.scope : 0 }
    Rectangle {
        x: 66.67; y: 84; width: 292; height: 32; radius: 4; color: root.th.surface; border.width: 0.67; border.color: root.th.pick("#C8C8C8", "#605E5C")
        Text { x: 8; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 16; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.link ? root.link.url : ""; font.family: root.th.font; font.pixelSize: 14; color: root.ink }
    }
    TextButton { objectName: "link-copy"; x: 362; y: 84; least: 60; label: qsTr("Copy"); Accessible.name: qsTr("Copy link"); onClicked: Backends.core.copyText(root.link.url) }
    IconButton { objectName: "link-remove"; x: 424; y: 84; icon: "delete-20"; label: qsTr("Remove link"); onClicked: root.removeRequested() }
    Text {
        id: does
        objectName: "link-sentence"
        x: 66.67; y: 124; width: 389; wrapMode: Text.Wrap
        textFormat: Text.PlainText; text: root.sentence(root.link)
        font.family: root.th.font; font.pixelSize: 14; color: root.ink
    }
    Text {
        id: settingsHead
        x: 24; y: does.y + does.height + 24; text: qsTr("Settings")
        font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ink
        Accessible.role: Accessible.Heading; Accessible.name: text
    }

    Column {
        id: settings
        x: 24; y: settingsHead.y + settingsHead.height + 8; width: 432; spacing: 12
        Column {
            width: parent.width; spacing: 4
            Rectangle {
                id: roleBox
                objectName: "link-role"
                width: parent.width; height: 42
                color: root.roleOpen && roleHover.hovered ? root.th.menuHover : "transparent"
                readonly property color line: root.th.onFill(roleBox, root.roleOpen ? root.soft : root.th.disabled)
                FluentIcon { x: 16; anchors.verticalCenter: parent.verticalCenter; size: 16; name: root.role === 2 || root.role === 9 ? "edit-20" : "eye-20"; color: roleBox.line }
                Text { x: 42; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 80; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.roleName(root.role); font.family: root.th.font; font.pixelSize: 14; color: roleBox.line }
                FluentIcon { visible: root.roleOpen; anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; size: 12; name: "chevron-down-20"; color: roleBox.line }
                Underline {}
                signal clicked()
                onClicked: if (root.roleOpen) roleMenu.open()
                HoverHandler { id: roleHover; cursorShape: root.roleOpen ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: root.roleOpen; gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: roleBox.clicked() }
                // (A stop when it can't be changed too: the line under it says why.)
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) roleBox.clicked() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) roleBox.clicked() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) roleBox.clicked() }
                Keys.onDownPressed: e => { if (KeyPress.acts(e)) roleBox.clicked() }
                FocusOutline {}
                Accessible.role: Accessible.ComboBox
                Accessible.name: qsTr("Select a role, %1").arg(root.roleName(root.role))
                Accessible.description: root.roleOpen ? "" : fixedRole.text
                Accessible.onPressAction: roleBox.clicked()
                MenuPopup {
                    id: roleMenu
                    objectName: "link-role-menu"
                    y: roleBox.height + 4
                    readonly property var roles: [2, 1]
                    items: roles.map(r => ({ label: root.roleName(r), icon: r === 2 ? "edit-20" : "eye-20", endCheck: root.role === r, secondary: r === 2 ? qsTr("Make any changes") : qsTr("Can't make changes") }))
                    onPicked: i => root.role = roles[i]
                }
            }
            Text {
                id: fixedRole
                objectName: "link-role-fixed"
                visible: !root.roleOpen
                width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
                text: qsTr("This setting can't be changed. Create a new link if you need different permissions.")
                font.family: root.th.font; font.pixelSize: 12; color: root.soft
            }
        }
        // The expiration date: the field opens the calendar, its cross takes
        // the date away.
        Item {
            visible: root.anyone
            width: parent.width; height: 32.67
            FluentIcon { y: 8.33; size: 16; name: "calendar-20"; color: root.ink }
            Rectangle {
                id: dateBox
                objectName: "link-expiration"
                x: 28; width: parent.width - 28 - 36; height: 32.67; color: "transparent"
                Underline {}
                Text {
                    id: dateText
                    x: 12.67; anchors.verticalCenter: parent.verticalCenter
                    textFormat: Text.PlainText
                    text: root.expiration ? root.th.fmtDate(new Date(root.expiration), "MM/dd/yyyy") : qsTr("Set expiration date (%1)").arg("MM/DD/YYYY")
                    font.family: root.th.font; font.pixelSize: 14; color: root.expiration ? root.ink : root.soft
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: expiryPicker.openPicker() }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) expiryPicker.openByKey() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) expiryPicker.openByKey() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) expiryPicker.openByKey() }
                Keys.onDownPressed: e => { e.accepted = !!(e.modifiers & Qt.AltModifier); if (e.accepted && KeyPress.acts(e)) expiryPicker.openByKey() }
                FocusOutline {}
                Accessible.role: Accessible.ComboBox
                Accessible.name: qsTr("Set expiration date")
                Accessible.description: root.expiration ? dateText.text : ""
                Accessible.onPressAction: expiryPicker.openByKey()
                DatePickerField {
                    id: expiryPicker
                    bare: true; width: parent.width; height: parent.height
                    minDate: root.daysAhead(1); maxDate: root.daysAhead(730)
                    date: root.expiration ? new Date(root.expiration) : root.daysAhead(1)
                    onPicked: d => root.expiration = root.endOf(d)
                }
            }
            IconButton { objectName: "link-expiration-clear"; anchors.right: parent.right; glyph: 12; icon: "dismiss-20"; label: qsTr("Remove expiration date"); onClicked: root.expiration = "" }
        }
        // A new password over the one the link has.
        Column {
            visible: !!root.link && root.link.requires_password
            width: parent.width; spacing: 4
            Item {
                width: parent.width; height: 32.67
                FluentIcon { y: 9.33; size: 14; name: "lock-closed-20"; color: root.ink }
                Rectangle {
                    x: 26; width: parent.width - 26; height: 32.67; color: "transparent"
                    Underline {}
                    TextInput {
                        id: passwordBox
                        objectName: "link-password"
                        y: 2; width: parent.width; height: 28; verticalAlignment: TextInput.AlignVCenter
                        clip: true
                        echoMode: TextInput.Password
                        text: root.password; onTextEdited: root.password = text
                        font.family: root.th.font; font.pixelSize: 14; color: root.ink
                        activeFocusOnTab: true
                        Text { visible: !passwordBox.text; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Set password"); font: passwordBox.font; color: root.th.pick("#3F3D3D", "#C8C6C4", "#FFFFFF") }
                        Accessible.role: Accessible.EditableText
                        Accessible.name: qsTr("Password field")
                        Accessible.description: setBy.text
                    }
                }
            }
            Text {
                id: setBy
                objectName: "link-password-by"
                visible: text.length > 0
                x: 26; width: parent.width - 26; elide: Text.ElideRight; textFormat: Text.PlainText
                text: root.link && root.link.password_by ? qsTr("Password set by: ") + root.link.password_by : ""
                font.family: root.th.font; font.pixelSize: 12; font.italic: true; color: root.soft
            }
        }
    }

    Text {
        objectName: "link-error"
        visible: root.error.length > 0
        x: 24; y: buttons.y - height - 12; width: 432; wrapMode: Text.Wrap
        textFormat: Text.PlainText; text: root.error
        font.family: root.th.font; font.pixelSize: 12; color: root.th.pick("#A4262C", "#F1707B", "#FFFFFF")
        Accessible.role: Accessible.AlertMessage; Accessible.name: text
    }
    Row {
        id: buttons
        anchors.right: parent.right; anchors.rightMargin: 24; anchors.bottom: parent.bottom; anchors.bottomMargin: 24; spacing: 8
        TextButton { objectName: "link-apply"; label: qsTr("Apply"); primary: true; on: root.dirty && !root.busy; onClicked: root.apply() }
        TextButton { objectName: "link-cancel"; label: qsTr("Cancel"); on: root.dirty && !root.busy; onClicked: root.back() }
    }
}
