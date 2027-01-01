// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic
import "key_press.mjs" as KeyPress

// Attach cloud files for a personal account (Teams free embeds OneDrive's
// consumer picker, onedrive.live.com/picker, seen on teams.live.com as OST
// Personal 1 on 2026-11-28): a dialog 76 % x 82 % of the window, white,
// radius 8; on the left (224 wide, #F5F5F5) "OneDrive" (20/28 semibold)
// over My files, Recent, Photos and Shared (36 tall rows, a 20 px glyph,
// the current one #EBEBEB with a 3 px brand bar); on the right the place's
// title (20/28 semibold), the list (Name, Modified, Modified by in My files;
// Name, Accessed in Recent) with 58 tall rows and a 32 px type glyph, and
// Attach (primary, off until a file is picked) and Cancel at the bottom.
// Folders open; files toggle their selection. The rows come from Graph
// (your OneDrive's folders, recent files, Pictures and shared files).
Popup {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    parent: Overlay.overlay
    // By keyboard (TASK-0857; the web picker's order isn't measured: reading
    // order): the places are one Tab stop with Up / Down, the folders above
    // the open one one with Left / Right, the files one with Up / Down, Home
    // and End, then Attach and Cancel; Esc closes it and the Popup gives the
    // focus back.
    modal: true; focus: true
    width: Math.round(Overlay.overlay.width * 0.76)
    height: Math.round(Overlay.overlay.height * 0.82)
    x: (Overlay.overlay.width - width) / 2
    y: (Overlay.overlay.height - height) / 2
    padding: 0
    closePolicy: Popup.CloseOnEscape
    Overlay.modal: Rectangle { color: Qt.rgba(37 / 255, 36 / 255, 36 / 255, 0.75) }
    background: Rectangle { radius: 8; color: root.th.surface; PopupStart {} }
    /// The picked files ({name, web_url, drive_id, id, kind}).
    signal attached(var files)

    property string place: "recent"
    /// The folders opened in My files: [{id, name}].
    property var path: []
    property var items: []
    property bool loading: false
    property var picked: ({})
    // The picked files themselves (from any folder visited), by id.
    readonly property var pickedItems: Object.keys(picked).map(k => picked[k])
    readonly property string tag: "ppicker-" + Math.floor(Math.random() * 1e9) + ":"
    readonly property var places: [
        { key: "myfiles", label: qsTr("My files"), icon: "folder-20" },
        { key: "recent", label: qsTr("Recent"), icon: "clock-20" },
        { key: "photos", label: qsTr("Photos", "x.odsp.fp.i:902.l"), icon: "image-20" },
        { key: "shared", label: qsTr("Shared"), icon: "people-20" }
    ]
    function go(key) { place = key; path = []; load() }
    function load() {
        loading = true
        items = []
        Backends.files.driveAction(tag + "personal_picker", "{}", JSON.stringify({ place: place, folder: path.length ? path[path.length - 1].id : "", drive: path.length ? path[path.length - 1].drive : "" }))
    }
    onOpened: { picked = ({}); go("recent"); toPlace() }
    // Tab lands on the place shown.
    onPlaceChanged: toPlace()
    function toPlace() { placeList.current = placeRepeater.itemAt(places.findIndex(p => p.key === place)) }
    // Fluent's keyboard outline (strokeFocus2, 2 px), `out` round what has
    // the focus: only the keyboard gives it to a button or a link here. A
    // `filled` button's is #1AEBFF in High contrast, where its fill is white;
    // on a selected one's #1AEBFF (`picked`) it is black.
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
    Connections {
        target: Backends.files
        function onDriveActionDone(op, result, error) {
            if (op !== root.tag + "personal_picker") return
            if (error) { root.loading = false; console.warn("personal picker:", error); return }
            const v = JSON.parse(result)
            // (Only the folder shown now: a late answer for another is dropped.)
            const here = root.path.length ? root.path[root.path.length - 1].id : ""
            if (v.place !== root.place || (v.folder || "") !== here) return
            root.loading = false
            root.items = v.items || []
        }
    }
    function tap(it) {
        if (it.is_folder) { path = path.concat([{ id: it.id, name: it.name, drive: it.drive_id || "" }]); load(); return }
        const m = Object.assign({}, picked)
        if (m[it.id]) delete m[it.id]; else m[it.id] = it
        picked = m
    }
    function attach() {
        const files = pickedItems.map(i => ({ name: i.name, web_url: i.web_url || i.id, drive_id: i.drive_id, id: i.id, kind: i.kind }))
        if (!files.length) return
        close()
        root.attached(files)
    }
    function ago(t) {
        const d = new Date(t)
        if (isNaN(d)) return ""
        const s = Math.max(0, (Date.now() - d.getTime()) / 1000)
        if (s < 60) return qsTr("Just now")
        if (s < 3600) { const n = Math.round(s / 60); return n === 1 ? qsTr("1 minute ago") : qsTr("%1 minutes ago").arg(n) }
        if (s < 86400) { const n = Math.round(s / 3600); return n === 1 ? qsTr("1 hour ago") : qsTr("%1 hours ago").arg(n) }
        const n = Math.round(s / 86400)
        return n === 1 ? qsTr("Yesterday") : n < 30 ? qsTr("%1 days ago").arg(n) : d.toLocaleDateString(Qt.locale(), Locale.ShortFormat)
    }
    function size(b) { return b < 1024 ? qsTr("%1 bytes").arg(b) : b < 1048576 ? (b / 1024).toFixed(1) + " KB" : (b / 1048576).toFixed(2) + " MB" }
    function typeIcon(it) {
        if (it.is_folder) return "ft-folder-32"
        const t = String(it.kind || "").toLowerCase()
        const k = t === "doc" || t === "docx" ? "docx" : t === "xls" || t === "xlsx" ? "xlsx" : t === "ppt" || t === "pptx" ? "pptx"
                : t === "pdf" ? "pdf" : t === "txt" ? "txt" : ["png", "jpg", "jpeg", "gif", "bmp", "webp", "heic"].indexOf(t) >= 0 ? "photo"
                : ["mp4", "mov", "avi", "mkv", "webm", "wmv", "m4v"].indexOf(t) >= 0 ? "video" : "genericfile"
        return "ft-" + k + "-32"
    }
    function stateForTest() { return { place: place, path: path.map(p => p.name), items: items.map(i => i.name), picked: pickedItems.map(i => i.name) } }
    function tapForTest(name) { const it = items.find(i => i.name === name); if (it) tap(it); return !!it }

    readonly property string placeName: (places.find(p => p.key === place) || {}).label || ""
    // Narrow (a chat window): a slimmer place list and fewer columns.
    readonly property real side: width < 700 ? 160 : 224
    // The places.
    Rectangle {
        width: root.side; height: parent.height
        topLeftRadius: 8; bottomLeftRadius: 8
        color: root.th.pick("#F5F5F5", "#292929", "#000000")
        Text { x: 24; y: 22; text: qsTr("OneDrive"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; lineHeight: 28; lineHeightMode: Text.FixedHeight; color: root.th.text }
        RovingColumn {
            id: placeList
            items: [placeRepeater]
            x: 16; y: 58; width: parent.width - 32
            spacing: 0
            Repeater {
                id: placeRepeater
                model: root.places
                Rectangle {
                    id: pl
                    required property var modelData
                    readonly property bool on: root.place === modelData.key
                    width: parent.width; height: 36; radius: 4
                    color: on ? root.th.pick("#EBEBEB", "#3D3D3D", "#1AEBFF") : plHover.hovered ? root.th.menuHover : "transparent"
                    Rectangle { visible: pl.on; x: -12; y: 8; width: 3; height: 20; radius: 1.5; color: root.th.brand }
                    FluentIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; size: 20; name: pl.modelData.icon; color: root.th.onFill(pl, pl.on ? root.th.brand : root.th.text) }
                    Text { x: 36; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: pl.modelData.label; font.family: root.th.font; font.pixelSize: 14; font.weight: pl.on ? Font.DemiBold : Font.Normal; color: root.th.onFill(pl, root.th.text) }
                    HoverHandler { id: plHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.go(pl.modelData.key) }
                    Accessible.role: Accessible.PageTab
                    Accessible.name: pl.modelData.label
                    Accessible.selected: pl.on
                    Accessible.onPressAction: root.go(pl.modelData.key)
                    Ring {}
                }
            }
        }
    }
    // The place.
    Item {
        id: listPane
        x: root.side; width: parent.width - root.side; height: parent.height
        RovingRow {
            x: 23; y: 30
            spacing: 6
            items: [crumbs]
            activeFocusOnTab: root.path.length > 0  // focus-stop: hands the focus on at once
            Repeater {
                id: crumbs
                model: root.path.length + 1
                // (A focus scope: the arrows give it the focus, its name takes it.)
                FocusScope {
                    id: crumb
                    required property int index
                    readonly property string name: index === 0 ? root.placeName : (root.path[index - 1] || {}).name || ""
                    /// The place shown: no stop, and it opens nothing.
                    readonly property bool disabled: index >= root.path.length
                    function go() {
                        if (disabled) return
                        // (The folders after it go, and it with them: the
                        // keyboard goes on in the list it opens.)
                        if (crumb.activeFocus) rows.forceActiveFocus(Qt.TabFocusReason)
                        root.path = root.path.slice(0, crumb.index)
                        root.load()
                    }
                    width: crumbRow.width; height: crumbRow.height
                    Row {
                        id: crumbRow
                        spacing: 6
                        Text {
                            visible: crumb.index > 0
                            text: ">"; font.family: root.th.font; font.pixelSize: 20; color: root.th.textSecondary
                        }
                        Text {
                            focus: true
                            textFormat: Text.PlainText
                            text: crumb.name
                            font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; lineHeight: 28; lineHeightMode: Text.FixedHeight
                            color: root.th.text
                            HoverHandler { enabled: !crumb.disabled; cursorShape: Qt.PointingHandCursor }
                            TapHandler { enabled: !crumb.disabled; onTapped: crumb.go() }
                            Accessible.role: crumb.disabled ? Accessible.Heading : Accessible.Link
                            Accessible.name: crumb.name
                            Accessible.onPressAction: crumb.go()
                            Ring { corner: 0; out: 2 }
                        }
                    }
                }
            }
        }
        readonly property bool recentCols: root.place === "recent"
        // Columns: the type glyph and name, then Modified / Accessed, then
        // Modified by while there is room.
        readonly property bool showBy: cols.width >= 480 && !recentCols
        readonly property real iconX: cols.width < 420 ? 8 : 56
        readonly property real nameX: iconX + 44
        readonly property real timeX: cols.width < 420 ? cols.width - 120 : cols.width * 0.42
        Item {
            id: cols
            x: 16; y: 96; width: parent.width - 46; height: 44
            Text { x: listPane.nameX; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Name"); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
            Text { x: listPane.timeX; anchors.verticalCenter: parent.verticalCenter; text: listPane.recentCols ? qsTr("Accessed") : qsTr("Modified"); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
            Text { visible: listPane.showBy; x: parent.width * 0.62; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Modified by"); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
            Rectangle { y: parent.height - 1; width: parent.width; height: 1; color: root.th.divider }
        }
        ListView {
            id: rows
            x: 16; y: cols.y + cols.height; width: cols.width; height: parent.height - y - 72
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: root.items
            // The list keeps the focus while a folder loads, and its current
            // row has it.
            // keyboard-group: the ListView's own Up / Down move its current row, the row takes Enter and Space.
            activeFocusOnTab: true
            highlightMoveDuration: 0
            Keys.onPressed: e => {
                if (e.key !== Qt.Key_Home && e.key !== Qt.Key_End || !count) return
                e.accepted = true
                currentIndex = e.key === Qt.Key_Home ? 0 : count - 1
            }
            Accessible.role: Accessible.List
            Accessible.name: root.placeName
            delegate: Rectangle {
                id: rw
                required property var modelData
                focus: ListView.isCurrentItem
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.tap(rw.modelData) }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.tap(rw.modelData) }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.tap(rw.modelData) }
                readonly property bool sel: !!root.picked[modelData.id]
                width: rows.width; height: 58
                color: sel ? root.th.pick("#EBEBEB", "#3D3D3D", "#1AEBFF") : rwHover.hovered ? root.th.menuHover : "transparent"
                FluentIcon { x: listPane.iconX; anchors.verticalCenter: parent.verticalCenter; size: 32; name: root.typeIcon(rw.modelData) }
                Column {
                    x: listPane.nameX; anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(60, listPane.timeX - listPane.nameX - 10)
                    Text { width: parent.width; textFormat: Text.PlainText; text: rw.modelData.name; elide: Text.ElideMiddle; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(rw, root.th.text) }
                    Text { visible: rw.modelData.size > 0 && root.place === "myfiles"; textFormat: Text.PlainText; text: root.size(rw.modelData.size); font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(rw, root.th.textSecondary) }
                }
                Text { x: listPane.timeX; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.ago(rw.modelData.time); font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(rw, root.th.text) }
                Text { visible: listPane.showBy; x: cols.width * 0.62; anchors.verticalCenter: parent.verticalCenter; width: parent.width - x - 8; elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: rw.modelData.modified_by; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(rw, root.th.text) }
                Rectangle { y: parent.height - 1; width: parent.width; height: 1; color: root.th.divider }
                HoverHandler { id: rwHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.tap(rw.modelData) }
                Accessible.role: Accessible.Row
                Accessible.name: rw.modelData.name
                Accessible.selected: rw.sel
                Accessible.onPressAction: root.tap(rw.modelData)
                Ring { corner: 0 }
            }
        }
        Text {
            visible: !root.loading && root.items.length === 0
            anchors.centerIn: rows
            text: qsTr("This folder is empty")
            font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary
        }
        BusyIndicator { anchors.centerIn: rows; running: root.loading; visible: running }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 24
            anchors.bottom: parent.bottom; anchors.bottomMargin: 22
            spacing: 8
            Rectangle {
                id: attachButton
                readonly property bool ok: root.pickedItems.length > 0
                width: 80; height: 32; radius: 4
                color: !ok ? root.th.pick("#F0F0F0", "#3D3D3D", "#000000") : atHover.hovered ? root.th.brandHover : root.th.brandFill
                Text { anchors.centerIn: parent; text: qsTr("Attach"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: parent.ok ? root.th.textOnBrand : root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F") }
                HoverHandler { id: atHover; enabled: parent.ok; cursorShape: Qt.PointingHandCursor }
                TapHandler { enabled: parent.ok; onTapped: root.attach() }
                activeFocusOnTab: ok || activeFocus
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) if (attachButton.ok) root.attach() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) if (attachButton.ok) root.attach() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) if (attachButton.ok) root.attach() }
                Accessible.onPressAction: if (attachButton.ok) root.attach()
                Ring {}
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Attach")
            }
            Rectangle {
                id: cancelButton
                width: 80; height: 32; radius: 4
                color: cnHover.hovered ? root.th.menuHover : root.th.surface
                border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
                Text { anchors.centerIn: parent; text: qsTr("Cancel"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(cancelButton, root.th.text) }
                HoverHandler { id: cnHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.close() }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.close() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.close() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.close() }
                Accessible.onPressAction: root.close()
                Ring {}
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Cancel")
            }
        }
    }
}
