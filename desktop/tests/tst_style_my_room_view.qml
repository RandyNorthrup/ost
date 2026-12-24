// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Style my room's view (StyleMyRoomView.qml, TASK-0778). In a meeting,
// Teams' confirmation says your meeting video goes off: Start turns it off
// first (as VideoEffectsPane wires it, its turnOffVideo, which CallWindow
// turns into the camera going off), and closing the view never turns it
// on. Each request's tag comes from the backend (unique across the
// pre-join's view and the meeting's); a request whose view closed is
// cancelled, and an answer that still comes for it has its pictures
// forgotten; another view's answer isn't touched. Apply and save keeps the
// selected picture with its theme, then goes back and forgets the others;
// a save that fails says why (a full disk, a folder OST can't write) and
// keeps the pictures. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 360
    height: 700

    Ost.Theme { id: theme }
    Backend {
        id: core
        Component.onCompleted: Backends.core = core
    }
    CallBackend {
        id: call
        Component.onCompleted: Backends.call = call
    }

    // The pane's side of the wiring (VideoEffectsPane.qml): Start's video
    // off reaches the call as the camera going off.
    property bool cameraOn: true
    property int cameraOns: 0
    property var savedIds: []
    property int backs: 0

    Ost.StyleMyRoomView {
        id: view
        th: theme
        inCall: true
        visible: false
        onVideoOff: root.cameraOn = false
        onWantCamera: if (root.cameraOn) root.cameraOns++
        onSaved: id => root.savedIds = root.savedIds.concat([id])
        onBack: root.backs++
    }

    TestCase {
        name: "StyleMyRoomView"
        when: windowShown

        function find(name) {
            const walk = it => {
                if (it.objectName === name) return it
                for (const c of it.children) { const r = walk(c); if (r) return r }
                return null
            }
            return walk(view)
        }
        function shown(name) {
            const walk = it => {
                if (!it.visible) return null
                if (it.objectName === name) return it
                for (const c of it.children) { const r = walk(c); if (r) return r }
                return null
            }
            return walk(view)
        }
        /// Generated pictures shown, the second one selected.
        function twoResults() {
            open(false)
            mouseClick(find("styleMyRoomGenerate"))
            core.eventsReply("styleMyRoom:1", JSON.stringify({ frames: ["style-my-room-1", "style-my-room-2"] }))
            view.selected = "style-my-room-2"
            waitForRendering(view)
        }
        function calls(name) { return call.mockCalls.filter(c => c[0] === name) }
        // The view as a pane shows it: in a meeting or before joining.
        function open(inCall) {
            view.inCall = inCall
            view.phase = inCall ? "confirm" : "choose"
            view.visible = true
            waitForRendering(view)
        }

        function init() {
            // Every warning fails but the icon provider's, which only the
            // app has (the checkmark on the chosen picture).
            failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/)
            view.visible = false
            view.sent = []
            view.results = []
            root.cameraOn = true
            root.cameraOns = 0
            root.savedIds = []
            root.backs = 0
            view.saving = ""
            view.error = ""
            view.mood = "fancy"
            let n = 0, m = 0
            call.mockReturns = ({
                styleMyRoomInfo: JSON.stringify({ generationLimit: 100, generatedToday: 0, parallel: 2 }),
                styleMyRoomGenerate: () => "styleMyRoom:" + (++n),
                styleMyRoomSave: () => "styleMyRoomSave:" + (++m)
            })
            call.mockCalls = []
        }

        function test_start_in_a_meeting_turns_the_video_off_first() {
            open(true)
            compare(view.phase, "confirm")
            verify(root.cameraOn, "nothing turns the video off before Start")
            mouseClick(find("styleMyRoomStart"))
            verify(!root.cameraOn, "after Start no video goes out")
            compare(view.phase, "choose")
            waitForRendering(view)
            // Generate takes the pane's preview, never the call's camera.
            mouseClick(find("styleMyRoomGenerate"))
            compare(calls("styleMyRoomGenerate").length, 1)
            compare(root.cameraOns, 0)
            // Closing the view leaves it off.
            view.visible = false
            verify(!root.cameraOn)
        }

        function test_a_late_answer_to_a_closed_view_is_forgotten() {
            open(false)
            mouseClick(find("styleMyRoomGenerate"))
            compare(view.pending, "styleMyRoom:1")
            view.visible = false
            compare(calls("styleMyRoomCancel"), [["styleMyRoomCancel", "styleMyRoom:1"]])
            // Another view's answer: not this view's to forget.
            core.eventsReply("styleMyRoom:7", JSON.stringify({ frames: ["style-my-room-70"] }))
            compare(calls("styleMyRoomClear").length, 0)
            // Its own answer that still came: its pictures forgotten.
            core.eventsReply("styleMyRoom:1", JSON.stringify({ frames: ["style-my-room-1", "style-my-room-2"] }))
            compare(calls("styleMyRoomClear"), [["styleMyRoomClear", JSON.stringify(["style-my-room-1", "style-my-room-2"])]])
            compare(view.results.length, 0)
            compare(view.sent.length, 0)
        }

        function test_apply_and_save_keeps_the_selected_and_forgets_the_rest() {
            twoResults()
            const apply = shown("styleMyRoomApply")
            verify(apply.enabledButton)
            mouseClick(apply)
            compare(calls("styleMyRoomSave"), [["styleMyRoomSave", "style-my-room-2", "fancy"]])
            // Once: pressed again while it saves, nothing more is asked.
            verify(!apply.enabledButton)
            mouseClick(apply)
            compare(calls("styleMyRoomSave").length, 1)
            // Another request's answer isn't this save's.
            core.eventsReply("styleMyRoomSave:9", JSON.stringify({ id: "53df6282-6b2d-451b-a148-a2f33f482c53" }))
            compare(root.savedIds.length, 0)
            core.eventsReply("styleMyRoomSave:1", JSON.stringify({ id: "1b7136b3-71e1-4b1c-bf86-70fc7a066e42" }))
            compare(root.savedIds, ["1b7136b3-71e1-4b1c-bf86-70fc7a066e42"])
            compare(root.backs, 1)
            compare(calls("styleMyRoomClear"), [["styleMyRoomClear", JSON.stringify(["style-my-room-1", "style-my-room-2"])]])
            compare(view.results.length, 0)
            // Nothing more was generated or sent for it.
            compare(calls("styleMyRoomGenerate").length, 1)
        }

        function test_a_failed_save_says_why_and_keeps_the_pictures() {
            twoResults()
            mouseClick(shown("styleMyRoomApply"))
            core.eventsReply("styleMyRoomSave:1", JSON.stringify({ error: "disk", folder: "/home/u/.local/share/ost/backgrounds/uploads" }))
            waitForRendering(view)
            compare(view.phase, "results")
            compare(view.results.length, 2)
            compare(calls("styleMyRoomClear").length, 0)
            compare(root.savedIds.length, 0)
            verify(shown("styleMyRoomError").text.indexOf("disk is full") >= 0, shown("styleMyRoomError").text)
            // Try again: the folder can't be written, and it's named.
            verify(shown("styleMyRoomApply").enabledButton)
            mouseClick(shown("styleMyRoomApply"))
            core.eventsReply("styleMyRoomSave:2", JSON.stringify({ error: "folder", folder: "/home/u/.local/share/ost/backgrounds/uploads" }))
            waitForRendering(view)
            verify(shown("styleMyRoomError").text.indexOf("/home/u/.local/share/ost/backgrounds/uploads") >= 0, shown("styleMyRoomError").text)
            mouseClick(shown("styleMyRoomApply"))
            core.eventsReply("styleMyRoomSave:3", JSON.stringify({ error: "limit" }))
            waitForRendering(view)
            compare(shown("styleMyRoomError").text, "Max of 200 images has been saved.")
            compare(view.results.length, 2)
        }

        function test_the_still_picture_line_is_read_before_generate() {
            open(false)
            const line = shown("styleMyRoomDisclosure")
            const gen = shown("styleMyRoomGenerate")
            verify(line && gen)
            verify(line.mapToItem(view, 0, 0).y < gen.mapToItem(view, 0, 0).y)
        }

        function test_the_answer_to_the_waiting_request_is_shown() {
            open(false)
            mouseClick(find("styleMyRoomGenerate"))
            core.eventsReply("styleMyRoom:1", JSON.stringify({ frames: ["style-my-room-1"] }))
            compare(view.phase, "results")
            compare(view.results.length, 1)
            compare(calls("styleMyRoomClear").length, 0)
        }
    }
}
