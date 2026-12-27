// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtMultimedia
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The list card, the Loop card, the video clip, Copilot's plan card, and a hero
// and an adaptive card with an action of their own, each inside something that
// takes clicks itself, as a channel post that is cut off does (a click on it
// shows the rest): each control in the card does its own thing and the post
// stays as it is (TASK-1235). No media and no web page is loaded: the clip gets
// a stand-in player, the Loop card isn't live.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: board
    width: 700
    height: 600
    /// What ran, in order.
    property var ran: []
    function did(what) { ran = ran.concat([what]) }

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ linkHref: u => u }) }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.appHost = appHostBackend
        Backends.files = filesBackend
    }

    // The cut post: ChannelPosts.qml's own handler is a plain TapHandler too.
    component Post: Item {
        width: 660; height: 560
        TapHandler { onTapped: board.did("post") }
    }
    QtObject {
        id: standInPlayer
        property int playbackState: MediaPlayer.PlayingState
        property real position: 5000
        property real duration: 60000
        property bool hasAudio: true
        property real playbackRate: 1
        property url source
        property var videoOutput
        property QtObject audioOutput: QtObject { property bool muted: false; property real volume: 1; onMutedChanged: board.did(muted ? "mute" : "unmute") }
        function play() { board.did("play") }
        function pause() { board.did("pause") }
        function stop() { board.did("stop") }
    }

    Component {
        id: listComp
        Post {
            Ost.ListCard {
                x: 20; y: 20
                content: ({ title: "Files", items: [{ type: "resultItem", title: "Plan", subtitle: "Edited today", tap: { type: "imBack", value: "item" } }],
                            buttons: [{ type: "imBack", title: "Show all", value: "button" }] })
                onImBack: b => board.did(b.value)
            }
        }
    }
    Component {
        id: heroComp
        Post {
            Ost.HeroCard {
                x: 20; y: 20
                content: ({ title: "Lunch", text: "Open the report", tap: { type: "imBack", value: "card" } })
                onImBack: b => board.did(b.value)
            }
        }
    }
    Component {
        id: planComp
        Post {
            Ost.OdslCards {
                x: 20; y: 20; width: 600
                host: QtObject { function suggestedAction(message, action) { board.did(action.kind) } }
                message: ({ id: "m1", suggested: [{ kind: "odsl", statements: [
                    { raw: "s0", command: { kind: "plan", title: "Launch plan", tasks: [{ task_id: "t1", title: "Draft the brief" }] } }] }] })
            }
        }
    }
    Component {
        id: adaptiveComp
        Post {
            Ost.AdaptiveCard {
                x: 20; y: 20
                cardWidth: 448
                content: ({ type: "AdaptiveCard", version: "1.5", selectAction: { type: "Action.Submit", data: "card" },
                            body: [{ type: "TextBlock", text: "Open the report" }] })
                onAction: a => board.did(a.data)
            }
        }
    }
    Component {
        id: loopComp
        Post {
            property alias mode: loop.mode
            Ost.LoopCard {
                id: loop
                x: 20; y: 20; width: 600
                live: false; webWarm: []
                name: "Agenda"; description: "People with the link can edit"
                componentUrl: "https://example.invalid/loop"
                onPinRequested: board.did("pin")
                onDiscardRequested: board.did("discard")
                onLinkSettingsRequested: board.did("link settings")
            }
        }
    }
    Component {
        id: clipComp
        Post {
            property alias clip: clip
            Ost.VideoClipCard {
                id: clip
                x: 20; y: 20
                videoClip: ({ id: "clip-1", duration: 60, url: "https://example.invalid/clip" })
                mediaPlayer: standInPlayer
            }
        }
    }

    NestedTapCase {
        name: "NestedTapsMediaCards"

        function named(scope, name) { return find(scope, i => i.visible && i.width > 0 && i.Accessible.name === name) }
        function init() { board.ran = []; standInPlayer.audioOutput.muted = false; board.ran = []; backend.mockCalls = [] }

        function test_a_list_card_acts_alone_data() {
            return [
                { tag: "an item", name: "Plan Edited today", ran: "item" },
                { tag: "a button", name: "Show all", ran: "button" }
            ]
        }
        function test_a_list_card_acts_alone(row) {
            const p = createTemporaryObject(listComp, board)
            waitForRendering(p)
            const c = named(p, row.name)
            verify(c, row.name)
            mouseClick(c, c.width / 2, c.height / 2)
            compare(board.ran.join(), row.ran)
            // (The post still takes a click beside the card.)
            mouseClick(p, 640, 540)
            compare(board.ran.join(), row.ran + ",post")
        }

        function test_a_cards_own_action_acts_alone_data() {
            return [{ tag: "hero card", card: heroComp }, { tag: "adaptive card", card: adaptiveComp }]
        }
        function test_a_cards_own_action_acts_alone(row) {
            const p = createTemporaryObject(row.card, board)
            waitForRendering(p)
            const text = find(p, i => i.visible && i.width > 0 && String(i.text || "").indexOf("Open the report") >= 0)
            verify(text, "the card's text")
            mouseClick(text, 8, text.height / 2)
            compare(board.ran.join(), "card")
        }

        function test_a_plan_cards_button_acts_alone() {
            const p = createTemporaryObject(planComp, board)
            waitForRendering(p)
            const c = named(p, "Ask for changes")
            verify(c, "Ask for changes")
            mouseClick(c, c.width / 2, c.height / 2)
            compare(board.ran.join(), "botMention")
        }

        function test_a_loop_card_acts_alone_data() {
            return [
                { tag: "the page's name", mode: "embed", name: "Agenda", opens: 1, ran: "" },
                { tag: "Pin for everyone", mode: "embed", name: "Pin for everyone", opens: 0, ran: "pin" },
                { tag: "Discard", mode: "compose", name: "Discard", opens: 0, ran: "discard" },
                { tag: "the link's description", mode: "compose", name: "People with the link can edit", opens: 0, ran: "link settings" }
            ]
        }
        function test_a_loop_card_acts_alone(row) {
            const p = createTemporaryObject(loopComp, board, { mode: row.mode })
            waitForRendering(p)
            const c = named(p, row.name)
            verify(c, row.name)
            mouseClick(c, c.width / 2, c.height / 2)
            compare(board.ran.join(), row.ran)
            compare(backend.mockCalls.filter(x => x[0] === "openExternal").length, row.opens)
        }

        function test_a_clip_before_it_plays() {
            const p = createTemporaryObject(clipComp, board)
            waitForRendering(p)
            mouseMove(p.clip, 100, 40)
            const options = named(p, "Options")
            verify(options, "Options shows with the pointer on the clip")
            mouseClick(options, options.width / 2, options.height / 2)
            compare(board.ran.join(), "", "Options opens its menu only")
            keyClick(Qt.Key_Escape)
            const play = find(p, i => i.visible && String(i.Accessible.name).startsWith("Play video."))
            verify(play, "Play")
            mouseClick(play, play.width / 2, play.height / 2)
            compare(p.clip.state_, "loading")
            compare(board.ran.join(), "", "Play starts the clip only")
        }

        // The controls lie over the video, which a click pauses: a click on
        // Mute mutes and the clip goes on.
        function test_a_playing_clip() {
            const p = createTemporaryObject(clipComp, board)
            p.clip.state_ = "playback"
            waitForRendering(p)
            mouseMove(p.clip, 100, 40)
            const mute = find(p, i => i.visible && String(i.Accessible.name).startsWith("Mute"))
            verify(mute, "Mute")
            mouseClick(mute, mute.width / 2, mute.height / 2)
            compare(board.ran.join(), "mute", "Mute neither pauses the clip nor opens the post")
            board.ran = []
            mouseClick(p.clip, 100, 40)
            compare(board.ran.join(), "pause", "a click on the video pauses it, once")
        }

        function test_a_clips_shortcut_list_closes_alone_data() {
            return [{ tag: "while it plays", state: "playback" }, { tag: "the clip ended meanwhile", state: "ended" }]
        }
        function test_a_clips_shortcut_list_closes_alone(row) {
            const p = createTemporaryObject(clipComp, board)
            p.clip.state_ = "playback"
            waitForRendering(p)
            mouseClick(p.clip, 100, 40)
            keyClick(Qt.Key_G, Qt.AltModifier)
            const close = named(p, "Close keyboard shortcuts modal")
            verify(close, "the list is open")
            p.clip.state_ = row.state
            board.ran = []
            mouseClick(close, close.width / 2, close.height / 2)
            verify(!named(p, "Close keyboard shortcuts modal"), "it closed")
            compare(board.ran.join(), "", "and nothing under it ran")
        }

        function test_play_again() {
            const p = createTemporaryObject(clipComp, board)
            p.clip.state_ = "ended"
            waitForRendering(p)
            const again = named(p, "Play again")
            verify(again, "Play again")
            mouseClick(again, again.width / 2, again.height / 2)
            compare(board.ran.join(), "play")
            compare(p.clip.state_, "playback")
        }
    }
}
