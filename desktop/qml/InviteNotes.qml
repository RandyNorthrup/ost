// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// An invitation's notes (Add an agenda on its page beside Activity,
// TASK-0936): the meeting's Loop notes read from its collab object, or made
// as Teams 26334 makes them (reserve, make the page, commit), through the
// backend's call_notes_request kinds meetingNotes and meetingNotesMade.
// MeetingForm draws it; the race rules live here so tst_invite_notes.qml
// can hold them:
// - every request's id carries `gen`, which reset() moves on for another
//   event, so an earlier event's late answer (an error too, which carries
//   no calendar id) changes nothing (Codex on #843);
// - read(), run once the event's details are in, starts only when nothing
//   is in progress for this event, so notes being made aren't cut short.
QtObject {
    id: notes
    /// callNotesRequest(kind, id, json) and the signal callNotesReply(id, json).
    required property var backend
    /// {threadId, organizer ("oid@tid"), title, joinUrl, iCalUid}.
    property var meeting: ({})
    /// The meeting's notes can be read and made (a Teams meeting whose chat,
    /// organizer and calendar id are known).
    property bool possible: false
    /// An invitation's page (the form's inviteLayout).
    property bool active: false

    /// "", "reading" (its collab object asked), "reserving" (Add an agenda
    /// pressed), "waiting" (someone else is making them), "creating" (the
    /// Loop page being made), "ready" (shown) or "error".
    property string phase: ""
    property string url: ""
    property string title: ""
    /// The page shown is being made here (it stays that page once committed).
    property bool create: false
    /// The page made here was committed to the meeting's collab object.
    property bool committed: false
    /// The page made, kept while its commit is asked again.
    property var made: null
    property bool commitFailed: false
    property int gen: 0
    property int seq: 0

    /// The notes' page to load (made here, or the one they have).
    signal pageWanted()
    /// The page loaded so far isn't this event's.
    signal pageCleared()

    function request(kind, extra) {
        notes.backend.callNotesRequest(kind, "invnotes" + gen + "." + (++seq), JSON.stringify(Object.assign({}, meeting, extra || {})))
    }
    /// Another event opens in the form: nothing of the last one's stays.
    function reset() {
        gen++
        phase = ""; url = ""; create = false; committed = false; made = null; commitFailed = false
        waitTimer.stop()
        notes.pageCleared()
    }
    function read() {
        if (phase !== "" || !active || !possible) return
        phase = "reading"; request("meetingNotes", {})
    }
    function add() {
        if (["reserving", "waiting", "creating", "ready"].indexOf(phase) >= 0 || !possible) return
        phase = "reserving"; request("meetingNotes", { make: "1" })
    }
    /// The page made (its link, drive and item): its commit.
    function created(componentUrl, info) {
        url = componentUrl
        made = { componentUrl: componentUrl, driveId: (info || {}).driveId || "", itemId: (info || {}).itemId || "" }
        request("meetingNotesMade", made)
    }
    function retryCommit() {
        if (!made) return
        commitFailed = false
        request("meetingNotesMade", made)
    }
    function handle(id, json) {
        if (String(id).indexOf("invnotes" + gen + ".") !== 0) return
        let v = {}
        try { v = JSON.parse(json) } catch (e) {}
        if (v.iCalUid && v.iCalUid !== (meeting.iCalUid || "")) return
        console.info("INVITENOTES", phase, JSON.stringify({ url: !!v.url, source: v.source || "", create: !!v.create, waiting: !!v.waiting, error: v.error || "" }))
        // (A page made whose commit failed stays, its commit asked again by
        // Try again: the backend keeps the claim until it succeeds.)
        if (v.error && phase === "creating" && made) { commitFailed = true; return }
        if (v.error) { phase = phase === "reading" ? "" : "error"; return }
        if (v.source === "made") { committed = true; commitFailed = false }
        if (v.url) { url = v.url; if (v.source !== "made") { create = false; phase = "ready"; notes.pageWanted() } return }
        if (v.create) { title = v.title || ""; create = true; phase = "creating"; notes.pageWanted(); return }
        if (v.waiting) { phase = "waiting"; waitTimer.restart(); return }
        if (phase === "reading") phase = ""
    }
    property Connections replies: Connections {
        target: notes.backend
        function onCallNotesReply(id, json) { notes.handle(id, json) }
    }
    // Someone else is making them: ask again (Teams asks the collab object
    // again too).
    property Timer waitTimer: Timer {
        interval: 10000
        onTriggered: if (notes.phase === "waiting") { notes.phase = ""; notes.add() }
    }
}
