// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Manage team ▸ Members (Teams' tab, measured on winpc 2026-11-09;
// docs/spec/chat-list-and-header.md §5.6.4). Offsets from the tab area:
// - Add member (transparent, the add glyph, 14/20 semibold #424242) at 20,
//   20.6; Search members (280 x 32, outlined) 20 from the right (re-measured
//   2026-11-09 from Teams' DOM: the first pass put the left side 20 too far
//   in).
// - Sections (44 tall headers, chevron at 10, label 14/20 at 38) 22 in,
//   74.3 down: Owners (n) and Members and guests (n).
// - Their grids 12 further in: a 48.7 header (12/16: Name, Title, Location,
//   Tags with an info glyph, Team role; 146.8 wide columns, padding 0 8),
//   rows 44.7 with a #EBEBEB line: the picture (32, presence) and name; the
//   title; the location; the person's tags as chips (12 bold #4F52B2, a
//   #DCE0FA border, radius 4); the role (Owner / Member, a transparent
//   dropdown; Guest stays); Remove from team for members.
// Role changes and removals are Teams' membership updates (Promoted,
// Demoted, Left).
// By keyboard (TASK-0857): Add member, the search box and each section's
// header are a Tab stop; so is each grid for an owner, Up and Down moving
// along its people, Right to Remove from team and Left back to the role,
// whose list is a stop of its own while it's open (Esc or Tab close it). The
// roster read again after a change leaves the keyboard on the same person,
// or on the role of who took a removed one's place, never on their Remove: a
// second Enter, pressed as nothing had happened yet, would remove them too.
Item {
    id: view
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string teamId: ""
    property string teamThread: ""
    property bool owner: false
    property string myPresence: ""
    property var members: []
    property bool ownersOpen: true
    property bool othersOpen: true
    signal addMember()
    readonly property string myMri: (Backends.core.userMri || "").toLowerCase()
    readonly property string query: search.text.trim().toLowerCase()
    readonly property var shown: members.filter(m => !query || (m.name || "").toLowerCase().indexOf(query) >= 0)
    readonly property var owners: shown.filter(m => m.role === "Admin")
    readonly property var others: shown.filter(m => m.role !== "Admin")

    function load() { if (teamThread) Backends.chat.channelAction("team-roster", teamId, teamThread, "") }
    onTeamThreadChanged: { members = []; search.text = ""; load() }
    Component.onCompleted: load()
    Connections {
        target: Backends.chat
        function onChannelActionResultChanged() {
            const r = JSON.parse(Backends.chat.channelActionResult || "{}")
            if (r.channel !== view.teamThread) return
            if (r.op === "team-roster" && r.ok) {
                const at = view.keysAt()
                view.members = r.data.members || []
                if (at) view.keysBack(at)
            }
            else if (r.op === "team-membership") {
                if (!r.ok || r.data.code) Backends.core.showToast(qsTr("Something went wrong on our end. Please try again."), "error")
                view.load()
            } else if (r.op === "add-members") view.load()
        }
    }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: view.th.focusRing(over)
    }
    /// The person of the grids the keyboard is on ({ grid, mri, index }), or
    /// null: the rows are made anew when the roster comes in.
    function keysAt() {
        for (const g of [ownersGrid, othersGrid]) {
            if (!FocusWithin.within(view.Window.activeFocusItem, g.rows)) continue
            for (let i = 0; i < g.rep.count; i++) {
                const r = g.rep.itemAt(i) as PersonRow
                if (r && FocusWithin.within(view.Window.activeFocusItem, r)) return { grid: g, mri: r.modelData.mri, index: i }
            }
        }
        return null
    }
    function keysBack(at) {
        for (const g of [ownersGrid, othersGrid])
            for (let i = 0; i < g.rep.count; i++) {
                const r = g.rep.itemAt(i) as PersonRow
                if (r && r.modelData.mri === at.mri && r.visible) { focusRow(r); return }
            }
        const next = at.grid.rep.itemAt(Math.min(at.index, at.grid.rep.count - 1)) as PersonRow
        at.grid.rows.onRemove = false
        if (next && next.visible && next.changeable) focusRow(next)
        else othersHead.header.forceActiveFocus(Qt.OtherFocusReason)
    }
    function focusRow(row) {
        // (Laid out first, inside out, so the view scrolls to where it is.)
        for (let p = row.parent; p && p !== flick.contentItem; p = p.parent) if (typeof p.forceLayout === "function") p.forceLayout()
        row.forceActiveFocus(Qt.OtherFocusReason)
    }

    Rectangle {
        id: hcFill1
        x: 20; y: 20.6; width: 134.8; height: 31.3; radius: 4
        color: addHover.hovered ? view.th.menuHover : "transparent"
        FluentIcon { x: 12.7; anchors.verticalCenter: parent.verticalCenter; name: "add-20"; size: 20; color: view.th.onFill(hcFill1, view.th.textStrong) }
        Text { x: 38.7; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Add member"); font.family: view.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: view.th.onFill(hcFill1, view.th.textStrong) }
        HoverHandler { id: addHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: view.addMember() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) view.addMember() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) view.addMember() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) view.addMember() }
        FocusOutline {}
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Add member")
        Accessible.onPressAction: view.addMember()
    }
    Rectangle {
        x: parent.width - 20 - width; y: 20.6; width: 280; height: 32; radius: 4
        color: view.th.surface
        border.color: view.th.stroke; border.width: 0.67
        Rectangle { anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: search.activeFocus ? 2 : view.th.tableBorder; color: search.activeFocus ? view.th.brand : view.th.textSecondary }
        TextInput {
            id: search
            x: 12; width: parent.width - 24; anchors.verticalCenter: parent.verticalCenter
            font.family: view.th.font; font.pixelSize: 14
            color: view.th.text
            clip: true
            selectByMouse: true
            activeFocusOnTab: true
            Text { visible: !search.text; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Search members"); font: search.font; color: view.th.textSecondary }
            Accessible.role: Accessible.EditableText
            Accessible.name: qsTr("Search members")
        }
    }

    Flickable {
        id: flick
        FocusFollow { view: flick }
        x: 22; y: 74.3; width: parent.width - 44; height: parent.height - y
        contentHeight: sections.implicitHeight + 24
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        Column {
            id: sections
            width: parent.width
            Section {
                label: qsTr("Owners") + " (" + view.owners.length + ")"
                open: view.ownersOpen; onToggled: view.ownersOpen = !view.ownersOpen
                Grid_ { id: ownersGrid; people: view.owners }
            }
            Section {
                id: othersHead
                label: qsTr("Members and guests") + " (" + view.others.length + ")"
                open: view.othersOpen && view.others.length > 0; onToggled: view.othersOpen = !view.othersOpen
                Grid_ { id: othersGrid; people: view.others }
            }
        }
    }

    component Section: Column {
        id: sec
        property string label
        property bool open: false
        default property alias body: bodyCol.data
        readonly property alias header: hcFill2
        signal toggled()
        width: parent ? parent.width : 0
        Rectangle {
            id: hcFill2
            width: parent.width; height: 44; radius: 4
            color: secHover.hovered ? view.th.menuHover : "transparent"
            FluentIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; name: sec.open ? "chevron-down-20" : "chevron-right-20"; size: 20; color: view.th.onFill(hcFill2, view.th.text) }
            Text { x: 38; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: sec.label; font.family: view.th.font; font.pixelSize: 14; color: view.th.onFill(hcFill2, view.th.text) }
            HoverHandler { id: secHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: sec.toggled() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) sec.toggled() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) sec.toggled() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) sec.toggled() }
            FocusOutline {}
            Accessible.role: Accessible.Button
            Accessible.name: sec.label
            Accessible.onPressAction: sec.toggled()
        }
        Column {
            id: bodyCol
            visible: sec.open; width: parent.width
            // (Closed around the keyboard: hidden items keep the focus.)
            onVisibleChanged: if (!visible && !sec.open && FocusWithin.within(view.Window.activeFocusItem, bodyCol)) hcFill2.forceActiveFocus(Qt.OtherFocusReason)
        }
    }

    // A person's row, as the grid's arrows and keysBack find it.
    component PersonRow: Rectangle {
        required property var modelData
        /// You own the team and may change their role (not a guest's).
        readonly property bool changeable: view.owner && modelData.role !== "Guest"
    }
    component Grid_: Item {
        id: grid
        property var people: []
        readonly property alias rows: rowsCol
        readonly property alias rep: rowsRep
        readonly property real col: 146.8
        x: 12; width: parent ? parent.width - 24 : 0
        height: people.length ? 48.7 + people.length * 44.7 + 4 : 0
        Repeater {
            model: grid.people.length ? [qsTr("Name"), qsTr("Title", "teamsAndChannels:kdeyny7h8"), qsTr("Location", "teamsAndChannels:k8j1emyc5"), qsTr("Tags"), qsTr("Team role")] : []
            Row {
                id: headCell
                required property string modelData
                required property int index
                x: 8 + index * grid.col + 10; y: 16
                spacing: 10
                Text { textFormat: Text.PlainText; text: headCell.modelData; font.family: view.th.font; font.pixelSize: 12; color: view.th.text }
                FluentIcon { visible: headCell.index === 3; y: -1.7; name: "info-16-regular"; size: 16; color: view.th.text }
            }
        }
        RovingColumn {
            id: rowsCol
            items: [rowsRep]
            /// The arrows are on Remove from team, not on the roles.
            property bool onRemove: false
            // (Tab comes back to the person left, on their role: no landing
            // on a button that removes at once.)
            Keys.onTabPressed: e => { rowsCol.onRemove = false; e.accepted = false }
            Keys.onBacktabPressed: e => { rowsCol.onRemove = false; e.accepted = false }
            // (Only an owner has anything to change.)
            activeFocusOnTab: view.owner && grid.people.length > 0  // focus-stop: it hands the focus to a row
            y: 52.7; x: 4; width: parent.width - 22
            Repeater {
                id: rowsRep
                model: grid.people
                PersonRow {
                    id: row
                    // The row's stop is its role, or Remove from team.
                    readonly property bool removable: view.owner && !me
                    readonly property bool keysIn: activeFocus || role.activeFocus || remove.activeFocus || roleMenu.byKeys
                    onActiveFocusChanged: if (activeFocus) {
                        const it = removable && (rowsCol.onRemove || !role.changeable) ? remove : role
                        it.forceActiveFocus(Qt.TabFocusReason)
                    }
                    Keys.onPressed: e => {
                        if (e.key !== Qt.Key_Left && e.key !== Qt.Key_Right) return
                        e.accepted = true
                        const on = (e.key === Qt.Key_Left) === (Application.layoutDirection === Qt.RightToLeft)
                        if (on ? !removable : !role.changeable) return
                        rowsCol.onRemove = on
                        if (on) remove.forceActiveFocus(Qt.TabFocusReason)
                        else role.forceActiveFocus(Qt.BacktabFocusReason)
                    }
                    readonly property bool me: modelData.mri.toLowerCase() === view.myMri
                    width: parent.width; height: 44.7
                    color: rowHover.hovered ? view.th.menuHover : "transparent"
                    HoverHandler { id: rowHover }
                    Avatar {
                        x: 14; y: 6; size: 32
                        name: row.modelData.name || "?"
                        photoId: row.modelData.mri
                        presence: row.me ? view.myPresence : ""
                    }
                    Text {
                        x: 56; width: grid.col - 52; elide: Text.ElideRight
                        anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: row.modelData.name || ""
                        font.family: view.th.font; font.pixelSize: 14
                        color: view.th.onFill(row, view.th.text)
                    }
                    Text {
                        x: 4 + grid.col + 10; width: grid.col - 20; elide: Text.ElideRight
                        anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: row.modelData.title || ""
                        font.family: view.th.font; font.pixelSize: 14
                        color: view.th.onFill(row, view.th.text)
                    }
                    Text {
                        x: 4 + grid.col * 2 + 10; width: grid.col - 20; elide: Text.ElideRight
                        anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: row.modelData.location || ""
                        font.family: view.th.font; font.pixelSize: 14
                        color: view.th.onFill(row, view.th.text)
                    }
                    Row {
                        x: 4 + grid.col * 3 + 12; anchors.verticalCenter: parent.verticalCenter
                        spacing: 4
                        Repeater {
                            model: (row.modelData.tags || []).slice(0, 2)
                            Rectangle {
                                id: tagChip
                                required property string modelData
                                width: chip.implicitWidth + 16; height: 23.3; radius: 4
                                color: "transparent"
                                border.color: view.th.pick("#DCE0FA", "#3D3E78", "#FFFFFF"); border.width: 0.67
                                Text { id: chip; anchors.centerIn: parent; textFormat: Text.PlainText; text: tagChip.modelData; font.family: view.th.font; font.pixelSize: 12; font.weight: Font.Bold; color: view.th.onFill(row, view.th.brandForeground1) }
                            }
                        }
                    }
                    // Team role.
                    Item {
                        id: role
                        x: 4 + grid.col * 4 + 15; y: 7.3; width: roleRow.implicitWidth; height: 30
                        readonly property bool changeable: row.changeable
                        Row {
                            id: roleRow
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: 5
                            Text {
                                id: roleName
                                anchors.verticalCenter: parent.verticalCenter
                                text: row.modelData.role === "Admin" ? qsTr("Owner") : row.modelData.role === "Guest" ? qsTr("Guest") : qsTr("Member")
                                font.family: view.th.font; font.pixelSize: 14
                                color: view.th.onFill(row, view.th.text)
                            }
                            FluentIcon { visible: role.changeable; name: "chevron-down-20"; size: 20; color: view.th.onFill(row, view.th.textSecondary) }
                        }
                        HoverHandler { enabled: role.changeable; cursorShape: Qt.PointingHandCursor }
                        TapHandler { enabled: role.changeable; onTapped: roleMenu.open() }
                        FocusOutline { anchors.margins: -2; over: row }
                        Accessible.onPressAction: if (role.changeable) roleMenu.openByKeys()
                        // (A guest's role, or anybody's to one who isn't an owner, is its word only.)
                        Accessible.role: role.changeable ? Accessible.ComboBox : Accessible.StaticText
                        Accessible.name: role.changeable ? qsTr("Current role for %1 is %2. Open the change role dropdown.").arg(row.modelData.name || "").arg(roleName.text) : roleName.text
                        Popup {
                            id: roleMenu
                            // Opened by keyboard it takes the focus, and
                            // closing gives it back (Qt's Popup does).
                            property bool byKeys: false
                            focus: byKeys
                            // (Open by the mouse already: anew, with the focus.)
                            function openByKeys() { close(); byKeys = true; open() }
                            onOpened: if (byKeys) {
                                roleRows.current = roleRep.itemAt(row.modelData.role === "Admin" ? 0 : 1)
                                roleRows.forceActiveFocus(Qt.TabFocusReason)
                            }
                            onClosed: byKeys = false
                            y: role.height + 2; width: 127.6; height: 74; padding: 4
                            background: FluentSurface { depth: 16; radius: 4; color: view.th.surface }
                            RovingColumn {
                                id: roleRows
                                items: [roleRep]
                                Keys.onTabPressed: roleMenu.close()
                                Keys.onBacktabPressed: roleMenu.close()
                                spacing: 2
                                Repeater {
                                    id: roleRep
                                    model: [[qsTr("Owner"), "Admin"], [qsTr("Member"), "User"]]
                                    Rectangle {
                                        id: opt
                                        required property var modelData
                                        readonly property bool chosen: row.modelData.role === modelData[1]
                                        width: 119.6; height: 32; radius: 4
                                        color: optHover.hovered ? view.th.menuHover : "transparent"
                                        FluentIcon { visible: opt.chosen; x: 8; anchors.verticalCenter: parent.verticalCenter; name: "checkmark-16"; size: 16; color: view.th.onFill(opt, view.th.text) }
                                        Text { x: 32; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: opt.modelData[0]; font.family: view.th.font; font.pixelSize: 14; color: view.th.onFill(opt, view.th.text) }
                                        HoverHandler { id: optHover; cursorShape: Qt.PointingHandCursor }
                                        function pick() {
                                            roleMenu.close()
                                            if (!opt.chosen) Backends.chat.channelAction("team-membership", view.teamId, view.teamThread, JSON.stringify({ mri: row.modelData.mri, update: opt.modelData[1] === "Admin" ? "Promoted" : "Demoted" }))
                                        }
                                        TapHandler { onTapped: opt.pick() }
                                        FocusOutline {}
                                        Accessible.role: Accessible.ListItem
                                        Accessible.name: opt.modelData[0]
                                        Accessible.onPressAction: opt.pick()
                                    }
                                }
                            }
                        }
                    }
                    // Remove from team (owners, for others).
                    Rectangle {
                        id: remove
                        visible: row.removable && (rowHover.hovered || row.keysIn)
                        x: 4 + grid.col * 5 + 10; y: 6.7; width: 32; height: 31.3; radius: 4
                        color: "transparent"
                        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: view.th.onFill(row, rmHover.hovered ? view.th.brand : view.th.textStrong) }
                        HoverHandler { id: rmHover; cursorShape: Qt.PointingHandCursor }
                        function take() { Backends.chat.channelAction("team-membership", view.teamId, view.teamThread, JSON.stringify({ mri: row.modelData.mri, update: "Left" })) }
                        TapHandler { onTapped: remove.take() }
                        FocusOutline { over: row }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Remove from team")
                        Accessible.onPressAction: remove.take()
                    }
                    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: view.th.tableBorder; color: view.th.pick("#EBEBEB", "#333333", "#000000") }
                }
            }
        }
    }
}
