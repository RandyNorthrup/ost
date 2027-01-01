// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Audio recap mini player by keyboard (AudioRecapPlayer.qml, TASK-0857):
// View generated audio recaps and Close a Tab stop each; the controls one,
// Left and Right along them, once there is something to play; Like and
// Dislike one. When it can't be played any more, the keyboard goes on to the
// first button. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    // What the player calls of the window that shows it (Main.qml).
    QtObject {
        id: window
        property int opened: 0
        function openAudioRecaps() { opened++ }
    }
    Component { id: playerComponent; Ost.AudioRecapPlayer { subject: "Weekly" } }

    KeyTestCase {
        id: walk
        name: "AudioRecapPlayerKeys"
        property var player: null

        /// Shown, as the recap window shows it, while its recap is made.
        function init() {
            guard()
            window.opened = 0
            player = playerComponent.createObject(null)
            // (The keys go to the window the test case is in.)
            walk.parent = player.contentItem
            player.show()
            player.requestActivate()
            tryVerify(() => player.active)
        }
        function cleanup() { guarded(); walk.parent = top; player.close(); player.destroy() }
        /// Its audio is there: one of OST's own sounds.
        function ready() {
            player.result({ status: "COMPLETED", podcast: { fullAudioFile: { fileUrl: "https://example.com/recap.mp3" } } })
            backend.eventsReply(player.replyTag + "https://example.com/recap.mp3", JSON.stringify({ url: String(Qt.resolvedUrl("../assets/sounds/eureka.mp3")) }))
            compare(player.state_, "playing")
        }
        function speed() { return named(scene, "Playback speed")[0].Accessible.description }

        function test_tab_order_while_it_plays() {
            ready()
            tabs(["View generated audio recaps", "Close mini player", "Playback speed", "Like", "View generated audio recaps"])
            keyClick(Qt.Key_Backtab)
            on("Like")
            keyClick(Qt.Key_Backtab)
            on("Playback speed")
        }
        // Dimmed, the controls are no stop.
        function test_tab_order_while_it_is_made() {
            tabs(["View generated audio recaps", "Close mini player", "Like", "View generated audio recaps"])
        }
        function test_the_arrows_go_along_the_controls() {
            ready()
            tabs(["View generated audio recaps", "Close mini player", "Playback speed"])
            keyClick(Qt.Key_Right)
            on("Skip back 10 seconds")
            keyClick(Qt.Key_Right)
            on("Pause")
            keyClick(Qt.Key_Right)
            on("Skip forward 10 seconds")
            keyClick(Qt.Key_Right)
            on("Skip forward 10 seconds", "the last one: More options has nothing to open")
            keyClick(Qt.Key_Home)
            on("Playback speed")
            keyClick(Qt.Key_End)
            on("Skip forward 10 seconds")
            keyClick(Qt.Key_Left)
            on("Pause")
            keyClick(Qt.Key_Tab)
            on("Like", "Tab leaves the controls")
            keyClick(Qt.Key_Backtab)
            on("Pause", "and comes back to the one left")
        }
        function test_enter_and_space_press_once() {
            ready()
            tabs(["View generated audio recaps"])
            keyClick(Qt.Key_Return)
            compare(window.opened, 1)
            keyClick(Qt.Key_Space)
            compare(window.opened, 2)
            tabs(["Close mini player", "Playback speed"])
            compare(speed(), "1x")
            keyClick(Qt.Key_Return)
            compare(speed(), "1.25x")
            keyClick(Qt.Key_Space)
            compare(speed(), "1.5x")
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Space)
            compare(speed(), "1x")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            on("Pause")
            keyClick(Qt.Key_Space)
            on("Play", "paused, the keyboard still on it")
            keyClick(Qt.Key_Return)
            on("Pause")
        }
        function test_skipping() {
            ready()
            const media = Array.from(player.data).find(o => o.playbackRate !== undefined)
            tryVerify(() => media.duration > 1000 && media.seekable, 5000, "the sound is read")
            tabs(["View generated audio recaps", "Close mini player", "Playback speed"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            on("Play", "paused")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            tryVerify(() => media.position >= media.duration - 100, 2000, "10 seconds on: its end")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Left)
            on("Skip back 10 seconds")
            keyClick(Qt.Key_Return)
            tryCompare(media, "position", 0)
        }
        function test_like_and_dislike() {
            tabs(["View generated audio recaps", "Close mini player", "Like"])
            keyClick(Qt.Key_Space)
            compare(player.liked, true)
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Right)
            on("Dislike")
            keyClick(Qt.Key_Return)
            compare(player.disliked, true)
            compare(player.liked, false)
            keyClick(Qt.Key_Return)
            compare(player.disliked, false)
        }
        function test_close() {
            tabs(["View generated audio recaps", "Close mini player"])
            keyClick(Qt.Key_Return)
            tryCompare(player, "visible", false)
        }
        // What had the keyboard goes: on to the first button, which acts on
        // nothing of the recap.
        function test_an_error_takes_the_controls() {
            ready()
            tabs(["View generated audio recaps", "Close mini player", "Playback speed"])
            player.result({ error: "failed" })
            on("View generated audio recaps", "the controls went")
        }
        function test_an_error_takes_like() {
            tabs(["View generated audio recaps", "Close mini player", "Like"])
            player.result({ error: "failed" })
            on("View generated audio recaps", "Like went")
            keyClick(Qt.Key_Tab)
            on("Close mini player")
            keyClick(Qt.Key_Tab)
            on("View generated audio recaps", "nothing else is left")
        }
        function test_asked_for_again() {
            ready()
            tabs(["View generated audio recaps", "Close mini player", "Playback speed"])
            player.state_ = "generating"
            on("View generated audio recaps", "the controls are off")
            tabs(["Close mini player", "Like"])
        }
    }
}
