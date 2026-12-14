// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A person's picture as SharePoint's sharing dialogs show it in Teams
// (Copy link's pictures, the people picker, Manage Access; 2026-12-08):
// their photo, else SharePoint's default instead of initials, a white
// figure on #B1B1B1 (its userphoto for someone without a photo: the head a
// 0.4 wide circle 0.15 down, the shoulders from 0.6 down).
Item {
    id: pic
    property string name
    /// Whose picture: "sp:<sign-in address>" (Backend.photoFor).
    property string photoId
    property int size: 24
    /// SharePoint's grey and the figure's white.
    property color fill: "#B1B1B1"
    property color figure: "#FFFFFF"
    /// The backend: whether the picture is known to be missing
    /// (photoAbsent) and when one lands (photoReady).
    property var source: null
    property bool absent: false
    width: size; height: size

    function check() { absent = !!source && photoId.length > 0 && source.photoAbsent(photoId, name) }
    onPhotoIdChanged: check()
    onNameChanged: check()
    onSourceChanged: check()
    Component.onCompleted: check()
    Connections {
        target: pic.source
        ignoreUnknownSignals: true
        function onPhotoReady(id) { if (id === pic.photoId) pic.check() }
    }

    Avatar { visible: !pic.absent; size: pic.size; name: pic.name; photoId: pic.photoId }
    Canvas {
        visible: pic.absent
        anchors.fill: parent
        onPaint: {
            const c = getContext("2d"), s = width
            c.reset()
            c.beginPath(); c.arc(s / 2, s / 2, s / 2, 0, 2 * Math.PI); c.closePath(); c.clip()
            c.fillStyle = pic.fill; c.fillRect(0, 0, s, s)
            c.fillStyle = pic.figure
            c.beginPath(); c.arc(s / 2, s * 0.35, s * 0.2, 0, 2 * Math.PI); c.fill()
            c.beginPath(); c.ellipse(s * 0.11, s * 0.6, s * 0.78, s * 0.64); c.fill()
        }
        onVisibleChanged: if (visible) requestPaint()
    }
}
