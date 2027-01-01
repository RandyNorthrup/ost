// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop

// One of OST's own sounds, a ring or a notification's, on the speaker of that
// name (TASK-1332). OST plays it itself (CallBackend.playSound), and looks
// the name up each time: Qt's players aim at the number a speaker had as Qt
// listed it, and Qt doesn't list them again once the sound server was started
// again, so a ring went to the default speaker until OST was. Nothing here
// waits for the sound server.
QtObject {
    id: root
    /// Which of OST's voices plays it: each plays one sound at a time.
    required property string voice
    /// The sound's name (assets/sounds).
    property string file
    /// The speaker as the settings name it; "" is the system's default, which
    /// also plays while that one isn't there, unless `only`.
    property string speaker
    property bool only: false
    /// Again and again until it is stopped.
    property bool looped: false
    /// Asked for, and neither stopped nor at its end.
    readonly property bool playing: number !== 0
    property int number: 0

    function play() {
        number = Backends.call.playSound(voice, String(Qt.resolvedUrl("../assets/sounds/" + file + ".mp3")), speaker, looped, only)
    }
    function stop() {
        if (!playing) return
        number = 0
        Backends.call.stopSound(voice)
    }
    readonly property Connections ends: Connections {
        target: Backends.call
        function onSoundEnded(number) { if (number === root.number) root.number = 0 }
    }
}
