// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress
import "meeting_apps.mjs" as MeetingApps
import "roving.mjs" as Roving

// Teams' in-meeting Apps pane (the bar's Apps, "Find apps and more": the
// extensibility app picker's right rail, ECS meetingAddTabPanelConfig;
// measured in Teams 26304's web client 2026-12-09, a Meet now, 360 wide):
// - the header "Apps" (16 semibold, 16 in) and Close;
// - "Search for apps" (32 high, 16 in);
// - the meeting's apps ("recent": the meeting's tab apps, a 3-column grid
//   of 52 px icons with their names; See all past 9), or, when there are
//   none and you may add apps, the illustration and "Add some apps for this
//   meeting.";
// - "Add a new app" between rules, then the apps you can add as a list:
//   the 36 px icon, the name (14 bold), the short description (12), the
//   rating, "Privacy | Terms of use | Permissions" and Add;
// - the footer: Manage apps (20 px glyph) and "Get more apps" (outlined,
//   the Add glyph).
// A meeting app opens its meeting side panel; Add sets its tab up first.
Rectangle {
    id: root
    /// The window's theme and app host (handed in: the pane reads no
    /// globals of its own).
    property var th
    property var host
    color: root.th.surface
    /// The meeting chat's thread (the meeting's apps are its tabs).
    property string thread: ""
    /// The picker kind: "meetingPanel", or "channelMeetingPanel" on a
    /// channel meeting's post with its `team` thread (apps with a meeting
    /// side panel tab, Teams' Se/ze).
    property string kind: "meetingPanel"
    property string team: ""
    // (Another conversation: a breakout room, a call that became a
    // meeting: its apps afresh. Not while the pane is being made: its
    // first open() loads once, as Teams fetches once.)
    property bool opened: false
    onThreadChanged: if (opened) open()
    signal closed()
    signal openApp(var tab)
    signal addApp(var app)
    /// The app's details ("permissions": on its Permissions page).
    signal appDetails(string appId, string view)
    /// A link to open in the browser (an app's privacy or terms page).
    signal openLink(string url)
    signal getMoreApps()
    signal manageApps()

    /// The meeting's tabs that are apps (not Teams' own tabs): the call
    /// window's, kept for this conversation (another conversation's tabs
    /// loading in the main window don't replace them).
    property var appTabs: []
    readonly property var meetingApps: appTabs
    /// The top grid (Teams' "recent" section, meetingAddTabPanelConfig;
    /// its shared worker's He.recent and Se/ze, spec §1.10): the apps
    /// installed here with a meeting side panel tab, MRU first (Polls for
    /// ost-test1 in a new Meet now; the chat's own Website, PDF, Word…
    /// tabs have none): the tab store's `installed` that are `meeting`.
    readonly property var recentApps: store && store.installed ? store.installed.filter(a => a.meeting) : []
    /// The ids of the recent apps that open here without setup: the call
    /// window's to say.
    property var noSetupApps: []
    /// A recent app the meeting already has as a tab opens it; another
    /// sets its tab up first. (One that needs no setup has a tab of its
    /// own: one that was set up isn't it, Teams 26334, TASK-1092.)
    function openRecent(app) {
        var own = noSetupApps.includes(app.id)
        var tab = meetingApps.find(t => t.app_id === app.id && !(own && t.set_up))
        if (tab) openApp(tab); else addApp(app)
    }
    /// The tab store for this pane's conversation and kind: the backend's
    /// answer is shared with the main window's Add a tab (another kind of
    /// picker for the same chat), so the pane keeps its own once it comes.
    property var store: null
    function takeStore() {
        var s = root.host.agentStoreJson ? JSON.parse(root.host.agentStoreJson) : null
        if (s && s.conversation === root.thread && s.mode === "tab" && s.kind === root.kind) root.store = s
    }
    property var found: null
    function takeFound() {
        var r = root.host.agentSearchJson ? JSON.parse(root.host.agentSearchJson) : null
        if (r && r.query === root.query && r.mode === "tab" && r.kind === root.kind) root.found = r
    }
    Connections {
        target: root.host
        function onAgentStoreJsonChanged() { root.takeStore() }
        function onAgentSearchJsonChanged() { root.takeFound() }
    }
    onQueryChanged: found = null
    /// "Add a new app": every app the meeting can take as a tab, once each,
    /// by name in Teams' order (meeting_apps.mjs: by character code,
    /// TASK-1093).
    readonly property var addable: MeetingApps.addableApps(store && store.collections ? store.collections : [], meetingApps)
    readonly property string query: search.text.trim()
    property bool showAll: false
    function open() {
        if (!has(root.Window.activeFocusItem)) before = root.Window.activeFocusItem
        opened = true
        search.text = ""; showAll = false
        store = null; found = null
        // (No conversation, as a call to a phone number has none: nothing
        // to load.)
        if (thread) {
            root.host.meetingTabsLoad(thread)
            root.host.tabStoreLoad(thread, team, kind)
        }
        search.forceActiveFocus()
    }
    function reload() { if (thread) root.host.meetingTabsLoad(thread) }
    Timer { id: searchDelay; interval: 300; onTriggered: if (root.query && root.thread) root.host.tabStoreSearch(root.thread, root.kind, root.query) }

    // By keyboard (TASK-0857; Teams' order isn't measured: reading order):
    // Close, the search box and its Clear, the meeting's apps as one Tab stop
    // with the arrows of a grid, See all, the apps to add as one with Up /
    // Down (Right goes into a row, to its links and Add, Left back, as in
    // Teams' chat list), Manage apps and Get more apps. What gets the focus
    // is scrolled into view; closed from here, the focus is back on what had
    // it before the pane.
    property Item before: null
    function has(it) { return FocusWithin.within(it, root) }
    function leave() {
        const to = has(root.Window.activeFocusItem) ? before : null
        closed()
        if (to && to.visible) to.forceActiveFocus(Qt.OtherFocusReason)
    }
    Connections {
        target: root.Window.window
        function onActiveFocusItemChanged() { if (FocusWithin.within(root.Window.activeFocusItem, content)) root.reveal(root.Window.activeFocusItem) }
    }
    function reveal(it) {
        const y = it.mapToItem(content, 0, 0).y
        if (y - 4 < body.contentY) body.contentY = Math.max(0, y - 4)
        else if (y + it.height + 4 > body.contentY + body.height) body.contentY = y + it.height + 4 - body.height
    }
    /// Before a list's items are made anew (an app added, the store's answer
    /// again): which of them has the keyboard.
    function lose(rep, i, it) { if (FocusWithin.within(root.Window.activeFocusItem, it)) { rep.lostAt = i; rep.lostId = (it.app || it.modelData).id } }
    /// After it: the same app again, else the one in its place, else the
    /// search box.
    function find(rep) {
        if (rep.lostAt < 0) return
        let to = rep.itemAt(Math.min(rep.lostAt, rep.count - 1))
        for (let i = 0; i < rep.count; i++) if ((rep.itemAt(i).app || rep.itemAt(i).modelData).id === rep.lostId) to = rep.itemAt(i)
        rep.lostAt = -1
        ;(to || search).forceActiveFocus(Qt.OtherFocusReason)
    }

    // Header.
    Item {
        id: header
        width: parent.width; height: 60
        Text {
            x: 16; anchors.verticalCenter: parent.verticalCenter
            text: qsTr("Apps"); textFormat: Text.PlainText
            font.family: root.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.th.text
            Accessible.role: Accessible.Heading; Accessible.name: text
        }
        Rectangle {
            id: closeB
            x: parent.width - 13 - width; anchors.verticalCenter: parent.verticalCenter
            width: 32; height: 32; radius: 4
            color: closeHover.hovered ? root.th.rowHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: closeHover.hovered ? "dismiss-20-filled" : "dismiss-20"; size: 20; color: root.th.onFill(closeB, root.th.textStrong) }
            HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.leave() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.leave() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.leave() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.leave() }
            Accessible.onPressAction: root.leave()
            Ring { th: root.th }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Close")
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: root.th.divider }
    }
    // "Search for apps".
    Rectangle {
        id: searchBox
        x: 16; y: header.height + 26; width: parent.width - 32; height: 32; radius: 4
        color: root.th.pick("#F5F5F5", "#1F1F1F", "#000000")
        border.width: root.th.highContrast ? 1 : 0; border.color: "#FFFFFF"
        FluentIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; name: "search-20"; size: 16; color: root.th.textStrong }
        TextField {
            id: search
            x: 30; width: parent.width - 30 - (search.text ? 32 : 8); height: parent.height
            background: null; padding: 0; leftPadding: 4
            placeholderText: qsTr("Search for apps"); placeholderTextColor: root.th.textSecondary
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
            verticalAlignment: TextInput.AlignVCenter
            onTextChanged: searchDelay.restart()
            Accessible.name: qsTr("Search for apps")
        }
        Rectangle {
            id: clearButton
            visible: search.text.length > 0
            x: parent.width - 30; anchors.verticalCenter: parent.verticalCenter; width: 24; height: 24; radius: 4
            color: clearHover.hovered ? root.th.rowHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 16; color: root.th.onFill(clearButton, root.th.textStrong) }
            HoverHandler { id: clearHover; cursorShape: Qt.PointingHandCursor }
            function clear() { search.text = ""; search.forceActiveFocus() }
            TapHandler { onTapped: clearButton.clear() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) clearButton.clear() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) clearButton.clear() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) clearButton.clear() }
            Accessible.onPressAction: clearButton.clear()
            Ring { th: root.th }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Clear search")
        }
        // Teams' focus line.
        Rectangle { visible: search.activeFocus; anchors.bottom: parent.bottom; width: parent.width; height: 2; radius: 1; color: root.th.brand }
    }

    Flickable {
        id: body
        anchors { top: searchBox.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: footer.top }
        contentHeight: content.height + 16
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}
        Column {
            id: content
            width: body.width
            spacing: 0
            // The meeting's apps.
            Grid {
                id: appGrid
                visible: !root.query && root.recentApps.length > 0
                x: 16; columns: 3; columnSpacing: 0; rowSpacing: 8
                topPadding: 16; bottomPadding: 8
                // keyboard-group: roving.mjs's gridStep: the arrows, Home and End move, Enter and Space open.
                activeFocusOnTab: true
                /// The tile the arrows left: back in, the focus is on it.
                property int at: 0
                function goTo(i) { at = i; tiles.itemAt(i).forceActiveFocus(Qt.TabFocusReason) }
                onActiveFocusChanged: if (activeFocus) goTo(Math.min(at, tiles.count - 1))
                Keys.onPressed: e => {
                    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
                    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
                        e.accepted = true
                        if (KeyPress.acts(e)) tiles.itemAt(at).Accessible.pressAction()
                        return
                    }
                    const to = Roving.gridStep(e.key, at, tiles.count, columns)
                    if (to < 0) return
                    e.accepted = true
                    goTo(to)
                }
                Repeater {
                    id: tiles
                    property int lostAt: -1
                    property string lostId: ""
                    onItemRemoved: (i, it) => root.lose(tiles, i, it)
                    onModelChanged: root.find(tiles)
                    model: root.showAll ? root.recentApps : root.recentApps.slice(0, 9)
                    onItemAdded: (i, it) => {
                        it.th = root.th
                        it.cellWidth = Qt.binding(() => (content.width - 32) / 3)
                        it.opened.connect(() => root.openRecent(it.modelData))
                    }
                    Item {
                        id: tile
                        required property var modelData
                        required property int index
                        property var th
                        property real cellWidth
                        signal opened()
                        width: tile.cellWidth; height: 96
                        Rectangle { id: tileFill; anchors.fill: parent; radius: 4; color: tileHover.hovered ? tile.th.rowHover : "transparent" }
                        // Teams desktop 26334: the 52 px icon itself, in the
                        // app squircle (border-radius 50%, corner-shape
                        // superellipse(2)), on no tile of its own.
                        AppIcon { x: (parent.width - 52) / 2; y: 6; width: 52; height: 52; source: tile.modelData.icon || "" }
                        Text {
                            y: 64; width: parent.width - 8; x: 4
                            horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; maximumLineCount: 2; wrapMode: Text.Wrap
                            textFormat: Text.PlainText; text: tile.modelData.name
                            font.family: tile.th.font; font.pixelSize: 12; color: tile.th.onFill(tileFill, tile.th.text)
                        }
                        HoverHandler { id: tileHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: tile.opened() }
                        onActiveFocusChanged: if (activeFocus) parent.at = index
                        Accessible.role: Accessible.Button; Accessible.name: tile.modelData.name
                        Accessible.onPressAction: tile.opened()
                        Ring { th: tile.th }
                    }
                }
            }
            Text {
                visible: !root.query && root.recentApps.length > 9
                x: 16; height: 32; verticalAlignment: Text.AlignVCenter
                text: root.showAll ? qsTr("See less") : qsTr("See all")
                font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.brand
                TapHandler { onTapped: root.showAll = !root.showAll }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.showAll = !root.showAll }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.showAll = !root.showAll }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.showAll = !root.showAll }
                Accessible.onPressAction: root.showAll = !root.showAll
                Ring { th: root.th }
                Accessible.role: Accessible.Button; Accessible.name: text
            }
            // None yet: Teams' empty state.
            Column {
                visible: !root.query && !!root.store && !root.store.loading && root.recentApps.length === 0
                width: content.width; topPadding: 32; bottomPadding: 24; spacing: 20
                Image {
                    // Teams' picture for it (light, dark and high contrast).
                    anchors.horizontalCenter: parent.horizontalCenter; width: 160; height: root.th.pick(131.2, 160, 160)
                    source: "../assets/illustrations/meeting-apps-empty-" + root.th.pick("light", "dark", "hc") + ".svg"
                    fillMode: Image.PreserveAspectFit; sourceSize: Qt.size(320, 320)
                }
                Text {
                    width: parent.width - 32; x: 16; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                    text: qsTr("Add some apps for this meeting."); textFormat: Text.PlainText
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                }
            }
            // "Add a new app" between rules.
            Item {
                visible: !root.query
                width: content.width; height: 48
                Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: (parent.width - addHead.width) / 2 - 22; height: 1; color: root.th.divider }
                Text { id: addHead; anchors.centerIn: parent; text: qsTr("Add a new app"); font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary }
                Rectangle { x: parent.width - 14 - width; anchors.verticalCenter: parent.verticalCenter; width: (parent.width - addHead.width) / 2 - 22; height: 1; color: root.th.divider }
            }
            RovingColumn {
                items: [appRows]
                activeFocusOnTab: appRows.count > 0  // focus-stop: hands the focus on at once
                Repeater {
                    id: appRows
                    property int lostAt: -1
                    property string lostId: ""
                    onItemRemoved: (i, it) => root.lose(appRows, i, it)
                    onModelChanged: root.find(appRows)
                    model: root.query ? (root.found && root.found.results ? root.found.results : []) : root.addable
                    AppRow { required property var modelData; app: modelData }
                    onItemAdded: (i, it) => {
                        it.th = root.th
                        it.rowWidth = Qt.binding(() => content.width)
                        it.details.connect(() => root.appDetails(it.app.id, ""))
                        it.permissions.connect(() => root.appDetails(it.app.id, "permissions"))
                        it.link.connect(u => root.openLink(u))
                        it.add.connect(() => root.addApp(it.app))
                    }
                }
            }
            Column {
                visible: !!root.query && !!root.found && !root.found.loading && (root.found.results || []).length === 0
                width: content.width - 32; x: 16; topPadding: 24; spacing: 4
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: qsTr("No results found"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: qsTr("Results include only apps that can be used from here. Check your spelling and spacing or try searching for another app."); font.family: root.th.font; font.pixelSize: 12; color: root.th.textSecondary }
            }
        }
    }
    // Footer.
    Item {
        id: footer
        anchors.bottom: parent.bottom; width: parent.width; height: 56
        Rectangle { width: parent.width; height: 1; color: root.th.divider }
        Rectangle {
            id: manageButton
            x: 16; anchors.verticalCenter: parent.verticalCenter; width: 32; height: 32; radius: 4
            color: manageHover.hovered ? root.th.rowHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: manageHover.hovered ? "apps-settings-20-filled" : "apps-settings-20"; size: 20; color: root.th.onFill(manageButton, root.th.textStrong) }
            HoverHandler { id: manageHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.manageApps() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.manageApps() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.manageApps() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.manageApps() }
            Accessible.onPressAction: root.manageApps()
            Ring { th: root.th }
            ToolTip.visible: manageHover.hovered || manageButton.activeFocus; ToolTip.delay: 500; ToolTip.text: qsTr("Manage apps")
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Manage apps")
        }
        Rectangle {
            id: moreButton
            x: parent.width - 16 - width; anchors.verticalCenter: parent.verticalCenter
            width: moreRow.implicitWidth + 24; height: 32; radius: 4
            color: moreHover.hovered ? root.th.rowHover : root.th.surface
            border.width: 1; border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
            Row {
                id: moreRow; anchors.centerIn: parent; spacing: 6
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "add-square-20"; size: 20; color: root.th.onFill(moreButton, root.th.textStrong) }
                Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Get more apps"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(moreButton, root.th.text) }
            }
            HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.getMoreApps() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.getMoreApps() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.getMoreApps() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.getMoreApps() }
            Accessible.onPressAction: root.getMoreApps()
            Ring { th: root.th }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Get more apps")
        }
    }

    // Fluent's keyboard outline (strokeFocus2, 2 px), round what has the
    // focus: only the keyboard gives it to a button here.
    component Ring: Rectangle {
        property var th
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        visible: parent.activeFocus
        anchors.fill: parent
        radius: 4; color: "transparent"
        border.width: 2; border.color: th ? th.focusRing(over) : "#000000"
    }
    // An app you can add: icon, name, description, rating, its links, Add.
    // (An Item round its Text: on a Text itself a TapHandler that takes the
    // press never taps, the Text ending its grab; Qt 6.10.)
    component LinkRun: Item {
        id: lr
        property string label
        property var th
        // The row it lies on, which lights up under the pointer.
        property Rectangle under
        signal picked()
        implicitWidth: lrText.implicitWidth; implicitHeight: lrText.implicitHeight
        Text { id: lrText; textFormat: Text.PlainText; text: lr.label; font.family: lr.th.font; font.pixelSize: 10; font.underline: lrHover.hovered; color: lr.th.onFill(lr.under, lr.th.text) }
        HoverHandler { id: lrHover; cursorShape: Qt.PointingHandCursor }
        // (Taking the press, so the row's own tap, its details, doesn't fire
        // as well.)
        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: lr.picked() }
        Ring { th: lr.th; anchors.margins: -1; radius: 2 }
        Accessible.role: Accessible.Link; Accessible.name: lr.label
        Accessible.onPressAction: lr.picked()
    }
    component AppRow: Item {
        id: row
        property var app
        property var th
        property real rowWidth
        signal details()
        signal add()
        signal permissions()
        signal link(string url)
        // keyboard-group: Right goes into the row, through its links to Add, Left back out; the list's column does the rest.
        Keys.onPressed: e => {
            if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier) || e.key !== Qt.Key_Left && e.key !== Qt.Key_Right) return
            const parts = [row, privacyLink, termsLink, permissionsLink, addButton].filter(p => p.visible)
            const step = (e.key === Qt.Key_Right) === (Application.layoutDirection !== Qt.RightToLeft) ? 1 : -1
            const to = parts[parts.findIndex(p => p.activeFocus) + step]
            e.accepted = true
            if (to) to.forceActiveFocus(step > 0 ? Qt.TabFocusReason : Qt.BacktabFocusReason)
        }
        Accessible.role: Accessible.Button; Accessible.name: row.app ? row.app.name : ""
        Accessible.description: row.app ? row.app.short || "" : ""
        Accessible.onPressAction: row.details()
        width: row.rowWidth; height: 90
        Rectangle { id: rowFill; anchors.fill: parent; color: rowHover.hovered ? row.th.rowHover : "transparent" }
        HoverHandler { id: rowHover }
        TapHandler { onTapped: row.details() }
        Ring { th: row.th }
        // The 36 px icon in the app squircle (Teams desktop 26334).
        AppIcon { x: 24; y: 10; width: 36; height: 36; source: row.app.icon || "" }
        Column {
            x: 72; y: 8; width: row.width - 72 - 64
            Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: row.app.name; font.family: row.th.font; font.pixelSize: 14; font.weight: Font.Bold; color: row.th.onFill(rowFill, row.th.text) }
            Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: row.app.short || ""; font.family: row.th.font; font.pixelSize: 12; color: row.th.onFill(rowFill, row.th.textSecondary) }
            Row {
                visible: (row.app.count || 0) > 0
                spacing: 4; height: 18
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "star-16-filled"; size: 12; color: row.th.onFill(rowFill, row.th.brand) }
                // Teams' "<b>4.7</b> (12 ratings)", in two plain runs.
                Row {
                    anchors.verticalCenter: parent.verticalCenter
                    Text { textFormat: Text.PlainText; text: row.app.average_text || ""; font.family: row.th.font; font.pixelSize: 12; font.weight: Font.Bold; color: row.th.onFill(rowFill, row.th.text) }
                    Text { textFormat: Text.PlainText; text: " " + (row.app.count === 1 ? qsTr("(%1 rating)") : qsTr("(%1 ratings)")).arg(row.app.count_text || ""); font.family: row.th.font; font.pixelSize: 12; color: row.th.onFill(rowFill, row.th.text) }
                }
            }
            // Teams' "Privacy | Terms of use | Permissions" under each app:
            // the app's privacy and terms pages, and its details' Permissions.
            Row {
                spacing: 4; height: 16
                LinkRun { id: privacyLink; th: row.th; under: rowFill; visible: !!row.app.privacy_url; label: qsTr("Privacy"); onPicked: row.link(row.app.privacy_url) }
                Text { visible: !!row.app.privacy_url; text: "|"; font.family: row.th.font; font.pixelSize: 10; color: row.th.onFill(rowFill, row.th.textSecondary) }
                LinkRun { id: termsLink; th: row.th; under: rowFill; visible: !!row.app.terms_url; label: qsTr("Terms of use"); onPicked: row.link(row.app.terms_url) }
                Text { visible: !!row.app.terms_url; text: "|"; font.family: row.th.font; font.pixelSize: 10; color: row.th.onFill(rowFill, row.th.textSecondary) }
                LinkRun { id: permissionsLink; th: row.th; under: rowFill; label: qsTr("Permissions"); onPicked: row.permissions() }
            }
        }
        Rectangle {
            id: addButton
            x: row.width - 22 - width; y: 12; width: Math.max(40, addLabel.implicitWidth + 16); height: 24; radius: 4
            color: addHover.hovered ? row.th.rowHover : row.th.surface
            border.width: 1; border.color: row.th.pick("#D1D1D1", "#666666", "#FFFFFF")
            Text { id: addLabel; anchors.centerIn: parent; text: qsTr("Add"); font.family: row.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: row.th.onFill(addButton, row.th.text) }
            HoverHandler { id: addHover; cursorShape: Qt.PointingHandCursor }
            // (Taking the press: Add doesn't open the details too.)
            TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: row.add() }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Add") + " " + row.app.name
            Accessible.onPressAction: row.add()
            Ring { th: row.th }
        }
    }
    function searchForTest(t) { search.text = t }
    function stateForTest() { return JSON.stringify({ recent: recentApps.map(a => a.name), apps: meetingApps.map(t => t.name), addable: addable.slice(0, 12).map(a => a.name), query: query, found: found && found.results ? found.results.slice(0, 12).map(a => a.name) : null }) }
}
