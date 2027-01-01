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
    // sound, and 5 s later the ringer (until the next banner), its
    // speaker chosen as a ringing call's is (CallRinger). SOUNDDEV lines
    // (with the time, ISO) give Qt's speakers and microphones (the clip
    // recorder's Mic menu lists those), the call backend's speakers and how
    // long that list took (ms), and each sound's speaker; a ring's line
    // also how long choosing its speaker took, and how long starting it
    // held the main thread; a banner's, how long showing it did.
    Timer {
        readonly property string arg: (Qt.application.arguments.find(a => a === "--sound-device-test" || a.indexOf("--sound-device-test=") === 0) || "")
        readonly property string speaker: arg.indexOf("=") > 0 ? arg.slice(arg.indexOf("=") + 1).split(",")[0] : ""
        readonly property int seconds: parseInt(arg.split(",")[1] || "60")
        property int step: 0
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
                // The ring, as a ringing call's: the ringer's own binding
                // chooses its speaker; chooseMs is that choice made again.
                log("ring")
                const t1 = Date.now()
                const d = ringers.named(settingsBackend.setting("speakerDevice")) || banners.outputDefault
                const chose = Date.now() - t1
                ringers.start()
                const started = Date.now() - t1 - chose
                const r = ringers.item
                log("ringing", { ringer: r.ringer.audioOutput.device.description, chosenNow: d.description, chooseMs: chose, startMs: started,
                                 playing: r.ringer.playing, second: r.secondRinger.device ? r.secondRinger.device.description : null })
                step++
                return
            }
            ringers.stop()
            const t0 = Date.now()
            let live = {}
            try { live = JSON.parse(callBackend.audioDevices()) } catch (e) {}
            const ms = Date.now() - t0
            log("qt", banners.outputList.map(d => ({ id: String(d.id), description: d.description, isDefault: d.isDefault })))
            log("qt-inputs", banners.outputs.audioInputs.map(d => ({ id: String(d.id), description: d.description, isDefault: d.isDefault })))
            log("pipewire", { known: live.known, outputs: live.outputs || [], defaultOutput: live.defaultOutput || "" }, "ms", ms)
            if (step * 5 >= seconds) { running = false; log("done"); return }
            log("banner")
            const t2 = Date.now()
            banners.add({ id: "sd" + step, kind: "standard", title: "OST Test", text: "Sound device check", chatId: "19:sounddevice@unq.gbl.spaces",
                          messageId: String(step), senderMri: "", senderName: "OST Test", seconds: 3, sound: "00_teams_basic_notification_r4_default" })
            const showed = Date.now() - t2
            const banner = banners.speakerNow()
            log("sounds", { banner: banner ? banner.description : null, bannerMs: showed })
            step++
        }
    }
    ]
}
