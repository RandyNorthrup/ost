// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The voice profile dialog (VoiceCaptureDialog.qml) with its component
// behaviour bound (TASK-0782): its level meter's 13 bars are drawn from
// the dialog's level, filled left to right in the brand colour, the rest
// in Teams' grey.
Item {
    id: top
    width: 800
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    CallBackend { id: callBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.call = callBackend
    }

    TestCase {
        name: "VoiceCaptureDialog"
        when: windowShown

        function bars(item) {
            for (let i = 0; i < item.children.length; i++) {
                const k = item.children[i]
                if (k.model === 13 && k.count !== undefined) return k
                const r = bars(k)
                if (r) return r
            }
            return null
        }

        function test_the_meter_fills_with_the_level() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/VoiceCaptureDialog.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const d = createTemporaryObject(c, top)
            verify(d)
            d.show()
            tryVerify(() => d.opened, 2000)
            d.level = 50
            const rep = bars(d.contentItem)
            verify(rep, "the meter")
            compare(rep.count, 13)
            const grey = d.th.pick("#BDBDBD", "#5C5C5C", "#000000")
            for (let i = 0; i < 13; i++) {
                const want = (i + 1) / 13 <= 0.5 + 0.0001 ? d.th.brandFill : grey
                verify(Qt.colorEqual(rep.itemAt(i).color, want), "bar " + i + ": " + rep.itemAt(i).color)
            }
            d.level = 0
            for (let i = 0; i < 13; i++) verify(Qt.colorEqual(rep.itemAt(i).color, grey), "bar " + i + " at 0")
            d.close()
        }

        function calls(name) { return callBackend.mockCalls.filter(c => c[0] === name) }
        function button(item, label) {
            for (const k of item.children) { if (k.label === label && k.clicked) return k; const r = button(k, label); if (r) return r }
            return null
        }
        function shown(d, label) { const b = button(d.contentItem, label); return b && b.visible ? b : null }
        /// The dialog with "Start voice capture" pressed and its microphone still opening.
        function opening() {
            callBackend.mockCalls = []
            callBackend.mockReturns = { audioDevices: JSON.stringify({ inputs: ["Desk mic", "Headset"], outputs: [] }) }
            const d = createTemporaryObject(Qt.createComponent(Qt.resolvedUrl("../qml/VoiceCaptureDialog.qml")), top)
            verify(d)
            d.show()
            tryVerify(() => d.opened, 2000)
            d.picked = "Headset"
            shown(d, "Start voice capture").clicked()
            compare(calls("voiceCaptureStart"), [["voiceCaptureStart", "Headset"]])
            compare(d.phase, "starting")
            return d
        }
        // A microphone can take seconds to open (TASK-1333): until it says it
        // has, nothing is recorded, and a second click starts no second one.
        function test_a_microphone_that_opens_late() {
            const d = opening(), start = shown(d, "Start voice capture")
            verify(start.enabled, "it keeps the keyboard")
            start.clicked()
            compare(calls("voiceCaptureStart").length, 1)
            compare(calls("voiceCaptureEnd").length, 0)
            callBackend.voiceCaptureStarted(true)
            compare(d.phase, "listening")
            shown(d, "End voice capture").clicked()
            compare(calls("voiceCaptureEnd").length, 1)
            compare(d.phase, "learning")
            d.close()
            compare(calls("voiceCaptureCancel").length, 0)
        }
        function test_a_microphone_that_does_not_open() {
            const d = opening()
            callBackend.voiceCaptureStarted(false)
            compare(d.phase, "error")
            compare(d.errorText, "Error: Voice Enrollment Failed. Try using a different mic, and start your voice capture again.")
            shown(d, "Start voice capture").clicked()
            compare(d.phase, "starting")
            compare(d.errorCode, "")
            compare(calls("voiceCaptureStart").length, 2)
            d.close()
        }
        function test_closed_while_the_microphone_opens() {
            const d = opening()
            shown(d, "Cancel").clicked()
            tryVerify(() => !d.visible, 2000)
            compare(calls("voiceCaptureCancel").length, 1)
            compare(d.phase, "idle")
            // (An answer that was on its way changes nothing.)
            d.show()
            tryVerify(() => d.opened, 2000)
            callBackend.voiceCaptureStarted(true)
            compare(d.phase, "idle")
            d.close()
        }
    }
}
