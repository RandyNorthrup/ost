// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "cell_rows.mjs" as CellRows
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// A personal account's People app, as Teams for personal use shows it
// (Teams 26304 on testpc2 and teams.live.com, 2026-11-28, TASK-0295):
// - the pane: "People" with People settings (the gear), All contacts and
//   Active now, a rule, your profile (your picture with presence, your
//   name over "Your profile"), and Invite to Teams at the bottom;
// - the content: the view's title with "Find a contact", then the table:
//   Name (sorts, ↑ / ↓), Email and Phone; each contact shows their picture
//   with presence and their name over their status, then Chat, Call and
//   More options (Block, Delete); the address is a mailto link with Copy;
// - Active now: the contacts whose presence isn't offline;
// - empty: "Bring your contacts with you" (Sync device contacts), "No
//   active contacts at this time", or "No results found for '…'";
// - People settings: Sync contacts and Blocked users (Unblock, Delete).
// Your contacts are Teams free's buddy list and block list
// (api::tfl_people); Invite to Teams copies your invite link.
// TASK-0386 (teams.live.com, 2026-11-29): your profile's More options
// (Edit name: "To update your name, go to your Microsoft account." with
// Manage account; Change profile picture: ProfilePictureDialog), and
// contacts synced from Outlook or a phone who aren't on Teams (an
// off-network MRI): no presence or status, no card, left out of Active
// now, and a single Invite button (copies your invite link: "Link copied
// to clipboard") in place of Chat, Call and More options.
// By keyboard (TASK-0857): All contacts and Active now are one Tab stop, Up
// and Down between them; the contacts one, and the blocked people one, Up and
// Down from person to person, Left and Right along what a person's row has;
// the rest a stop each. The contacts come in anew every minute: the keyboard
// stays with its person, or goes to who took their place (to their profile, not
// to the button it was on: nobody is called or unblocked by an Enter too many).
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The backend's contacts_json for a personal account: {personal,
    /// contacts, blocked, notice}.
    property var data_: ({})
    property bool busy: false
    signal load()
    signal change(string op, string json)
    signal chatWith(string mri, string name)
    signal callPerson(string mri, string name)
    signal openProfile(string mri)

    /// "all", "active", "settings" or "blocked".
    property string view: "all"
    property bool descending: false
    property string keyword: ""
    readonly property var all: data_.contacts || []
    readonly property var blockedPeople: data_.blocked || []
    function isActive(c) { const a = c.presence || ""; return !c.off_network && !!a && a !== "Offline" && a !== "PresenceUnknown" && a !== "OffWork" }
    readonly property var shown: {
        const q = keyword.trim().toLowerCase()
        const list = all.filter(c => (view !== "active" || isActive(c))
            && (!q || [c.name, c.email, c.phone].some(t => !!t && String(t).toLowerCase().indexOf(q) >= 0)))
        list.sort((a, b) => (descending ? -1 : 1) * String(a.name || "").localeCompare(String(b.name || "")))
        return list
    }
    // (Be right back reads Away in this list.)
    function statusOf(c) { return c.off_network ? "" : c.presence === "BeRightBack" ? qsTr("Away") : Presence.label(c.presence) || qsTr("Offline") }
    function op(name, extra) { root.change(name, JSON.stringify(extra)) }
    function stateForTest() {
        return { view: view, busy: busy, error: data_.error || "", shown: shown.map(c => ({ name: c.name, mri: c.mri, presence: c.presence, status: statusOf(c), email: c.email, blocked: !!c.blocked, offNetwork: !!c.off_network })),
                 blocked: blockedPeople }
    }
    function find(name) { return all.find(c => c.name === name) || null }
    Component.onCompleted: load()
    onVisibleChanged: if (visible) load()
    // Their presence as it changes (Teams free's list follows it live).
    Timer { interval: 60000; repeat: true; running: root.visible; onTriggered: root.load() }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }
    /// The keyboard was on something that went with its view: on to what
    /// stands for it there. (Hidden items keep the focus.)
    onViewChanged: Qt.callLater(leaveHidden)
    onShownChanged: Qt.callLater(leaveHidden)
    function leaveHidden() {
        const f = root.Window.activeFocusItem
        if (!f || f.visible || !root.visible || !FocusWithin.within(f, root)) return
        if (view === "blocked") crumb.forceActiveFocus(Qt.OtherFocusReason)
        else if (view === "settings") blockedCard.button.forceActiveFocus(Qt.OtherFocusReason)
        else navRows.forceActiveFocus(Qt.OtherFocusReason)
    }

    Rectangle { anchors.fill: parent; color: root.th.surface }

    // ---- The pane (380 wide) ----------------------------------------
    Rectangle {
        id: pane
        width: 380; height: parent.height
        color: root.th.pane
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: root.th.dividerSoft }
        Text { x: 20; y: 18; text: qsTr("People"); font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text
               Accessible.role: Accessible.Heading; Accessible.name: text }
        RowTool {
            x: 328; y: 14; icon: "settings-20"; tip: qsTr("People settings"); active: root.view === "settings" || root.view === "blocked"
            onClicked: root.view = "settings"
        }
        RovingColumn {
            id: navRows
            /// The open view: where Tab lands.
            property Item selected: root.view === "all" ? allRow : root.view === "active" ? activeRow : null
            onSelectedChanged: if (selected) current = selected
            items: [allRow, activeRow]
            x: 20; y: 69; width: parent.width - 40; spacing: 4
            NavRow { id: allRow; label: qsTr("All contacts"); icon: root.view === "all" ? "people-20-filled" : "people-20"; selected: root.view === "all"; onClicked: root.view = "all" }
            NavRow { id: activeRow; label: qsTr("Active now"); icon: root.view === "active" ? "checkmark-circle-20-filled" : "checkmark-circle-20"; selected: root.view === "active"; onClicked: root.view = "active" }
        }
        Rectangle { x: 20; y: 153; width: parent.width - 40; height: 1; color: root.th.dividerSoft }
        // Your profile.
        Rectangle {
            id: me
            x: 20; y: 167; width: parent.width - 40; height: 58; radius: root.th.radius
            color: meh.hovered ? root.th.rowHover : "transparent"
            Avatar { x: 12; y: 15; size: 28; name: Backends.core.userName; photoId: Backends.core.userMri; presence: window.myPresence || "" }
            Text { x: 48; y: 12; width: parent.width - 100; elide: Text.ElideRight; textFormat: Text.PlainText; text: Backends.core.userName; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(me, root.th.text) }
            Text { x: 48; y: 31; text: qsTr("Your profile"); font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(me, root.th.textSecondary) }
            HoverHandler { id: meh; cursorShape: Qt.PointingHandCursor }
            // (Not when More options is what's pressed.)
            TapHandler { onTapped: (pt) => { const q = meMore.mapFromItem(me, pt.position); if (!meMore.contains(q)) root.openProfile(Backends.core.userMri) } }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.openProfile(Backends.core.userMri) }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.openProfile(Backends.core.userMri) }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.openProfile(Backends.core.userMri) }
            FocusOutline {}
            Accessible.onPressAction: root.openProfile(Backends.core.userMri)
            Accessible.role: Accessible.Button
            Accessible.name: Backends.core.userName + ", " + qsTr("Your profile")
            // More options: Edit name and Change profile picture.
            RowTool {
                id: meMore
                row: me
                x: parent.width - 28 - width / 2; anchors.verticalCenter: parent.verticalCenter
                icon: "more-horizontal-20"; tip: qsTr("More options"); active: meMenu.opened
                onClicked: { const keys = activeFocus; meMenu.open(); meMenu.focusRing = keys }
                MenuPopup {
                    id: meMenu
                    y: parent.height + 4; minRowWidth: 196
                    items: [{ label: qsTr("Edit name", "contacts:kbqr1s8nw"), icon: "edit-20", k: "name" }, { label: qsTr("Change profile picture", "contacts:k58wxe50x"), icon: "camera-20", k: "picture" }]
                    onPicked: i => { if (items[i].k === "name") editNameDialog.open(); else pictureDialog.open() }
                }
            }
        }
        // Invite to Teams.
        Rectangle {
            id: invite
            x: 20; y: parent.height - 16 - height; width: parent.width - 40; height: 32; radius: root.th.radius
            color: ih.hovered ? root.th.rowHover : root.th.input; border.color: root.th.stroke; border.width: 1
            Row {
                anchors.centerIn: parent; spacing: 6
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "person-add-20"; size: 20; color: root.th.onFill(invite, root.th.textStrong) }
                Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Invite to Teams"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(invite, root.th.text) }
            }
            HoverHandler { id: ih; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Backends.chat.peopleInviteLink() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) Backends.chat.peopleInviteLink() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) Backends.chat.peopleInviteLink() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) Backends.chat.peopleInviteLink() }
            FocusOutline {}
            Accessible.onPressAction: Backends.chat.peopleInviteLink()
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Invite to Teams")
        }
    }

    // ---- Contacts ---------------------------------------------------
    Item {
        id: content
        visible: root.view === "all" || root.view === "active"
        anchors { left: pane.right; right: parent.right; top: parent.top; bottom: parent.bottom }
        Text { x: 20; y: 18; text: root.view === "active" ? qsTr("Active now") : qsTr("All contacts")
               font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text
               Accessible.role: Accessible.Heading; Accessible.name: text }
        Rectangle {
            id: findBox
            x: parent.width - 20 - width; y: 14; width: 240; height: 32; radius: 4
            color: root.th.input; border.width: 1; border.color: findInput.activeFocus ? root.th.brand : root.th.stroke
            FluentIcon { x: 9; anchors.verticalCenter: parent.verticalCenter; name: "search-20"; size: 16; color: root.th.textSecondary }
            TextInput {
                id: findInput
                x: 34; width: parent.width - 44; anchors.verticalCenter: parent.verticalCenter
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true; selectByMouse: true
                activeFocusOnTab: true
                onTextChanged: findDebounce.restart()
                Keys.onEscapePressed: text = ""
                Text { visible: !findInput.text; text: qsTr("Find a contact", "contacts:k3wsharul"); color: root.th.textSecondary; font: findInput.font }
                Accessible.role: Accessible.EditableText
                Accessible.name: qsTr("Find a contact", "contacts:k3wsharul")
            }
            Timer { id: findDebounce; interval: 300; onTriggered: root.keyword = findInput.text }
        }
        Rectangle { y: 59; width: parent.width; height: 1; color: root.th.dividerSoft }

        Item {
            id: table
            visible: root.shown.length > 0
            anchors { fill: parent; topMargin: 80; leftMargin: 20; rightMargin: 20 }
            readonly property color rule: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
            readonly property color link: root.th.pick("#4F52B2", "#7F85F5", "#FFFF00")
            readonly property real nameW: Math.max(320, width * 0.5)
            readonly property real emailW: (width - nameW) / 2
            Item {
                id: head
                width: parent.width; height: 33
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: table.rule }
                Rectangle {
                    id: nameHead
                    x: 8; y: 0; width: nameRow.implicitWidth + 12; height: 32; radius: 4
                    color: nhh.hovered ? root.th.rowHover : "transparent"
                    Row {
                        id: nameRow
                        x: 6; anchors.verticalCenter: parent.verticalCenter; spacing: 4
                        Text { text: qsTr("Name"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(nameHead, root.th.text) }
                        FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: root.descending ? "arrow-down-12" : "arrow-up-12"; size: 12; color: root.th.onFill(nameHead, root.th.text) }
                    }
                    HoverHandler { id: nhh; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.descending = !root.descending }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.descending = !root.descending }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.descending = !root.descending }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.descending = !root.descending }
                    FocusOutline {}
                    Accessible.onPressAction: root.descending = !root.descending
                    Accessible.role: Accessible.ColumnHeader
                    Accessible.name: qsTr("Name")
                }
                Text { x: table.nameW + 14; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Email"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                Text { x: table.nameW + table.emailW + 14; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Phone"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
            }
            ListView {
                id: list
                anchors { top: head.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
                clip: true
                model: root.shown
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                // One Tab stop (cell_rows.mjs): the keyboard's person, its
                // place in the list, and what it is on there.
                property string at: ""
                property int atIndex: 0
                property int col: 0
                function keyOf(i) { return root.shown[i].mri }
                function rowAt(i) {
                    forceLayout()
                    // (The current row stays made while it's scrolled away.)
                    currentIndex = i
                    positionViewAtIndex(i, ListView.Contain)
                    return itemAtIndex(i)
                }
                function emptied() { navRows.forceActiveFocus(Qt.OtherFocusReason) }
                function settle() { CellRows.settled(list, focusedItem) }
                readonly property Item focusedItem: Window.activeFocusItem
                onFocusedItemChanged: if (CellRows.unsettled(list, focusedItem)) Qt.callLater(list.settle)
                activeFocusOnTab: count > 0 || activeFocus
                keyNavigationEnabled: false
                highlightMoveDuration: 0
                // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
                Keys.onPressed: e => { e.accepted = CellRows.keyPressed(list, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
                delegate: PersonRow {
                    id: crow
                    cells: modelData.off_network ? [inviteRow, mail, copyTool] : [pic, chatTool, callTool, moreTool, mail, copyTool]
                    readonly property bool hot: rh.hovered || rowMenu.opened
                    width: ListView.view.width; height: 44
                    color: crow.hot ? root.th.rowHover : "transparent"
                    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: table.rule }
                    Avatar {
                        id: pic
                        x: 8; y: 8; size: 28; name: crow.modelData.name || ""
                        photoId: crow.modelData.off_network ? "" : crow.modelData.mri
                        presence: crow.modelData.off_network ? "" : crow.modelData.blocked ? "Blocked" : (crow.modelData.presence || "Offline")
                        HoverHandler { enabled: !crow.modelData.off_network; cursorShape: Qt.PointingHandCursor }
                        TapHandler { enabled: !crow.modelData.off_network; onTapped: root.openProfile(crow.modelData.mri) }
                        FocusOutline { anchors.margins: -2; over: crow }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("View profile")
                        Accessible.description: crow.modelData.name || ""
                        Accessible.onPressAction: if (!crow.modelData.off_network) root.openProfile(crow.modelData.mri)
                    }
                    Column {
                        x: 44; anchors.verticalCenter: parent.verticalCenter
                        width: table.nameW - 44 - 120
                        Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: crow.modelData.name || crow.modelData.email || ""; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(crow, root.th.text) }
                        Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.statusOf(crow.modelData); font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(crow, root.th.textSecondary) }
                    }
                    // Someone who isn't on Teams: Invite (Teams free's small
                    // secondary button with its person-add glyph; copies
                    // your invite link, a checkmark for 5 s after).
                    Rectangle {
                        id: inviteRow
                        visible: !!crow.modelData.off_network
                        property bool done: false
                        x: table.nameW - 120; anchors.verticalCenter: parent.verticalCenter
                        width: inviteRowLabel.implicitWidth + 36; height: 24; radius: 4
                        color: irh.hovered ? root.th.rowHover : root.th.surface
                        border.width: 1; border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
                        Row {
                            anchors.centerIn: parent; spacing: 4
                            FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: inviteRow.done ? "checkmark-16" : "person-add-16"; size: 16; color: root.th.onFill(inviteRow, root.th.textStrong) }
                            Text { id: inviteRowLabel; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Invite"); font.family: root.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.th.onFill(inviteRow, root.th.text) }
                        }
                        HoverHandler { id: irh; cursorShape: Qt.PointingHandCursor }
                        function press() { Backends.chat.peopleInviteLink(); inviteRow.done = true; inviteDone.restart() }
                        TapHandler { onTapped: inviteRow.press() }
                        FocusOutline {}
                        Accessible.onPressAction: inviteRow.press()
                        Timer { id: inviteDone; interval: 5000; onTriggered: inviteRow.done = false }
                        ToolTip.visible: irh.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("Copy invite link")
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Invite")
                        Accessible.description: qsTr("Copy invite link")
                    }
                    // Chat, Call and More options.
                    Row {
                        visible: !crow.modelData.off_network
                        x: table.nameW - 120; anchors.verticalCenter: parent.verticalCenter; spacing: 0
                        RowTool { id: chatTool; row: crow; tabStop: false; about: crow.modelData.name || ""; anchors.verticalCenter: parent.verticalCenter; icon: "chat-20"; small: true; tip: qsTr("Chat"); onClicked: root.chatWith(crow.modelData.mri, crow.modelData.name) }
                        RowTool { id: callTool; row: crow; tabStop: false; about: crow.modelData.name || ""; anchors.verticalCenter: parent.verticalCenter; icon: "call-20"; small: true; tip: qsTr("Call"); onClicked: root.callPerson(crow.modelData.mri, crow.modelData.name) }
                        RowTool {
                            id: moreTool
                            row: crow
                            tabStop: false; about: crow.modelData.name || ""
                            anchors.verticalCenter: parent.verticalCenter
                            icon: "more-horizontal-20"; tip: qsTr("More options"); active: rowMenu.opened
                            onClicked: { const keys = activeFocus; rowMenu.open(); rowMenu.focusRing = keys }
                            MenuPopup {
                                id: rowMenu
                                y: parent.height; minRowWidth: 128
                                items: [{ label: qsTr("Block"), icon: "prohibited-20", k: "block" }, { label: qsTr("Delete"), icon: "delete-20", k: "delete" }]
                                onPicked: i => {
                                    if (items[i].k === "block") { blockDialog.person = crow.modelData; blockDialog.open() }
                                    else { deleteDialog.person = crow.modelData; deleteDialog.open() }
                                }
                            }
                        }
                    }
                    // The address (a mailto link) with Copy.
                    Row {
                        visible: !!crow.modelData.email
                        x: table.nameW + 14; anchors.verticalCenter: parent.verticalCenter; spacing: 4
                        Text {
                            id: mail
                            anchors.verticalCenter: parent.verticalCenter
                            width: Math.min(implicitWidth, table.emailW - 50); elide: Text.ElideRight
                            textFormat: Text.PlainText
                            text: crow.modelData.email || ""; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(crow, table.link)
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: Backends.core.openExternal("mailto:" + crow.modelData.email) }
                            FocusOutline { anchors.margins: -2; over: crow }
                            Accessible.role: Accessible.Link
                            Accessible.name: text
                            Accessible.onPressAction: Backends.core.openExternal("mailto:" + crow.modelData.email)
                        }
                        RowTool {
                            id: copyTool
                            tabStop: false; about: crow.modelData.name || ""
                            row: crow
                            anchors.verticalCenter: parent.verticalCenter
                            property bool done: false
                            icon: done ? "checkmark-16" : "copy-16"; small: true; tip: qsTr("Copy")
                            onClicked: { Backends.core.copyHtml("", crow.modelData.email); done = true; copied.restart() }
                            Timer { id: copied; interval: 500; onTriggered: copyTool.done = false }
                        }
                    }
                    Text {
                        x: table.nameW + table.emailW + 14; anchors.verticalCenter: parent.verticalCenter
                        width: table.emailW - 20; elide: Text.ElideRight
                        textFormat: Text.PlainText
                        text: crow.modelData.phone || ""; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(crow, root.th.text)
                    }
                    HoverHandler { id: rh }
                    Accessible.role: Accessible.ListItem
                    Accessible.name: (modelData.name || "") + ", " + root.statusOf(modelData)
                }
            }
        }

        // Empty: Teams free's picture (192, its person-toggle-on for All
        // contacts and person-hint for Active now, light or dark), its
        // heading 10 under it (16/22 bold), the line 10 under that (14/20)
        // and Sync device contacts 30 under that, centred under the header
        // (teams.live.com and Teams 26304, 2026-11-29).
        Column {
            visible: !root.busy && !root.data_.error && root.shown.length === 0
            // (Centred under the 61 px header.)
            anchors.centerIn: parent; anchors.verticalCenterOffset: 30.5
            spacing: 10
            readonly property bool searching: root.keyword.trim().length > 0
            Image {
                visible: !parent.searching
                anchors.horizontalCenter: parent.horizontalCenter
                width: 192; height: 192
                sourceSize: Qt.size(384, 384)
                smooth: true; mipmap: true
                source: "../assets/illustrations/person-" + (root.view === "active" ? "hint" : "toggle-on") + (root.th.dark ? "-d" : "-l") + "-standard.png"
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                textFormat: Text.PlainText
                text: parent.searching ? qsTr("No results found for '%1'").arg(root.keyword.trim())
                    : root.view === "active" ? qsTr("No active contacts at this time") : qsTr("Bring your contacts with you")
                font.family: root.th.font; font.pixelSize: 16; font.weight: Font.Bold; color: root.th.text
                lineHeight: 22; lineHeightMode: Text.FixedHeight
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: parent.searching ? qsTr("They may not be in your contacts yet. Try expanding your search to all of Teams.")
                    : root.view === "active" ? qsTr("Check back later!") : qsTr("Sync your device contacts, or invite folks to Teams.")
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                lineHeight: 20; lineHeightMode: Text.FixedHeight
            }
            Item { width: 1; height: 10; visible: syncButton.visible }
            Rectangle {
                id: syncButton
                visible: !parent.searching && root.view === "all"
                anchors.horizontalCenter: parent.horizontalCenter
                width: syncLabel.implicitWidth + 48; height: 32; radius: 4
                color: sbh.hovered ? root.th.brandHover : root.th.brandFill
                Text { id: syncLabel; anchors.centerIn: parent; text: qsTr("Sync device contacts"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(syncButton, "white") }
                HoverHandler { id: sbh; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: syncDialog.open() }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) syncDialog.open() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) syncDialog.open() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) syncDialog.open() }
                FocusOutline {}
                Accessible.onPressAction: syncDialog.open()
                Accessible.role: Accessible.Button
                Accessible.name: syncLabel.text
            }
        }
        Text {
            visible: !!root.data_.error && root.all.length === 0
            anchors.centerIn: parent
            text: qsTr("We've run into an issue") + "\n" + qsTr("Try refreshing or check back later.")
            horizontalAlignment: Text.AlignHCenter
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
        }
        BusyIndicator { anchors.centerIn: parent; running: root.busy && root.all.length === 0 && !root.data_.personal; visible: running }
    }

    // ---- People settings: Sync contacts and Blocked users -------------
    Item {
        id: settingsPage
        visible: root.view === "settings" || root.view === "blocked"
        anchors { left: pane.right; right: parent.right; top: parent.top; bottom: parent.bottom }
        // The breadcrumb: People (› Blocked users).
        Row {
            x: 20; y: 16; spacing: 8
            Text {
                id: crumb
                text: qsTr("People"); font.family: root.th.font; font.pixelSize: 18
                font.weight: root.view === "settings" ? Font.Bold : Font.Normal; color: root.th.text
                HoverHandler { enabled: root.view === "blocked"; cursorShape: Qt.PointingHandCursor }
                // (By keyboard it goes back to where it came from.)
                function press() {
                    if (root.view !== "blocked") return
                    root.view = "settings"
                    if (activeFocus) blockedCard.button.forceActiveFocus(Qt.OtherFocusReason)
                }
                TapHandler { enabled: root.view === "blocked"; onTapped: crumb.press() }
                activeFocusOnTab: root.view === "blocked" || activeFocus
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) crumb.press() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) crumb.press() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) crumb.press() }
                FocusOutline { anchors.margins: -2 }
                Accessible.onPressAction: crumb.press()
                Accessible.role: root.view === "blocked" ? Accessible.Link : Accessible.Heading
                Accessible.name: text
            }
            FluentIcon { visible: root.view === "blocked"; anchors.verticalCenter: parent.verticalCenter; name: "chevron-right-16"; size: 16; color: root.th.textStrong }
            Text { visible: root.view === "blocked"; text: qsTr("Blocked users"); font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text
                   Accessible.role: Accessible.Heading; Accessible.name: text }
        }
        Rectangle { y: 59; width: parent.width; height: 1; color: root.th.dividerSoft }
        Column {
            visible: root.view === "settings"
            x: 20; y: 78; width: Math.min(760, parent.width - 40); spacing: 12
            SettingCard {
                icon: "people-20"; title: qsTr("Sync contacts"); subtitle: qsTr("Manage contact sync settings.")
                onManage: syncDialog.open()
            }
            SettingCard {
                id: blockedCard
                icon: "prohibited-20"; title: qsTr("Blocked users"); subtitle: qsTr("Blocked users won't be able to call you, message you, or see your presence in Teams.")
                onManage: root.view = "blocked"
            }
        }
        // (Scrolls when there are more blocked people than fit.)
        Flickable {
            id: blockedFlick
            FocusFollow { view: blockedFlick }
            visible: root.view === "blocked"
            anchors { fill: parent; topMargin: 60 }
            contentHeight: blockedCol.height + 40
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            Column {
                id: blockedCol
                x: 20; y: 20; width: Math.min(700, settingsPage.width - 40); spacing: 0
                Text {
                    width: parent.width; wrapMode: Text.Wrap
                    text: qsTr("Blocking a user prevents you from seeing their messages. They will still be able to see any content you send in a group with them, including messages, files.")
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                }
                Item { width: 1; height: 24 }
                Text {
                    visible: root.blockedPeople.length === 0
                    text: qsTr("When you block people, you'll see them listed below.")
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                }
                // (A scope: it has the focus itself when the row under the
                // keyboard goes.)
                FocusScope {
                    id: blockedRows
                    width: parent.width; height: blockedInner.height
                    // One Tab stop (cell_rows.mjs), as the contacts; but each
                    // has only Unblock and Delete, so it doesn't go on to the
                    // next by itself.
                    readonly property bool actsAtOnce: true
                    property string at: ""
                    property int atIndex: 0
                    property int col: 0
                    readonly property int count: blockedRep.count
                    function keyOf(i) { return root.blockedPeople[i].mri }
                    function rowAt(i) { blockedInner.forceLayout(); return blockedRep.itemAt(i) }
                    function emptied() { crumb.forceActiveFocus(Qt.OtherFocusReason) }
                    function settle() { CellRows.settled(blockedRows, focusedItem) }
                    readonly property Item focusedItem: Window.activeFocusItem
                    onFocusedItemChanged: if (CellRows.unsettled(blockedRows, focusedItem)) Qt.callLater(blockedRows.settle)
                    activeFocusOnTab: count > 0 || activeFocus
                    // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
                    Keys.onPressed: e => { e.accepted = CellRows.keyPressed(blockedRows, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
                    Column {
                        id: blockedInner
                        width: parent.width
                        Repeater {
                            id: blockedRep
                            model: root.blockedPeople
                            PersonRow {
                                id: brow
                                cells: [unblock, forget]
                                color: "transparent"
                                width: parent.width; height: 46
                                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF") }
                                Avatar { x: 6; y: 7; size: 32; name: brow.modelData.name || "?"; photoId: brow.modelData.mri; presence: "Blocked" }
                                Text { x: 52; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 52 - 210; elide: Text.ElideRight
                                       textFormat: Text.PlainText
                                       text: brow.modelData.name || brow.modelData.mri; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                                Row {
                                    anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; spacing: 6
                                    DialogButton { id: unblock; tabStop: false; about: brow.modelData.name || ""; label: qsTr("Unblock"); onClicked: root.op("tflBlock", { mri: brow.modelData.mri, on: false }) }
                                    DialogButton { id: forget; tabStop: false; about: brow.modelData.name || ""; label: qsTr("Delete"); onClicked: root.op("tflForget", { mri: brow.modelData.mri }) }
                                }
                                Accessible.role: Accessible.ListItem
                                Accessible.name: brow.modelData.name || ""
                            }
                        }
                    }
                }
            }
        }
    }

    // ---- Dialogs (Teams free's contacts strings) -------------------------
    ConfirmDialog {
        id: deleteDialog
        property var person: null
        dialogWidth: 600
        title: qsTr("Delete this person?")
        body: qsTr("When you delete a contact they’ll no longer show up in your contacts and will be removed from your blocked list. This means they can contact you again.")
              + "\n\n" + qsTr("If you synced this contact to Teams from another device, you'll need to delete them there too. If you don't, they might show up as a contact in Teams again.")
        confirmText: qsTr("Delete")
        onConfirmed: if (person) root.op("tflDelete", { mri: person.mri })
    }
    ConfirmDialog {
        id: blockDialog
        property var person: null
        dialogWidth: 600
        title: qsTr("Block this person?", "contacts:kcr59srgj")
        body: qsTr("When you block someone, they can't see your status and you won't receive any Teams communications from them. They'll still be able to see your messages in group chats.", "contacts:k6ua0oq6j")
              + "\n\n" + qsTr("To delete this person, go to Settings > People > Blocked users.", "contacts:k8wfolyko")
        confirmText: qsTr("Block")
        onConfirmed: if (person) root.op("tflBlock", { mri: person.mri, on: true })
    }
    // Your profile ▸ Edit name: Teams for personal use sends you to your
    // Microsoft account's profile (msa-profile-name-update-dialog v2).
    ConfirmDialog {
        id: editNameDialog
        title: qsTr("Edit name", "people:kb3g1k4uz")
        body: qsTr("To update your name, go to your Microsoft account.")
        confirmText: qsTr("Manage account")
        confirmIcon: "open-20"
        dialogWidth: 480
        onConfirmed: {
            const lang = Qt.locale().name.replace("_", "-").toLowerCase()
            Backends.core.openExternal("https://account.microsoft.com/profile?lang=" + encodeURIComponent(lang || "en-us") + "#main-content-landing-react")
        }
    }
    ProfilePictureDialog { id: pictureDialog }
    function profileMenuForTest() { return meMenu.items.map(x => x.label) }
    function openEditNameForTest() { editNameDialog.open() }
    function closeEditNameForTest() { editNameDialog.close() }
    function openPictureForTest() { pictureDialog.open() }
    function pictureDialogForTest() { return pictureDialog }

    // Sync contacts: Teams desktop syncs device contacts through its mobile
    // app ("Sync or import your device contacts using Teams mobile app").
    ConfirmDialog {
        id: syncDialog
        dialogWidth: 480
        title: qsTr("Sync or import your device contacts using Teams mobile app")
        body: qsTr("Find people you know in Teams by installing the mobile app and syncing your phone contacts.")
        confirmText: qsTr("Learn more")
        cancelText: qsTr("Close")
        onConfirmed: Backends.core.openExternal("https://go.microsoft.com/fwlink/?linkid=2272231")
    }

    // A person's row: what the arrows go to in it, in order.
    component PersonRow: Rectangle {
        required property var modelData
        required property list<Item> cells
    }
    component NavRow: Rectangle {
        id: nr
        property string label
        property string icon
        property bool selected
        signal clicked()
        width: parent ? parent.width : 300; height: 32; radius: root.th.radius
        color: selected ? root.th.hc(root.th.surface, root.th.hcHighlight) : nh.hovered ? root.th.rowHover : "transparent"
        border.width: selected ? 1 : 0; border.color: root.th.stroke
        FluentIcon { x: 20; anchors.verticalCenter: parent.verticalCenter; name: nr.icon; size: 20; color: root.th.onFill(nr, nr.selected ? root.th.brand : root.th.textStrong) }
        Text { x: 46; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: nr.label; font.family: root.th.font; font.pixelSize: 14
               font.weight: nr.selected ? Font.DemiBold : Font.Normal; color: root.th.onFill(nr, root.th.text) }
        HoverHandler { id: nh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: nr.clicked() }
        FocusOutline {}
        Accessible.onPressAction: nr.clicked()
        Accessible.role: Accessible.RadioButton
        Accessible.name: label
        Accessible.checked: selected
    }
    component RowTool: Rectangle {
        id: rt
        property string icon
        property string tip
        property bool active: false
        property bool small: false
        /// Whose it is, for a screen reader, on a person's row; there the
        /// arrows reach it, not Tab.
        property string about: ""
        property bool tabStop: true
        /// The person's row it lies on (Theme.onFill, Theme.focusRing).
        property Rectangle row: null
        signal clicked()
        width: small ? 24 : 32; height: small ? 24 : 32; radius: 4
        color: rth.hovered || rt.active ? root.th.hc(root.th.pick("#F5F5F5", "#3D3D3D", "#000000"), root.th.hcHighlight) : "transparent"
        FluentIcon { anchors.centerIn: parent; name: rt.icon; size: rt.small ? 16 : 20; color: root.th.onFill([rt, rt.row], rt.active ? root.th.brand : root.th.textStrong) }
        HoverHandler { id: rth; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: rt.clicked() }
        activeFocusOnTab: tabStop  // focus-stop: fixed per button
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) rt.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) rt.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) rt.clicked() }
        FocusOutline { over: [rt, rt.row] }
        Accessible.onPressAction: rt.clicked()
        Accessible.description: rt.about
        ToolTip.visible: rth.hovered; ToolTip.delay: 500; ToolTip.text: rt.tip
        Accessible.role: Accessible.Button
        Accessible.name: rt.tip
    }
    component DialogButton: Rectangle {
        id: db
        property string label
        /// As RowTool's.
        property string about: ""
        property bool tabStop: true
        signal clicked()
        width: 96; height: 32; radius: 4
        color: dbh.hovered ? root.th.rowHover : root.th.surface
        border.width: 1; border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
        Text { anchors.centerIn: parent; textFormat: Text.PlainText; text: db.label; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(db, root.th.text) }
        HoverHandler { id: dbh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: db.clicked() }
        activeFocusOnTab: tabStop  // focus-stop: fixed per button
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) db.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) db.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) db.clicked() }
        FocusOutline {}
        Accessible.onPressAction: db.clicked()
        Accessible.description: db.about
        Accessible.role: Accessible.Button
        Accessible.name: db.label
    }
    component SettingCard: Rectangle {
        id: sc
        property string icon
        property string title
        property string subtitle
        readonly property alias button: manageButton
        signal manage()
        width: parent ? parent.width : 700; height: 78; radius: 4
        color: root.th.surface; border.width: 1; border.color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
        FluentIcon { x: 20; anchors.verticalCenter: parent.verticalCenter; name: sc.icon; size: 20; color: root.th.textStrong }
        Column {
            x: 56; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 56 - 140
            Text { textFormat: Text.PlainText; text: sc.title; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
            Text { width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: sc.subtitle; font.family: root.th.font; font.pixelSize: 12; color: root.th.textSecondary }
        }
        DialogButton { id: manageButton; about: sc.title; anchors.right: parent.right; anchors.rightMargin: 56; anchors.verticalCenter: parent.verticalCenter; label: qsTr("Manage"); onClicked: sc.manage() }
        Accessible.role: Accessible.Grouping
        Accessible.name: sc.title
    }
}
