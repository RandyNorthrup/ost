// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A meeting's recap in High contrast (TASK-1305): the rows, pills and buttons
// of the recap window, its card and tab, the Audio recap player and Share
// recap access, and those of a channel's meetings and of the event form's
// people, are light blue under the pointer, where their white texts and icons
// couldn't be read. Each is drawn with the pointer on it and measured in the
// picture (InkTestCase.qml).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme; dark: true; highContrast: true }
    // (Main's shared web profile, which the recap window looks up; no web page is made here.)
    QtObject { id: webAppsProfile }
    // (What the player calls of the window that shows it.)
    QtObject { id: window; function openAudioRecaps() {} }
    Backend { id: backend; mockReturns: ({ durationText: "31m", regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }
    // (The app's own font: how many pills fit goes by its widths.)
    FontLoader { source: "../assets/fonts/OSTSans-Regular.ttf" }
    FontLoader { source: "../assets/fonts/OSTSans-Semibold.ttf" }
    Component { id: recapWindow; Ost.RecapWindow { width: 1100; height: 760 } }
    Component { id: player; Ost.AudioRecapPlayer { subject: "Weekly" } }

    InkTestCase {
        id: ink
        name: "RecapsInHighContrast"
        stage: top
        when: windowShown

        function init() { mouseMove(top, top.width - 1, top.height - 1) }
        /// A window of its own, shown: the stage until the test ends.
        property var entered: null
        function enter(component, props) {
            entered = component.createObject(null, props || {})
            ink.parent = entered.contentItem; ink.stage = entered.contentItem
            entered.show()
            entered.requestActivate()
            tryVerify(() => entered.active)
            return entered
        }
        function cleanup() {
            if (!entered) return
            ink.parent = top; ink.stage = top
            entered.close(); entered.destroy(); entered = null
        }
        /// The nearest item around `it` with a fill and a radius: its row or button.
        function box(it) {
            while (it && !(it.color !== undefined && it.radius !== undefined && it.width > 20)) it = it.parent
            verify(it)
            return it
        }

        function test_the_recap_window() {
            const w = enter(recapWindow, { recap: { thread_id: "19:meeting@thread.v2", subject: "Weekly", item_id: "i" }, hasAttendance: true })
            const reply = (what, v) => backend.eventsReply(w.tag + what, JSON.stringify(v))
            // (The recording's player is a web page: it stays unmade.)
            find(w.contentItem, i => i.setSource !== undefined && i.player !== undefined).active = false
            reply("open", { player: "https://example.com/p", audioRecap: true, transcript: [] })
            reply("extras", { clipchamp: "https://example.com/c", copilot: true, remainingDays: 9, file: { canEdit: true, name: "r.mp4" } })
            reply("ainotes", { notes: [{ title: "One", summary: "Summary", details: [] }], tasks: [] })
            readable(box(text(w.contentItem, "Attendance")), ["Attendance", "icon people-list-20"])
            // Its pills under the pointer, as the window shows them: one says
            // New, one has a menu.
            const pills = []
            const look = i => { if (!i.visible) return; if (i.isNew !== undefined && i.chevron !== undefined) pills.push(i); for (const c of i.children) look(c) }
            look(w.contentItem)
            const said = pills.map(p => p.label + (p.isNew ? ", New" : "") + (p.chevron ? ", a menu" : "")).join("; ")
            verify(pills.some(p => p.isNew) && pills.some(p => p.chevron), said)
            const parts = p => [p.label].concat(p.isNew ? ["New"] : [], p.chevron ? ["icon chevron-down-12"] : [])
            for (const p of pills.filter(p => !p.chosen)) readable(p, parts(p))
            // The one that says New, chosen, the pointer elsewhere.
            const fresh = pills.find(p => p.isNew)
            mouseClick(fresh)
            tryCompare(fresh, "chosen", true)
            mouseMove(w.contentItem, 1, 1)
            waitForRendering(w.contentItem, 200)
            compare(faint(fresh, parts(fresh)), "", "the chosen pill")
        }

        function test_the_audio_player() {
            const w = enter(player)
            readable(button(w.contentItem, "Close mini player"), ["icon dismiss-16"])
            // The pointer lights the controls only once there is something to play.
            w.state_ = "playing"
            readable(button(w.contentItem, "Playback speed"), ["1x"])
            readable(button(w.contentItem, "Skip forward 10 seconds"))
        }

        function test_the_card_and_the_tab() {
            const recap = { subject: "Weekly", start: "2026-11-18T20:00:00Z", end: "2026-11-18T21:00:00Z", transcript: true, recordings: [{ duration_seconds: 1860, expires_days: 9 }] }
            const card = make("RecapCard.qml", { width: 646, recap: recap })
            readable(box(text(card, "Transcript")), ["Transcript", "icon document-text-20"])
            card.visible = false
            const tab = make("RecapTab.qml", { width: 864, height: 555, meeting: true, hasAttendance: true })
            readable(box(text(tab, "Attendance")), ["Attendance"])
        }

        function test_share_recap_access() {
            const d = make("RecapShareDialog.qml", {})
            d.openFor({ id: "r", start_ms: 0, end_ms: 3600000 })
            tryVerify(() => d.opened)
            for (const c of "per") keyClick(c)
            backend.eventsReply(d.tag + "people", JSON.stringify([{ object_id: "o1", name: "Person One", email: "one@example.com" }]))
            tryVerify(() => find(d.contentItem, i => i.text === "one@example.com"))
            const row = box(text(d.contentItem, "one@example.com").parent.parent)
            readable(row, ["Person One", "one@example.com"])
            mouseClick(row)
            readable(box(text(d.contentItem, "Give access")), ["Give access"])
            d.close()
            tryVerify(() => !d.visible)
        }

        function test_a_channels_meetings() {
            const p = make("ChannelMeetingsPane.qml", { width: 420, height: 700 })
            p.meetings = [{ id: "a", subject: "Planning", location: "Room 1", organizer: "Bo Diaz", start: "2027-01-07T10:00:00Z", end: "2027-01-07T10:30:00Z" }]
            p.pastCount = 1
            waitForRendering(p)
            const card = find(p, i => i.m !== undefined && i.m.subject === "Planning")
            verify(card)
            readable(card, ["Planning", "7", "JAN", "Room 1"], 200, 60)
        }

        function test_the_event_forms_people_data() { return [{ tag: "people", kind: "team" }, { tag: "rooms", kind: "rooms" }] }
        function test_the_event_forms_people(row) {
            const p = make("EventPeoplePicker.qml", { width: 400, kind: row.kind })
            p.typeForTest("bo")
            const found = [{ name: "Bo Diaz", email: "bo@example.com", availability: "Free" }, { name: "Bob Ray", email: "bob@example.com", availability: "Busy" }]
            backend.eventsReply(p.pending, JSON.stringify(row.kind === "rooms" ? { rooms: found } : { people: found }))
            // (Its list is a popup: it lies in the window's own layer.)
            let all = top
            while (all.parent) all = all.parent
            tryVerify(() => find(all, i => i.text === "<b>Bo</b> Diaz"))
            for (const name of ["Bo Diaz", "Bob Ray"]) readable(box(text(all, name)), [name === "Bo Diaz" ? "<b>Bo</b> Diaz" : "<b>Bo</b>b Ray"].concat(row.kind === "rooms" ? [name === "Bo Diaz" ? "icon checkmark-circle-16" : "icon clock-12"] : []))
        }
    }
}
