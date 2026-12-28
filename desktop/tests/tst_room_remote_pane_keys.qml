// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Room Remote pane by keyboard (RoomRemotePane.qml, TASK-0857): Close;
// Video, Mic and Captions as one Tab stop with Left / Right; Layout and its
// list; the volume box as one stop; Disconnect room. A control the room
// doesn't offer is no stop, the room's state coming in doesn't take the focus,
// and a room that goes hands it to Close. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 500
    height: 700

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    // A Tab stop, the pane, a Tab stop.
    Component {
        id: hostC
        Item {
            width: 500; height: 700
            property alias before: beforeStop
            property alias pane: remotePane
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.RoomRemotePane {
                id: remotePane
                property var log: []
                width: 360; height: 660
                onClosed: log = log.concat(["closed"])
                onCommand: name => log = log.concat([name])
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "RoomRemotePaneKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        function room(media, layouts) {
            return { view: "remote", roomName: "Room A",
                caps: { mediaControls: media || ["toggleMute", "toggleCamera", "toggleCaptions", "volume"], stageLayoutControls: layouts || ["showVideoGallery", "showContent", "showFrontRow"], meetingControls: ["leaveMeeting"] },
                state: { toggleMute: false, toggleCamera: false, toggleCaptions: false, stageLayout: "showContent" } }
        }
        function make(remote) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.pane.remote = remote || room()
            waitForRendering(h.pane)
            // (Opened while the stop before it has the focus.)
            h.pane.visible = false
            h.before.forceActiveFocus()
            h.pane.visible = true
            return h.pane
        }
        // Closed by keys: back on what had the focus as the pane opened, not
        // on the stop that comes before the pane (in a call that may be one
        // to leave with).
        function test_closed_the_focus_is_back_on_the_opener() {
            const p = make()
            const opener = Array.from(p.parent.children).find(c => c.objectName === "after")
            p.visible = false
            opener.forceActiveFocus()
            p.visible = true
            p.parent.before.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(focusedIn(p), "in the pane")
            p.visible = false
            on("after")
        }
        function focusedIn(p) { let i = top.Window.activeFocusItem; while (i && i !== p) i = i.parent; return i === p }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }

        function test_the_stops_and_arrows() {
            const p = make()
            for (const n of ["Close", "Video off", "Layout", "volume down", "Disconnect room", "after"]) { keyClick(Qt.Key_Tab); on(n) }
            for (const n of ["Disconnect room", "volume down", "Layout", "Video off"]) { keyClick(Qt.Key_Backtab); on(n) }
            keyClick(Qt.Key_Right)
            on("Mic on")
            keyClick(Qt.Key_Return)
            compare(p.log, ["mute"])
            keyClick(Qt.Key_End)
            on("Captions off")
            keyClick(Qt.Key_Right)
            on("Captions off", "stops at the end")
            keyClick(Qt.Key_Space)
            compare(p.log, ["mute", "captionsOn"])
            tabs(2)
            keyClick(Qt.Key_Right)
            on("volume up")
            keyClick(Qt.Key_Space)
            tabs(1)
            keyClick(Qt.Key_Return)
            compare(p.log, ["mute", "captionsOn", "volumeUp", "leaveMeeting"])
        }
        function test_layout_list() {
            const p = make()
            tabs(3)
            on("Layout")
            keyClick(Qt.Key_Return)
            tryVerify(() => nameOf(focused()).indexOf("Content") === 0, 1000, "opens on the room's layout")
            on("Content selected")
            // The room's state comes in again, as it does every few seconds.
            p.remote = room()
            on("Content selected")
            keyClick(Qt.Key_Down)
            on("Front row")
            keyClick(Qt.Key_Escape)
            tryVerify(() => nameOf(focused()) === "Layout")
            compare(p.log, [])
            keyClick(Qt.Key_Space)
            tryVerify(() => nameOf(focused()) === "Content selected")
            keyClick(Qt.Key_Up)
            on("Gallery")
            keyClick(Qt.Key_Return)
            compare(p.log, ["showVideoGallery"])
            tryVerify(() => nameOf(focused()) === "Layout")
        }
        // Only the mic: Tab lands on it, the arrows find nothing else; no
        // layouts and no volume, no stops for them.
        function test_what_the_room_does_not_offer_is_no_stop() {
            const p = make(room(["toggleMute"], []))
            tabs(2)
            on("Mic on")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Home)
            on("Mic on")
            keyClick(Qt.Key_Tab)
            on("Disconnect room")
            keyClick(Qt.Key_Backtab)
            on("Mic on")
            // Taken away under the focus: Enter does nothing, Tab goes on.
            p.remote = room([], [])
            keyClick(Qt.Key_Return)
            compare(p.log, [])
            keyClick(Qt.Key_Tab)
            on("Disconnect room")
        }
        // The same with Shift+Tab: back to what comes before the row, not
        // onto the row itself, which has no control to hand the focus to.
        function test_taken_away_under_the_focus_shift_tab_goes_back() {
            const p = make()
            tabs(2)
            on("Video off")
            p.remote = room(["volume"], [])
            on("Video off")
            keyClick(Qt.Key_Backtab)
            on("Close")
            keyClick(Qt.Key_Tab)
            on("volume down")
            p.remote = room([], [])
            on("volume down")
            keyClick(Qt.Key_Backtab)
            on("Close")
            // Offered again, they are stops again.
            p.remote = room()
            keyClick(Qt.Key_Tab)
            on("Video off")
        }
        function test_a_room_that_goes_hands_the_focus_to_close() {
            const p = make()
            tabs(5)
            on("Disconnect room")
            p.remote = { view: "loading" }
            on("Close")
            keyClick(Qt.Key_Return)
            compare(p.log, ["closed"])
            p.visible = false
            on("before")
        }
        // A click on the glyph or on the label acts once, between them not
        // at all, as before.
        function test_keys_and_clicks_on_a_control() {
            const p = make()
            tabs(2)
            keyClick(Qt.Key_Return)
            compare(p.log, ["cameraOn"])
            const v = focused()
            mouseClick(v, 48, 15)
            compare(p.log.length, 2)
            mouseClick(v, 48, 60)
            compare(p.log.length, 3)
            mouseClick(v, 48, 40)
            compare(p.log.length, 3)
        }
    }
}
