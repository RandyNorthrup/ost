// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// Teams' chat details pane, "In this chat" (chat-info-pane; Teams web
// 26110100726, OST Test 3, measured 2026-12-09), on the right where Find in
// chat goes (the two share the place):
// - Teams' end slot wide (pane.th.endSlotWidth: 360, 420 from a 1440 window,
//   480 from 1680, 600 from 1920; Teams desktop at 1386 and web swept
//   2026-12-09) with a 1 px NeutralStroke2 line on its left; the header
//   (60): "In this chat" (14/600) at (21, 20), Find in chat (32, Search)
//   84 and Close (32, Dismiss) 52 from the end, 14 down, NeutralForeground2;
// - sections from 75, each a 20 px header button (a 12 px chevron at 7,
//   the label 12 px NeutralForeground2 at 21) that folds it:
//   - People (N) in a group chat: their 32 px pictures with presence, 40
//     apart from (21, 28), at most 7, then "See all" (14 brand) at 64.3;
//   - Pinned: up to 10 pinned messages, newest first;
//   - Shared: the chat's files, newest first;
//   a pinned or shared row is 48 tall: a 32 px picture (the sender's, or
//   the file's type) at 21, the text (14) at 61 over "{who}, {time}" (12),
//   and More options (32) 42 from the end (Pinned: Unpin for everyone, Copy Link,
//   View in chat; Shared: Open, Copy link, Download, View in chat);
// - with nothing pinned or shared: Teams' three cards, a 64 px picture at
//   17 and its title (14/600) and text (14, NeutralForeground3) at 93, 84
//   apart: Find in chat, Pin messages, Create and share content.
Rectangle {
    id: pane
    color: pane.th.surface
    /// The window's theme (Main.qml's).
    required property Theme th
    property bool group: false
    /// The chat's people ([{mri, name, presence, me}]).
    property var members: []
    /// Pinned messages ([{id, text, sender, sender_mri, time}]), newest first.
    property var pinned: []
    /// Shared files ([{name, file_type, from, time, message_id, …}]),
    /// newest first.
    property var files: []
    signal closed()
    signal findRequested()
    signal seeAllPeople()
    signal jumpTo(string messageId)
    signal unpin(string messageId)
    signal copyMessageLink(string messageId)
    signal openFile(var file)
    signal fileAction(var file, string label)
    property var folded: ({})
    /// "pinned": Pinned's own view (the pinned banner's See all; Teams'
    /// chatpinnedmessagesdetails), with Back; "" the pane itself.
    property string view: ""
    onVisibleChanged: if (!visible) view = ""
    /// The chat it shows: another chat starts on "In this chat".
    property string chatId: ""
    onChatIdChanged: pane.view = ""
    onViewChanged: if (view) forceActiveFocus()
    Keys.onEscapePressed: e => { if (view) { view = ""; e.accepted = true } else e.accepted = false }
    function fold(key) { const f = Object.assign({}, folded); f[key] = !f[key]; folded = f }
    function stamp(iso) {
        const d = new Date(iso), now = new Date()
        if (isNaN(d.getTime())) return ""
        if (d.toDateString() === now.toDateString()) return pane.th.time(d)
        return d.getFullYear() === now.getFullYear() ? pane.th.dateNoYear(d) + " " + pane.th.time(d) : pane.th.date(d)
    }
    function fileIcon(type, name) {
        const t = String(type || String(name || "").split(".").pop()).toLowerCase()
        const kind = t === "doc" || t === "docx" ? "docx" : t === "xls" || t === "xlsx" ? "xlsx" : t === "ppt" || t === "pptx" ? "pptx"
                   : t === "pdf" ? "pdf" : t === "one" || t === "onetoc2" ? "one" : t === "loop" || t === "fluid" ? "loop"
                   : t === "txt" ? "txt" : ["png", "jpg", "jpeg", "gif", "bmp", "webp"].indexOf(t) >= 0 ? "photo" : "genericfile"
        return "ft-" + kind + "-32"
    }
    readonly property color stroke2: pane.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
    readonly property color fg2: pane.th.pick("#424242", "#D6D6D6", "#FFFFFF")
    readonly property color fg3: pane.th.pick("#616161", "#ADADAD", "#FFFFFF")
    readonly property bool empty: pinned.length === 0 && files.length === 0

    Rectangle { width: 1; height: parent.height; color: pane.stroke2 }
    // Pinned's own view (Teams web 2026-12-09): a 48 px header with a
    // NeutralStroke2 line under it, Back (32) at (13, 7.5) and "Pinned"
    // (14/600) at 45; then every pinned message, 48 px rows 52 apart from
    // 60, 393 wide from 11.
    Item {
        visible: pane.view === "pinned"
        z: 2
        anchors.fill: parent
        Rectangle { x: 1; width: parent.width - 1; height: parent.height; color: pane.th.surface }
        Rectangle { x: 1; y: 47; width: parent.width - 1; height: 1; color: pane.stroke2 }
        Rectangle {
            id: backBtn
            x: 13; y: 7.5; width: 32; height: 32; radius: 4
            color: backHover.hovered ? pane.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "chevron-left-20"; size: 20; color: pane.th.onFill(backBtn, pane.fg2) }
            HoverHandler { id: backHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: pane.view = "" }
            ToolTip.visible: backHover.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("Back")
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Back")
            Accessible.onPressAction: pane.view = ""
        }
        Text {
            x: 45; y: 13.5; height: 20; verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: qsTr("Pinned")
            font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.text
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
        Flickable {
            x: 1; y: 48; width: parent.width - 1; height: parent.height - 48
            contentHeight: 12 + 52 * pane.pinned.length + 12
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            Repeater {
                model: pane.view === "pinned" ? pane.pinned : []
                DetailRow {
                    required property var modelData
                    required property int index
                    th: pane.th; ink: pane.fg2
                    x: 10; y: 12 + 52 * index
                    width: pane.width - 27
                    title: String(modelData.text || "").replace(/\s+/g, " ")
                    sub: (modelData.sender || "") + ", " + pane.stamp(modelData.time)
                    person: modelData.sender_mri || ""
                    personName: modelData.sender || ""
                    onActivated: pane.jumpTo(modelData.id)
                    menuItems: [{ key: "unpin", label: qsTr("Unpin for everyone"), icon: "pin-off-20" }, { key: "link", label: qsTr("Copy Link"), icon: "link-20" }, { key: "view", label: qsTr("View in chat"), icon: "chat-20" }]
                    onMenuPicked: k => k === "unpin" ? pane.unpin(modelData.id) : k === "link" ? pane.copyMessageLink(modelData.id) : pane.jumpTo(modelData.id)
                }
            }
        }
    }
    // ("In this chat" is away while Pinned's view shows: nothing of it
    // under that view takes the pointer or reads out.)
    Text {
        visible: pane.view === ""
        x: 21; y: 20; height: 20; verticalAlignment: Text.AlignVCenter
        text: qsTr("In this chat")
        font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.text
        Accessible.role: Accessible.Heading
        Accessible.name: text
    }
    Repeater {
        model: [{ key: "find", x: pane.width - 84, icon: "search-20", label: qsTr("Find in chat") }, { key: "close", x: pane.width - 52, icon: "dismiss-20", label: qsTr("Close") }]
        Rectangle {
            id: hb
            required property var modelData
            visible: pane.view === ""
            x: modelData.x; y: 14; width: 32; height: 32; radius: 4
            color: hbHover.hovered ? pane.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: hb.modelData.icon; size: 20; color: pane.th.onFill(hb, pane.fg2) }
            HoverHandler { id: hbHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: hb.modelData.key === "find" ? pane.findRequested() : pane.closed() }
            ToolTip.visible: hbHover.hovered; ToolTip.delay: 500; ToolTip.text: modelData.label
            Accessible.role: Accessible.Button
            Accessible.name: modelData.label
            Accessible.onPressAction: hb.modelData.key === "find" ? pane.findRequested() : pane.closed()
        }
    }

    Flickable {
        id: flick
        visible: pane.view === ""
        x: 1; y: 60; width: parent.width - 1; height: parent.height - 60
        contentHeight: col.height + 24
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: flick.contentHeight > flick.height ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff }
        Column {
            id: col
            y: 15; width: parent.width
            spacing: 16
            // People (group chats).
            Item {
                visible: pane.group && pane.members.length > 0
                // (See all ends 86.3 down; the next section is 14 after it.)
                width: col.width; height: pane.folded.people ? 20 : 84.3
                SectionHead { th: pane.th; x: 6; width: pane.width - 13; folded: !!pane.folded.people; ink: pane.fg2; label: qsTr("People (%1)").arg(pane.members.length); onToggled: pane.fold("people") }
                Repeater {
                    model: pane.folded.people ? [] : pane.members.slice(0, 7)
                    Avatar {
                        required property var modelData
                        required property int index
                        x: 20 + 40 * index; y: 28; size: 32
                        name: modelData.name || ""
                        photoId: modelData.mri || ""
                        presence: modelData.presence || ""
                        Accessible.name: qsTr("Profile picture of %1.").arg(modelData.name || "")
                    }
                }
                Text {
                    id: seeAll
                    visible: !pane.folded.people
                    x: 10; y: 64.3; height: 22; leftPadding: 1; rightPadding: 1
                    verticalAlignment: Text.AlignVCenter
                    text: qsTr("See all")
                    font.family: pane.th.font; font.pixelSize: 14; font.underline: seeAllHover.hovered
                    color: pane.th.brandForeground1
                    HoverHandler { id: seeAllHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: pane.seeAllPeople() }
                    Accessible.role: Accessible.Link
                    Accessible.name: text
                    Accessible.onPressAction: pane.seeAllPeople()
                }
            }
            // Pinned messages.
            Item {
                visible: pane.pinned.length > 0
                // (Rows 48 tall, 52 apart, from 24: Teams web 2026-12-09.)
                width: col.width; height: 20 + (pane.folded.pinned ? 0 : 52 * Math.min(10, pane.pinned.length))
                SectionHead { th: pane.th; x: 6; width: pane.width - 13; folded: !!pane.folded.pinned; ink: pane.fg2; label: qsTr("Pinned"); onToggled: pane.fold("pinned") }
                Repeater {
                    model: pane.folded.pinned ? [] : pane.pinned.slice(0, 10)
                    DetailRow {
                        required property var modelData
                        required property int index
                        th: pane.th; ink: pane.fg2
                        x: 10; y: 24 + 52 * index; width: pane.width - 17
                        title: String(modelData.text || "").replace(/\s+/g, " ")
                        sub: (modelData.sender || "") + ", " + pane.stamp(modelData.time)
                        person: modelData.sender_mri || ""
                        personName: modelData.sender || ""
                        onActivated: pane.jumpTo(modelData.id)
                        menuItems: [{ key: "unpin", label: qsTr("Unpin for everyone"), icon: "pin-off-20" }, { key: "link", label: qsTr("Copy Link"), icon: "link-20" }, { key: "view", label: qsTr("View in chat"), icon: "chat-20" }]
                        onMenuPicked: k => k === "unpin" ? pane.unpin(modelData.id) : k === "link" ? pane.copyMessageLink(modelData.id) : pane.jumpTo(modelData.id)
                    }
                }
            }
            // Shared files.
            Item {
                visible: pane.files.length > 0
                width: col.width; height: 20 + (pane.folded.shared ? 0 : 52 * pane.files.length)
                SectionHead { th: pane.th; x: 6; width: pane.width - 13; folded: !!pane.folded.shared; ink: pane.fg2; label: qsTr("Shared"); onToggled: pane.fold("shared") }
                Repeater {
                    model: pane.folded.shared ? [] : pane.files
                    DetailRow {
                        required property var modelData
                        required property int index
                        th: pane.th; ink: pane.fg2
                        x: 10; y: 24 + 52 * index; width: pane.width - 17
                        title: modelData.name || ""
                        sub: (modelData.from || "") + ", " + pane.stamp(modelData.time)
                        icon: pane.fileIcon(modelData.file_type, modelData.name)
                        onActivated: pane.openFile(modelData)
                        // (Teams' first item, Open, shows its icon with no label.)
                        menuItems: [{ key: "open", label: "", aria: qsTr("Open"), icon: "document-20" }, { key: "link", label: qsTr("Copy link"), icon: "link-20" }, { key: "download", label: qsTr("Download"), icon: "arrow-download-20" }, { key: "view", label: qsTr("View in chat"), icon: "chat-20" }]
                        onMenuPicked: k => k === "open" ? pane.openFile(modelData) : k === "link" ? pane.fileAction(modelData, "Copy link")
                            : k === "download" ? pane.fileAction(modelData, "Download") : pane.jumpTo(modelData.message_id || "")
                    }
                }
            }
            // Nothing pinned or shared: Teams' three cards (93 from the
            // pane's top without People, measured on Teams 26304 2026-12-11;
            // 32 under See all with it), their text centred beside the
            // picture.
            Column {
                visible: pane.empty
                topPadding: pane.group && pane.members.length > 0 ? 16 : 18
                spacing: 20
                Repeater {
                    model: [{ pic: "chat-info-pane-search-keywords.svg", title: qsTr("Find in chat"), body: qsTr("Search for messages and content shared in the group.") },
                            { pic: "chat-info-pane-pin.svg", title: qsTr("Pin messages"), body: qsTr("Highlight messages for the group.") },
                            { pic: "chat-info-pane-document-add.svg", title: qsTr("Create and share content"), body: qsTr("Create and share content without leaving this workspace.") }]
                    Item {
                        id: card
                        required property var modelData
                        width: col.width; height: Math.max(64, cardText.height)
                        Image {
                            x: 16; y: (card.height - 64) / 2; width: 64; height: 64; sourceSize: Qt.size(128, 128)
                            source: pane.visible ? "../assets/illustrations/" + card.modelData.pic : ""
                        }
                        Column {
                            id: cardText
                            x: 92; y: (card.height - height) / 2; width: card.width - 108
                            Text {
                                width: parent.width; height: 20; verticalAlignment: Text.AlignVCenter
                                textFormat: Text.PlainText
                                text: card.modelData.title
                                font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.text
                            }
                            Text {
                                width: parent.width; wrapMode: Text.Wrap
                                lineHeight: 20; lineHeightMode: Text.FixedHeight
                                textFormat: Text.PlainText
                                text: card.modelData.body
                                font.family: pane.th.font; font.pixelSize: 14; color: pane.fg3
                            }
                        }
                        Accessible.role: Accessible.StaticText
                        Accessible.name: modelData.title + ". " + modelData.body
                    }
                }
            }
        }
    }

    // A section's header: the chevron and its label, folding the section.
    component SectionHead: Item {
        id: sh
        required property Theme th
        property string label
        property bool folded
        property color ink
        signal toggled()
        height: 20
        FluentIcon { x: 0; y: 4; name: sh.folded ? "chevron-right-12" : "chevron-down-12"; size: 12; color: sh.ink }
        Text {
            x: 14; height: 20; verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: sh.label
            font.family: sh.th.font; font.pixelSize: 12; color: sh.ink
        }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: sh.toggled() }
        Accessible.role: Accessible.Button
        Accessible.name: sh.label
        Accessible.onPressAction: sh.toggled()
    }
    // A pinned message's or a file's row.
    component DetailRow: Rectangle {
        id: dr
        required property Theme th
        property color ink
        property string title
        property string sub
        property string icon: ""
        property string person: ""
        property string personName: ""
        property var menuItems: []
        signal activated()
        signal menuPicked(string key)
        height: 48; radius: 4
        color: drHover.hovered ? dr.th.menuHover : "transparent"
        Avatar { visible: !dr.icon; x: 11; y: 8; size: 32; name: dr.personName; photoId: dr.person }
        FluentIcon { visible: !!dr.icon; x: 11; y: 8; name: dr.icon; size: 32; color: dr.th.onFill(dr, dr.th.icon) }
        Text {
            x: 51; y: 6; width: dr.width - 94; height: 20; verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight; textFormat: Text.PlainText
            text: dr.title
            font.family: dr.th.font; font.pixelSize: 14; color: dr.th.onFill(dr, dr.th.textStrong)
        }
        Text {
            x: 51; y: 26; width: dr.width - 94; height: 16; verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight; textFormat: Text.PlainText
            text: dr.sub
            font.family: dr.th.font; font.pixelSize: 12; color: dr.th.onFill(dr, dr.th.textStrong)
        }
        HoverHandler { id: drHover; cursorShape: Qt.PointingHandCursor }
        // (A tap on More options is the menu's, not the row's.)
        TapHandler { onTapped: (point, button) => { const p = dr.mapToItem(drMore, point.position); if (!(drMore.visible && drMore.contains(p))) dr.activated() } }
        Rectangle {
            id: drMore
            x: dr.width - 36; y: 8; width: 32; height: 32; radius: 4
            visible: drHover.hovered || drMenu.opened || drMoreHover.hovered
            color: drMoreHover.hovered ? dr.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 20; color: dr.th.onFill(drMore, dr.ink) }
            HoverHandler { id: drMoreHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: drMenu.open() }
            Accessible.role: Accessible.ButtonMenu
            Accessible.name: qsTr("More options")
            Accessible.onPressAction: drMenu.open()
            MenuPopup {
                id: drMenu
                x: parent.width - implicitWidth; y: parent.height + 4
                items: dr.menuItems.map(m => ({ label: m.label, icon: m.icon, aria: m.aria }))
                onPicked: i => dr.menuPicked(dr.menuItems[i].key)
            }
        }
        Accessible.role: Accessible.ListItem
        Accessible.name: dr.title + ", " + dr.sub
        Accessible.onPressAction: dr.activated()
    }
}
