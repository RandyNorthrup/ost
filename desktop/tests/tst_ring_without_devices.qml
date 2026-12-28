// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtMultimedia
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The incoming call's ring and card, and a banner's sound, while the sound
// server is silent (TASK-1211): with the speakers not known the card and its
// buttons show at once and nothing asks for a list; a ring that is over
// stays silent when the speakers come; a banner's sound that wasn't heard in
// time is dropped, one that plays isn't. Offscreen (tools/ci/qml-tests.sh).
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
            Ost.CallRinger {
                id: ringers
                ringtone: "Ring"
                speakers: banners.outputList
                defaultSpeaker: banners.outputDefault
            }
        }
    }

    Component { id: ringerComponent; Ost.CallRinger { ringtone: "Ring" } }

    TestCase {
        name: "RingWithoutDevices"
        when: windowShown

        function init() { callBackend.ringerOn = false; callBackend.mockCalls = [] }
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

        function test_the_ring_and_the_card_dont_wait_for_the_devices() {
            const s = sounds()
            callBackend.ringerOn = true
            s.banners.add({ id: "call", kind: "call", title: "OST Test", senderMri: "", video: false, silent: true })
            // (At once: no turn of the event loop since.)
            verify(s.banners.visible, "the card shows")
            compare(s.banners.outputs, null, "nothing asked for the speakers")
            compare(callBackend.mockCalls.filter(c => c[0] === "audioDevices"), [])
            const decline = find(s.banners.contentItem, i => i.Accessible && i.Accessible.role === Accessible.Button && /Decline/.test(i.Accessible.name))
            verify(decline, "the card's Decline")
            tryCompare(s.ringers.item.ringer, "playbackState", MediaPlayer.PlayingState)
            compare(s.banners.outputs, null, "and the ring plays, still without them")
        }

        function test_a_ring_that_is_over_stays_silent() {
            const s = sounds()
            callBackend.ringerOn = true
            callBackend.ringerOn = false
            s.banners.readDevices()
            // (Its file is loaded: it would play from here on.)
            tryCompare(s.ringers.item.ringer, "mediaStatus", MediaPlayer.LoadedMedia)
            tryCompare(s.ringers.item.secondRinger, "mediaStatus", MediaPlayer.LoadedMedia)
            compare(s.ringers.item.ringer.playbackState, MediaPlayer.StoppedState)
            compare(s.ringers.item.secondRinger.playbackState, MediaPlayer.StoppedState)
        }

        function test_the_speaker_is_the_settings_one_as_the_ring_starts() {
            // (Stand-ins for Qt's audio devices: there are none in CI. Qt's
            // AudioOutput doesn't take them, and logs that.)
            const headset = { id: "h", description: "Test headset" }, monitor = { id: "m", description: "Test monitor" }, dock = { id: "d", description: "Test dock" }
            const s = createTemporaryObject(ringerComponent, top, { speakers: [monitor, headset, dock], defaultSpeaker: monitor })
            verify(s)
            const names = { speakerDevice: "Test headset", secondaryRinger: "Test dock" }
            settingsBackend.mockReturns = ({ setting: name => names[name] || "" })
            callBackend.ringerOn = true
            compare(s.item.ringer.audioOutput.chosen.id, "h", "by its name")
            compare(s.item.secondRinger.audioOutput.chosen.id, "d")
            tryCompare(s.item.secondRinger, "playbackState", MediaPlayer.PlayingState)
            s.speakers = [monitor, dock]
            compare(s.item.ringer.audioOutput.chosen.id, "m", "unplugged: the default")
            s.speakers = [monitor, dock, headset]
            compare(s.item.ringer.audioOutput.chosen.id, "h", "back again")
            callBackend.ringerOn = false
            names.speakerDevice = "Test dock"
            names.secondaryRinger = "none"
            callBackend.ringerOn = true
            compare(s.item.ringer.audioOutput.chosen.id, "d", "chosen since the last ring")
            compare(s.item.secondRinger.playbackState, MediaPlayer.StoppedState, "no secondary ringer now")
        }

        // The first of two calls ringing answered: the other goes on over the
        // call with the beep (TASK-1138). A player given a new file stops.
        function test_another_ringtone_while_it_rings_plays_on() {
            const s = createTemporaryObject(ringerComponent, top)
            verify(s)
            callBackend.ringerOn = true
            tryCompare(s.item.ringer, "playbackState", MediaPlayer.PlayingState)
            s.ringtone = "Beep"
            verify(String(s.item.ringer.source).endsWith("beep.mp3"))
            tryCompare(s.item.ringer, "playbackState", MediaPlayer.PlayingState)
            // Over by then: it stays silent.
            s.ringtone = "Ring"
            callBackend.ringerOn = false
            nextTurn()
            compare(s.item.ringer.playbackState, MediaPlayer.StoppedState)
        }

        // What the ringer does once this turn is over is done after this.
        function nextTurn() {
            let over = false
            Qt.callLater(() => { over = true })
            tryVerify(() => over)
        }

        function test_a_secondary_ringer_known_later_joins_the_ring() {
            const monitor = { id: "m", description: "Test monitor" }, dock = { id: "d", description: "Test dock" }
            const s = createTemporaryObject(ringerComponent, top)
            verify(s)
            let second = "Test dock"
            settingsBackend.mockReturns = ({ setting: name => name === "secondaryRinger" ? second : "" })
            callBackend.ringerOn = true
            tryCompare(s.item.ringer, "playbackState", MediaPlayer.PlayingState)
            compare(s.item.secondRinger.playbackState, MediaPlayer.StoppedState, "its speaker isn't known")
            s.speakers = [monitor, dock]
            tryCompare(s.item.secondRinger, "playbackState", MediaPlayer.PlayingState)
            callBackend.ringerOn = false
            compare(s.item.secondRinger.playbackState, MediaPlayer.StoppedState)
            // The ring is over: a speaker that comes starts nothing.
            s.speakers = []
            s.speakers = [monitor, dock]
            nextTurn()
            compare(s.item.secondRinger.playbackState, MediaPlayer.StoppedState, "after the ring")
            // Nor does one that comes just before the ring ends.
            s.speakers = []
            callBackend.ringerOn = true
            s.speakers = [monitor, dock]
            callBackend.ringerOn = false
            nextTurn()
            compare(s.item.secondRinger.playbackState, MediaPlayer.StoppedState, "as the ring ends")
            // No secondary ringer chosen: the speakers' coming changes nothing.
            second = "none"
            s.speakers = []
            callBackend.ringerOn = true
            s.speakers = [monitor, dock]
            nextTurn()
            compare(s.item.secondRinger.playbackState, MediaPlayer.StoppedState, "none chosen")
        }

        function test_a_banners_sound_that_comes_too_late_is_dropped() {
            const s = sounds()
            s.banners.add({ id: "b1", kind: "standard", title: "OST Test", text: "Late", chatId: "19:late@unq.gbl.spaces", messageId: "1", senderMri: "", senderName: "OST Test",
                            seconds: 5, sound: "00_teams_basic_notification_r4_default" })
            compare(s.banners.outputs, null, "nothing asked for the speakers")
            const player = s.banners.soundForTest()
            tryCompare(player, "playbackState", MediaPlayer.PlayingState)
            // (Not a moment of it heard yet, as with a silent server.)
            s.banners.dropLateSound()
            compare(player.playbackState, MediaPlayer.StoppedState)
            // One that is being heard goes on (stopped, it would be back at 0).
            player.play()
            tryVerify(() => player.position >= 200)
            s.banners.dropLateSound()
            verify(player.position >= 200, "goes on")
        }
    }
}
