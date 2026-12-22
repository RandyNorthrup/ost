// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' Style my room ("Decorate your background", TASK-0778), as far as
// OST has built it: the pane's first view, the back row and the
// confirmation Teams asks for before it turns your video off and sends a
// frame of your camera to be decorated. Its layout follows the pane's Show
// all row until Teams' pane is measured. Generating backgrounds isn't built:
// Start does nothing, nothing leaves the PC, and the tile that opens this
// view is pinned off outside the test harness (video_effects.rs
// STYLE_MY_ROOM_BUILT). Strings are Teams 26334.1703.5459.7547's en-us
// calling_style_my_room_* ones.
import QtQuick

Column {
    id: view
    required property Theme th
    /// "Go back": to the backgrounds.
    signal back()
    /// Start: the user's confirmation. Nothing is sent before it, and,
    /// while generation isn't built, nothing after it either.
    signal start()
    width: 341.3
    spacing: 0

    Item {
        width: view.width; height: 31
        Rectangle {
            id: backFill
            objectName: "styleMyRoomBack"
            x: 3; width: 32; height: 25; radius: 4
            color: backHover.hovered ? view.th.menuHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "arrow-left-20"; size: 20; color: view.th.onFill(backFill, view.th.textStrong) }
            HoverHandler { id: backHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: view.back() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Go back to backgrounds panel", "calling:kkpk3v8y")
        }
        Text {
            objectName: "styleMyRoomTitle"
            x: 35; y: 2.5; width: view.width - 47; height: 20; verticalAlignment: Text.AlignVCenter
            text: qsTr("Decorate your background", "calling:k2y6cq3gn")
            elide: Text.ElideRight
            textFormat: Text.PlainText
            font.family: view.th.font; font.pixelSize: 14
            color: view.th.text
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
    }
    Item { width: 1; height: 8 }
    Text {
        objectName: "styleMyRoomConsent"
        x: 12.7; width: view.width - 25.4
        text: qsTr("Your meeting video would be turned off as you generate, preview and select a background effect.", "calling:kc2fagh61")
        wrapMode: Text.WordWrap
        textFormat: Text.PlainText
        font.family: view.th.font; font.pixelSize: 12
        color: view.th.text
    }
    Item { width: 1; height: 16 }
    Rectangle {
        id: startFill
        objectName: "styleMyRoomStart"
        x: 12.7; width: view.width - 25.4; height: 32; radius: 4
        color: startHover.hovered ? view.th.brandHover : view.th.brandFill
        Text {
            anchors.centerIn: parent
            text: qsTr("Start", "calling:k1wyjimzt")
            font.family: view.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: view.th.onFill(startFill, view.th.textOnBrand)
        }
        HoverHandler { id: startHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: view.start() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Start", "calling:k1wyjimzt")
    }
}
