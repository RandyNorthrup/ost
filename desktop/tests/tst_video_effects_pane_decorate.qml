// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Decorate in the video effects pane (VideoEffectsPane.qml, TASK-0778).
// Decorate shows your camera from when it opens (in a meeting from Start
// on), with your camera off through the pane's preview (Generate's still is
// taken from it), mirrored with Mirror my video (TASK-0778 #4). Codex on #970: that preview must end when Decorate goes,
// whichever way it goes (back, saved, another tab, the pane closed), before
// joining and in a meeting, or the camera keeps running while it reads off.
// A preview you had on already stays on. And in a meeting the pane's own
// footer (Preview, Apply and turn on video) isn't shown under Decorate,
// which has its own Apply with the picture. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
        Backends.settings = settingsBackend
    }
    // (Main.qml's and CallWindow's, which the pane reads by id.)
    Ost.VideoEffectsState { id: videoEffects }
    QtObject {
        id: avatarHost
        property var app: ({ url: "" })
    }

    TestCase {
        name: "VideoEffectsPaneDecorate"
        when: windowShown

        property var pane: null
        property bool cameraOn: false

        function init() {
            failOnWarning(/^(?![\s\S]*(Invalid image provider|Cannot open: image:))/)
            let n = 0
            callBackend.mockReturns = ({
                setCameraPreview: () => true,
                videoDevices: JSON.stringify({ devices: [], current: "" }),
                videoBackgrounds: "[]",
                videoUploads: "[]",
                videoBackgroundPolicy: JSON.stringify(Object.assign({}, videoEffects.policy, { styleMyRoom: true })),
                videoTenantBackgrounds: JSON.stringify({ images: [], loaded: true }),
                videoFilters: "{}",
                styleMyRoomInfo: JSON.stringify({ generationLimit: 100, generatedToday: 0, parallel: 2 }),
                styleMyRoomGenerate: () => "styleMyRoom:" + (++n),
                styleMyRoomSave: () => "styleMyRoomSave:1",
                videoBackgroundState: () => "loading"
            })
            callBackend.mockCalls = []
            videoEffects.policy = Object.assign({}, videoEffects.policy, { styleMyRoom: true })
            cameraOn = false
        }
        function cleanup() {
            if (pane) pane.destroy()
            pane = null
        }
        /// The pane before joining or in a meeting, shown, camera off.
        function open(inCall) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/VideoEffectsPane.qml"))
            compare(c.status, Component.Ready, c.errorString())
            pane = c.createObject(top, { width: 360, height: 880, inCall: inCall, cameraOn: false, visible: false })
            verify(pane)
            pane.visible = true
            waitForRendering(pane)
            verify(videoEffects.showStyleMyRoom, "Decorate is offered")
        }
        function view() {
            const walk = it => {
                if (it.objectName === "styleMyRoomView") return it
                for (const c of it.children) { const r = walk(c); if (r) return r }
                return null
            }
            return walk(pane)
        }
        /// Decorate opened and Generate pressed (in a meeting, after Start).
        function generate(inCall) {
            open(inCall)
            pane.styleMyRoomOpen = true
            const v = view()
            tryVerify(() => v.visible)
            if (inCall) v.phase = "choose"
            v.generate()
            verify(pane.previewing, "Generate starts the preview")
            verify(pane.decoratePreview)
            return v
        }
        function lastPreview() {
            const p = callBackend.mockCalls.filter(c => c[0] === "setCameraPreview")
            return p.length ? p[p.length - 1][1] : undefined
        }

        function test_back_ends_decorates_preview_data() {
            return [{ tag: "before joining", inCall: false }, { tag: "in a meeting", inCall: true }]
        }
        function test_back_ends_decorates_preview(d) {
            const v = generate(d.inCall)
            v.back()
            tryVerify(() => !pane.previewing, 1000, "the preview stops")
            compare(lastPreview(), false)
        }

        function test_saved_ends_decorates_preview_data() {
            return [{ tag: "before joining", inCall: false }]
        }
        function test_saved_ends_decorates_preview(d) {
            const v = generate(d.inCall)
            backend.eventsReply("styleMyRoom:1", JSON.stringify({ frames: ["style-my-room-1"] }))
            v.selected = "style-my-room-1"
            v.save()
            backend.eventsReply("styleMyRoomSave:1", JSON.stringify({ id: "saved-1" }))
            tryVerify(() => !v.visible)
            tryVerify(() => !pane.previewing, 1000, "the preview stops once saved")
            compare(lastPreview(), false)
        }

        function test_another_tab_ends_decorates_preview() {
            generate(true)
            pane.tab = "settings"
            tryVerify(() => !pane.previewing, 1000, "the preview stops on another tab")
            compare(lastPreview(), false)
        }

        function test_closing_the_pane_ends_decorates_preview_data() {
            return [{ tag: "before joining", inCall: false }, { tag: "in a meeting", inCall: true }]
        }
        function test_closing_the_pane_ends_decorates_preview(d) {
            generate(d.inCall)
            pane.visible = false
            tryVerify(() => !pane.previewing)
            compare(lastPreview(), false)
        }

        // The counter-case: a preview you started stays yours.
        function test_a_preview_already_on_stays_on() {
            open(true)
            pane.setPreview(true)
            verify(pane.previewing)
            pane.styleMyRoomOpen = true
            const v = view()
            tryVerify(() => v.visible)
            v.phase = "choose"
            v.generate()
            verify(!pane.decoratePreview, "not Decorate's")
            v.back()
            wait(100)
            verify(pane.previewing, "your preview stays on")
        }

        // TASK-0778 #4: Decorate shows your camera from when it opens, as
        // Teams 26334 (before this, only from Generate on).
        function test_decorate_opens_with_your_camera() {
            open(false)
            verify(!pane.previewing)
            pane.styleMyRoomOpen = true
            tryVerify(() => view().visible)
            tryVerify(() => pane.previewing, 1000, "the preview starts as Decorate opens")
            verify(pane.decoratePreview)
            compare(lastPreview(), true)
            compare(callBackend.mockCalls.filter(c => c[0] === "styleMyRoomGenerate").length, 0, "nothing generated")
            view().back()
            tryVerify(() => !pane.previewing, 1000, "and stops with it")
            compare(lastPreview(), false)
        }
        // In a meeting Teams asks first: no preview at its confirmation (the
        // box isn't shown there); Start turns your meeting video off, and
        // then Decorate's preview shows, once the call has turned it off.
        function test_in_a_meeting_from_start_on_data() {
            return [{ tag: "video on", cameraOn: true }, { tag: "video off", cameraOn: false }]
        }
        function test_in_a_meeting_from_start_on(d) {
            open(true)
            pane.cameraOn = d.cameraOn
            pane.styleMyRoomOpen = true
            const v = view()
            tryVerify(() => v.visible)
            compare(v.phase, "confirm")
            wait(50)
            verify(!pane.previewing, "nothing at the confirmation")
            let off = 0, on = 0
            pane.turnOffVideo.connect(() => ++off)
            pane.turnOnVideo.connect(() => ++on)
            v.videoOff()
            v.phase = "choose"
            compare(off, 1)
            if (d.cameraOn) {
                wait(50)
                verify(!pane.previewing, "not while your meeting video is on")
                // The call turns your camera off a moment later.
                pane.cameraOn = false
            }
            tryVerify(() => pane.previewing, 1000, "the preview once your video is off")
            verify(pane.decoratePreview)
            // The preview stays yours: the pane's only way to the meeting's
            // camera is turnOnVideo (CallWindow's pressCamera), never sent;
            // and the only camera call is the local preview's.
            compare(on, 0, "nothing turned your meeting video on")
            const cams = callBackend.mockCalls.map(c => c[0]).filter(n => /camera|video(on|send)/i.test(n))
            compare(cams.filter(n => n !== "setCameraPreview"), [], "only the local preview: " + cams)
            verify(!pane.cameraOn)
            pane.visible = false
            tryVerify(() => !pane.previewing)
            compare(lastPreview(), false)
        }
        // Mirror my video: Decorate's box is mirrored like your own video
        // (your camera and the picture selected to preview), and not when
        // it's off.
        function test_decorates_box_follows_mirror_my_video() {
            const was = videoEffects.mirror
            open(false)
            pane.styleMyRoomOpen = true
            const v = view()
            tryVerify(() => v.visible)
            const box = findChild(v, "styleMyRoomVideo")
            verify(box)
            videoEffects.mirror = true
            compare(box.transform[0].xScale, -1)
            v.results = [{ key: "style-my-room-1", mood: "fancy" }]
            v.selected = "style-my-room-1"
            v.phase = "results"
            compare(box.source, "style-my-room-1")
            compare(box.transform[0].xScale, -1, "the picture selected to preview too")
            videoEffects.mirror = false
            compare(box.transform[0].xScale, 1)
            videoEffects.mirror = was
        }

        // Codex on #970: the pane's footer (Preview, Apply and turn on video)
        // isn't under Decorate; back on the effects it is.
        function test_the_panes_footer_isnt_shown_under_decorate() {
            open(true)
            verify(pane.footer, "the footer with your camera off in a meeting")
            pane.styleMyRoomOpen = true
            tryVerify(() => view().visible)
            verify(!pane.footer, "no footer under Decorate")
            view().back()
            tryVerify(() => pane.footer)
        }
    }
}
