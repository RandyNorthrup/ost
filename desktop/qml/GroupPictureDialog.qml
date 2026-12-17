// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs

// Teams' group chat picture dialog (Change profile picture: the group
// chat header's picture, Teams web 26110100726, measured 2026-12-09):
// 600 x 600, radius 8; the picked picture (120 px circle) at (240, 29) and
// Close (32) at (543, 29); a line under it; then the choices, 66 px buttons
// 82 apart from (60, 200), six to a row (scrolling): the chat's current
// picture first, then Teams' 35 preset pictures (56 px in their button,
// the picked one ringed in brand); at the bottom Upload (25, 539, a picture
// from this device, up to 4 MB), Emoji (89, 539: Teams' emoticons, saved
// as its 100 px picture on #F0F0F0) and Save (64 x 32 at (511, 549), off until
// another picture is picked). Saving sets the chat's picture for everyone
// (chatBackend.setGroupPicture), and the chat shows "{name} changed the
// group profile picture.".
Popup {
    id: dlg
    /// The window's theme, its app and chat backends (Main.qml's, given by
    /// the conversation).
    required property Theme th
    required property var app
    required property var chats
    /// A message for the window's toast (its creator shows it).
    signal toast(var data)
    property string chatId: ""
    property string chatName: ""
    /// "" (the current picture), a preset's name, or "file:{path}".
    property string picked: ""
    property bool saving: false
    parent: Overlay.overlay
    modal: true; focus: true
    width: 600; height: 600; padding: 0
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: dlg.th.surface }
    Overlay.modal: Rectangle { color: dlg.th.hc("#66000000", "#80000000") }
    readonly property var presets: ["Beetle", "Unicorn", "Dog face", "Thinking face", "Globe showing Europe-Africa", "Teamwork",
        "Nurture growth", "Fostering innovation", "Holding magic", "Partnership", "Hands forming heart shape", "Screaming megaphone",
        "Multitasking octopus", "Buoy the beach guard", "Magic bunny", "Research", "Things gone wrong", "Camera", "Calendar",
        "Rocket", "Cup", "Notification", "Boombox", "Heart", "Reel", "Balloon", "Web browser", "Instrument", "Video",
        "Bonding", "Solidarity", "Health", "Growth", "Rejuvenation", "Celebration"]
    function presetUrl(name) {
        return "https://teams.public.onecdn.static.microsoft/evergreen-assets/illustrations/tfw/groupchatavatar/120/"
            + name.split(/[ -]/).map(w => w.charAt(0).toUpperCase() + w.slice(1)).join("") + ".png"
    }
    function start(id, name) { chatId = id; chatName = name; picked = ""; saving = false; emojiPage = false; emojiTab = 0; uploaded = ""; uploadNote = false; hasCustom = dlg.chats.hasGroupPicture(id); open() }
    /// A picture from this device, offered first once picked; and whether
    /// the chat has a picture of its own (then its members' merged picture
    /// is offered after it, to go back to).
    property string uploaded: ""
    property bool uploadNote: false
    property bool hasCustom: false
    readonly property var choices: (uploaded ? ["file:" + uploaded] : []).concat([""]).concat(hasCustom ? ["default"] : []).concat(presets)
    /// Remote pictures come through the engine's checked fetch
    /// (dlg.app.picture: a cache file once it's in); this changes when one
    /// lands, so the bindings read again.
    readonly property int pictures: dlg.app.emoticonsVersion
    function emojiUrl(id) { return "https://statics.teams.cdn.office.net/evergreen-assets/personal-expressions/v2/assets/emoticons/" + id + "/default/100_f.png" }
    function pickedSource() { return picked.startsWith("file:") ? "file://" + picked.slice(5) : picked.startsWith("emoji:") ? emojiUrl(picked.slice(6)) : picked && picked !== "default" ? presetUrl(picked) : "" }
    /// The Emoji page (Teams: "Emoji", Teams' emoticons by category, Back).
    property bool emojiPage: false
    Connections {
        target: dlg.chats
        function onGroupPictureSaved(chat, error) {
            if (chat !== dlg.chatId || !dlg.saving) return
            dlg.saving = false
            if (error) dlg.toast({ text: qsTr("Couldn't change the picture. Try again."), intent: "error" })
            else dlg.close()
        }
    }
    // The picked picture.
    Item {
        x: 240; y: 29; width: 120; height: 120
        Avatar {
            visible: !dlg.picked
            anchors.fill: parent; size: 120
            name: dlg.chatName; group: true
            photoId: dlg.chatId ? "chat:" + dlg.chatId : ""
        }
        // Reset to default: the members' merged picture (Avatar asks for
        // it by its id).
        Avatar {
            visible: dlg.picked === "default"
            anchors.fill: parent; size: 120
            name: dlg.chatName; group: true
            photoId: dlg.chatId ? "chatmembers:" + dlg.chatId : ""
        }
        // A picture of your own, cut to the circle as the chat's. (No name
        // or id: Avatar would replace the picture when those change.)
        Avatar {
            visible: dlg.picked.startsWith("file:")
            anchors.fill: parent; size: 120
            photo: visible ? "file://" + dlg.picked.slice(5) : ""
        }
        // A preset: Teams' round picture, through the engine's checked fetch.
        Image {
            visible: !!dlg.picked && dlg.picked !== "default" && !dlg.picked.startsWith("file:") && !dlg.picked.startsWith("emoji:")
            anchors.fill: parent
            sourceSize: Qt.size(120, 120)
            source: visible && dlg.pictures >= 0 ? dlg.app.picture(dlg.presetUrl(dlg.picked)) : ""
        }
        // An emoticon: Teams' 100 px picture filling the 120 px circle on
        // #F0F0F0 (saved with imageBgColor 0xF0F0F0).
        Rectangle {
            visible: dlg.picked.startsWith("emoji:")
            anchors.fill: parent; radius: 60
            color: "#F0F0F0"
            // (Teams' emoticon through the engine's checked fetch.)
            Image { anchors.fill: parent; sourceSize: Qt.size(120, 120); source: parent.visible && dlg.pictures >= 0 ? dlg.app.picture(dlg.pickedSource()) : "" }
        }
        Accessible.role: Accessible.Graphic
        Accessible.name: qsTr("Current group chat avatar")
    }
    Rectangle {
        id: hcClose
        x: 543; y: 29; width: 32; height: 32; radius: 4
        color: closeHover.hovered ? dlg.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: dlg.th.onFill(hcClose, dlg.th.textStrong) }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: dlg.close() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Close")
        Accessible.onPressAction: dlg.close()
    }
    Text {
        visible: dlg.emojiPage
        x: 25; y: 29; height: 28; verticalAlignment: Text.AlignVCenter
        text: qsTr("Emoji")
        font.family: dlg.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: dlg.th.textStrong
        Accessible.role: Accessible.Heading
        Accessible.name: text
    }
    Rectangle { visible: !dlg.emojiPage; x: 24; y: 175; width: 552; height: 1; color: dlg.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF") }
    // The Emoji page (Teams web 2026-12-09): the category tabs (57.1 x 52,
    // the icon 20 in brand once picked over a 3 px brand line 12 in) from
    // (41, 175), then one category: its name (14/600) at (41, 250) over 48 px
    // buttons 62.5 apart, eight a row, the 40 px emoticon in each, scrolling
    // in 546 x 276 from (25, 249).
    property int emojiTab: 0
    readonly property var emojiCats: {
        dlg.app.emoticonsVersion
        const t = dlg.emojiPage && dlg.opened ? dlg.app.emoticonCatalogJson() : ""
        return t ? JSON.parse(t) : []
    }
    Row {
        visible: dlg.emojiPage
        x: 41; y: 175
        Repeater {
            model: dlg.emojiCats
            Rectangle {
                id: et
                required property var modelData
                required property int index
                readonly property bool selected: dlg.emojiTab === index
                width: 57.1; height: 52; radius: 4
                color: etHover.hovered ? dlg.th.menuHover : "transparent"
                EmojiPanel.CategoryIcon {
                    anchors.centerIn: parent
                    categoryId: et.modelData.id
                    color: et.selected || etHover.hovered ? dlg.th.brand : dlg.th.textStrong
                }
                Rectangle {
                    visible: et.selected
                    x: 12; y: parent.height - 3; width: parent.width - 24; height: 3; radius: 1.5
                    color: dlg.th.brand
                }
                HoverHandler { id: etHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { dlg.emojiTab = et.index; emojiGrid.contentY = 0 } }
                ToolTip.visible: etHover.hovered; ToolTip.delay: 500; ToolTip.text: modelData.title
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.title
                Accessible.selected: selected
                Accessible.onPressAction: { dlg.emojiTab = et.index; emojiGrid.contentY = 0 }
            }
        }
    }
    Flickable {
        id: emojiGrid
        visible: dlg.emojiPage
        x: 25; y: 249; width: 546; height: 276
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        readonly property var cat: dlg.emojiCats[dlg.emojiTab] || null
        contentHeight: 27 + 48 * Math.ceil((cat ? cat.emoticons.length : 0) / 8)
        ScrollBar.vertical: ScrollBar {}
        Text {
            x: 16; y: 1; height: 20; verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: emojiGrid.cat ? emojiGrid.cat.title : ""
            font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: dlg.th.textStrong
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
        Repeater {
            model: emojiGrid.cat ? emojiGrid.cat.emoticons : []
            Rectangle {
                id: ec
                required property var modelData
                required property int index
                readonly property bool chosen: dlg.picked === "emoji:" + modelData.id
                x: 16 + 62.5 * (index % 8); y: 27 + 48 * Math.floor(index / 8)
                width: 48; height: 48; radius: 24
                color: ecHover.hovered ? dlg.th.menuHover : "transparent"
                border.color: chosen ? dlg.th.brand : "transparent"; border.width: 2
                Emoticon { x: 4; y: 4; key: ec.modelData.id; named: "medium-large"; size: 40 }
                HoverHandler { id: ecHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: dlg.picked = "emoji:" + ec.modelData.id }
                ToolTip.visible: ecHover.hovered; ToolTip.delay: 300; ToolTip.text: modelData.description
                Accessible.role: Accessible.Button
                Accessible.name: modelData.description
                Accessible.onPressAction: dlg.picked = "emoji:" + ec.modelData.id
            }
        }
    }
    // Back to the pictures.
    Item {
        visible: dlg.emojiPage
        // (Teams: a 96 x 32 subtle button at (1, 549), ChevronLeft 20 at 18,
        // "Back" 14/600 NeutralForeground2.)
        x: 1; y: 549; width: 96; height: 32
        FluentIcon { x: 18; anchors.verticalCenter: parent.verticalCenter; name: "chevron-left-20"; size: 20; color: dlg.th.pick("#424242", "#D6D6D6", "#FFFFFF") }
        Text { x: 44; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Back"); font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: dlg.th.pick("#424242", "#D6D6D6", "#FFFFFF") }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: dlg.emojiPage = false }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Back")
        Accessible.onPressAction: dlg.emojiPage = false
    }
    Flickable {
        id: grid
        visible: !dlg.emojiPage
        x: 0; y: 190; width: parent.width; height: 335
        contentHeight: 10 + 82 * Math.ceil(dlg.choices.length / 6)
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        Repeater {
            model: dlg.choices
            Rectangle {
                id: choice
                required property string modelData
                required property int index
                readonly property bool on: dlg.picked === modelData
                x: 60 + 82 * (index % 6); y: 10 + 82 * Math.floor(index / 6)
                width: 66; height: 66; radius: 33
                color: "transparent"
                border.width: on ? 2 : 0; border.color: dlg.th.brand
                readonly property bool own: choice.modelData.startsWith("file:")
                // The chat's picture and the members' merged one ("Reset
                // to default"), which Avatar asks for by id.
                Avatar {
                    visible: !choice.modelData || choice.modelData === "default"
                    x: 5; y: 5; size: 56
                    name: dlg.chatName; group: true
                    photoId: !dlg.chatId ? "" : choice.modelData === "default" ? "chatmembers:" + dlg.chatId : "chat:" + dlg.chatId
                }
                // An uploaded picture (no name or id, so nothing replaces it).
                Avatar {
                    visible: choice.own
                    x: 5; y: 5; size: 56
                    photo: choice.own ? "file://" + choice.modelData.slice(5) : ""
                }
                Image {
                    visible: !!choice.modelData && choice.modelData !== "default" && !choice.own
                    x: 5; y: 5; width: 56; height: 56
                    sourceSize: Qt.size(120, 120)
                    source: visible && dlg.opened && dlg.pictures >= 0 ? dlg.app.picture(dlg.presetUrl(choice.modelData)) : ""
                    asynchronous: true
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: dlg.picked = choice.modelData }
                Accessible.role: Accessible.RadioButton
                Accessible.checked: choice.on
                Accessible.name: !choice.modelData ? qsTr("Selected current custom profile image") : choice.modelData === "default" ? qsTr("Reset to default") : choice.own ? qsTr("Uploaded picture") : choice.modelData
                Accessible.onPressAction: dlg.picked = choice.modelData
            }
        }
    }
    // Emoji (Teams' emoticons).
    Item {
        visible: !dlg.emojiPage
        x: 89; y: 539; width: 66; height: 52
        FluentIcon { anchors.horizontalCenter: parent.horizontalCenter; y: 6; name: "emoji-20"; size: 20; color: dlg.th.textStrong }
        Text { anchors.horizontalCenter: parent.horizontalCenter; y: 28; text: qsTr("Emoji"); font.family: dlg.th.font; font.pixelSize: 12; color: dlg.th.textStrong }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: dlg.emojiPage = true }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Select emoji for group profile picture")
        Accessible.onPressAction: dlg.emojiPage = true
    }
    // Upload a picture from this device.
    Item {
        id: uploadBtn
        visible: !dlg.emojiPage
        x: 25; y: 539; width: 64; height: 52
        FluentIcon { anchors.horizontalCenter: parent.horizontalCenter; y: 6; name: "arrow-upload-20"; size: 20; color: dlg.th.textStrong }
        Text { anchors.horizontalCenter: parent.horizontalCenter; y: 28; text: qsTr("Upload"); font.family: dlg.th.font; font.pixelSize: 12; color: dlg.th.textStrong }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: uploadDialog.open() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Upload a picture from your computer. To get the best result, choose an image that's at least 1600 by 1600 px. Max size 4 MB.")
        Accessible.onPressAction: uploadDialog.open()
    }
    FileDialog {
        id: uploadDialog
        title: qsTr("Upload")
        nameFilters: [qsTr("Images") + " (*.png *.jpg *.jpeg *.gif *.bmp)"]
        onAccepted: {
            const path = decodeURIComponent(selectedFile.toString().replace(/^file:\/\//, ""))
            if (dlg.app.fileSize(path) > 4 * 1024 * 1024) { dlg.toast({ text: qsTr("The picture is too big. Choose one up to 4 MB."), intent: "error" }); return }
            dlg.uploaded = path
            dlg.picked = "file:" + path
            dlg.uploadNote = true
        }
    }
    // Teams' success bar after an upload (578 x 40 at (11, 499.5)).
    Rectangle {
        visible: dlg.uploadNote && !dlg.emojiPage
        x: 11; y: 499.5; width: 578; height: 40; radius: 4
        color: dlg.th.pick("#F1FAF1", "#052505", "#000000")
        border.color: dlg.th.pick("#9FD89F", "#107C10", "#FFFFFF"); border.width: 1
        FluentIcon { x: 13; anchors.verticalCenter: parent.verticalCenter; name: "checkmark-circle-20-filled"; size: 20; color: dlg.th.pick("#107C10", "#54B054", "#FFFFFF") }
        Text { x: 41; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Image uploaded successfully"); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textStrong }
        Rectangle {
            x: parent.width - 37; anchors.verticalCenter: parent.verticalCenter; width: 36; height: 24; radius: 4
            color: noteX.hovered ? dlg.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "dismiss-16"; size: 16; color: dlg.th.textStrong }
            HoverHandler { id: noteX; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: dlg.uploadNote = false }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Dismiss")
        }
        Accessible.role: Accessible.AlertMessage
        Accessible.name: qsTr("Image uploaded successfully")
    }
    Rectangle {
        id: hcSave
        readonly property bool can: !!dlg.picked && !dlg.saving
        x: 511; y: 549; width: 64; height: 32; radius: 4
        color: !can ? dlg.th.pick("#F0F0F0", "#141414", "#000000") : saveHover.hovered ? dlg.th.brandHover : dlg.th.brandFill
        Text {
            anchors.centerIn: parent
            text: qsTr("Save")
            font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: dlg.th.onFill(hcSave, hcSave.can ? "white" : dlg.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F"))
        }
        HoverHandler { id: saveHover; cursorShape: hcSave.can ? Qt.PointingHandCursor : Qt.ArrowCursor }
        TapHandler { enabled: hcSave.can; onTapped: dlg.save() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Save the group chat avatar picture")
        Accessible.onPressAction: if (hcSave.can) dlg.save()
    }
    function save() {
        if (!picked || saving) return
        saving = true
        dlg.chats.setGroupPicture(chatId, picked === "default" || picked.startsWith("file:") || picked.startsWith("emoji:") ? picked : "preset:" + picked)
    }
}
