// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Camera flyout (VideoFlyout.qml, TASK-0782): reads VideoEffectsState and
// AvatarHost through typed properties (root.fx, root.avatars) with no
// unresolved names, switching between Effects and Avatars tabs and toggling
// appearance switches on the window's VideoEffectsState.
Item {
    id: top
    width: 500
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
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

    TestCase {
        name: "VideoFlyoutTyped"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function init() {
            failOnWarning(bad)
            callBackend.mockReturns = ({
                setCameraPreview: () => true,
                videoDevices: JSON.stringify({ devices: [{ path: "/dev/video0", name: "Cam 0" }], current: "/dev/video0" }),
                videoBackgrounds: JSON.stringify([{ id: "ms1", name: "Beach", thumb: "", animated: false }, { id: "ms2", name: "Office", thumb: "", animated: false }]),
                videoUploads: "[]",
                videoBackgroundPolicy: JSON.stringify(videoEffects.policy),
                videoTenantBackgrounds: JSON.stringify({ images: [], loaded: true }),
                videoFilters: "{}"
            })
        }

        function test_opens_and_reads_typed_effects_and_avatars() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/VideoFlyout.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const f = createTemporaryObject(c, top, { cameraOn: false })
            verify(f)
            compare(f.fx, videoEffects)
            compare(f.avatars, avatarHost)
            verify(f.avatarsOffered)
            f.open()
            tryVerify(() => f.opened, 2000)
            compare(f.tab, "effects")
            f.tab = "avatars"
            compare(videoEffects.avatarViews, 1)
            verify(videoEffects.avatarCamera)
            f.tab = "effects"
            compare(videoEffects.avatarViews, 0)
            verify(!videoEffects.avatarCamera)
            f.close()
        }

        function tiles(item, out) {
            if (!item.visible) return out
            if (typeof item.blurPicked === "function" && item.accessibleName !== undefined) out.push(item)
            for (let i = 0; i < item.children.length; i++) tiles(item.children[i], out)
            return out
        }
        function test_the_quick_tiles_set_their_background() {
            const f = createTemporaryObject(Qt.createComponent(Qt.resolvedUrl("../qml/VideoFlyout.qml")), top, { cameraOn: true })
            f.tab = "effects"
            f.open()
            tryVerify(() => f.opened, 2000)
            const quick = tiles(f.contentItem, []).filter(t => t.kind === "image")
            compare(quick.map(t => t.accessibleName), ["Beach background effect", "Office background effect"])
            verify(!quick[1].selected)
            quick[1].picked()
            compare(videoEffects.background, "ms2")
            verify(quick[1].selected)
            verify(!quick[0].selected)
            f.close()
        }
    }
}
