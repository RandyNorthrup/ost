// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sound-device-test
//
// A test-harness mode (TASK-1202). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has the flag
// above, in its own context: Main.qml's ids (window, banners, ringers,
// callBackend, settingsBackend) are in scope here.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --sound-device-test[=<speaker>][,<seconds>]: which speaker OST's
    // sounds go to, with no account. Settings ▸ Devices' speaker set to
    // <speaker> (as Settings saves it, a name from the call backend's list;
    // none: the default), then for <seconds> (60), every 10 s: a banner's
    // sound, and 5 s later the ring, for 3 s, as a ringing call starts it
    // (CallRinger). SOUNDDEV lines (with the time, ISO) give
    // the speakers OST lists and how long that list took (ms), and for each
    // sound how long starting it held the main thread, and whether the
    // banner's before had come to its end. The speaker each sound went to
    // is in the engine's lines ("sound: playing", RUST_LOG=info).
    // tools/ci/sound-restart-test.sh runs it over a sound server's restart.
    Timer {
        readonly property string arg: (Qt.application.arguments.find(a => a === "--sound-device-test" || a.indexOf("--sound-device-test=") === 0) || "")
        readonly property string speaker: arg.indexOf("=") > 0 ? arg.slice(arg.indexOf("=") + 1).split(",")[0] : ""
        readonly property int seconds: parseInt(arg.split(",")[1] || "60")
        property int step: 0
        property Timer ringOver: Timer {
            interval: 3000
            onTriggered: { ringers.stop(); console.warn("SOUNDDEV", new Date().toISOString(), "silent") }
        }
        running: Qt.application.arguments.some(a => a === "--sound-device-test" || a.indexOf("--sound-device-test=") === 0)
        interval: 5000
        repeat: true
        onTriggered: {
            const log = (...a) => console.warn("SOUNDDEV", "t=" + step * 5, new Date().toISOString(), ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (step === 0) {
                if (speaker) settingsBackend.setSetting("speakerDevice", speaker)
                log("chosen", speaker || "(default)")
            }
            if (step % 2 === 1) {
                const t1 = Date.now()
                log("ring")
                ringers.start()
                ringOver.restart()
                log("ringing", { startMs: Date.now() - t1, speaker: ringers.ringer.speaker, second: ringers.secondRinger.playing, bannerEnded: !banners.sound.playing })
                step++
                return
            }
            const t0 = Date.now()
            let live = {}
            try { live = JSON.parse(callBackend.audioDevices()) } catch (e) {}
            const ms = Date.now() - t0
            log("pipewire", { known: live.known, outputs: live.outputs || [], defaultOutput: live.defaultOutput || "" }, "ms", ms)
            if (step * 5 >= seconds) { running = false; log("done"); return }
            log("banner")
            const t2 = Date.now()
            banners.add({ id: "sd" + step, kind: "standard", title: "OST Test", text: "Sound device check", chatId: "19:sounddevice@unq.gbl.spaces",
                          messageId: String(step), senderMri: "", senderName: "OST Test", seconds: 3, sound: "00_teams_basic_notification_r4_default" })
            log("sounds", { banner: banners.sound.speaker, bannerMs: Date.now() - t2 })
            step++
        }
    }
    ]
}
