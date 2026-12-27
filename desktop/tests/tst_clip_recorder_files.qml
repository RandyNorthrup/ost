// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The pictures the clip recorder takes every two seconds while it records
// (TASK-0973): the clip's own, its thumbnail, goes with the clip to its
// box; the rest go at once, whatever becomes of the recording, and never
// wait on disk for a later start. Driven with made-up recordings (no
// camera). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 900; height: 700
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    QtObject {
        id: backend
        signal clipRendered(string json)
        property var removed: []
        function recorderFile(name) { return "/rec/" + name }
        function removeRecorderFile(path) { removed = removed.concat([String(path).replace("file://", "")]) }
        function renderClip(spec) {}
        function saveRecording(path) {}
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    Loader { id: loader; active: true; sourceComponent: Ost.VideoClipRecorder {} }
    Ost.Theme { id: theme }
    SignalSpy { id: finished; target: loader.item; signalName: "finished" }

    TestCase {
        name: "ClipRecorderFiles"
        when: windowShown
        readonly property var rec: loader.item

        function init() { rec.reset(); backend.removed = []; finished.clear() }
        // A recording taken, with its pictures 0 to `n` - 1.
        function take(ms, n) {
            const shots = []
            for (let i = 0; i < n; i++) shots.push("file:///rec/frame-" + ms + "-" + i + ".jpg")
            rec.stage = "review"
            rec.recordedMs = 6000
            rec.shots = shots
            rec.recorded("/rec/recording-" + ms + ".mp4")
        }
        function test_a_finished_clip_keeps_its_recording_and_one_picture() {
            take(1, 3)
            rec.finishClip()
            compare(finished.count, 1)
            const clip = finished.signalArguments[0][0]
            compare(clip.path, "file:///rec/recording-1.mp4")
            compare(clip.thumb, "file:///rec/frame-1-0.jpg")
            compare(backend.removed, ["/rec/frame-1-1.jpg", "/rec/frame-1-2.jpg"])
            // (The next recording's start takes nothing of it.)
            rec.reset()
            verify(backend.removed.indexOf("/rec/recording-1.mp4") < 0)
            verify(backend.removed.indexOf("/rec/frame-1-0.jpg") < 0)
        }
        function test_an_edited_clip_keeps_its_parts_and_one_picture() {
            take(1, 2)
            take(2, 2)
            rec.finishClip()
            const clip = finished.signalArguments[0][0]
            compare(clip.spec.segments.map(s => s.path), ["file:///rec/recording-1.mp4", "file:///rec/recording-2.mp4"])
            compare(clip.thumb, "file:///rec/frame-1-0.jpg")
            compare(backend.removed.slice().sort(), ["/rec/frame-1-1.jpg", "/rec/frame-2-0.jpg", "/rec/frame-2-1.jpg"])
        }
        function test_a_recording_thrown_away_goes_with_its_pictures() {
            take(1, 2)
            rec.reset()
            compare(backend.removed.slice().sort(), ["/rec/frame-1-0.jpg", "/rec/frame-1-1.jpg", "/rec/recording-1.mp4"])
        }
        // A picture still on its way to disk when its recording is thrown
        // away goes as it lands; one of a recording under way is its own.
        function test_a_picture_that_lands_late_goes() {
            rec.frameSaved("/rec/frame-9-0.jpg", true, true)
            compare(backend.removed, ["/rec/frame-9-0.jpg"])
            compare(rec.shots, [])
            compare(rec.thumbPath, "")
            rec.stage = "recording"
            rec.frameSaved("/rec/frame-9-1.jpg", true, true)
            rec.frameSaved("/rec/frame-9-2.jpg", false, false)
            compare(rec.shots, ["file:///rec/frame-9-1.jpg"])
            compare(rec.thumbPath, "/rec/frame-9-1.jpg")
            compare(backend.removed, ["/rec/frame-9-0.jpg", "/rec/frame-9-2.jpg"])
            rec.stage = "setup"
        }
        // The part whose picture the clip would show is deleted: the clip
        // never names that picture.
        function test_a_clip_never_names_a_picture_that_went() {
            take(1, 0)
            take(2, 1)
            rec.thumbPath = "/rec/frame-2-0.jpg"
            rec.selected = 1
            rec.deleteSelected()
            compare(backend.removed.slice().sort(), ["/rec/frame-2-0.jpg", "/rec/recording-2.mp4"])
            rec.finishClip()
            compare(finished.signalArguments[0][0].thumb, "")
        }
        // Record again keeps the parts recorded before, with theirs.
        function test_record_again_takes_only_the_takes_own() {
            take(1, 2)
            backend.removed = []
            rec.stage = "recording"
            rec.shots = ["file:///rec/frame-2-0.jpg"]
            rec.discardOnStop = true
            rec.stage = "setup"
            rec.recorded("/rec/recording-2.mp4")
            compare(backend.removed, ["/rec/recording-2.mp4", "/rec/frame-2-0.jpg"])
            compare(rec.segments.length, 1)
        }
        // One part of two deleted: its pictures go unless the other half of
        // a split still shows them.
        function test_a_deleted_part_goes_with_its_pictures() {
            take(1, 2)
            const sg = rec.segments[0]
            rec.segments = [Object.assign({}, sg, { end: 3000 }), Object.assign({}, sg, { start: 3000 })]
            rec.selected = 1
            rec.deleteSelected()
            compare(backend.removed, [])
            rec.selected = 0
            rec.deleteSelected()
            compare(backend.removed.slice().sort(), ["/rec/frame-1-0.jpg", "/rec/frame-1-1.jpg", "/rec/recording-1.mp4"])
        }
    }
}
