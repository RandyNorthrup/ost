// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "cell_rows.mjs" as CellRows
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Your teams and channels (the chat list's "See all your teams"), in the
// conversation's place as Teams shows it (measured on winpc 2026-11-09 and
// read from its teams-dashboard code; docs/spec/chat-list-and-header.md
// §5.6.9):
// - Header (61, white, no line under it): "Your teams and channels" (20/28
//   bold) at 20, then the tabs Teams, Pending invites and Analytics (14/20,
//   8 each side, the chosen one 600 with a 3 px brand pill under it); the
//   Create team split button (128.2 + 24 x 31.3, people-team-add icon,
//   14 semibold #424242) 7 from the right, its chevron offering Create team
//   and Join Team.
// - Teams: the filter pills All / Teams you own / 3 more (Teams you own,
//   Teams with channels hidden, Teams with channels shown, Archived Teams;
//   the menu leaves out the chosen one) 48 in and 24.3 under the header;
//   Sort (A-Z, Z-A, Team type, Membership Type, Visibility Type); Search
//   teams (280 x 32, outlined) 48 from the right. Rows from 146 down, 45 in
//   and 39 from the right, 60.7 tall with a #F0F0F0 line: the team's
//   picture (28, round), its name (14/20 semibold), then 10/14 Private |
//   N people | N channels | description with #E0E0E0 dividers; the hidden
//   mark (a 20 px eye off, 8, a 20 tall #E0E0E0 line, 8) before the role
//   when none of its channels is shown; the role (Owner, Member, Guest;
//   14/20) at the right. On hover the row is #F5F5F5 and the mark and role
//   give way to the team's ··· (its team menu). A row opens Manage team.
// - Pending invites: shared-channel invitations to your teams; Teams'
//   No_request illustration (245 x 230.7, 70 under the header) and "When
//   people invite your team to a shared channel, the invite will show up
//   here." (18/25.7 semibold) when there are none.
// - Analytics: across the teams you own (TeamsAnalyticsTable).
// By keyboard (TASK-0857), as Manage team: the tabs are one Tab stop, on the
// open one, the filter pills one, on the chosen one; Create team, its
// chevron, Sort and Search one each; the teams one, Up and Down along them,
// Left and Right between a team and its More, which shows as on hover. The
// list is made anew whenever the teams come in: the keyboard stays on its
// team, or goes to the one that took its place. The invites that need an
// answer are one stop too; an invite answered, the keyboard goes to the tabs,
// not to the next one's Decline.
Rectangle {
    id: page
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string tab: "teams"
    color: page.th.pick("#FFFFFF", "#292929", "#000000")
    signal manageTeam(string teamId)
    signal manageTags(string teamId)
    signal openChannel(string channelId, string name)
    signal createTeam()
    signal joinTeam()
    readonly property var allTeams: Backends.chat.teamsJson ? JSON.parse(Backends.chat.teamsJson) : []
    onVisibleChanged: if (visible) { filter = ""; sort = "az"; search.text = ""; query = "" }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: page.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }
    /// The keyboard was on something that went with its tab: on to the tabs.
    /// (Hidden items keep the focus.)
    function leaveHidden() {
        const f = page.Window.activeFocusItem
        if (f && !f.visible && page.visible && FocusWithin.within(f, page)) tabRow.forceActiveFocus(Qt.OtherFocusReason)
    }

    readonly property var tabs: [["teams", qsTr("Teams")], ["pending", qsTr("Pending invites")], ["analytics", qsTr("Analytics")]]

    // Header.
    Item {
        id: header
        width: parent.width; height: 61
        Text {
            id: title
            x: 20; y: 15.5
            text: qsTr("Your teams and channels")
            font.family: page.th.font; font.pixelSize: 20; font.weight: Font.Bold
            lineHeight: 28; lineHeightMode: Text.FixedHeight
            color: page.th.text
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
        RovingRow {
            id: tabRow
            items: [tabRep]
            Accessible.role: Accessible.PageTabList
            x: title.x + title.implicitWidth + 2; y: 2; height: 57
            Repeater {
                id: tabRep
                model: page.tabs
                Item {
                    id: tabItem
                    required property var modelData
                    readonly property bool sel: page.tab === modelData[0]
                    width: tabText.implicitWidth + 16; height: parent.height
                    Text {
                        id: tabText
                        x: 8; y: 18.5
                        textFormat: Text.PlainText
                        text: tabItem.modelData[1]
                        font.family: page.th.font; font.pixelSize: 14; font.weight: tabItem.sel ? Font.DemiBold : Font.Normal
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        color: tabItem.sel ? page.th.text : page.th.textStrong
                    }
                    Rectangle {
                        visible: tabItem.sel
                        x: 8; width: tabText.implicitWidth; height: 3; radius: 1.5
                        anchors.bottom: parent.bottom
                        color: page.th.brand
                    }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: page.tab = tabItem.modelData[0] }
                    // (Tab lands on the open one.)
                    function land() { if (sel) { tabRow.selected = tabItem; tabRow.current = tabItem } }
                    onSelChanged: land()
                    Component.onCompleted: land()
                    FocusOutline {}
                    Accessible.onPressAction: page.tab = tabItem.modelData[0]
                    Accessible.role: Accessible.PageTab
                    Accessible.name: modelData[1]
                    Accessible.selected: sel
                }
            }
        }
        // Create team: a split button (the action and its chevron).
        Rectangle {
            id: createMain
            x: parent.width - 7 - 24 - width; y: 14.8; width: 128.2; height: 31.3
            radius: 4
            color: createHover.hovered ? page.th.rowHover : "transparent"
            Row {
                anchors.centerIn: parent; spacing: 6
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "people-team-add-20"; size: 20; color: page.th.onFill(createMain, page.th.textStrong) }
                Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Create team"); font.family: page.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: page.th.onFill(createMain, page.th.textStrong) }
            }
            HoverHandler { id: createHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: page.createTeam() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) page.createTeam() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) page.createTeam() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) page.createTeam() }
            FocusOutline {}
            Accessible.onPressAction: page.createTeam()
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Create team")
        }
        Rectangle {
            id: createMore
            x: parent.width - 7 - 24; y: 14.8; width: 24; height: 31.3
            radius: 4
            color: createMoreHover.hovered ? page.th.rowHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "chevron-down-12"; size: 12; color: page.th.onFill(createMore, page.th.textStrong) }
            HoverHandler { id: createMoreHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: createMenu.open() }
            function openByKeys() { createMenu.open(); createMenu.focusRing = true }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) createMore.openByKeys() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) createMore.openByKeys() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) createMore.openByKeys() }
            FocusOutline {}
            Accessible.onPressAction: createMore.openByKeys()
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("More create team options")
            MenuPopup {
                id: createMenu
                x: parent.width - implicitWidth - 4.3; y: parent.height + 4
                minRowWidth: 128.7
                items: [{ key: "create", label: qsTr("Create team") }, { key: "join", label: qsTr("Join Team") }]
                onPicked: i => items[i].key === "create" ? page.createTeam() : page.joinTeam()
            }
        }
    }

    // ---- Teams ----
    // Teams' filter tags: "" (All), OWNED, HIDDEN, SHOWN, ARCHIVED.
    property string filter: ""
    property string sort: "az"
    property string query: ""
    readonly property var filterNames: ({ "": qsTr("All"), OWNED: qsTr("Teams you own"), HIDDEN: qsTr("Teams with channels hidden"), SHOWN: qsTr("Teams with channels shown"), ARCHIVED: qsTr("Archived Teams") })
    // Teams' own "…, Selected" names for the chosen tag.
    readonly property var filterSelectedNames: ({ "": qsTr("All, Selected"), OWNED: qsTr("Teams you own, Selected"), HIDDEN: qsTr("Teams with channels hidden, Selected"), SHOWN: qsTr("Teams with channels shown, Selected"), ARCHIVED: qsTr("Archived Teams, Selected") })
    readonly property var sortNames: ({ az: "A-Z", za: "Z-A", type: qsTr("Team type"), membership: qsTr("Membership Type"), visibility: qsTr("Visibility Type") })
    function anyShown(t) { return (t.channels || []).some(c => c.shown !== false) }
    function roleName(r) { return r === "admin" ? qsTr("Owner") : r === "guest" ? qsTr("Guest") : qsTr("Member") }
    readonly property var rows: {
        let out = page.allTeams.filter(t => {
            switch (page.filter) {
            // Archived teams count everywhere (Teams marks them).
            case "OWNED": return t.role === "admin"
            case "HIDDEN": return !page.anyShown(t)
            case "SHOWN": return page.anyShown(t)
            case "ARCHIVED": return !!t.archived
            default: return true
            }
        })
        const q = page.query.trim().toLowerCase()
        if (q) out = out.filter(t => (t.name || "").toLowerCase().indexOf(q) >= 0)
        const name = t => (t.name || "").toLowerCase()
        const vis = t => t["public"] ? "Public" : "Private"
        out.sort((a, b) => {
            switch (page.sort) {
            case "za": return name(b).localeCompare(name(a))
            case "type": return (a.team_type - b.team_type) || name(a).localeCompare(name(b))
            case "membership": return page.roleName(a.role).localeCompare(page.roleName(b.role)) || name(a).localeCompare(name(b))
            case "visibility": return vis(a).localeCompare(vis(b)) || name(a).localeCompare(name(b))
            default: return name(a).localeCompare(name(b))
            }
        })
        return out
    }

    // Teams' tag buttons: the chosen one white with a #D1D1D1 line and
    // brand text, the others #F5F5F5.
    component Pill: Rectangle {
        id: pill
        property string label
        property bool chosen: false
        property bool chevron: false
        property bool menuOpen: false
        property string selectedName
        signal clicked()
        width: Math.max(96, pillRow.implicitWidth + 24); height: chosen || menuOpen ? 31.3 : 30; radius: height / 2
        y: chosen || menuOpen ? 0 : 0.7
        color: chosen || menuOpen ? page.th.hc(page.th.surface, page.th.hcHighlight) : pillHover.hovered ? page.th.pick("#EBEBEB", "#3D3D3D", "#1AEBFF") : page.th.pick("#F5F5F5", "#333333", "#000000")
        border.color: chosen || menuOpen ? page.th.stroke : "transparent"; border.width: 0.67
        Row {
            id: pillRow
            anchors.centerIn: parent; spacing: 4
            Text { anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: pill.label; font.family: page.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: page.th.onFill(pill, pill.chosen || pill.menuOpen ? page.th.brandForeground1 : page.th.text) }
            FluentIcon { visible: pill.chevron; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-12"; size: 12; color: page.th.onFill(pill, pill.chosen || pill.menuOpen ? page.th.brandForeground1 : page.th.text) }
        }
        HoverHandler { id: pillHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: pill.clicked() }
        FocusOutline { radius: pill.radius }
        Accessible.onPressAction: pill.clicked()
        Accessible.role: Accessible.Button
        Accessible.name: chosen ? (selectedName || label) : label
    }
    Item {
        id: teamsTab
        visible: page.tab === "teams"
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        RovingRow {
            id: pills
            /// The chosen filter: where Tab lands.
            selected: page.filter === "" ? allPill : filterPill
            onSelectedChanged: current = selected
            items: [allPill, filterPill, morePill]
            x: 48; y: 24.3; spacing: 12
            Pill { id: allPill; label: qsTr("All"); selectedName: page.filterSelectedNames[""]; chosen: page.filter === ""; onClicked: page.filter = "" }
            // Teams you own until another filter is chosen; then that one.
            Pill {
                id: filterPill
                readonly property string key: page.filter === "" ? "OWNED" : page.filter
                label: page.filterNames[key]
                selectedName: page.filterSelectedNames[key]
                chosen: page.filter === key
                onClicked: page.filter = key
            }
            Pill {
                id: morePill
                label: qsTr("3 more"); chevron: true
                menuOpen: moreMenu.opened
                // (By keyboard, the pill has the focus: the menu's outline shows.)
                onClicked: { const keys = activeFocus; moreMenu.open(); moreMenu.focusRing = keys }
                MenuPopup {
                    id: moreMenu
                    x: 4.8; y: parent.height + 4
                    minRowWidth: 189.2
                    items: ["OWNED", "HIDDEN", "SHOWN", "ARCHIVED"].filter(k => k !== page.filter).map(k => ({ key: k, label: page.filterNames[k] }))
                    onPicked: i => page.filter = items[i].key
                }
            }
            // Sort (transparent, 14 semibold #424242).
            Rectangle {
                id: sortButton
                width: sortRow.implicitWidth + 24; height: 31.3; radius: 4
                color: sortHover.hovered ? page.th.rowHover : "transparent"
                Row {
                    id: sortRow
                    anchors.centerIn: parent; spacing: 4
                    Text { anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: qsTr("Sort: %1", "teamsAndChannels:k9bigtxd6").arg(page.sortNames[page.sort]); font.family: page.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: page.th.onFill(sortButton, sortMenu.opened ? page.th.brandForeground1 : page.th.textStrong) }
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-12"; size: 12; color: page.th.onFill(sortButton, sortMenu.opened ? page.th.brandForeground1 : page.th.textStrong) }
                }
                HoverHandler { id: sortHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: sortMenu.open() }
                function openByKeys() { sortMenu.open(); sortMenu.focusRing = true }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) sortButton.openByKeys() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) sortButton.openByKeys() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) sortButton.openByKeys() }
                FocusOutline {}
                Accessible.onPressAction: sortButton.openByKeys()
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("%1 is selected", "teamsAndChannels:kasgi8g9x").arg(qsTr("Sort: %1", "teamsAndChannels:k9bigtxd6").arg(page.sortNames[page.sort]))
                MenuPopup {
                    id: sortMenu
                    x: 4.8; y: parent.height + 4
                    minRowWidth: 128.7
                    items: [{ key: "az", label: qsTr("A-Z") }, { key: "za", label: qsTr("Z-A") }, { key: "type", label: qsTr("Team type") }, { key: "membership", label: qsTr("Membership Type") }, { key: "visibility", label: qsTr("Visibility Type") }]
                    onPicked: i => page.sort = items[i].key
                }
            }
        }
        // Search teams (Fluent outline input; Teams waits 250 ms).
        Rectangle {
            x: parent.width - 48 - width; y: 24; width: 280; height: 32; radius: 4
            color: page.th.surface
            border.color: page.th.stroke; border.width: 0.67
            Rectangle { anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: search.activeFocus ? 2 : page.th.tableBorder; color: search.activeFocus ? page.th.brand : page.th.textSecondary }
            TextInput {
                id: search
                x: 12; width: parent.width - 24; anchors.verticalCenter: parent.verticalCenter
                font.family: page.th.font; font.pixelSize: 14; color: page.th.text; clip: true
                selectByMouse: true
                activeFocusOnTab: true
                onTextChanged: searchTimer.restart()
                Text { visible: !search.text; text: qsTr("Search teams"); font: search.font; color: page.th.pick("#707070", "#ADADAD", "#FFFFFF") }
                Accessible.role: Accessible.EditableText
                Accessible.name: qsTr("Search teams")
            }
            Timer { id: searchTimer; interval: 250; onTriggered: page.query = search.text }
        }
        // Teams' "no results": its tag_not_found illustration (245, 140.2
        // under the header) and "We didn't find any matches" (18/25.7
        // semibold) 430.1 under it, both centred.
        Image {
            asynchronous: true
            visible: page.rows.length === 0
            x: (parent.width - width) / 2; y: 140.2
            width: 245; height: 245
            source: visible ? "../assets/illustrations/no-matches.svg" : ""
            sourceSize: Qt.size(490, 490)
        }
        Text {
            visible: page.rows.length === 0
            x: 20; width: parent.width - 40; y: 430.1
            horizontalAlignment: Text.AlignHCenter
            text: qsTr("We didn't find any matches")
            font.family: page.th.font; font.pixelSize: 18; font.weight: Font.DemiBold
            lineHeight: 25.7; lineHeightMode: Text.FixedHeight
            color: page.th.text
        }
        ListView {
            id: teamList
            x: 45; y: 146 - 61; width: parent.width - 45 - 39; height: parent.height - y
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            model: page.rows
            // One Tab stop (cell_rows.mjs): the keyboard's team, its place in
            // the list, and what it is on there.
            property string at: ""
            property int atIndex: 0
            property int col: 0
            function keyOf(i) { return page.rows[i].id }
            function rowAt(i) {
                forceLayout()
                // (The current row stays made while it's scrolled away.)
                currentIndex = i
                positionViewAtIndex(i, ListView.Contain)
                return itemAtIndex(i)
            }
            function emptied() { pills.forceActiveFocus(Qt.OtherFocusReason) }
            function settle() { CellRows.settled(teamList, focusedItem) }
            readonly property Item focusedItem: Window.activeFocusItem
            onFocusedItemChanged: if (CellRows.unsettled(teamList, focusedItem)) Qt.callLater(teamList.settle)
            /// The keyboard is on the current row, whose More shows then.
            readonly property bool keysIn: FocusWithin.within(focusedItem, teamList)
            activeFocusOnTab: count > 0 || activeFocus
            keyNavigationEnabled: false
            highlightMoveDuration: 0
            // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
            Keys.onPressed: e => { e.accepted = CellRows.keyPressed(teamList, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
            delegate: TeamRow {
                id: row
                cells: [nameLink, rowMore]
                readonly property bool menuOpen: rowMenu.menu.opened && rowMenu.team.id === row.modelData.id
                readonly property bool hot: rowHover.hovered || menuOpen || (ListView.isCurrentItem && teamList.keysIn)
                readonly property bool hidden: !page.anyShown(row.modelData)
                width: teamList.width; height: 60.7
                color: hot ? page.th.pick("#F5F5F5", "#2E2E2E", "#000000") : "transparent"
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: page.th.tableBorder; color: page.th.pick("#F0F0F0", "#333333", "#000000") }
                HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: page.manageTeam(row.modelData.id) }
                Accessible.role: Accessible.Row
                Accessible.name: row.modelData.name || ""
                Avatar {
                    x: 8; y: 16; size: 28
                    name: row.modelData.name || ""
                    initialsText: (row.modelData.name || "").split(/\s+/).filter(w => w).slice(0, 2).map(w => w[0]).join("").toUpperCase()
                    photoId: "team:" + row.modelData.id
                }
                Row {
                    x: 46; y: 10; spacing: 4
                    Text {
                        id: nameLink
                        FocusOutline { anchors.margins: -2 }
                        Accessible.onPressAction: page.manageTeam(row.modelData.id)
                        textFormat: Text.PlainText
                        text: row.modelData.name || ""
                        font.family: page.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        color: page.th.onFill(row, page.th.text)
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Team %1, Go to Manage channels").arg(text)
                    }
                    FluentIcon { visible: !!row.modelData.archived; anchors.verticalCenter: parent.verticalCenter; name: "archive-20"; size: 16; color: page.th.onFill(row, page.th.text) }
                }
                Row {
                    id: facts
                    x: 46; y: 30; height: 20; spacing: 8
                    component Fact: Text {
                        anchors.verticalCenter: parent.verticalCenter
                        font.family: page.th.font; font.pixelSize: 10; lineHeight: 14; lineHeightMode: Text.FixedHeight
                        color: page.th.onFill(row, page.th.text)
                    }
                    component Bar: Rectangle { width: page.th.tableBorder; height: 20; color: page.th.divider }
                    Fact { text: row.modelData["public"] ? qsTr("Public") : qsTr("Private") }
                    Bar {}
                    Fact { textFormat: Text.PlainText; text: qsTr("%1 people").arg(row.modelData.people || 0) }
                    Bar {}
                    Fact { textFormat: Text.PlainText; text: qsTr("%1 channels").arg((row.modelData.channels || []).length) }
                    Bar {}
                    Fact {
                        width: Math.min(implicitWidth, row.width - 46 - facts.x - 300)
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        text: row.modelData.description || ""
                    }
                }
                // The hidden mark (Teams' eye off and a long divider).
                // Hover shows only the ··· in their place.
                Row {
                    visible: row.hidden && !row.hot
                    x: role.x - 8 - width; y: 20; spacing: 8
                    FluentIcon { name: "eye-off-20"; size: 20; color: page.th.onFill(row, page.th.text) }
                    Rectangle { width: page.th.tableBorder; height: 20; color: page.th.divider }
                    Accessible.role: Accessible.StaticText
                    Accessible.name: qsTr("All channels are hidden")
                }
                Text {
                    id: role
                    visible: !row.hot
                    x: parent.width - 8 - width; y: 20
                    textFormat: Text.PlainText
                    text: page.roleName(row.modelData.role)
                    font.family: page.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight
                    color: page.th.onFill(row, page.th.text)
                }
                Rectangle {
                    id: rowMore
                    visible: row.hot
                    x: parent.width - 8 - 32; y: 14.7; width: 32; height: 31.3; radius: 4
                    color: rowMoreHover.hovered ? page.th.hover : "transparent"
                    FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 20; color: page.th.onFill(rowMore, row.menuOpen ? page.th.brand : page.th.textStrong) }
                    HoverHandler { id: rowMoreHover; cursorShape: Qt.PointingHandCursor }
                    function openMenu() {
                        rowMenu.team = row.modelData
                        rowMenu.show(rowMore, rowMore.width - rowMenu.menu.implicitWidth, rowMore.height + 4)
                    }
                    TapHandler {
                        gesturePolicy: TapHandler.ReleaseWithinBounds
                        onTapped: rowMore.openMenu()
                    }
                    FocusOutline {}
                    Accessible.onPressAction: { rowMore.openMenu(); rowMenu.menu.focusRing = true }
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Team %1, More Options").arg(row.modelData.name || "")
                }
            }
        }
    }
    // A row of the teams or the invites: what the arrows go to in it, in order.
    component TeamRow: Rectangle {
        required property var modelData
        required property list<Item> cells
    }
    TeamMenu {
        id: rowMenu
        onManageTeam: id => page.manageTeam(id)
        onManageTags: id => page.manageTags(id)
        onChannelCreated: (id, name) => page.openChannel(id, name)
    }

    // ---- Pending invites ----
    property var invitations: []
    readonly property var peopleNames: Backends.core.peopleNamesJson ? JSON.parse(Backends.core.peopleNamesJson) : ({})
    property bool invitationsLoaded: false
    onTabChanged: {
        Qt.callLater(leaveHidden)
        inviteError = ""
        if (tab === "pending") Backends.chat.channelAction("invitations", "", "", "")
    }
    Connections {
        target: Backends.chat
        function onChannelActionResultChanged() {
            const r = JSON.parse(Backends.chat.channelActionResult || "{}")
            if (r.op !== "invitations") return
            page.invitationsLoaded = true
            page.invitationsFailed = !r.ok
            page.invitations = r.ok ? r.data || [] : []
            const who = page.invitations.map(i => i.inviter_mri).filter(m => !!m)
            if (who.length) Backends.core.resolveNames(JSON.stringify(who))
        }
    }
    Item {
        visible: page.tab === "pending" && page.invitationsLoaded
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        Image {
            visible: page.invitations.length === 0 && !page.invitationsFailed
            x: (parent.width - width) / 2; y: 70
            width: 245; height: 230.7
            source: visible ? "../assets/illustrations/no-invites.svg" : ""
            sourceSize: Qt.size(490, 461)
            fillMode: Image.PreserveAspectFit
        }
        Text {
            visible: page.invitations.length === 0
            x: 20; width: parent.width - 40; y: 345.6
            horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            text: page.invitationsFailed ? qsTr("We ran into a problem getting your pending invites.")
                : qsTr("When people invite your team to a shared channel, the invite will show up here.")
            font.family: page.th.font; font.pixelSize: 18; font.weight: Font.DemiBold
            lineHeight: 25.7; lineHeightMode: Text.FixedHeight
            color: page.th.text
        }
        // An answer that failed, until one works. (Teams' list tells
        // nobody: a declined invite is back the next time it's read. Its
        // general words, TASK-1277.)
        Text {
            id: inviteErrorLine
            visible: page.inviteError !== ""
            x: 20; y: 12; width: parent.width - 40; wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: page.inviteError
            font.family: page.th.font; font.pixelSize: 14; color: page.th.danger
            Accessible.role: Accessible.AlertMessage
            Accessible.name: text
        }
        // With invitations: Teams' two sections, Needs action and Pending
        // owner approval, each a table (Shared channel, Sent by,
        // Organization for another org's channel, Expires in).
        Flickable {
            id: inviteFlick
            FocusFollow { view: inviteFlick }
            visible: page.invitations.length > 0
            anchors.fill: parent; anchors.margins: 8
            anchors.topMargin: inviteErrorLine.visible ? inviteErrorLine.y + inviteErrorLine.height : 8
            contentHeight: invCol.implicitHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            Column {
                id: invCol
                width: parent.width
                spacing: 8
                Repeater {
                    id: sectionRep
                    // (By number: sections made anew with each answer would
                    // lose the focus.)
                    model: sections.length
                    readonly property var sections: [
                        [qsTr("Needs action"), page.invitations.filter(i => ["Validating", "Sent", "Revoked"].indexOf(i.state) >= 0)],
                        [qsTr("Pending owner approval"), page.invitations.filter(i => ["Validating", "Sent", "Revoked"].indexOf(i.state) < 0)]
                    ]
                    Column {
                        id: sectionCol
                        required property int index
                        readonly property var modelData: sectionRep.sections[index] || ["", []]
                        width: invCol.width
                        Text {
                            height: 44; verticalAlignment: Text.AlignVCenter; leftPadding: 12
                            textFormat: Text.PlainText
                            text: qsTr("%1 (%2)").arg(sectionCol.modelData[0]).arg(sectionCol.modelData[1].length)
                            font.family: page.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                            color: page.th.text
                        }
                        Item {
                            width: sectionCol.width; height: 32
                            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: page.th.tableBorder; color: page.th.divider }
                            Row {
                                x: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 16
                                Repeater {
                                    model: [[qsTr("Shared channel"), 220], [qsTr("Sent by"), 180], [qsTr("Organization"), 160], [qsTr("Expires in"), 120]]
                                    Text { required property var modelData; width: modelData[1]; textFormat: Text.PlainText; text: modelData[0]; font.family: page.th.font; font.pixelSize: 14; color: page.th.textSecondary }
                                }
                            }
                        }
                        // (A scope: it has the focus itself when the row
                        // under the keyboard goes.)
                        FocusScope {
                            id: invRows
                            width: sectionCol.width; height: invInner.height
                            // One Tab stop (cell_rows.mjs), where there is
                            // something to answer; Decline acts at once, so
                            // it doesn't go on to the next by itself.
                            readonly property bool actsAtOnce: true
                            property string at: ""
                            property int atIndex: 0
                            property int col: 0
                            readonly property int count: sectionCol.index === 0 ? invRep.count : 0
                            function keyOf(i) { return String(sectionCol.modelData[1][i].id) }
                            function rowAt(i) { invInner.forceLayout(); return invRep.itemAt(i) }
                            function emptied() { tabRow.forceActiveFocus(Qt.OtherFocusReason) }
                            function settle() { CellRows.settled(invRows, focusedItem) }
                            readonly property Item focusedItem: Window.activeFocusItem
                            onFocusedItemChanged: if (CellRows.unsettled(invRows, focusedItem)) Qt.callLater(invRows.settle)
                            activeFocusOnTab: count > 0 || activeFocus
                            // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
                            Keys.onPressed: e => { e.accepted = CellRows.keyPressed(invRows, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
                            Column {
                                id: invInner
                                width: parent.width
                                Repeater {
                                    id: invRep
                                    model: sectionCol.modelData[1]
                                    TeamRow {
                                        id: inv
                                        cells: [decline, accept]
                                        color: "transparent"
                                        width: sectionCol.width; height: 44
                                        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: page.th.tableBorder; color: page.th.divider }
                                        Row {
                                            x: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 16
                                            Text { width: 220; elide: Text.ElideRight; textFormat: Text.PlainText; text: inv.modelData.channel + (inv.modelData.channel_tenant && inv.modelData.channel_tenant !== Backends.core.tenantId() ? qsTr(" (External)") : ""); font.family: page.th.font; font.pixelSize: 14; color: page.th.text }
                                            Text { width: 180; elide: Text.ElideRight; textFormat: Text.PlainText; text: inv.modelData.inviter || page.peopleNames[inv.modelData.inviter_mri] || ""; font.family: page.th.font; font.pixelSize: 14; color: page.th.text }
                                            Text { width: 160; elide: Text.ElideRight; textFormat: Text.PlainText; text: inv.modelData.organization; font.family: page.th.font; font.pixelSize: 14; color: page.th.text }
                                            Text { width: 120; textFormat: Text.PlainText; text: page.expiresIn(inv.modelData.expires); font.family: page.th.font; font.pixelSize: 14; color: page.th.text }
                                        }
                                        // Needs action: Teams' Accept (pick one of your
                                        // teams) and Decline.
                                        Row {
                                            visible: ["Validating", "Sent", "Revoked"].indexOf(inv.modelData.state) >= 0
                                            anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                                            spacing: 8
                                            InviteButton { id: decline; tabStop: false; about: inv.modelData.channel || ""; text: qsTr("Decline"); onClicked: Backends.chat.channelAction("invitation-answer", "", "", JSON.stringify({ id: inv.modelData.id })) }
                                            InviteButton { id: accept; tabStop: false; about: inv.modelData.channel || ""; text: qsTr("Accept"); primary: true; onClicked: acceptDialog.start(inv.modelData, activeFocus) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // An invite's answer: the list read again, or why it failed (Accept:
    // in its dialog, which stays with the team picked, as Teams' does).
    Connections {
        target: Backends.chat
        function onChannelActionResultChanged() {
            const r = JSON.parse(Backends.chat.channelActionResult || "{}")
            if (r.op !== "invitation-answer") return
            const asked = !!r.thread && acceptDialog.opened && !!acceptDialog.invitation && acceptDialog.invitation.id === r.id
            if (r.ok) {
                page.inviteError = ""
                if (asked) acceptDialog.close()
                Backends.chat.channelAction("invitations", "", "", "")
            } else if (asked) acceptDialog.refuse(r.thread)
            else {
                page.inviteError = r.thread ? acceptDialog.refusal : qsTr("Something went wrong on our end. Please try again.")
                page.say(page.inviteError)
            }
        }
    }
    property string inviteError: ""
    /// The invites couldn't be read.
    property bool invitationsFailed: false
    property string lastAnnounce: ""
    function say(t) { page.lastAnnounce = t; page.Accessible.announce(t) }
    component InviteButton: Rectangle {
        id: ib
        property string text
        property bool primary: false
        /// Which invite it answers, for a screen reader; there the arrows
        /// reach it, not Tab.
        property string about: ""
        property bool tabStop: true
        signal clicked()
        width: Math.max(96, ibText.implicitWidth + 24); height: 32; radius: 4
        color: !enabled ? page.th.bgDisabled : primary ? (ibh.hovered ? page.th.brandHover : page.th.brandFill) : (ibh.hovered ? page.th.menuHover : page.th.surface)
        border.color: primary || !enabled ? "transparent" : page.th.stroke; border.width: 0.67
        Text { id: ibText; anchors.centerIn: parent; textFormat: Text.PlainText; text: ib.text; font.family: page.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: page.th.onFill(ib, !ib.enabled ? page.th.disabled : ib.primary ? page.th.textOnBrand : page.th.text) }
        HoverHandler { id: ibh; enabled: ib.enabled; cursorShape: Qt.PointingHandCursor }
        TapHandler { enabled: ib.enabled; onTapped: ib.clicked() }
        activeFocusOnTab: tabStop  // focus-stop: fixed per use, not a state
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        FocusOutline {}
        Accessible.onPressAction: ib.clicked()
        Accessible.description: about
        Accessible.role: Accessible.Button
        Accessible.name: text
    }
    // Accept: "Pick a team to give access to the {channel} channel" with
    // Teams' "Select a team" (the teams you own), then Accept.
    Popup {
        id: acceptDialog
        property var invitation: null
        property string team: ""
        /// The team an answer is waited for, and those refused.
        property string asking: ""
        property var refused: ({})
        readonly property string refusal: qsTr("The channel can't be shared with this team. Pick another team or contact your admin for more info.")
        readonly property string wrong: team && refused[team] ? refusal : ""
        function start(i, keys) {
            invitation = i; team = ""; asking = ""; refused = {}; open()
            if (keys) teamPick.forceActiveFocus(Qt.TabFocusReason)
        }
        function send() {
            if (asking) return
            asking = team
            page.say(qsTr("Validating..."))
            Backends.chat.channelAction("invitation-answer", "", "", JSON.stringify({ id: invitation.id, thread: team }))
        }
        /// `thread` can't have the channel: said under it while it's picked
        /// (Accept goes off, so the keyboard goes back to the teams).
        function refuse(thread) {
            const keys = acceptButton.activeFocus
            if (asking === thread) asking = ""
            refused = Object.assign({}, refused, { [thread]: true })
            if (keys && !acceptButton.enabled) teamPick.forceActiveFocus(Qt.TabFocusReason)
            page.say(refusal)
        }
        parent: Overlay.overlay
        anchors.centerIn: Overlay.overlay
        modal: true; focus: true; width: 480; padding: 24
        background: FluentSurface { depth: 64; radius: 8; color: page.th.surface }
        Overlay.modal: Rectangle { color: page.th.dialogScrim }
        readonly property var ownTeams: page.allTeams.filter(t => t.owner === true && !t.archived)
        contentItem: Column {
            spacing: 16
            Text {
                width: parent.width; wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: qsTr("Pick a team to give access to the %1 channel").arg(acceptDialog.invitation ? acceptDialog.invitation.channel : "")
                font.family: page.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; lineHeight: 28; lineHeightMode: Text.FixedHeight
                color: page.th.text
            }
            Dropdown {
                id: teamPick
                // By keyboard Up, Down, Home and End choose, as a closed
                // Fluent dropdown's (nothing is sent before Accept).
                function step(e) {
                    const own = acceptDialog.ownTeams
                    const at = own.findIndex(t => t.thread_id === acceptDialog.team)
                    const to = e.key === Qt.Key_Down ? at + 1 : e.key === Qt.Key_Up ? at - 1 : e.key === Qt.Key_Home ? 0 : e.key === Qt.Key_End ? own.length - 1 : -2
                    if (to === -2) return
                    e.accepted = true
                    if (own.length) acceptDialog.team = own[Math.max(0, Math.min(to, own.length - 1))].thread_id
                }
                activeFocusOnTab: true
                Keys.onPressed: e => step(e)
                FocusOutline {}
                Accessible.description: !acceptDialog.team ? "" : acceptDialog.wrong ? label + ". " + acceptDialog.wrong : label
                width: parent.width
                label: (acceptDialog.ownTeams.find(t => t.thread_id === acceptDialog.team) || {}).name || qsTr("Select a team")
                options: acceptDialog.ownTeams.map(t => [t.thread_id, t.name])
                accessibleName: qsTr("Select a team")
                onPicked: code => acceptDialog.team = code
            }
            Text {
                visible: acceptDialog.wrong !== ""
                width: parent.width; wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: acceptDialog.wrong
                font.family: page.th.font; font.pixelSize: 12; color: page.th.danger
            }
            Row {
                anchors.right: parent.right; spacing: 8
                InviteButton { text: qsTr("Cancel"); onClicked: acceptDialog.close() }
                InviteButton {
                    id: acceptButton
                    text: acceptDialog.asking ? qsTr("Validating...") : qsTr("Accept"); primary: true
                    enabled: acceptDialog.team.length > 0 && !acceptDialog.wrong
                    onClicked: acceptDialog.send()
                }
            }
        }
    }
    function expiresIn(iso) {
        const d = Math.ceil(((Date.parse(iso) || Date.now()) - Date.now()) / 86400000)
        return d <= 0 ? "" : qsTr("%n days", "", d)

    }

    // ---- Analytics ----
    TeamsAnalyticsTable {
        id: analyticsView
        visible: page.tab === "analytics"
        active: visible
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        teams: page.allTeams
    }

    // Test hooks.
    function openMoreForTest() { moreMenu.open() }
    function openSortForTest() { sortMenu.open() }
    function openCreateMenuForTest() { createMenu.open() }
    function closeMenusForTest() { moreMenu.close(); sortMenu.close(); createMenu.close() }
    function rowsForTest() { return page.rows }
    function setQueryForTest(q) { search.text = q; page.query = q }
    function rowMenuForTest() { return rowMenu }
    function analyticsForTest() { return analyticsView }
}
