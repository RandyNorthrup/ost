// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// An invitation's notes (InviteNotes.qml, TASK-0936): the two race rules
// Codex found on #843, held without a live run.
// - A reply to an earlier event's request (its id's generation), an error
//   included, which carries no calendar id, changes nothing once the form
//   has moved to another event.
// - The event's details arriving (read()) while Add an agenda's notes are
//   being made don't reset them.
Item {
    id: root

    // The backend's notes requests and replies, recorded.
    QtObject {
        id: fakeBackend
        signal callNotesReply(string id, string json)
        property var sent: []
        function callNotesRequest(kind, id, payload) { sent = sent.concat([{ kind: kind, id: id, payload: JSON.parse(payload) }]) }
    }

    Ost.InviteNotes {
        id: notes
        backend: fakeBackend
        possible: true
        active: true
    }
    SignalSpy { id: wanted; target: notes; signalName: "pageWanted" }
    SignalSpy { id: cleared; target: notes; signalName: "pageCleared" }

    TestCase {
        name: "InviteNotes"

        function meeting(uid) {
            return { threadId: "19:meeting_" + uid + "@thread.v2", organizer: "o@t", title: "OST TEST " + uid, joinUrl: "", iCalUid: uid }
        }
        function init() {
            fakeBackend.sent = []
            notes.meeting = meeting("A")
            notes.reset()
            wanted.clear(); cleared.clear()
        }

        function test_an_earlier_events_late_answer_changes_nothing() {
            // Meeting A's notes asked for; the form moves to meeting B, whose
            // notes are then shown.
            notes.read()
            compare(fakeBackend.sent.length, 1)
            const askedA = fakeBackend.sent[0].id
            compare(fakeBackend.sent[0].kind, "meetingNotes")
            compare(fakeBackend.sent[0].payload.iCalUid, "A")
            notes.meeting = meeting("B")
            notes.reset()
            compare(cleared.count, 1)
            notes.read()
            const askedB = fakeBackend.sent[1].id
            verify(askedA !== askedB)
            fakeBackend.callNotesReply(askedB, JSON.stringify({ url: "https://x/:fl:/b", source: "collab", iCalUid: "B" }))
            compare(notes.phase, "ready")
            compare(notes.url, "https://x/:fl:/b")
            // A's late failure (no calendar id in an error) and a late answer
            // naming A's notes: B stays as it is.
            fakeBackend.callNotesReply(askedA, JSON.stringify({ error: "The collab object service answered 503" }))
            compare(notes.phase, "ready")
            fakeBackend.callNotesReply(askedA, JSON.stringify({ url: "https://x/:fl:/a", source: "collab" }))
            compare(notes.url, "https://x/:fl:/b")
            compare(wanted.count, 1)
            // (The current event's own error still counts.)
            notes.reset(); notes.add()
            fakeBackend.callNotesReply(fakeBackend.sent[fakeBackend.sent.length - 1].id, JSON.stringify({ error: "x" }))
            compare(notes.phase, "error")
        }

        function test_details_arriving_while_notes_are_made_dont_reset_them() {
            // Add an agenda pressed before the event's details are in.
            notes.add()
            compare(notes.phase, "reserving")
            compare(fakeBackend.sent[0].payload.make, "1")
            fakeBackend.callNotesReply(fakeBackend.sent[0].id, JSON.stringify({ create: true, title: "OST TEST A", iCalUid: "A" }))
            compare(notes.phase, "creating")
            compare(wanted.count, 1)
            // The details arrive: nothing is asked again, nothing reset.
            notes.read()
            compare(notes.phase, "creating")
            compare(fakeBackend.sent.length, 1)
            compare(cleared.count, 0)
            // The page made is committed as before.
            notes.created("https://x/:fl:/made", { driveId: "d", itemId: "i" })
            compare(fakeBackend.sent[1].kind, "meetingNotesMade")
            compare(fakeBackend.sent[1].payload.itemId, "i")
            fakeBackend.callNotesReply(fakeBackend.sent[1].id, JSON.stringify({ url: "https://x/:fl:/made?nav=1", source: "made", iCalUid: "A" }))
            verify(notes.committed)
            compare(notes.phase, "creating")
            notes.read()
            compare(fakeBackend.sent.length, 2)
        }

        function test_a_failed_commit_keeps_the_page_and_tries_it_again() {
            notes.add()
            fakeBackend.callNotesReply(fakeBackend.sent[0].id, JSON.stringify({ create: true, title: "OST TEST A", iCalUid: "A" }))
            notes.created("https://x/:fl:/made", { driveId: "d", itemId: "i" })
            fakeBackend.callNotesReply(fakeBackend.sent[1].id, JSON.stringify({ error: "The collab object service answered 500" }))
            verify(notes.commitFailed)
            compare(notes.phase, "creating")
            notes.retryCommit()
            compare(fakeBackend.sent[2].kind, "meetingNotesMade")
            compare(fakeBackend.sent[2].payload.componentUrl, "https://x/:fl:/made")
            verify(!notes.commitFailed)
        }
    }
}
