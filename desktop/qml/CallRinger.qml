// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtMultimedia
import com.ost.desktop

// The ring of an incoming call: Teams' ringtone, again and again while the
// call backend says so (ringerOn), on the speaker chosen in Settings and on
// the secondary ringer when one is chosen. It takes the speakers it is given
// and never asks for them. Nothing here waits for the sound server: with one
// that stands still, Qt hands it the sound once it answers, and nothing when
// the ring was stopped before (Qt 6.10.2 with PipeWire, TASK-1211).
Item {
    id: root
    visible: false
    /// The ringtone's name, as Settings lists it.
    required property string ringtone
    /// The speakers known now, and the system's default (Qt's audioDevice).
    property var speakers: []
    property var defaultSpeaker: null
    /// Settings' speaker and Secondary ringer, read as a ring starts (the
    /// settings don't notify).
    property string wanted: ""
    property string wantedSecond: ""
    /// The ringers, once made.
    readonly property Ringers item: loader.item as Ringers

    function named(name) {
        return speakers.find(d => d.description === name || d.id == name) || null
    }
    function start() {
        wanted = Backends.settings.setting("speakerDevice")
        wantedSecond = Backends.settings.setting("secondaryRinger")
        loader.active = true
        item.ringer.play()
        startSecond()
    }
    // (Another ringtone while it rings, as when the first of two calls
    // ringing is answered: a player given a new file stops.)
    onRingtoneChanged: Qt.callLater(root.ringOn)
    function ringOn() { if (Backends.call.ringerOn) root.start() }
    function startSecond() { if (Backends.call.ringerOn && item.secondRinger.device) item.secondRinger.play() }
    function stop() {
        if (!item) return
        item.ringer.stop()
        item.secondRinger.stop()
    }
    Connections {
        target: Backends.call
        function onRingerOnChanged() { if (Backends.call.ringerOn) root.start(); else root.stop() }
    }

    // (Follows the devices while it rings: unplugged, the default; back
    // again, the chosen one. With none known it stays on Qt's own default.)
    component Speaker: AudioOutput {
        property var chosen
        onChosenChanged: if (chosen) device = chosen
    }
    component SecondRinger: MediaPlayer {
        /// The secondary ringer's speaker, nothing without one.
        property var device
    }
    component Ringers: QtObject {
        readonly property MediaPlayer ringer: MediaPlayer {
            id: ringer
            source: "../assets/sounds/" + root.ringtone.toLowerCase() + ".mp3"
            loops: MediaPlayer.Infinite
            audioOutput: Speaker { chosen: root.named(root.wanted) || root.defaultSpeaker }
            onErrorOccurred: (e, msg) => console.warn("RINGER error", source, msg)
            onPlayingChanged: console.info("RINGER", ringer.playing ? "playing" : "stopped", ringer.source)
        }
        readonly property SecondRinger secondRinger: SecondRinger {
            id: secondRinger
            source: ringer.source
            loops: MediaPlayer.Infinite
            device: root.named(root.wantedSecond)
            // (Known, or plugged in, only after the ring began: it joins in,
            // once its output has the speaker too.)
            onDeviceChanged: Qt.callLater(root.startSecond)
            audioOutput: Speaker { chosen: secondRinger.device || root.defaultSpeaker }
        }
    }
    // Made the first time a call rings (TASK-0505: a media player opens its
    // file and the media backend when it's made).
    Loader {
        id: loader
        active: false
        sourceComponent: Component { Ringers {} }
    }
}
