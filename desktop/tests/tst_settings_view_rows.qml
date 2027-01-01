// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Settings (SettingsView.qml) with its component behaviour bound and its
// backends read through the Backends registry (TASK-0782): its rows read
// their model data through their own ids, and a search result is a
// SearchHit. Each page draws, Notifications and activity's three type
// cards are there, and a search lists its results and opens the one picked,
// none of it with a name that doesn't resolve or a required property left
// unset: what binding the components wrongly shows as. (The stand-in
// backends answer their JSON reads with nothing, so the pages' own
// TypeErrors about missing data are expected here and not checked.)
Item {
    id: top
    width: 1100
    height: 800

    // What SettingsView reads from Main.qml's context: the theme, the
    // backends (the registry's members are this test's stand-ins) and the
    // main window's own objects.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ ecsSetting: "", numericDate: "", picture: "", appPicture: "" }) }
    SettingsBackend {
        id: settingsBackend
        mockReturns: ({ settingsSearch: JSON.stringify([
            { category: "appearance", id: "theme", section: "theme", label: "Theme", accessible: "Theme, Appearance and accessibility" },
            { category: "notifications", id: "sound", section: "sound", label: "Notification sound", accessible: "Notification sound, Notifications and activity" }
        ]) })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ audioDevices: "{\"inputs\":[],\"outputs\":[]}", betterTogetherDevices: "[]" }) }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.appHost = appHostBackend
        Backends.files = filesBackend
    }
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
    QtObject {
        id: videoEffects
        property real brightness: 0
        property bool denoising: false
        property color detectedColor: "green"
        property bool greenScreen: false
        property color greenScreenColor: "green"
        property bool greenScreenShown: false
        property bool mirror: true
        property bool softFocus: false
        function setBrightness(v) {}
        function setDenoising(v) {}
        function setGreenScreen(v) {}
        function setGreenScreenColor(v) {}
        function setMirror(v) {}
        function setSoftFocus(v) {}
    }
    QtObject { id: callWindow; property var meeting: null; function showMutedNotice() {} }
    QtObject { id: titleBar; property string presence: "Available" }

    TestCase {
        name: "SettingsViewRows"
        when: windowShown

        function view() {
            // Made here, so its type loads inside the test, where a warning
            // fails it.
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SettingsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1100, height: 800 })
            verify(v)
            return v
        }
        function find(item, pred) {
            if (pred(item)) return item
            for (const k of item.children) { const f = find(k, pred); if (f) return f }
            return null
        }

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign/

        function test_pages_draw() {
            failOnWarning(bad)
            const v = view()
            for (const p of v.pages) {
                v.page = p.key
                wait(0)
            }
        }

        // The switch's label and On/Off text are part of the same control.
        // Click each separately so a tap handled twice cannot pass.
        function test_appearance_switches() {
            const v = view()
            v.pageForTest("appearance")
            waitForRendering(v)
            for (const [label, key] of [["Show app names", "appBarShowNames"], ["Auto collapse app bar", "appBarAutoCollapse"]]) {
                const row = find(v, i => i.visible && i.label === label)
                verify(row, label)
                const toggle = find(row, i => i.accessibleName === label)
                verify(toggle, label)
                const before = toggle.on
                settingsBackend.mockCalls = []
                mouseClick(row, 10, 16) // setting name
                compare(toggle.on, !before, label)
                mouseClick(toggle, 6, 10) // On or Off
                compare(toggle.on, before)
                mouseClick(toggle, toggle.width - 20, 10) // track
                compare(toggle.on, !before)
                toggle.forceActiveFocus()
                keyClick(Qt.Key_Space)
                compare(toggle.on, before)
                row.usable = false
                mouseClick(row, 10, 16)
                mouseClick(toggle, 6, 10)
                mouseClick(toggle, toggle.width - 20, 10)
                compare(toggle.on, before)
                compare(settingsBackend.mockCalls.filter(c => c[0] === "setSetting"),
                        [!before, before, !before, before].map(on => ["setSetting", key, String(on)]))
            }
        }

        function test_notification_type_cards() {
            failOnWarning(bad)
            const v = view()
            v.page = "notifications"
            const titles = ["Replies to followed threads and posts", "Likes and reactions", "Reminders"]
            for (const t of titles)
                tryVerify(() => !!find(v, i => i.visible && i.title === t), 1000, t)
        }

        function test_search_results() {
            failOnWarning(bad)
            const v = view()
            compare(v.searchUiForTest().results.length, 0)
            compare(v.searchForTest("theme").length, 2)
            tryVerify(() => v.searchUiForTest().results.length === 2, 3000, "two results drawn")
            // Each row's label comes from its SearchHit's modelData.
            const ui = v.searchUiForTest()
            compare(ui.results[0][2], "Theme")
            compare(ui.results[1][2], "Notification sound")
            v.pickResultForTest(1)
            compare(v.page, "notifications")
        }

        // High contrast fills the result under the mouse with #1AEBFF, where
        // the keyboard's outline was white (1.5 to 1, TASK-1280).
        function test_a_results_outline_in_high_contrast() {
            failOnWarning(bad)
            const v = view()
            theme.dark = true; theme.highContrast = true
            v.searchForTest("theme")
            tryVerify(() => v.searchUiForTest().results.length === 2, 3000, "two results drawn")
            const list = find(v, i => i.itemAtIndex !== undefined && i.count === 2 && i.visible)
            list.forceActiveFocus(); list.currentIndex = 0
            const row = list.itemAtIndex(0).children[0]
            const ring = row.children.find(c => c.border && c.border.width === 2)
            verify(ring.visible, "the result shows its outline")
            compare([String(row.color), String(ring.border.color)], ["#00000000", "#ffffff"])
            mouseMove(row, 60, 20)
            tryCompare(row, "color", "#1aebff")
            compare(String(ring.border.color), "#000000", "under the mouse")
            mouseMove(top, 1090, 790)
            theme.highContrast = false; theme.dark = false
        }

        // A call card's "Go to Call settings" (TASK-1187) with Settings open
        // on another page: Calls, its top, no sub-page left over.
        function test_a_launch_at_calls_leaves_the_page_that_was_open() {
            const v = view()
            v.pageForTest("privacy")
            v.subPage = "blocked"
            waitForRendering(v)
            v.launchSection("calls")
            compare(v.page, "calls")
            compare(v.subPage, "")
        }

        // Local-setting checkboxes and switches (TASK-1265): flip is seen at
        // once even when the backend stub leaves setting() unchanged, reopening
        // Settings reloads the stored value, and reactive bindings (Spatial
        // audio's usable in a 1:1 call) stay alive after a toggle.
        function test_local_checks_and_switches_keep_bindings_across_reopen() {
            const v = view()
            v.pageForTest("general")
            waitForRendering(v)
            const autoStart = find(v, i => i.visible && i.label === "Auto-start OST")
            verify(autoStart, "Auto-start OST row")
            compare(autoStart.checked, false)
            // Stub setSetting doesn't change setting(), yet the flip shows at once.
            mouseClick(autoStart, 16, 16)
            compare(autoStart.checked, true, "flip seen at once even when setting() unchanged")
            // Leave Settings and come back: reloads stored value (false).
            v.visible = false
            v.visible = true
            compare(autoStart.checked, false, "reopen shows stored value")

            // Spatial audio switch keeps its binding to usable (1:1 call disables it).
            callBackend.mockReturns = Object.assign({}, callBackend.mockReturns, { spatialAudioCapable: true })
            callBackend.callState = ""
            v.pageForTest("devices")
            waitForRendering(v)
            const spatial = find(v, i => i.visible && i.label === "Spatial audio")
            verify(spatial, "Spatial audio row")
            verify(spatial.usable, "Spatial audio usable outside 1:1 call")
            const spatialToggle = find(spatial, i => i.accessibleName === "Spatial audio")
            verify(spatialToggle, "Spatial audio toggle")
            v.scrollToForTest(spatialToggle.mapToItem(v, 0, 0).y - 200)
            waitForRendering(v)
            mouseClick(spatialToggle, spatialToggle.width - 10, 10)
            compare(spatial.on, true, "Spatial audio flips at once")
            callBackend.callState = "connected"
            compare(spatial.usable, false, "1:1 call disables Spatial audio")
            compare(spatial.on, false, "Spatial audio follows usable binding after toggle")
            callBackend.callState = ""
        }

        // Every switch and check box that keeps its value on this device shows
        // what was just chosen, and a second press takes it back. (Two of them
        // only wrote it: they stood still until Settings was opened again.)
        function test_every_local_switch_moves_both_ways() {
            const kept = settingsBackend.mockReturns, store = {}
            settingsBackend.mockReturns = Object.assign({}, kept, { setting: n => store[n] || "", setSetting: (n, v) => { store[n] = v } })
            const v = view(), seen = [], stuck = []
            const all = (item, out) => { if (typeof item.toggled === "function" && item.visible && item.usable !== false) out.push(item); for (const k of item.children) all(k, out); return out }
            for (const p of v.pages) {
                v.page = p.key
                wait(0)
                for (const it of all(v, [])) {
                    const shown = () => it.on !== undefined ? it.on : it.checked
                    const was = shown(), name = p.key + ": " + (it.label || it.accessibleName)
                    settingsBackend.mockCalls = []
                    it.toggled(!was)
                    if (!settingsBackend.mockCalls.some(c => c[0] === "setSetting")) continue
                    seen.push(name)
                    const there = shown()
                    it.toggled(!there)
                    if (there === was || shown() !== was) stuck.push(name)
                }
            }
            settingsBackend.mockReturns = kept
            compare(stuck, [])
            for (const n of ["general: Auto-start OST", "devices: Automatically activate meeting room mode when in a meeting", "files: Always ask where to save downloaded file"])
                verify(seen.includes(n), n + " in " + seen.join(", "))
        }
    }
}
