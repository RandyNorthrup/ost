// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Camera's flyout while your avatar is your video: "Turn off Avatars" is one
// step of the backend's (TASK-1367). As two (your video off, then your
// camera as the camera) the second still saw the video on and started your
// real camera. And while your video is only just starting, the flyout leaves
// its camera alone: opened then, its Effects tab made your camera the camera
// again, and that one started. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 500; height: 500
    Ost.Theme { id: theme }
    CallBackend {
        id: callBackend
        mockReturns: ({ videoDevices: JSON.stringify({ devices: [{ path: "/dev/video-yours", name: "Yours" }], current: "/dev/video-yours" }), videoBackgrounds: "[]", videoUploads: "[]", videoBackgroundPolicy: "{}", videoTenantBackgrounds: "{}", videoFilters: "{}" })
    }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: key => key === "avatarLastUsed" ? JSON.stringify({ filterId: "a1" }) : "" }) }
    QtObject {
        id: avatarHost
        property var app: ({ url: "https://avatars.invalid/" })
        property bool listed: true
        property var avatars: [{ id: "a1", name: "One" }]
        property var backgrounds: []
        signal itemsChanged()
        function select(id, background) { }
    }
    Ost.VideoEffectsState { id: videoEffects }
    Component { id: flyout; Ost.VideoFlyout { cameraOn: true } }
    SignalSpy { id: turnedOn; signalName: "turnOnVideo" }

    TestCase {
        name: "TurnOffAvatars"
        when: windowShown

        function button(item, name) {
            if (item.Accessible.name === name && item.visible) return item
            for (let i = 0; i < item.children.length; ++i) {
                const found = button(item.children[i], name)
                if (found) return found
            }
            return null
        }

        function starting(on) { callBackend.mockReturns = Object.assign({}, callBackend.mockReturns, { cameraStarting: on }) }
        function cameraCalls() { return callBackend.mockCalls.map(c => c[0]).filter(n => /^set.*(camera|avatar)|turnoff|toggle/i.test(n)) }
        function cleanup() { starting(false) }

        function test_opened_while_your_avatar_starts_leaves_it_your_video() {
            videoEffects.setAvatarCamera(true)
            const f = createTemporaryObject(flyout, top, { cameraOn: false })
            starting(true)
            callBackend.mockCalls = []
            f.open()
            tryCompare(f, "opened", true)
            compare(f.tab, "avatars")
            f.tab = "effects"
            f.tab = "avatars"
            compare(cameraCalls(), [])
            verify(videoEffects.avatarCamera)
            verify(!f.previewing)
            // Your video is on now: the box with Turn off Avatars.
            starting(false)
            f.cameraOn = true
            verify(f.avatarOn)
            f.close()
            tryCompare(f, "opened", false)
        }

        // Your camera is what you turned on: a look at the tabs doesn't make
        // it your avatar.
        function test_opened_while_your_camera_starts_leaves_it_your_video() {
            videoEffects.setAvatarCamera(false)
            const f = createTemporaryObject(flyout, top, { cameraOn: false })
            starting(true)
            callBackend.mockCalls = []
            f.open()
            tryCompare(f, "opened", true)
            compare(f.tab, "effects")
            f.tab = "avatars"
            f.tab = "effects"
            compare(cameraCalls(), [])
            verify(!videoEffects.avatarCamera)
            f.close()
            tryCompare(f, "opened", false)
        }

        // With your video off the tabs choose the camera, as before.
        function test_with_your_video_off_the_tabs_choose_the_camera() {
            videoEffects.setAvatarCamera(true)
            const f = createTemporaryObject(flyout, top, { cameraOn: false })
            f.tab = "avatars"
            callBackend.mockCalls = []
            f.open()
            tryCompare(f, "opened", true)
            compare(f.tab, "effects")
            f.tab = "avatars"
            compare(callBackend.mockCalls.filter(c => c[0] === "setAvatarCamera"), [["setAvatarCamera", false], ["setAvatarCamera", true]])
            verify(videoEffects.avatarCamera)
            f.close()
            tryCompare(f, "opened", false)
        }

        function test_one_step_and_nothing_starts_your_camera() {
            videoEffects.setAvatarCamera(true)
            const f = createTemporaryObject(flyout, top)
            turnedOn.target = f
            f.open()
            tryCompare(f, "opened", true)
            verify(f.avatarOn)
            const off = button(f.contentItem, "Turn off Avatars")
            verify(off)
            waitForRendering(off)
            callBackend.mockCalls = []
            mouseClick(off)
            compare(callBackend.mockCalls.map(c => c[0]).filter(n => /camera|avatar/i.test(n)), ["turnOffAvatar"])
            verify(!videoEffects.avatarCamera)
            tryCompare(f, "opened", false)
            compare(turnedOn.count, 0)
        }
    }
}
