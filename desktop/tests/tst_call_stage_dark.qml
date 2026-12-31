// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The 1:1 call's stage and your tile (TASK-0820), as Teams 26334's (read
// on two PCs, 2026-12-26 and 2026-12-29; docs/spec/call-and-meeting-window.md
// §8.2c): flat in every theme, #F5F5F5 in Light with the camera-off glows at
// alpha .08, #1F1F1F in Dark with them at .1, black in High contrast with
// none. A meeting's stage is flat with no 1:1 glow. Offscreen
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
    Ost.AvatarHost { id: avatarHost }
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
        // Every glow is one of the theme's camera-off colours, at its alpha.
        function glows(spec, alpha, what) {
            verify(spec && spec.length >= 3 && spec.length <= 4, what + ": three or four glows, " + JSON.stringify(spec))
            for (const g of spec) verify(g.color.startsWith("hsla(") && g.color.endsWith(", " + alpha + ")"), what + ": " + g.color + " at " + alpha)
        }

        function cleanup() { setTheme(false, false) }

        function test_flat_with_glows_data() {
            return [{ tag: "Light", dark: false, base: "#F5F5F5", alpha: ".08" }, { tag: "Dark", dark: true, base: "#1F1F1F", alpha: ".1" }]
        }
        function test_flat_with_glows(d) {
            setTheme(d.dark, false)
            const w = callWindow()
            const stage = find(w.contentItem, "callStage"), self = find(w.contentItem, "oneToOneSelfTile")
            verify(stage && self)
            for (const [item, glowName, what] of [[stage, "callStageGlow", "the stage"], [self, "oneToOneSelfGlow", "your tile"]]) {
                verify(!item.gradient, what + " has no gradient: " + item.gradient)
                verify(Qt.colorEqual(item.color, d.base), what + " is " + d.base + ": " + item.color)
                const glow = find(item, glowName)
                verify(glow.visible, what + "'s glows show (cameras off)")
                glows(glow.spec, d.alpha, what)
            }
        }
        // The theme changed during a call: the other theme's glows, and the
        // first ones again after it (kept for the call).
        function test_the_theme_changed_in_a_call() {
            const w = callWindow()
            const glow = find(find(w.contentItem, "callStage"), "callStageGlow")
            const light = JSON.stringify(glow.spec)
            glows(glow.spec, ".08", "Light")
            setTheme(true, false)
            glows(glow.spec, ".1", "Dark")
            setTheme(false, false)
            compare(JSON.stringify(glow.spec), light, "Light's own again")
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

        function test_high_contrast_is_black() {
            setTheme(true, true)
            const w = callWindow()
            const stage = find(w.contentItem, "callStage"), self = find(w.contentItem, "oneToOneSelfTile")
            for (const [item, glowName] of [[stage, "callStageGlow"], [self, "oneToOneSelfGlow"]]) {
                verify(!item.gradient, "flat")
                verify(Qt.colorEqual(item.color, "#000000"), String(item.color))
                verify(!find(item, glowName).visible, "no glow in High contrast")
            }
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
