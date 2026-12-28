// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Settings ▸ Devices' speaker, microphone and secondary ringer
// (SettingsView.qml, TASK-1211): each picker shows the saved device until
// the devices are known; once they are, one that isn't there gives way to
// Default (None), and is back with its device. Nothing is ever saved over.
// Offscreen (tools/ci/qml-tests.sh).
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
        mockReturns: ({ setting: name => ({ micDevice: "Test headset", speakerDevice: "Test headset", secondaryRinger: "Test dock" })[name] || "" })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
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
        name: "SettingsDeviceChoice"
        when: windowShown

        // (Kept in a plain object: the stand-in's answer changes without a
        // property changing, as the real one's does.)
        readonly property var now: ({ list: "" })
        function initTestCase() { callBackend.mockReturns = ({ betterTogetherDevices: "[]", headsetStatus: "{}", audioDevices: () => now.list }) }
        function list(d) { now.list = JSON.stringify(d) }
        function answer(d) { list(d); callBackend.audioDevicesRev++ }
        function find(item, name) {
            if (item.accessibleName === name && item.options !== undefined) return item
            for (const k of item.children) { const f = find(k, name); if (f) return f }
            return null
        }
        /// What the three pickers show.
        function shown(v) {
            return ["Speaker", "Microphone", "Secondary Ringer"].map(n => { const d = find(v, n); return d.options[d.current].label })
        }

        function test_unknown_then_known_then_changed() {
            settingsBackend.mockCalls = []
            list({ known: false, inputs: [], outputs: [] })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SettingsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1100, height: 800 })
            verify(v)
            v.page = "devices"
            compare(shown(v), ["Test headset", "Test headset", "Test dock"], "the saved ones, not known to be gone")
            answer({ known: true, inputs: ["Test webcam"], outputs: ["Test monitor"] })
            compare(shown(v), ["Default", "Default", "None"], "not there")
            compare(find(v, "Speaker").options.map(o => o.label), ["Default", "Test monitor"])
            answer({ known: true, inputs: ["Test webcam", "Test headset"], outputs: ["Test monitor", "Test headset", "Test dock"] })
            compare(shown(v), ["Test headset", "Test headset", "Test dock"], "plugged in again")
            compare(settingsBackend.mockCalls.filter(c => c[0] === "setSetting"), [], "nothing saved over")
        }
    }
}
