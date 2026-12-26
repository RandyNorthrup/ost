// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The 1:1 call's stage and your tile in Dark (TASK-0820), as Teams 26334's
// (cb1226r on testpc2, 2026-12-26; docs/spec/call-and-meeting-window.md
// §8.2c): flat #1F1F1F with the camera-off glows at alpha .1, not the light
// gradient. Light keeps its gradient, High contrast its black one, and a
// meeting's stage stays flat with no 1:1 glow. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    QtObject { id: avatarHost; property var app: ({}) }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }
    TestCase {
        name: "CallStageDark"
        when: windowShown

        function find(item, name) {
            if (!item) return null
            if (item.objectName === name) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], name)
                if (f) return f
            }
            return null
        }
        function callWindow() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, { peer: "OST Test 1", peerOid: "8:orgid:peer" })
            verify(w)
            return w
        }
        function setTheme(dark, hc) { theme.highContrast = hc; theme.dark = dark || hc }
        // Every glow is one of the dark camera-off colours, at alpha .1.
        function darkGlows(spec, what) {
            verify(spec && spec.length >= 3 && spec.length <= 4, what + ": three or four glows, " + JSON.stringify(spec))
            for (const g of spec) verify(/^hsla\(.*, \.1\)$/.test(g.color), what + ": " + g.color + " at .1")
        }

        function cleanup() { setTheme(false, false) }

        function test_dark_is_flat_1f1f1f_with_glows() {
            setTheme(true, false)
            const w = callWindow()
            const stage = find(w.contentItem, "callStage"), self = find(w.contentItem, "oneToOneSelfTile")
            verify(stage && self)
            verify(!stage.gradient, "the stage has no gradient in Dark: " + stage.gradient)
            verify(Qt.colorEqual(stage.color, "#1F1F1F"), "the stage is #1F1F1F: " + stage.color)
            const glow = find(stage, "callStageGlow")
            verify(glow.visible, "the stage's glows show")
            darkGlows(glow.spec, "the stage")
            verify(!self.gradient, "your tile has no gradient in Dark: " + self.gradient)
            verify(Qt.colorEqual(self.color, "#1F1F1F"), "your tile is #1F1F1F: " + self.color)
            const selfGlow = find(self, "oneToOneSelfGlow")
            verify(selfGlow.visible, "your tile's glows show (camera off)")
            darkGlows(selfGlow.spec, "your tile")
        }

        // Their video or their shared screen on the stage: no camera-off
        // glow beside the picture; the stage stays flat #1F1F1F.
        function test_dark_no_glow_under_their_video_or_share_data() {
            return [{ tag: "video", source: "remote" }, { tag: "share", source: "share" }]
        }
        function test_dark_no_glow_under_their_video_or_share(d) {
            setTheme(true, false)
            const w = callWindow()
            w.state = "connected"
            const stage = find(w.contentItem, "callStage")
            const glow = find(stage, "callStageGlow")
            verify(glow.visible, "the glow before any frame")
            let frame = null
            for (let i = 0; i < stage.children.length && !frame; ++i) {
                const c = stage.children[i]
                if (c.setHasFrame !== undefined && c.source === d.source) frame = c
            }
            verify(frame, "the stage's " + d.source + " frame")
            frame.setHasFrame(true)
            tryVerify(() => frame.visible, 2000, d.tag + " shows")
            verify(!glow.visible, "no glow under their " + d.tag)
            verify(!stage.gradient, "still flat")
            verify(Qt.colorEqual(stage.color, "#1F1F1F"), String(stage.color))
            frame.setHasFrame(false)
            tryVerify(() => glow.visible, 2000, "the glow back once the " + d.tag + " stops")
        }

        function test_light_keeps_its_gradient() {
            const w = callWindow()
            const stage = find(w.contentItem, "callStage"), self = find(w.contentItem, "oneToOneSelfTile")
            verify(stage.gradient !== null, "Light: the 1:1 gradient")
            verify(Qt.colorEqual(stage.gradient.stops[0].color, "#F2F1F8"), String(stage.gradient.stops[0].color))
            verify(!find(stage, "callStageGlow").visible, "no Dark glow in Light")
            verify(self.gradient !== null, "Light: your tile's gradient")
            verify(!find(self, "oneToOneSelfGlow").visible)
        }

        function test_high_contrast_keeps_its_black() {
            setTheme(true, true)
            const w = callWindow()
            const stage = find(w.contentItem, "callStage"), self = find(w.contentItem, "oneToOneSelfTile")
            verify(stage.gradient !== null, "High contrast: the gradient as before")
            for (const st of stage.gradient.stops) verify(Qt.colorEqual(st.color, "#000000"), String(st.color))
            verify(!find(stage, "callStageGlow").visible, "no glow in High contrast")
            verify(self.gradient !== null)
            for (const st of self.gradient.stops) verify(Qt.colorEqual(st.color, "#000000"), String(st.color))
            verify(!find(self, "oneToOneSelfGlow").visible)
        }

        function test_a_meeting_stage_has_no_1to1_glow() {
            setTheme(true, false)
            const w = callWindow()
            w.meeting = true
            const stage = find(w.contentItem, "callStage")
            verify(!stage.gradient, "a meeting's stage is flat: " + stage.gradient)
            verify(!find(stage, "callStageGlow").visible, "a meeting's stage: its tiles have the glows, not the stage")
        }
    }
}
