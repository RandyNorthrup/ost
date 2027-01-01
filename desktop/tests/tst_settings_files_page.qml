// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Settings ▸ Files and links (SettingsView.qml, TASK-0683): which of Teams,
// Desktop app and Browser is on under "Always open Word, PowerPoint, and
// Excel files in" (this device's choice first, then the synced one, whose
// default the backend knows), and Downloads' Change button by keyboard.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800
    /// What this device has saved, read when the page asks, and Teams'
    /// default as ECS has it now: plain values, as the backend's are, so
    /// nothing tells a binding that one has changed.
    readonly property var saved: ({ fileOpenIn: "", byDefault: "web" })

    // What SettingsView reads from Main.qml's context: the theme, the
    // backends (the registry's members are this test's stand-ins) and the
    // main window's own objects.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ ecsSetting: "", numericDate: "", picture: "", appPicture: "" }) }
    SettingsBackend {
        id: settingsBackend
        mockReturns: ({
            setting: name => (name === "fileOpenIn" ? top.saved.fileOpenIn : "") || "",
            setSetting: (name, value) => { if (name === "fileOpenIn") top.saved.fileOpenIn = value }
        })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    // (The rule itself is files_logic::file_open_default's, tested in Rust.)
    FilesBackend {
        id: filesBackend
        mockReturns: ({ downloadLocation: "/home/avery/Downloads", fileOpenDefault: synced => ({ teamsV2: "teams", web: "web" })[synced] || top.saved.byDefault })
    }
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
        name: "SettingsFilesPage"
        when: windowShown

        function all(item, test, out) {
            if (test(item)) out.push(item)
            for (const k of item.children) all(k, test, out)
            return out
        }
        /// The page with a synced choice and this device's own.
        function page(synced, saved) {
            top.saved.fileOpenIn = saved
            top.saved.byDefault = "web"
            const props = synced === undefined ? {} : { userPersonalSettings: { filesSettings: { fileOpenPreference: synced } } }
            settingsBackend.settingsJson = JSON.stringify({ props: props, mt: {}, loaded: true })
            settingsBackend.mockCalls = []
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SettingsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1100, height: 800 })
            verify(v)
            v.page = "files"
            return v
        }
        function row(v, label) {
            const r = all(v, i => i.label === label && i.picked !== undefined && i.usable !== undefined && i.visible, [])
            compare(r.length, 1, label)
            return r[0]
        }
        /// The choice that is on.
        function chosen(v) { return ["Teams", "Browser"].filter(l => row(v, l).checked).join() }

        function test_which_choice_is_on_data() {
            return [
                { tag: "nothing synced", synced: undefined, saved: "", on: "Browser" },
                { tag: "Unknown", synced: "Unknown", saved: "", on: "Browser" },
                { tag: "Browser synced", synced: "web", saved: "", on: "Browser" },
                { tag: "Teams synced", synced: "teamsV2", saved: "", on: "Teams" },
                { tag: "Teams on this device", synced: "web", saved: "teams", on: "Teams" },
                { tag: "Browser on this device", synced: "teamsV2", saved: "web", on: "Browser" }
            ]
        }
        function test_which_choice_is_on(d) { compare(chosen(page(d.synced, d.saved)), d.on) }

        function test_a_synced_choice_that_comes_later() {
            const v = page(undefined, "")
            compare(chosen(v), "Browser")
            settingsBackend.settingsJson = JSON.stringify({ props: { userPersonalSettings: { filesSettings: { fileOpenPreference: "teamsV2" } } }, mt: {}, loaded: true })
            compare(chosen(v), "Teams")
        }

        /// Teams' settings (ECS) are put in place with the page open.
        function ecsSays(byDefault) {
            top.saved.byDefault = byDefault
            settingsBackend.ecsLoads++
        }
        function test_teams_default_that_comes_later_data() {
            return [
                { tag: "nothing synced", synced: undefined, saved: "", on: "Teams" },
                { tag: "Unknown", synced: "Unknown", saved: "", on: "Teams" },
                { tag: "Browser synced", synced: "web", saved: "", on: "Browser" },
                { tag: "Browser on this device", synced: undefined, saved: "web", on: "Browser" }
            ]
        }
        function test_teams_default_that_comes_later(d) {
            const v = page(d.synced, d.saved)
            compare(chosen(v), "Browser")
            ecsSays("teams")
            compare(chosen(v), d.on)
            ecsSays("web")
            compare(chosen(v), "Browser")
        }

        function test_a_pick_stays_when_teams_default_comes() {
            const v = page(undefined, "")
            row(v, "Browser").picked()
            ecsSays("teams")
            compare(chosen(v), "Browser")
            row(v, "Teams").picked()
            compare(chosen(v), "Teams")
            ecsSays("web")
            compare(chosen(v), "Teams")
        }

        // (Opening a file reads what was kept: the page shows that too.)
        function test_a_pick_that_was_not_kept_is_not_shown() {
            const v = page("web", "")
            const mocks = settingsBackend.mockReturns
            settingsBackend.mockReturns = { setting: mocks.setting }
            row(v, "Teams").picked()
            settingsBackend.mockReturns = mocks
            compare(top.saved.fileOpenIn, "")
            compare(chosen(v), "Browser")
        }

        function test_a_pick_is_kept_here_and_synced() {
            const v = page("Unknown", "")
            row(v, "Teams").picked()
            compare(chosen(v), "Teams")
            const calls = settingsBackend.mockCalls.filter(c => c[0] === "setSetting" || c[0] === "changeSetting")
            compare(calls.length, 2)
            compare(calls[0].slice(0, 3), ["setSetting", "fileOpenIn", "teams"])
            compare(JSON.stringify(calls[1]).indexOf("teamsV2") > 0, true, JSON.stringify(calls[1]))
        }

        function test_change_is_a_button_of_the_keyboard() {
            const v = page("web", "")
            const b = all(v, i => i.label === "Change" && i.visible, [])
            compare(b.length, 1)
            compare(b[0].Accessible.name, "Change download location")
            compare(b[0].Accessible.role, Accessible.Button)
            compare(b[0].width, 96)
            verify(b[0].activeFocusOnTab)
        }
    }
}
