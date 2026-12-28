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
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: name => /^(mic|speaker)Device$/.test(name) ? devicesCase.now.saved : "" }) }
    Ost.VideoEffectsState { id: videoEffects }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend; Backends.settings = settingsBackend }

    Component { id: flyoutComponent; Ost.AudioFlyout { } }
    Component { id: paneComponent; Ost.AudioSettingsPane { width: 360; height: 800 } }
    Component { id: testComponent; Ost.AudioTestDialog { } }
    Component { id: testCallComponent; Ost.TestCallDevices { width: 360 } }
    Component { id: voiceComponent; Ost.VoiceCaptureDialog { } }

    TestCase {
        id: devicesCase
        name: "AudioViewsUnknownDevices"
        when: windowShown

        readonly property var unknown: ({ known: false, inputs: [], outputs: [], groups: [], inputDevices: [] })
        readonly property var both: ({ known: true, inputs: ["Test webcam", "Test headset"], outputs: ["Test monitor", "Test headset"], defaultInput: "Test webcam", defaultOutput: "Test monitor", groups: [], inputDevices: [] })
        readonly property var none: ({ known: true, inputs: [], outputs: [], groups: [], inputDevices: [] })
        // (Kept in a plain object: the stand-in's answer changes without a
        // property changing, as the real one's does.)
        readonly property var now: ({ list: "", spatial: false, saved: "" })
        function initTestCase() { callBackend.mockReturns = ({ videoDevices: "{}", audioDevices: () => now.list, spatialAudioCapable: () => now.spatial }) }
        function list(d) { now.list = JSON.stringify(d) }
        function answer(d) { list(d); callBackend.audioDevicesRev++ }
        function init() { list(unknown); now.spatial = false; now.saved = "Test headset"; settingsBackend.mockCalls = [] }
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

        // "Yes, I can hear it" before the list is known: the sound was on the
        // system's default, chosen as such ("") or since the saved device
        // isn't there. The answer counts for it once it has a name.
        function test_an_answer_before_the_list_counts_for_the_default_data() {
            return [
                { tag: "no device saved", saved: "", micFirst: false },
                { tag: "no device saved, both answered", saved: "", micFirst: true },
                { tag: "the saved one isn't there", saved: "Test dock", micFirst: false },
                { tag: "the saved one isn't there, both answered", saved: "Test dock", micFirst: true },
            ]
        }
        function test_an_answer_before_the_list_counts_for_the_default(data) {
            now.saved = data.saved
            const d = createTemporaryObject(testComponent, top)
            d.start()
            tryVerify(() => d.opened)
            compare(d.speaker, data.saved)
            d.proceedButton.run()
            compare(d.page, "mic")
            if (!data.micFirst) answer(both)
            d.proceedButton.run()
            compare(d.page, "summary")
            if (data.micFirst) answer(both)
            compare(d.speaker, "Test monitor", "the default")
            compare(d.mic, "Test webcam")
            verify(says(d.contentItem, /Your audio is ready for the meeting/), texts(d.contentItem, []).join(" | "))
            verify(says(d.contentItem, /^Speaker: Test monitor$/))
            // The saved one, plugged in now, wasn't heard.
            answer({ known: true, inputs: ["Test dock"], outputs: ["Test dock"], defaultInput: "Test dock", defaultOutput: "Test dock" })
            compare(d.result("speaker"), "untested")
            compare(d.result("mic"), "untested")
        }

        function test_an_answer_before_the_list_counts_for_no_other_speaker() {
            now.saved = ""
            const d = createTemporaryObject(testComponent, top)
            d.start()
            tryVerify(() => d.opened)
            d.proceedButton.run()
            // (The default is one the list leaves out: that one was heard.)
            answer({ known: true, inputs: ["Test webcam"], outputs: ["Test monitor"], defaultInput: "Test webcam", defaultOutput: "Test virtual speaker" })
            compare(d.speaker, "Test monitor")
            compare(d.result("speaker"), "untested")
        }

        function test_an_answer_stays_with_a_speaker_that_is_unplugged() {
            const d = createTemporaryObject(testComponent, top)
            list(both)
            d.start()
            tryVerify(() => d.opened)
            compare(d.speaker, "Test headset")
            d.proceedButton.run()
            compare(d.result("speaker"), "ok")
            answer({ known: true, inputs: ["Test webcam"], outputs: ["Test monitor"], defaultInput: "Test webcam", defaultOutput: "Test monitor" })
            compare(d.speaker, "Test monitor")
            compare(d.result("speaker"), "untested", "nobody has heard this one")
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
