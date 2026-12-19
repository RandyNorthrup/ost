// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --events-test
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

    // --events-test=invite (TASK-0212, as the organizer): a published event
    // "OST TEST 212 invite <hh:mm>" (Create from scratch, Specific people,
    // the form's default time) inviting --events-invitee=<name> (default "OST Test 3") as
    // its attendee; it's kept for --events-test=myevents (as the invitee:
    // Discover ▸ Filters ▸ My events, EVENTS lines, events-mine-*.png).
    // --events-test=uninvite (as the organizer) cancels every "OST TEST 212
    // invite" event; --events-test=calclean removes "Canceled: OST TEST 212"
    // entries from your calendar (the last 3 days to 14 ahead).
    Timer {
        readonly property string mode: (Qt.application.arguments.find(a => /^--events-test=(invite|myevents|uninvite|calclean)$/.test(a)) || "").slice(14)
        running: mode !== "" && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int waited: 0
        readonly property string invitee: (Qt.application.arguments.find(a => a.startsWith("--events-invitee=")) || "--events-invitee=OST Test 3").slice(17)
        property var queue: []
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-events-" + mode + "-" + tag + ".png")))
            const ev = eventsView.item
            const log = (tag, extra) => console.warn("EVENTS", mode, tag, ev ? ev.stateForTest() : "no view", extra !== undefined ? JSON.stringify(extra) : "")
            const range = () => calendarBackend.loadCalendar(new Date(Date.now() - 3 * 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 14 * 86400000).toISOString().slice(0, 19) + "Z")
            if (mode === "calclean") {
                if (step === 0) range()
                else if (step === 3) {
                    const old = (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(c => /^(Canceled: (Recording of )?OST TEST 212|OST TEST 212 notes)/.test(c.subject))
                    console.warn("EVENTS calclean", old.length, JSON.stringify(old.map(c => c.subject)))
                    queue = old.map(c => c.id)
                } else if (step === 4 && queue.length) {
                    // One at a time: the calendar service drops some of a burst.
                    backend.deleteEvent(queue.shift()); return
                } else if (step === 6) range()
                else if (step === 9) {
                    console.warn("EVENTS calclean left", JSON.stringify((calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(c => /OST TEST 212/.test(c.subject)).map(c => c.subject)))
                    Qt.quit()
                }
                step++; return
            }
            switch (step) {
            case 0: rail.openApp("events"); break
            case 3:
                if (mode === "myevents") { log("discover"); cap("discover"); ev.filtersForTest(true, "", null, null) }
                else if (mode === "uninvite") ev.openTab("manage")
                else { ev.startCreate() }
                break
            case 5:
                if (mode === "uninvite") {
                    // How the service keeps a room set to Attendee viewing
                    // (the draft Teams made on winpc).
                    const m = ev.manageData || {}
                    for (const e of [].concat((m.drafts || {}).items || [], (m.published || {}).items || []).filter(e => /^OST TEST 212 room options/.test(e.title)))
                        ev.call("event", { id: e.id }, v => console.warn("EVENTS room options form", JSON.stringify({ rooms: v.rooms, attendees: v.attendees, presenters: v.presenters }).slice(0, 1500)))
                }
                if (mode === "invite") {
                    ev.startForm(ev.templates[0]); ev.accessForTest("Private")
                    ev.openSectionsForTest([true, false, true, false])
                }
                break
            case 6:
                if (mode === "myevents") { log("my events"); cap("list") }
                else if (mode === "uninvite") {
                    const m = ev.manageData || {}
                    const all = [].concat((m.drafts || {}).items || [], (m.published || {}).items || [], (m.past || {}).items || [])
                    const ids = all.filter(e => /^OST TEST 212 (invite|room options|recording|recap long)/.test(e.title)).map(e => e.id)
                    ids.forEach((id, i) => backend.eventsRequest("cancel", "uninvite" + i, JSON.stringify({ id: id })))
                    log("cancelling", ids)
                } else ev.pickerForTest("attendees").typeForTest(invitee)
                break
            case 7: if (mode === "myevents") { ev.clearFilters(); Qt.quit() } break
            case 8: if (mode === "invite") { ev.pickerForTest("attendees").pickFirstForTest(); log("form") } break
            case 9:
                if (mode === "invite") {
                    cap("form")
                    // --events-new-title=<title> (~ for spaces): that title instead.
                    const nt = (Qt.application.arguments.find(a => a.startsWith("--events-new-title=")) || "").slice(19).replace(/~/g, " ")
                    ev.saveForTest(nt || "OST TEST 212 invite " + Qt.formatTime(new Date(), "hh:mm"))
                } else if (mode === "uninvite") range()
                break
            case 10: if (mode === "invite") ev.confirmSaveForTest(); break
            case 12:
                if (mode === "invite") { if (!ev.current && waited++ < 20) return; waited = 0; log("saved"); ev.publishCurrentForTest() }
                else if (mode === "uninvite") {
                    for (const c of (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(c => /^Canceled: (Recording of )?OST TEST 212/.test(c.subject))) { console.warn("EVENTS removing", c.subject); backend.deleteEvent(c.id) }
                    // --events-unpin: Events off the app bar again (the save
                    // dialog's "Pin the Events app" pinned it).
                    if (Qt.application.arguments.indexOf("--events-unpin") >= 0 && ev.pinned) { ev.setPinned(false); console.warn("EVENTS unpinned") }
                }
                break
            case 15: log("published", ev.current ? { id: ev.current.id, title: ev.current.title, start: ev.current.start, join: ev.current.join_url } : null); cap("published"); ev.eventTab = "people"; ev.loadPeopleTab(); break
            case 17: log("people"); cap("people"); break
            case 18: Qt.quit(); break
            }
            step++
        }
    }
    ]
}
