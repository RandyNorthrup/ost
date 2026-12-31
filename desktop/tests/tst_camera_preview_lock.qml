// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// "Turn off my camera and mic when my screen locks" and the previews of your
// camera: the backend ends them at the lock, and what showed one
// shows it off. Settings ▸ Devices starts its own again by itself (it
// stopped, a camera plugged in, a call that ended), but not one the lock
// ended: that comes back with a camera picked or a new look at the page. The
// Join page's: tst_prejoin_camera_lock.qml. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true; mockReturns: ({ ecsSetting: "", numericDate: "", picture: "", appPicture: "" }) }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: "" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    QtObject {
        id: window
        property var copilotState: ({})
        property bool copilotInstalled: false
        property bool darkCallSetting: false
        property bool appBarNames: true
        property bool appBarAutoCollapse: false
        property bool splitView: false
        property bool singlePointReordering: false
        property string plansUrl: ""
        property var md: null
        property Item activeFocusItem: null
    }
    QtObject { id: callWindow; property var meeting: null; function showMutedNotice() {} }
    QtObject { id: titleBar; property string presence: "Available" }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost {
        id: avatarHost
        app: ({ name: "Avatars", appId: "a1", url: "https://example.invalid/avatars" })
    }

    TestCase {
        name: "CameraPreviewLock"
        when: windowShown

        /// Whether the preview runs, as the backend has it, whether the
        /// screen is locked, and the cameras there are. (In a plain object:
        /// the stand-ins read it as asked.)
        readonly property var now: ({ runs: false, locked: false, cameras: "" })
        readonly property string twoCameras: JSON.stringify({ devices: [{ path: "/dev/video0", name: "Cam 0" }, { path: "/dev/video1", name: "Cam 1" }], current: "/dev/video0", opens: "/dev/video0" })

        function init() {
            now.runs = false
            now.locked = false
            now.cameras = twoCameras
            callBackend.callState = ""
            callBackend.mockCalls = []
            callBackend.mockReturns = ({
                betterTogetherDevices: "[]", headsetStatus: "{}", audioDevices: "{}",
                videoDevices: () => now.cameras,
                setCameraPreview: on => { now.runs = on; return true },
                cameraPreviewRunning: () => now.runs,
                cameraOffByLock: () => now.locked,
                videoBackgrounds: "[]", videoUploads: "[]", videoFilters: "{}",
                videoBackgroundPolicy: JSON.stringify(videoEffects.policy),
                videoTenantBackgrounds: JSON.stringify({ images: [], loaded: true })
            })
        }
        /// As the backend does it: the preview first, then the window.
        function lock() { now.locked = true; now.runs = false; callBackend.mediaOffByLock() }
        function make(file, props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + file))
            compare(c.status, Component.Ready, c.errorString())
            const o = createTemporaryObject(c, top, props)
            verify(o)
            return o
        }
        function find(item, name) {
            if (item.accessibleName === name && item.options !== undefined) return item
            for (const k of item.children) { const f = find(k, name); if (f) return f }
            return null
        }
        /// Settings has looked at the cameras once more since (its timer).
        function looked() {
            callBackend.mockCalls = []
            tryVerify(() => callBackend.mockCalls.some(c => c[0] === "videoDevices"), 10000)
        }

        function test_settings_starts_none_behind_the_lock() {
            const v = make("SettingsView.qml", { width: 1100, height: 800 })
            v.page = "devices"
            verify(now.runs, "it shows your camera")
            // Stopped by itself, it's started again.
            now.runs = false
            tryVerify(() => now.runs, 10000)
            lock()
            looked()
            looked()
            verify(!now.runs)
        }

        function test_settings_preview_stays_off_after_the_unlock() {
            const v = make("SettingsView.qml", { width: 1100, height: 800 })
            v.page = "devices"
            verify(now.runs, "it shows your camera")
            // A call takes the camera, the screen locks, the call ends.
            callBackend.callState = "connecting"
            verify(!now.runs)
            lock()
            callBackend.callState = ""
            verify(!now.runs, "again as the call ends")
            looked()
            verify(!now.runs, "again behind the lock")
            now.locked = false
            looked()
            looked()
            verify(!now.runs, "again by itself after the unlock")
            // A camera picked shows itself.
            const cameras = find(v, "Camera")
            cameras.picked(1)
            tryVerify(() => now.runs, 10000)
            // A new look at the page after the unlock too.
            lock()
            now.locked = false
            v.page = "general"
            v.page = "devices"
            verify(now.runs)
            now.runs = false
            tryVerify(() => now.runs, 10000, "started again, as before the lock")
        }

        /// The first camera plugged in behind the lock.
        function test_a_first_camera_behind_the_lock() {
            now.cameras = JSON.stringify({ devices: [], current: "", opens: "" })
            const v = make("SettingsView.qml", { width: 1100, height: 800 })
            v.page = "devices"
            verify(!now.runs, "no camera yet")
            lock()
            now.cameras = twoCameras
            looked()
            verify(!now.runs)
            looked()
            verify(!now.runs)
        }

        function test_the_flyouts_preview_shows_off() {
            const f = make("VideoFlyout.qml", { cameraOn: false })
            f.open()
            tryVerify(() => f.opened)
            verify(f.previewing && now.runs)
            lock()
            verify(!f.previewing && !now.runs)
            f.close()
        }

        function test_the_effects_panes_preview_shows_off() {
            const p = make("VideoEffectsPane.qml", { width: 400, height: 800, cameraOn: false })
            p.setPreview(true)
            verify(p.previewing && now.runs)
            lock()
            verify(!p.previewing && !now.runs)
            // The next press starts it.
            p.setPreview(true)
            verify(now.runs)
        }

        function test_the_avatars_preview_shows_off() {
            const p = make("AvatarPanel.qml", { width: 400, height: 700 })
            p.setPreview(true)
            verify(p.previewing && now.runs)
            lock()
            verify(!p.previewing && !now.runs)
            // The next press starts it.
            p.setPreview(true)
            verify(now.runs)
        }
    }
}
