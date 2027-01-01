// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Window

// A file in a message, as Teams draws it (OST TEST 121, measured on winpc
// 2026-11-13): a 320 wide card, radius 6, a 0.67 #E0E0E0 edge and a soft
// shadow.
// - The head: 48.67 tall, #FAFAFA, a 0.67 #E0E0E0 line under it. "Main
//   actions" (238.67 x 44 at 8, 2, radius 8; white on hover) holds the
//   32 px type icon at 4, 6 and, at 44, the name (14/20 semibold) over
//   where it lives (12/16 #616161: Teams' breadcrumbs, "personal >
//   ost-test1_…"); clicking opens the file.
// - Share (32 x 31.33 at 246.67, 8.33; a 20 px #616161 glyph) opens Share
//   this file; More actions (···, the same size, radius 6) opens the menu:
//   Open in Browser, Download, Share, Copy link, Favorite / Unfavorite.
// - The preview: 318.67 x 179.33 (16:9), #F5F5F5 under the picture; a
//   file without one keeps the head alone, except in a channel post,
//   where Teams keeps the area and centres the 32 px type icon in it
//   ("Default Thumbnail Preview": a file that has been deleted or has no
//   thumbnail yet; winpc 2026-12-01, TASK-0433).
// A narrower card (a channel post's files side by side, 240) keeps the
// head's actions at its right edge (Main actions W - 81.33, Share at
// W - 72.67 and More at W - 40.67 from its edge) and a 16:9 preview,
// (W - 1.33) x 9 / 16 (measured in Teams' posts list on winpc 2026-12-01).
// `post`: a channel post's card (posts list and post view), radius 8 and
// no shadow, white under the head.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The file (a message's properties.files entry, as parse_files reads it).
    property var file: ({})
    /// The preview picture (a local file URL), or "".
    property string thumbnail: ""
    /// Hover look for tests (grabToImage has no pointer).
    property bool hoverForTest: false
    signal openRequested()
    signal shareRequested()
    signal menuRequested(Item anchor)
    /// Teams free's file chip (a personal account's chats, seen on
    /// teams.live.com 2026-11-28): 48 tall, white, radius 4, a 24 px
    /// outline document glyph 18 in, the name (14/20 semibold) at 54 and
    /// More actions (···) at the end; no place line, Share or preview.
    property bool compact: false
    /// The chip under a video's player (Teams free, 2026-11-29): 56 tall,
    /// #FAFAFA, its bottom corners rounded 6, 12 in; the video's 32 px
    /// file type icon, the name at 53.
    property bool footer: false
    /// A channel post's card: radius 8, no shadow.
    property bool post: false
    readonly property real previewHeight: (width - 1.33) * 9 / 16
    readonly property bool video: ["mp4", "mov", "avi", "mkv", "webm", "wmv", "m4v"].indexOf(String(file.file_type || "").toLowerCase()) >= 0
    readonly property bool hasPreview: !compact && thumbnail !== "" && pic.status !== Image.Error
    /// The preview's area: the picture, or a post's default one.
    readonly property bool previewArea: hasPreview || (post && !compact)
    readonly property real hair: Math.max(0.67, 1 / Screen.devicePixelRatio)
    width: 320
    height: compact ? (footer ? 56 : 48) : previewArea ? 50 + previewHeight : 50
    Accessible.role: Accessible.Grouping
    Accessible.name: file.name || ""

    function moreButtonForTest() { return compact ? chipMore : moreButton }
    function typeIcon(kind) {
        const t = String(kind || "").toLowerCase()
        const k = t === "doc" || t === "docx" ? "docx" : t === "xls" || t === "xlsx" ? "xlsx" : t === "ppt" || t === "pptx" ? "pptx"
                : t === "pdf" ? "pdf" : t === "one" || t === "onetoc2" ? "one" : t === "loop" || t === "fluid" ? "loop"
                : t === "txt" ? "txt" : ["png", "jpg", "jpeg", "gif", "bmp", "webp", "heic"].indexOf(t) >= 0 ? "photo"
                : ["mp4", "mov", "avi", "mkv", "webm", "wmv", "m4v"].indexOf(t) >= 0 ? "video" : "genericfile"
        return "ft-" + k + "-32"
    }

    FluentSurface { visible: !root.compact; anchors.fill: parent; depth: root.post ? 0 : 2; radius: root.post ? 8 : 6; color: root.th.surface }
    Rectangle {
        id: chip
        visible: root.compact
        anchors.fill: parent
        radius: root.footer ? 6 : 4
        color: chipHover.hovered || root.hoverForTest ? root.th.hc(root.th.pick("#F5F5F5", "#333333", "#000000"), root.th.hcHighlight) : root.footer ? root.th.pick("#FAFAFA", "#1F1F1F", "#000000") : root.th.surface
        border.width: root.footer ? 0 : root.hair
        border.color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
        // (The footer's top corners are square, against the player.)
        Rectangle { visible: root.footer; width: parent.width; height: 6; color: parent.color }
        FluentSurface { visible: !root.footer; z: -1; anchors.fill: parent; depth: 2; radius: 4; color: "transparent" }
        // A video: its purple play file type icon (Teams free's chips).
        FluentIcon { x: root.footer ? 12 : 18; anchors.verticalCenter: parent.verticalCenter; size: root.footer ? 32 : 24
            name: root.video ? "ft-video-32" : root.file.file_type && ["png", "jpg", "jpeg", "gif", "bmp", "webp", "heic"].indexOf(String(root.file.file_type).toLowerCase()) >= 0 ? "image-20" : "document-20"; color: root.th.onFill(chip, root.th.textSecondary) }
        Text {
            x: root.footer ? 53 : 54; anchors.verticalCenter: parent.verticalCenter
            width: parent.width - x - 44
            textFormat: Text.PlainText
            text: root.file.name || ""
            elide: Text.ElideMiddle
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            color: root.th.onFill(chip, root.th.text)
        }
        HoverHandler { id: chipHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.openRequested() }
        Accessible.role: Accessible.Link
        Accessible.name: root.file.name || ""
        Rectangle {
            id: chipMore
            x: parent.width - 40; anchors.verticalCenter: parent.verticalCenter
            width: 32; height: 32; radius: 4
            color: chipMoreHover.hovered ? root.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; size: 20; name: "more-horizontal-20"; color: root.th.onFill([chipMore, chip], chipMoreHover.hovered ? root.th.textStrong : root.th.textSecondary) }
            HoverHandler { id: chipMoreHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.menuRequested(chipMore) }
            ToolTip.visible: chipMoreHover.hovered
            ToolTip.delay: 500
            ToolTip.text: qsTr("More options")
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("More options")
        }
    }
    Rectangle {
        visible: !root.compact
        anchors.fill: parent
        radius: root.post ? 8 : 6
        color: "transparent"
        border.width: root.hair
        border.color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
        z: 3
    }
    // (A post's card clips its preview to its rounded corners, as Teams'
    // overflow: hidden; the card sits on the white post.)
    RoundedCorners { visible: root.post && root.previewArea; anchors.fill: parent; radius: 8; background: root.th.surface; z: 2 }
    Item {
        id: inner
        visible: !root.compact
        x: 0.67; y: 0.67
        width: parent.width - 1.33; height: parent.height - 1.33
        clip: true
        // The head
        Rectangle {
            id: head
            width: parent.width; height: 48.67
            color: root.th.pick("#FAFAFA", "#1F1F1F", "#000000")
            radius: root.post ? 7.33 : 5.33
            Rectangle { y: parent.height - 6; width: parent.width; height: 6; color: parent.color; visible: root.previewArea }
            Rectangle { y: parent.height - root.hair; width: parent.width; height: root.hair; color: root.th.pick("#E0E0E0", "#3D3D3D", "#000000"); visible: root.previewArea }
            Rectangle {
                id: main
                x: 8; y: 2; width: root.width - 81.33; height: 44; radius: 8
                color: mainHover.hovered || root.hoverForTest ? root.th.hc(root.th.surface, root.th.hcHighlight) : "transparent"
                FluentIcon { x: 4; y: 6; size: 32; name: root.typeIcon(root.file.file_type) }
                Column {
                    x: 44; anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 44
                    Text {
                        width: parent.width
                        textFormat: Text.PlainText
                        text: root.file.name || ""
                        elide: Text.ElideRight
                        font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        color: root.th.onFill(main, root.th.text)
                    }
                    Text {
                        visible: text !== ""
                        width: parent.width
                        textFormat: Text.PlainText
                        text: root.file.location || ""
                        elide: Text.ElideRight
                        font.family: root.th.font; font.pixelSize: 12
                        lineHeight: 16; lineHeightMode: Text.FixedHeight
                        color: root.th.onFill(main, root.th.textSecondary)
                    }
                }
                HoverHandler { id: mainHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.openRequested() }
                ToolTip.visible: mainHover.hovered
                ToolTip.delay: 500
                ToolTip.text: (root.file.name || "") + "\n" + (root.file.object_url || "")
                Accessible.role: Accessible.Link
                Accessible.name: root.file.name || ""
            }
            Row {
                x: root.width - 73.33; y: 8.33
                Rectangle {
                    width: 32; height: 31.33; radius: 4
                    color: "transparent"
                    FluentIcon { anchors.centerIn: parent; size: 20; name: "share-20"; color: shareHover.hovered ? root.th.brand : root.th.textSecondary }
                    HoverHandler { id: shareHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.shareRequested() }
                    ToolTip.visible: shareHover.hovered
                    ToolTip.delay: 500
                    ToolTip.text: qsTr("Share")
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Share")
                }
                Rectangle {
                    id: moreButton
                    width: 32; height: 31.33; radius: 6
                    color: moreHover.hovered ? root.th.menuHover : "transparent"
                    FluentIcon { anchors.centerIn: parent; size: 20; name: "more-horizontal-20"; color: root.th.onFill(moreButton, moreHover.hovered ? root.th.textStrong : root.th.textSecondary) }
                    HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.menuRequested(moreButton) }
                    ToolTip.visible: moreHover.hovered
                    ToolTip.delay: 500
                    ToolTip.text: qsTr("More actions")
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("More actions")
                }
            }
        }
        // The preview
        Rectangle {
            visible: root.previewArea
            y: 48.67; width: parent.width; height: root.previewHeight
            color: root.th.pick("#F5F5F5", "#141414", "#000000")
            FluentIcon { visible: !root.hasPreview; anchors.centerIn: parent; size: 32; name: root.typeIcon(root.file.file_type) }
            Image {
                id: pic
                anchors.fill: parent
                source: root.thumbnail
                fillMode: Image.PreserveAspectCrop
                verticalAlignment: Image.AlignTop
                asynchronous: true
                sourceSize.width: 640
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.openRequested() }
            Accessible.role: Accessible.Button
            Accessible.name: root.hasPreview ? qsTr("Thumbnail Preview") : qsTr("Default Thumbnail Preview")
        }
    }
}
