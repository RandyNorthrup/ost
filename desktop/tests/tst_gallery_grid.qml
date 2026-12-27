// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Teams' gallery grid (GalleryGrid.qml, TASK-0782) with its component
// behaviour bound: MeetingTile delegates lay out 16:9 tiles from the
// enclosing gallery's dimensions with no unresolved names or warnings.
Item {
    id: top
    width: 900
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), avatarFor: "" }) }
    CallBackend { id: callBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
    }

    QtObject {
        id: fakeCall
        property bool tilesHighContrast: false
        property bool roomMode: false
        property bool cameraOn: false
        property bool incomingVideoOff: false
        property var videoKeys: ({})
        property var hands: []
        property string selfId: "8:orgid:me"
        property var selfEntry: ({ id: "8:orgid:me", name: "Ada", self: true })
        property int reactions: 0
        property bool meeting: true
        property bool oneOnOne: false
        property string tileMenuFor: ""
        property string tileOutlineHighContrast: "#FFFFFF"
        property var speakingIds: []
        property int mySkinTone: 0
        property string reactionWash: "transparent"
        property bool stageVisualRefresh: false
        property var pinnedIds: []
        property bool muted: false
        property bool hasAudio: true
        property bool nsiVisible: false
        property string networkStrength: "Good"
        property bool signMode: false
        property string tileHoverForTest: ""
        signal tileMenuRequested(string key)
        function isSigning(id) { return false }
        function tetheredOf(p) { return [] }
        function reactionFor(id) { return null }
        function tileBackground(id) { return [] }
        function fitted(id) { return false }
        function signingTooltip(t) { return "" }
        function handGlyph(tone) { return "\u270B" }
        function remoteStrength(p) { return "" }
        function remoteFeedback(p) { return "" }
        function showNetworkPopover(item, s, f) {}
        function leaveNetworkPopover() {}
        function signerShown(p) { return false }
        function openTileMenu(btn, p) {}
        function openTileMenuAt(item, x, y, p) {}
        function reactionSpriteUrl(name, tone, sheet) { return "" }
    }

    TestCase {
        name: "GalleryGridBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function test_renders_two_tiles_side_by_side_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/GalleryGrid.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const grid = createTemporaryObject(c, top, {
                width: 800,
                height: 450,
                call: fakeCall,
                people: [
                    { id: "8:orgid:me", name: "Ada Lovelace", self: true },
                    { id: "8:orgid:bob", name: "Bob Grace", self: false }
                ]
            })
            verify(grid)
            compare(grid.count, 2)
            compare(grid.cols, 2)
            compare(grid.rows, 1)
            compare(Math.round(grid.tileW), 400)
            compare(Math.round(grid.tileH), 225)
            // Find the two MeetingTile children and verify side-by-side layout.
            const tiles = []
            for (let i = 0; i < grid.children.length; i++) {
                const ch = grid.children[i]
                if (ch && ch.shownName !== undefined) tiles.push(ch)
            }
            compare(tiles.length, 2)
            compare(tiles[0].shownName, "Ada Lovelace")
            compare(tiles[1].shownName, "Bob Grace")
            compare(Math.round(tiles[0].x), 0)
            compare(Math.round(tiles[1].x), 400)
            compare(Math.round(tiles[0].width), 400)
            compare(Math.round(tiles[0].height), 225)
        }
    }
}
