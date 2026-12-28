// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Camera's flyout while your avatar is your video: "Turn off Avatars" is one
// step of the backend's (TASK-1367). As two (your video off, then your
// camera as the camera) the second still saw the video on and started your
// real camera. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 500
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    CallBackend {
        id: callBackend
        mockReturns: ({
            videoDevices: JSON.stringify({ devices: [{ path: "/dev/video-yours", name: "Yours" }], current: "/dev/video-yours" }),
            videoBackgrounds: "[]", videoUploads: "[]", videoFilters: "{}",
            videoBackgroundPolicy: JSON.stringify(videoEffects.policy),
            videoTenantBackgrounds: JSON.stringify({ images: [], loaded: true })
        })
    }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: key => key === "avatarLastUsed" ? JSON.stringify({ filterId: "av1" }) : "" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
    }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost {
        id: avatarHost
        app: ({ name: "Avatars", appId: "a1", url: "https://example.invalid/avatars" })
        items: [{ id: "av1", type: "avatar", name: "Ada", thumbnail: "" }]
        listed: true
    }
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

        function test_one_step_and_nothing_starts_your_camera() {
            failOnWarning(/ReferenceError|is not defined|is not a function|Cannot read property|Cannot assign/)
            videoEffects.avatarId = "av1"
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
