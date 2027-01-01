// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop

// The ring of an incoming call: Teams' ringtone, again and again while the
// call backend says so (ringerOn), on the speaker chosen in Settings and on
// the secondary ringer when one is chosen. While it rings it follows them:
// unplugged, the default speaker rings and the secondary one is silent; back
// again (or the sound server started again), they ring as before. It never
// asks for the speakers and never waits for the sound server (TASK-1211,
// TASK-1332).
Item {
    id: root
    visible: false
    /// The ringtone's name, as Settings lists it.
    required property string ringtone
    readonly property OwnSound ringer: OwnSound { voice: "ring"; looped: true; file: root.ringtone.toLowerCase() }
    readonly property OwnSound secondRinger: OwnSound { voice: "secondRing"; looped: true; only: true; file: root.ringtone.toLowerCase() }

    // (The settings are read as a ring starts: they don't notify.)
    function start() {
        ringer.speaker = Backends.settings.setting("speakerDevice")
        ringer.play()
        const second = Backends.settings.setting("secondaryRinger")
        if (!second || second === "none") { secondRinger.stop(); return }
        secondRinger.speaker = second
        secondRinger.play()
    }
    // (Another ringtone while it rings, as when the first of two calls
    // ringing is answered.)
    onRingtoneChanged: Qt.callLater(root.ringOn)
    function ringOn() { if (Backends.call.ringerOn) root.start() }
    function stop() {
        ringer.stop()
        secondRinger.stop()
    }
    Connections {
        target: Backends.call
        function onRingerOnChanged() { if (Backends.call.ringerOn) root.start(); else root.stop() }
    }
}
