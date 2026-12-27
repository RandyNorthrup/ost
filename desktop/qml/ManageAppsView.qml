pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import "cell_rows.mjs" as CellRows
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Teams' "Manage your apps" (the Store header's gear; measured on winpc
// 2026-11-20, CSS px from the area right of the app bar):
// - Back (32 x 31.3, a 20 px arrow) at (12, 14.8); the entity header from
//   52: a 32 px brand tile with a white gear (radius 4) at 14.2, "Manage
//   your apps" (18/24 bold) at 92, and the "Apps" tab (14/20 semibold, a
//   brand underline) after it; a hairline under the header (61).
// - The toolbar at 73.7: "Get more apps" (outline, 140.8 x 32, a 20 px
//   plus) at 20, "Upload an app" (transparent, an 18 px upload arrow) at
//   175.8; at the right Sort (96 x 32, a 20 px sort arrow) and "Find by
//   name" (210 x 32, #FAFAFA, radius 3, a 20 px search icon at its end).
// - The list from 117.7: each app a 65 tall row with a #D1D1D1 hairline
//   above it, inset 1: a 14 px caret at 41, the 36 px round icon at 63,
//   the name (14/20 bold) at 106 and the publisher (14/16 #616161) under
//   it, and "More options" (···) at 1119.7 (View details, Copy link).
//   Expanded: "Recently used" (12/16) with its info button at 90, then
//   "Personal app" (the 20 px icon) and each team (its 24 px tile), each
//   with Remove (a 20 px bin) at the right.
// - Sort: Recently used, A-Z, Z-A (a 160 wide menu, the check 6 in).
// Upload an app opens "Upload an app" (600 wide): Submit an app to your org.
// By keyboard (TASK-0857): Back, the toolbar's buttons and Find by name are a
// Tab stop each, the apps one: Up and Down through them and an opened one's
// places, Enter or Space opening or closing an app, Right to its ··· and Left
// back, as in Teams' chat list; on a place, its Remove.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    signal back()
    signal getMoreApps()
    signal viewDetails(string appId)
    signal toast(var data)
    /// Emitted when a manageApps read succeeds, with its apps and account MRI.
    signal appsLoaded(var apps, string account)
    property string sort: "recent"
    property var apps: []
    property bool loading: false
    property string error: ""
    property var expanded: ({})
    readonly property string call: "manage:" + Math.floor(Math.random() * 1e9).toString(36)
    readonly property string query: findBox.text.trim().toLowerCase()
    readonly property var shown: apps.filter(a => !query || a.name.toLowerCase().indexOf(query) >= 0)

    /// Where an app is: personal, then its teams.
    function places(a) { return (a.personal ? [{ thread: "", name: qsTr("Personal app"), personal: true }] : []).concat(a.teams) }
    function toggle(id) { const e = Object.assign({}, root.expanded); e[id] = !e[id]; root.expanded = e }

    function load() {
        loading = true; error = ""
        Backends.appHost.storeRequest("manageApps", call, JSON.stringify({ sort: sort }))
    }
    onSortChanged: load()
    Connections {
        target: Backends.appHost
        function onStoreReply(id, json) {
            if (id === root.call) {
                const r = JSON.parse(json)
                root.loading = false
                if (r.error) root.error = r.error
                else { root.apps = r.apps; root.appsLoaded(r.apps || [], r.account || "") }
            } else if (id === root.call + ":rm") {
                const r = JSON.parse(json)
                if (r.error) root.toast({ text: qsTr("We couldn't remove the app. Please try again."), intent: "error" })
                root.load()
            }
        }
    }
    Rectangle { anchors.fill: parent; color: root.th.surface }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }

    // Header.
    Rectangle {
        id: backBtn
        x: 12; y: 14.8; width: 32; height: 31.3; radius: 4
        color: backHover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "arrow-left-20"; size: 20; color: root.th.onFill(backBtn, root.th.textStrong) }
        HoverHandler { id: backHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.back() }
        Accessible.role: Accessible.Button; Accessible.name: qsTr("Back")
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.back() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.back() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.back() }
        FocusOutline {}
        Accessible.onPressAction: root.back()
    }
    Rectangle {
        x: 52; y: 14.2; width: 32; height: 32; radius: 4; color: root.th.brandFill
        FluentIcon { anchors.centerIn: parent; name: "settings-20-filled"; size: 20; color: root.th.textOnBrand }
    }
    Text { x: 92; y: 17.2; height: 24; verticalAlignment: Text.AlignVCenter; text: qsTr("Manage your apps"); font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
    Item {
        x: 260.8; y: 2; width: 48.3; height: 56.3
        Text { anchors.centerIn: parent; text: qsTr("Apps"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
        Rectangle { anchors.bottom: parent.bottom; x: 8; width: parent.width - 16; height: 3; radius: 1.5; color: root.th.brand }
        Accessible.role: Accessible.PageTab; Accessible.name: qsTr("Apps"); Accessible.selected: true
    }
    Rectangle { y: 60.3; width: parent.width; height: root.th.tableBorder; color: root.th.divider }

    // Toolbar.
    StoreButton {
        x: 20; y: 73.7; height: 32; label: qsTr("Get more apps"); icon: "add-20"; onClicked: root.getMoreApps()
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.getMoreApps() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.getMoreApps() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.getMoreApps() }
        FocusOutline {}
        Accessible.onPressAction: root.getMoreApps()
    }
    Rectangle {
        id: uploadBtn
        x: 175.8; y: 73.7; width: uploadRow.implicitWidth + 24; height: 32; radius: 4
        color: uploadHover.hovered ? root.th.menuHover : "transparent"
        Row { id: uploadRow; anchors.centerIn: parent; spacing: 8; FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "arrow-upload-20"; size: 18; color: root.th.onFill(uploadBtn, root.th.textStrong) } Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Upload an app"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(uploadBtn, root.th.textStrong) } }
        HoverHandler { id: uploadHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: uploadDialog.open() }
        Accessible.role: Accessible.Button; Accessible.name: qsTr("Upload an app")
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) uploadDialog.open() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) uploadDialog.open() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) uploadDialog.open() }
        FocusOutline {}
        Accessible.onPressAction: uploadDialog.open()
    }
    Rectangle {
        id: sortBtn
        x: parent.width - 341; y: 73.7; width: 96; height: 32; radius: 4
        color: sortHover.hovered || sortMenu.opened ? root.th.menuHover : "transparent"
        Row { anchors.centerIn: parent; spacing: 8; FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "arrow-sort-20"; size: 20; color: root.th.onFill(sortBtn, sortMenu.opened ? root.th.brand : root.th.textStrong) } Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Sort"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(sortBtn, sortMenu.opened ? root.th.brand : root.th.textStrong) } }
        HoverHandler { id: sortHover; cursorShape: Qt.PointingHandCursor }
        function openMenu(byKeys) { sortMenu.parent = sortBtn; sortMenu.y = sortBtn.height + 2; sortMenu.open(); sortMenu.focusRing = byKeys }
        TapHandler { onTapped: sortBtn.openMenu(false) }
        Accessible.role: Accessible.Button; Accessible.name: qsTr("Sort")
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) sortBtn.openMenu(true) }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) sortBtn.openMenu(true) }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) sortBtn.openMenu(true) }
        FocusOutline {}
        Accessible.onPressAction: sortBtn.openMenu(true)
        MenuPopup {
            id: sortMenu
            readonly property var keys: ["recent", "az", "za"]
            labelInset: 26
            items: [qsTr("Recently used"), qsTr("A-Z"), qsTr("Z-A")].map((l, i) => ({ label: l, icon: sortMenu.keys[i] === root.sort ? "checkmark-16" : "" }))
            onPicked: i => root.sort = keys[i]
        }
    }
    Rectangle {
        x: parent.width - 230; y: 73.7; width: 210; height: 32; radius: 3
        color: root.th.pick("#FAFAFA", "#1F1F1F", "#000000")
        TextInput {
            id: findBox
            x: 12; width: parent.width - 44; anchors.verticalCenter: parent.verticalCenter
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true
            activeFocusOnTab: true
            Text { visible: !findBox.text; text: qsTr("Find by name"); font: findBox.font; color: root.th.textSecondary }
            Keys.onEscapePressed: text = ""
            Accessible.role: Accessible.EditableText; Accessible.name: qsTr("Find by name")
        }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: 10.7; anchors.verticalCenter: parent.verticalCenter; name: "search-20"; size: 20; color: root.th.textStrong }
    }

    // The list.
    // (A scope: it has the focus itself when the row under the keyboard goes.)
    FocusScope {
        id: tree
        x: 0; y: 117.7; width: parent.width; height: parent.height - y
        // One Tab stop (cell_rows.mjs): the apps and, under each opened one,
        // its places, as one list.
        readonly property var lines: {
            const out = []
            root.shown.forEach((a, n) => {
                out.push({ key: "app:" + a.id, app: n, place: -1 })
                if (root.expanded[a.id]) root.places(a).forEach((p, k) => out.push({ key: "in:" + a.id + ":" + p.thread, app: n, place: k }))
            })
            return out
        }
        // (An app above opened or closed by the mouse: the same row, further on.)
        onLinesChanged: { const i = lines.findIndex(l => l.key === at); if (i >= 0) atIndex = i }
        property string at: ""
        property int atIndex: 0
        property int col: 0
        readonly property int count: lines.length
        function keyOf(i) { return lines[i].key }
        function rowAt(i) {
            const l = lines[i]
            list.forceLayout()
            // (The current app stays made while it's scrolled away.)
            list.currentIndex = l.app
            if (!list.itemAtIndex(l.app)) list.positionViewAtIndex(l.app, ListView.Contain)
            const it = list.itemAtIndex(l.app) as AppEntry
            if (!it || l.place < 0) return it
            it.inner.forceLayout(); it.forceLayout(); list.forceLayout()
            return it.placeRep.itemAt(l.place)
        }
        function emptied() { findBox.forceActiveFocus(Qt.OtherFocusReason) }
        function settle() { CellRows.settled(tree, focusedItem) }
        readonly property Item focusedItem: Window.activeFocusItem
        onFocusedItemChanged: if (CellRows.unsettled(tree, focusedItem)) Qt.callLater(tree.settle)
        activeFocusOnTab: count > 0 || activeFocus
        // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
        Keys.onPressed: e => { e.accepted = CellRows.keyPressed(tree, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }

        ListView {
            id: list
            anchors.fill: parent
            // (A scope too: with no cells of its own the focus on it is on
            // none of the rows yet.)
            readonly property list<Item> cells: []
            FocusFollow { view: list }
            keyNavigationEnabled: false
            highlightFollowsCurrentItem: false
            focus: true
            clip: true; boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            model: root.shown
            Accessible.role: Accessible.Tree; Accessible.name: qsTr("Installed apps")
            delegate: AppEntry {
                id: entry
                cells: [rowItem, moreBtn]
                inner: placeRows; placeRep: places
                readonly property bool open: !!root.expanded[modelData.id]
                width: list.width - 16
                Item {
                    id: rowItem
                    width: parent.width; height: 65
                    Rectangle { x: 1; width: parent.width; height: root.th.tableBorder; color: root.th.stroke }
                    Rectangle { id: rowFill; anchors.fill: parent; anchors.leftMargin: 1; color: rowHover.hovered ? root.th.rowHover : "transparent" }
                    FluentIcon { x: 41; y: 25; name: entry.open ? "caret-down-12-filled" : "caret-right-12-filled"; size: 14; color: root.th.onFill(rowFill, root.th.textStrong) }
                    Item {
                        x: 63; y: 13.6; width: 36; height: 36
                        Rectangle { anchors.fill: parent; radius: 18; color: root.th.pick("#FAFAFA", "#292929", "#000000") }
                        Image { anchors.fill: parent; source: { Backends.core.emoticonsVersion; return Backends.core.appPicture(entry.modelData.icon || "") }
                            sourceSize: Qt.size(72, 72); fillMode: Image.PreserveAspectCrop; asynchronous: true; smooth: true }
                        RoundedCorners { anchors.fill: parent; radius: 18; background: rowHover.hovered ? root.th.rowHover : root.th.surface }
                    }
                    Text { x: 106; y: 15.6; height: 20; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: entry.modelData.name; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.Bold; color: root.th.onFill(rowFill, root.th.text) }
                    Text { x: 106; y: 35.6; height: 16; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: entry.modelData.developer; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(rowFill, root.th.textSecondary) }
                    HoverHandler { id: rowHover }
                    TapHandler { onTapped: root.toggle(entry.modelData.id) }
                    FocusOutline { over: rowFill }
                    Rectangle {
                        id: moreBtn
                        x: 1119.7 * parent.width / 1196; y: 24.6; width: 31.3; height: 16; radius: 4
                        color: moreHover.hovered ? root.th.menuHover : "transparent"
                        FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 20; color: root.th.onFill([rowFill, moreBtn], root.th.textStrong) }
                        HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: moreBtn.openMenu(false) }
                        function openMenu(byKeys) { rowMenu.parent = moreBtn; rowMenu.y = moreBtn.height + 4; rowMenu.x = moreBtn.width - 129; rowMenu.open(); rowMenu.focusRing = byKeys }
                        FocusOutline { anchors.margins: -2; over: [rowFill, moreBtn] }
                        Accessible.role: Accessible.Button; Accessible.name: qsTr("More options")
                        // (Which one's: the arrows go from one to the next.)
                        Accessible.description: entry.modelData.name
                        Accessible.onPressAction: moreBtn.openMenu(true)
                        MenuPopup {
                            id: rowMenu
                            items: [{ label: qsTr("View details"), icon: "apps-20" }].concat(entry.modelData.shared ? [] : [{ label: qsTr("Copy link"), icon: "link-20" }])
                            onPicked: i => {
                                if (i === 0) root.viewDetails(entry.modelData.id)
                                else { Backends.core.copyText(entry.modelData.link); root.toast({ text: qsTr("Link copied") }) }
                            }
                        }
                    }
                    Accessible.role: Accessible.TreeItem; Accessible.name: entry.modelData.name
                    Accessible.onPressAction: root.toggle(entry.modelData.id)
                }
                Column {
                    id: placeRows
                    visible: entry.open
                    // (Closed around the keyboard: hidden items keep the focus.)
                    onVisibleChanged: if (!visible && !entry.open && FocusWithin.within(tree.focusedItem, placeRows)) { tree.col = 0; tree.at = "app:" + entry.modelData.id; tree.focus = true; Qt.callLater(rowItem.forceActiveFocus, Qt.OtherFocusReason) }
                    width: parent.width
                    Rectangle { x: 1; width: parent.width; height: root.th.tableBorder; color: root.th.stroke }
                    Item {
                        width: parent.width; height: 52
                        Row {
                            x: 90; anchors.verticalCenter: parent.verticalCenter; spacing: 6
                            Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Recently used"); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
                            Item {
                                width: 20; height: 20
                                FluentIcon { anchors.centerIn: parent; name: "info-12"; size: 12; color: root.th.textStrong }
                                HoverHandler { id: infoHover }
                                ToolTip.visible: infoHover.hovered; ToolTip.delay: 300
                                ToolTip.text: qsTr("Shows where the app was recently used, except for chats and meetings.")
                            }
                        }
                    }
                    Repeater {
                        id: places
                        model: root.places(entry.modelData)
                        Item {
                            id: place
                            required property var modelData
                            readonly property list<Item> cells: [rmBtn]
                            width: entry.width; height: 49.3
                            Avatar {
                                visible: !place.modelData.personal
                                x: 90; anchors.verticalCenter: parent.verticalCenter; size: 24; square: true
                                name: place.modelData.name
                                initialsText: place.modelData.name.split(/\s+/).filter(w => w).slice(0, 2).map(w => w[0]).join("").toUpperCase()
                            }
                            Image { visible: !!place.modelData.personal; x: 90; anchors.verticalCenter: parent.verticalCenter; width: 20; height: 20; source: { Backends.core.emoticonsVersion; return Backends.core.appPicture(entry.modelData.icon || "") }
                                asynchronous: true; sourceSize: Qt.size(40, 40); smooth: true }
                            Text { x: place.modelData.personal ? 118 : 122; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: place.modelData.name; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                            Rectangle {
                                id: rmBtn
                                x: parent.width - 52.3; anchors.verticalCenter: parent.verticalCenter; width: 21.3; height: 21.3; radius: 4
                                color: rmHover.hovered ? root.th.menuHover : "transparent"
                                FluentIcon { anchors.centerIn: parent; name: "delete-20"; size: 20; color: root.th.onFill(rmBtn, root.th.textStrong) }
                                HoverHandler { id: rmHover; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: removeDialog.start(entry.modelData, place.modelData) }
                                FocusOutline { anchors.margins: -2 }
                                Accessible.role: Accessible.Button; Accessible.name: qsTr("Remove")
                                Accessible.description: place.modelData.name
                                Accessible.onPressAction: removeDialog.start(entry.modelData, place.modelData)
                            }
                        }
                    }
                }
            }
        }
    }
    Text {
        visible: root.loading && root.apps.length === 0
        x: 20; y: 140; text: qsTr("Loading…"); font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary
    }
    Text {
        visible: !!root.error
        x: 20; y: 140; textFormat: Text.PlainText; text: root.error; font.family: root.th.font; font.pixelSize: 14; color: root.th.redForeground3
    }

    // An app's rows, as the tree's arrows find them.
    component AppEntry: Column {
        required property var modelData
        property list<Item> cells
        /// Its places, and what lays them out.
        property Repeater placeRep: null
        property Column inner: null
    }

    // Remove: Teams asks first.
    ConfirmDialog {
        id: removeDialog
        property var app: null
        property var place: null
        function start(a, p) {
            app = a; place = p
            title = qsTr("Remove %1?").arg(a.name)
            body = qsTr("Are you sure you want to remove %1?").arg(a.name)
            open()
        }
        confirmText: qsTr("Remove")
        onConfirmed: Backends.appHost.storeRequest("uninstall", root.call + ":rm", JSON.stringify({ app: app.id, thread: place.thread || "" }))
    }

    // Upload an app (measured: 600 x 216.7, padding 24.7, "Upload an app"
    // 20/28 semibold, Close; one 536 x 96 card: Submit an app to your org).
    Popup {
        id: uploadDialog
        anchors.centerIn: Overlay.overlay
        modal: true; focus: true
        // (Opened again it starts over: the scope would keep the stop left.)
        onAboutToShow: contentItem.focus = true
        width: 600; height: 216.7; padding: 0
        closePolicy: Popup.CloseOnEscape
        background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
        Overlay.modal: Rectangle { color: root.th.dialogScrim }
        Text { x: 24.7; y: 24.7; height: 31.3; verticalAlignment: Text.AlignVCenter; text: qsTr("Upload an app"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
        Rectangle {
            id: upClose
            x: 543.3; y: 24.7; width: 32; height: 31.3; radius: 4
            color: upCloseHover.hovered ? root.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(upClose, root.th.textStrong) }
            HoverHandler { id: upCloseHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: uploadDialog.close() }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Close")
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) uploadDialog.close() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) uploadDialog.close() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) uploadDialog.close() }
            FocusOutline {}
            Accessible.onPressAction: uploadDialog.close()
        }
        Item {
            id: submitCard
            x: 32; y: 88; width: 536; height: 96
            FluentSurface { id: subFill; anchors.fill: parent; depth: 2; radius: 4; color: subHover.hovered ? root.th.menuHover : root.th.surface; borderColor: root.th.stroke }
            Rectangle {
                x: 20.7; y: 16; width: 64; height: 64; radius: 4; color: root.th.pick("#E8EBFA", "#2B2B40", "#000000")
                FluentIcon { anchors.centerIn: parent; name: "arrow-upload-20"; size: 40; color: root.th.brandForeground1 }
            }
            Text { x: 116.7; y: 18; height: 20; verticalAlignment: Text.AlignVCenter; text: qsTr("Submit an app to your org"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.Bold; color: root.th.onFill(subFill, root.th.text) }
            Text { x: 116.7; y: 46; width: 398.7; wrapMode: Text.Wrap; lineHeight: 16; lineHeightMode: Text.FixedHeight; text: qsTr("Submit an app to your IT admin for approval and check the status of your submissions."); font.family: root.th.font; font.pixelSize: 12; font.weight: Font.Light; color: root.th.onFill(subFill, root.th.text) }
            HoverHandler { id: subHover; cursorShape: Qt.PointingHandCursor }
            function submit() { uploadDialog.close(); root.submitApp() }
            TapHandler { onTapped: submitCard.submit() }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Submit an app to your org")
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) submitCard.submit() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) submitCard.submit() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) submitCard.submit() }
            FocusOutline {}
            Accessible.onPressAction: submitCard.submit()
        }
    }
    /// Submit an app to your org: Teams picks the app package (.zip) and
    /// hands it to your admin for approval (api::manage_apps::submit_app).
    function submitApp() { packagePicker.open() }
    FileDialog {
        id: packagePicker
        title: qsTr("Upload an app")
        nameFilters: ["*.zip"]
        onAccepted: Backends.appHost.storeRequest("submitApp", root.call + ":submit", JSON.stringify({ file: selectedFile.toString() }))
    }
    Connections {
        target: Backends.appHost
        function onStoreReply(id, json) {
            if (id !== root.call + ":submit") return
            const r = JSON.parse(json)
            root.toast(r.error ? { text: r.error, intent: "error" } : { text: qsTr("Your app was submitted to your IT admin for approval.") })
        }
    }

    function rowsForTest() { return root.shown.map(a => a.name) }
    function expandForTest(name) { const a = root.apps.find(x => x.name === name); if (!a) return false; const e = Object.assign({}, root.expanded); e[a.id] = true; root.expanded = e; return true }
    function sortMenuForTest() { sortMenu.parent = sortBtn; sortMenu.y = sortBtn.height + 2; sortMenu.open() }
    function uploadForTest() { uploadDialog.open() }
    /// Remove's dialog for that app's personal copy (as its bin would);
    /// false when it has none.
    function removeForTest(name) { const a = root.apps.find(x => x.name === name); if (!a || !a.personal) return false; removeDialog.start(a, { thread: "", personal: true }); return true }
    function confirmRemoveForTest() { if (!removeDialog.opened) return false; removeDialog.close(); removeDialog.confirmed(); return true }
    function appForTest(name) { return root.apps.find(x => x.name === name) || null }
    function closeAllForTest() { sortMenu.close(); uploadDialog.close() }
}
