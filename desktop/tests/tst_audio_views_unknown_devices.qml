// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The views that list microphones and speakers while they aren't known yet
// (TASK-1211): none says there are none, each shows the saved device where
// it shows one, and each takes the list over when it comes, while it is
// open. The call window, the pre-join and Settings have tests of their own
// (tst_call_window_device_counts, tst_prejoin_device_choice,
// tst_settings_device_choice). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900; height: 900
    Ost.Theme { id: theme }
    Backend { id: backend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: name => ({ micDevice: "Test headset", speakerDevice: "Test headset" })[name] || "" }) }
    Ost.VideoEffectsState { id: videoEffects }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend; Backends.settings = settingsBackend }

    Component { id: flyoutComponent; Ost.AudioFlyout { } }
    Component { id: paneComponent; Ost.AudioSettingsPane { width: 360; height: 800 } }
    Component { id: testComponent; Ost.AudioTestDialog { } }
    Component { id: testCallComponent; Ost.TestCallDevices { width: 360 } }
    Component { id: voiceComponent; Ost.VoiceCaptureDialog { } }

    TestCase {
        name: "AudioViewsUnknownDevices"
        when: windowShown

        readonly property var unknown: ({ known: false, inputs: [], outputs: [], groups: [], inputDevices: [] })
        readonly property var both: ({ known: true, inputs: ["Test webcam", "Test headset"], outputs: ["Test monitor", "Test headset"], defaultInput: "Test webcam", defaultOutput: "Test monitor", groups: [], inputDevices: [] })
        readonly property var none: ({ known: true, inputs: [], outputs: [], groups: [], inputDevices: [] })
        // (Kept in a plain object: the stand-in's answer changes without a
        // property changing, as the real one's does.)
        readonly property var now: ({ list: "", spatial: false })
        function initTestCase() { callBackend.mockReturns = ({ videoDevices: "{}", audioDevices: () => now.list, spatialAudioCapable: () => now.spatial }) }
        function list(d) { now.list = JSON.stringify(d) }
        function answer(d) { list(d); callBackend.audioDevicesRev++ }
        function init() { list(unknown); now.spatial = false; settingsBackend.mockCalls = [] }
        function cleanup() { compare(settingsBackend.mockCalls.filter(c => c[0] === "setSetting"), [], "nothing saved over") }
        function texts(item, out) {
            if (!item || !item.visible) return out
            if (typeof item.text === "string") out.push(item.text)
            for (let i = 0; i < item.children.length; ++i) texts(item.children[i], out)
            return out
        }
        function says(item, re) { return texts(item, []).some(t => re.test(t)) }
        function dropdowns(item, out) {
            if (item.accessibleName !== undefined && item.options !== undefined && item.current !== undefined) out.push(item)
            for (let i = 0; i < item.children.length; ++i) dropdowns(item.children[i], out)
            return out
        }
        function shown(item, name) { const d = dropdowns(item, []).find(d => d.accessibleName === name); return d.options[d.current].label }

        function test_the_audio_flyout() {
            const f = createTemporaryObject(flyoutComponent, top)
            f.open()
            tryVerify(() => f.opened)
            compare(f.mic, "")
            verify(!f.spatialCapable, "nothing known of the speaker")
            now.spatial = true
            answer(both)
            verify(f.spatialCapable, "it can: known with the list")
            compare(f.devices.inputs, both.inputs)
            compare(f.mic, "Test headset")
            compare(f.speaker, "Test headset")
        }

        function test_the_audio_settings_pane() {
            const p = createTemporaryObject(paneComponent, top)
            p.reload()
            const missing = /Couldn't find a speaker|No microphone was found/
            verify(!says(p, missing), "not known isn't none")
            answer(none)
            verify(says(p, missing), "known to be none")
            verify(!p.spatialCapable)
            now.spatial = true
            answer(both)
            verify(p.spatialCapable, "a speaker that can came with the list")
            verify(!says(p, missing))
            verify(says(p, /^Test headset$/))
        }

        function test_the_audio_test() {
            const d = createTemporaryObject(testComponent, top)
            d.start()
            tryVerify(() => d.opened)
            verify(!says(d.contentItem, /No speakers/), "not known isn't none")
            compare(d.speaker, "Test headset")
            compare(shown(d.contentItem, "Choose your preferred speaker"), "Test headset")
            answer({ known: true, inputs: ["Test webcam"], outputs: ["Test monitor"], defaultInput: "Test webcam", defaultOutput: "Test monitor" })
            compare(shown(d.contentItem, "Choose your preferred speaker"), "Test monitor", "the saved one isn't there")
            compare(d.mic, "Test webcam")
            answer(none)
            verify(says(d.contentItem, /No speakers could be found/), "known to be none")
        }

        function test_the_test_calls_devices() {
            const p = createTemporaryObject(testCallComponent, top)
            p.reload()
            compare(shown(p, "Speaker"), "Test headset")
            compare(shown(p, "Microphone"), "Test headset")
            answer({ known: true, inputs: ["Test webcam"], outputs: ["Test monitor"], defaultInput: "Test webcam", defaultOutput: "Test monitor" })
            compare(shown(p, "Speaker"), "Test monitor")
            answer(both)
            compare(shown(p, "Microphone"), "Test headset")
        }

        function test_the_voice_profiles_microphone() {
            const d = createTemporaryObject(voiceComponent, top)
            d.show()
            compare(d.mics, ["Test headset"])
            verify(!dropdowns(d.contentItem, []).some(o => /Connect a microphone/.test(o.placeholder)))
            answer(both)
            compare(d.mics[d.micIndex], "Test headset", "the same one, now in the list")
            answer(none)
            verify(dropdowns(d.contentItem, []).some(o => /Connect a microphone/.test(o.placeholder)))
        }
    }
}
