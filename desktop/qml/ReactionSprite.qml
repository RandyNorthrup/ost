// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "meeting_stage.mjs" as Stage

// A meeting reaction as Teams draws it (TASK-0604): the V4 3D sprite of
// its CDN (102 frames at 24 fps, a skin tone as its own sheet), at the
// sheet size nearest what's shown (twice it on a high-density screen),
// drawn `size` px square and playing from its first frame.
Item {
    id: rs
    property string name
    property int tone: 0
    property real size: 84
    /// A new reaction (even the same one again) starts over.
    property int key: 0
    onKeyChanged: sprite.restart()
    width: size; height: size
    // Teams' sheets: 42, 56, 64, 84, 112, 128, 140, 168, 224.
    readonly property int sheet: {
        const want = size * Math.max(1, Screen.devicePixelRatio)
        const sheets = [42, 56, 64, 84, 112, 128, 140, 168, 224]
        return sheets.find(s => s >= want - 0.5) || 224
    }
    /// The call window (it fetches the sheets).
    property var call
    readonly property string url: rs.call ? rs.call.reactionSpriteUrl(rs.name, rs.tone, rs.sheet) : ""
    AnimatedSprite {
        id: sprite
        anchors.fill: parent
        visible: rs.url !== ""
        source: rs.url
        frameCount: Stage.REACTION_FRAMES
        frameWidth: rs.sheet; frameHeight: rs.sheet
        frameRate: 24
        interpolate: false
        smooth: true
        running: visible
    }
    Accessible.role: Accessible.Graphic
    Accessible.name: name
}
