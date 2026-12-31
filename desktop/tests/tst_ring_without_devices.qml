// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The incoming call's ring and card, and a banner's sound: each asked for by
// the name of the speaker chosen now, with no list of speakers asked for and
// nothing waited for (TASK-1211, TASK-1332). Playing them, over a sound
// server's restart too, is the engine's (sounds_tests.rs and
// tools/ci/sound-restart-test.sh). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    // Wired as Main.qml wires them.
    Component {
        id: soundsComponent
        Item {
            property alias banners: banners
            property alias ringers: ringers
            Ost.NotificationBanners { id: banners }
            Ost.CallRinger { id: ringers; ringtone: "Ring" }
        }
    }

    TestCase {
        name: "RingWithoutDevices"
        when: windowShown

        property var settings: ({})
        property int numbers: 0

        function init() {
            callBackend.ringerOn = false
            settings = {}
            settingsBackend.mockReturns = ({ setting: name => settings[name] || "" })
            callBackend.mockReturns = ({ playSound: () => ++numbers })
            callBackend.mockCalls = []
        }
        function sounds() {
            const s = createTemporaryObject(soundsComponent, top)
            verify(s)
            return s
        }
        function find(item, pred) {
            if (pred(item)) return item
            for (const k of item.children) { const f = find(k, pred); if (f) return f }
            return null
        }
        /// What was asked of the sounds since the last look: "ring ring.mp3
        /// on Dock again and again", or "stop ring".
        function asked() {
            const calls = callBackend.mockCalls.filter(c => c[0] === "playSound" || c[0] === "stopSound" || c[0] === "audioDevices")
            callBackend.mockCalls = []
            return calls.map(c => c[0] === "stopSound" ? "stop " + c[1]
                : c[0] === "audioDevices" ? c[0]
                : c[1] + " " + c[2].split("/").pop() + " on " + (c[3] || "the default") + (c[5] ? " only" : "") + (c[4] ? " again and again" : ""))
        }
        function banner(id) {
            return { id: id, kind: "standard", title: "OST Test", text: "Sound", chatId: "19:sound@unq.gbl.spaces", messageId: "1", senderMri: "", senderName: "OST Test",
                     seconds: 5, sound: "00_teams_basic_notification_r4_default" }
        }

        function test_the_ring_and_the_card_come_at_once() {
            const s = sounds()
            callBackend.ringerOn = true
            s.banners.add({ id: "call", kind: "call", title: "OST Test", senderMri: "", video: false, silent: true })
            // (At once: no turn of the event loop since.)
            verify(s.banners.visible, "the card shows")
            compare(asked(), ["ring ring.mp3 on the default again and again"], "and no list of speakers")
            const decline = find(s.banners.contentItem, i => i.Accessible && i.Accessible.role === Accessible.Button && /Decline/.test(i.Accessible.name))
            verify(decline, "the card's Decline")
            callBackend.ringerOn = false
            compare(asked(), ["stop ring"])
        }

        function test_the_speakers_are_the_settings_ones_as_the_ring_starts() {
            const s = sounds()
            settings = { speakerDevice: "Test headset", secondaryRinger: "Test dock" }
            callBackend.ringerOn = true
            // (The secondary ringer's own speaker or none.)
            compare(asked(), ["ring ring.mp3 on Test headset again and again", "secondRing ring.mp3 on Test dock only again and again"])
            callBackend.ringerOn = false
            compare(asked(), ["stop ring", "stop secondRing"])
            settings = { speakerDevice: "Test dock", secondaryRinger: "none" }
            callBackend.ringerOn = true
            compare(asked(), ["ring ring.mp3 on Test dock again and again"], "chosen since the last ring; no secondary ringer now")
            callBackend.ringerOn = false
            compare(asked(), ["stop ring"])
            settings = { speakerDevice: "default" }
            s.ringers.ringtone = "Beep"
            callBackend.ringerOn = true
            compare(asked(), ["ring beep.mp3 on default again and again"])
        }

        // The first of two calls ringing answered: the other goes on over the
        // call with the beep (TASK-1138).
        function test_another_ringtone_while_it_rings_plays_on() {
            const s = sounds()
            settings = { secondaryRinger: "Test dock" }
            callBackend.ringerOn = true
            compare(asked().length, 2)
            s.ringers.ringtone = "Beep"
            tryVerify(() => callBackend.mockCalls.filter(c => c[0] === "playSound").length === 2)
            compare(asked(), ["ring beep.mp3 on the default again and again", "secondRing beep.mp3 on Test dock only again and again"])
            // Over by then: it stays silent.
            s.ringers.ringtone = "Ring"
            callBackend.ringerOn = false
            let over = false
            Qt.callLater(() => { over = true })
            tryVerify(() => over)
            compare(asked(), ["stop ring", "stop secondRing"])
        }

        function test_a_banners_sound_goes_to_the_speaker_chosen_now() {
            const s = sounds()
            settings = { speakerDevice: "Test headset" }
            s.banners.add(banner("b1"))
            compare(asked(), ["banner 00_teams_basic_notification_r4_default.mp3 on Test headset"])
            verify(s.banners.sound.playing)
            settings = { speakerDevice: "Test dock" }
            s.banners.add(banner("b2"))
            compare(asked(), ["banner 00_teams_basic_notification_r4_default.mp3 on Test dock"], "in place of the first")
            // The first one's end, still on its way: not the second's.
            callBackend.soundEnded(numbers - 1)
            verify(s.banners.sound.playing)
            callBackend.soundEnded(numbers)
            verify(!s.banners.sound.playing)
            const silent = banner("b3")
            silent.silent = true
            s.banners.add(silent)
            compare(asked(), [])
        }
    }
}
