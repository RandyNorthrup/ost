// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --masked-meeting-test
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

    // --masked-meeting-test[=<dir>] (TASK-0642): a stand-in meeting that
    // hides attendees' names (backend.harnessMaskedMeeting: stand-in
    // people fed through the backend's masking, no account), then every
    // view of it walked: the People pane, the meeting chat (in the call
    // window and the main window), live captions and the transcript, and
    // the hidden person's profile card. Every text, accessible name,
    // picture and photo on screen is read; any of the hidden people's
    // names, address, ids or photos is a leak. The presenter's name and
    // photo must show (the walk sees the views). Logs MASKWALK PASS, or
    // MASKWALK FAIL with each leak, then quits; with <dir>, a picture of
    // each view (masked-*.png).
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a === "--masked-meeting-test" || a.startsWith("--masked-meeting-test=")) || ""
        readonly property string dir: arg.indexOf("=") > 0 ? arg.slice(arg.indexOf("=") + 1) : ""
        property int step: 0
        property var info: ({})
        property var seen: []
        property var views: []
        property var problems: []
        running: arg !== ""
        interval: 500
        repeat: true
        function walk(root, view) {
            var found = []
            var visited = []
            var visit = function (it, depth) {
                if (!it || depth > 120 || visited.indexOf(it) >= 0) return
                visited.push(it)
                var keys = ["text", "photo", "source", "title", "placeholderText", "toolTipText", "tip"]
                for (var i = 0; i < keys.length; i++) {
                    try { var v = it[keys[i]]; if (typeof v === "string" && v.length > 0) found.push(v); else if (v && typeof v.toString === "function" && keys[i] === "source") found.push(String(v)) } catch (e) {}
                }
                try { if (it.visible !== false && it.Accessible && it.Accessible.name) found.push(it.Accessible.name) } catch (e) {}
                var kids = []
                try { var c = it.children || []; for (var j = 0; j < c.length; j++) kids.push(c[j]) } catch (e) {}
                try { if (it.contentItem) kids.push(it.contentItem) } catch (e) {}
                try { if (it.item) kids.push(it.item) } catch (e) {}
                for (var k = 0; k < kids.length; k++) visit(kids[k], depth + 1)
            }
            visit(root, 0)
            views.push(view + " " + found.length)
            seen = seen.concat(found)
            return found
        }
        function shot(cw, name) {
            if (dir !== "") cw.contentItem.grabToImage(r => r.saveToFile(dir + "/masked-" + name + ".png"))
        }
        function finish() {
            const text = seen.join("\n").toLowerCase()
            for (const n of info.never || [])
                if (text.indexOf(String(n).toLowerCase()) >= 0) problems.push("leak: " + n + " in " + seen.filter(t => t.toLowerCase().indexOf(String(n).toLowerCase()) >= 0).slice(0, 3).join(" | "))
            for (const n of info.always || [])
                if (text.indexOf(String(n).toLowerCase()) < 0) problems.push("not shown (the walk can't see the views): " + n)
            if (info.photo && seen.indexOf(info.photo) < 0) problems.push("the presenter's photo isn't shown (the walk can't see photos)")
            console.warn("MASKWALK views", JSON.stringify(views))
            if (problems.length === 0) console.warn("MASKWALK PASS", seen.length, "strings read")
            else for (const p of problems) console.warn("MASKWALK FAIL", p)
            Qt.quit()
        }
        onTriggered: {
            step++
            const cw = callWindowHolder.item
            if (step === 1) {
                info = JSON.parse(backend.harnessMaskedMeeting() || "{}")
                if (!info.thread) { problems.push("no stand-in meeting (not a test-harness build?)"); finish() }
            } else if (step < 6) {
                return
            } else if (step === 6) {
                if (!cw) { problems.push("the call window didn't open"); finish(); return }
                cw.side = "people"
            } else if (step === 9) {
                walk(cw.contentItem, "people"); shot(cw, "people")
                cw.side = "chat"
            } else if (step === 12) {
                // (Opening the chat pane selects the meeting chat, whose
                // load can't reach the service here: its stand-in again.)
                backend.harnessMaskedMeeting()
            } else if (step === 16) {
                walk(cw.contentItem, "chat"); shot(cw, "chat")
                walk(window.contentItem, "main window")
                cw.captionsOn = true
            } else if (step === 19) {
                walk(cw.contentItem, "captions"); shot(cw, "captions")
                cw.side = "transcript"
            } else if (step === 22) {
                walk(cw.contentItem, "transcript"); shot(cw, "transcript")
                backend.loadProfileCard(info.hidden)
            } else if (step === 23) {
                const card = JSON.parse(backend.profileCardJson || "{}")
                if (card.masked !== true || card.displayName || card.mail) problems.push("the hidden person's profile card: " + backend.profileCardJson)
                if (backend.photoFor(info.hidden, "Attendee") !== "") problems.push("the hidden person's photo by id")
                if (backend.photoKept(info.hidden, "Attendee") !== "") problems.push("the hidden person's kept photo by id")
                finish()
            }
        }
    }
    ]
}
