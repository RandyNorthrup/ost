// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --avatar-timing
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --avatar-timing=<seconds> (TASK-0853, signed in): what the avatars on
    // screen show, from the first frame: AVATARTIME lines (ms since this
    // timer started, the wall clock, and how many show a photo, initials,
    // the unknown-name state or "?") on every change; then a 1:1 chat's
    // person's profile card is opened and its 100 px avatar sampled every
    // frame until it shows their photo (PROFILETIME lines, from the
    // request). Quits after <seconds>.
    Timer {
        readonly property int secs: parseInt((Qt.application.arguments.find(a => a.startsWith("--avatar-timing=")) || "--avatar-timing=0").slice(16)) || 0
        running: Qt.application.arguments.some(a => a.startsWith("--avatar-timing=")) && secs > 0
        interval: 16; repeat: true
        property real started: 0
        property string last: ""
        property real profileAt: 0
        property string profileLast: ""
        property bool profileDone: false
        property real walked: 0
        property int photos: 0
        onTriggered: {
            const now = Date.now()
            if (!started) { started = now; console.warn("AVATARTIME start", now) }
            const t = now - started
            // What an avatar shows: its photo, initials, the unknown-name
            // state (no name yet), or "?" (before TASK-0853).
            const shows = a => a.shows !== undefined ? a.shows : a.picShown ? "photo" : (a.group || a.meeting || a.phone || a.initialsText) ? "glyph" : a.initials(a.name) === "?" ? "question" : "initials"
            // (The whole window every 50 ms; the profile card every frame.)
            if (now - walked >= 50) {
                walked = now
                const all = []
                const walk = it => { if (!it || !it.visible) return; if (it.photoId !== undefined && it.picShown !== undefined && it.width > 0) all.push(it); for (var c of it.children) walk(c) }
                walk(window.contentItem)
                const n = { photo: 0, initials: 0, unknown: 0, question: 0, glyph: 0 }
                all.forEach(a => { var k = shows(a); n[k] = (n[k] || 0) + 1 })
                photos = n.photo
                const s = "photo " + n.photo + " initials " + n.initials + " unknown " + n.unknown + " question " + n.question + " glyph " + n.glyph
                if (s !== last) { last = s; console.warn("AVATARTIME", t, now, s) }
            }
            const n = { photo: photos }
            // The profile card, once the chat list has its 1:1 chats (a
            // second after the first photo, or at half time).
            const c11 = chatList.chats.find(c => !!c.peerMri && String(c.peerMri).indexOf("8:orgid:") === 0)
            if (!profileAt && c11 && (n.photo > 0 && t > 3000 || t > secs * 500)) {
                profileAt = now; console.warn("PROFILETIME open", c11.peerMri, now); backend.requestProfile(c11.peerMri, c11.name || "", "")
            }
            if (profileAt && !profileDone) {
                const card = window.profileCard
                const big = []
                const walkCard = it => { if (!it) return; if (it.photoId !== undefined && it.picShown !== undefined && it.size === 100) big.push(it); for (var c of it.children) walkCard(c) }
                if (card) walkCard(card.contentItem || card)
                const ps = big.length ? shows(big[0]) + " name " + JSON.stringify(big[0].name) : "no card avatar"
                if (ps !== profileLast) { profileLast = ps; console.warn("PROFILETIME", now - profileAt, ps) }
                if (big.length && big[0].picShown) profileDone = true
            }
            if (t > secs * 1000) { console.warn("AVATARTIME done"); Qt.quit() }
        }
    }
    ]
}
