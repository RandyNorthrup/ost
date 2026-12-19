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

    // --events-test[=create]: the Events app (docs/spec/events.md) from
    // View more apps: Discover, Manage, Create event and the New event
    // form, logging EVENTS lines (each page's state) and capturing
    // events-{discover,manage,create,form}.png. With =create it also saves
    // a draft named "OST TEST 209 draft <time>" (nobody invited, so nobody
    // is told), shows its page (events-draft.png), cancels it (the draft
    // is deleted) and reloads Manage. Quits unless --events-stay.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--events-test") && !/^--events-test=(full|invite|myevents|uninvite|calclean|emails|branding|collections|thapps:.*|highlights:.*)$/.test(a)) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-events-" + tag + ".png")))
            const ev = eventsView.item
            const log = tag => console.warn("EVENTS", tag, ev ? ev.stateForTest() : "no view")
            // =townhall: the same with Teams' Town hall template (TASK-0184),
            // the draft named "OST TEST 184 town hall draft <time>".
            const townHall = Qt.application.arguments.indexOf("--events-test=townhall") >= 0
            const live = Qt.application.arguments.indexOf("--events-test=create") >= 0 || townHall
            // =register:<title> (TASK-0217): Discover's card of that title
            // ("~" for spaces), Register's dialog, the terms ticked,
            // Register, "You're registered!", Discover reloaded with the
            // card Registered; then (--events-unregister) Unregister and
            // Discover again. EVENTS register lines; -events-reg-*.png.
            const regArg = Qt.application.arguments.find(a => a.startsWith("--events-test=register:"))
            if (regArg) {
                const title = regArg.slice(23).replace(/~/g, " ")
                const rlog = t => console.warn("EVENTS register", t, ev ? JSON.stringify(ev.registerStateForTest(title)) : "no view")
                // --events-answers=<json> (TASK-0227): the form's answers by
                // question index; Register is pressed empty first (Teams'
                // checks, -events-reg-errors.png), then with them.
                const ansArg = Qt.application.arguments.find(a => a.startsWith("--events-answers="))
                const answers = ansArg ? JSON.parse(ansArg.slice(17)) : null
                const flog = t => console.warn("EVENTS register form", t, ev ? JSON.stringify(ev.registerFormForTest()) : "no view")
                switch (step) {
                case 0: rail.openApp("events"); break
                case 3: rlog("discover"); cap("reg-discover"); break
                case 4: rlog("open " + ev.registerOpenForTest(title)); break
                case 6: rlog("dialog"); flog("shown"); cap("reg-dialog"); break
                case 7:
                    if (answers) { ev.registerAnswerForTest({}); flog("empty submit"); cap("reg-errors"); break }
                    ev.registerSubmitForTest(); rlog("submitted"); break
                case 8: if (answers) { ev.registerAnswerForTest(answers); flog("answered"); cap("reg-answered") } break
                case 9: rlog("done"); flog("done"); cap("reg-done"); break
                case 10: ev.registerCloseForTest(); ev.reload(); break
                case 13: rlog("reloaded"); cap("reg-card"); break
                case 14: if (Qt.application.arguments.indexOf("--events-unregister") < 0) { Qt.quit(); step = 1000; return } rlog("unregister " + ev.unregisterForTest(title)); break
                case 15: cap("reg-unregister"); ev.unregisterConfirmForTest(); break
                case 17: ev.reload(); break
                case 20: rlog("unregistered"); cap("reg-card-after"); Qt.quit(); step = 1000; return
                }
                step++
                return
            }
            switch (step) {
            case 0: rail.openApp("events"); break
            case 3: log("discover"); cap("discover"); break
            case 4: ev.openTab("manage"); break
            case 6: log("manage"); cap("manage"); break
            case 7: ev.startCreate(); break
            case 8: log("create"); cap("create"); break
            case 9: ev.startForm(ev.templates[townHall ? 2 : 0]); break
            case 10: if (townHall) ev.openOptionsForTest(); cap("form"); break
            case 11: if (!live) { log("done"); if (Qt.application.arguments.indexOf("--events-stay") < 0) Qt.quit(); step = 1000; return } ev.saveForTest((townHall ? "OST TEST 184 town hall draft " : "OST TEST 209 draft ") + Qt.formatTime(new Date(), "hh:mm")); break
            case 12: cap("save"); ev.confirmSaveForTest(); break
            case 16: log("saved"); cap("draft"); break
            case 17: ev.cancelCurrentForTest(); break
            case 19: log("cancelled"); ev.openTab("manage"); calendarBackend.loadCalendar(new Date(Date.now() - 7 * 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 7 * 86400000).toISOString().slice(0, 19) + "Z"); break
            case 22: log("manage after"); cap("manage-after"); break
            // Test cleanup: a cancelled event stays in your calendar as
            // "Canceled: <title>" (as in Teams); the test's are removed.
            case 23: for (const c of (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(c => /^Canceled: OST TEST (209|184 town hall draft)/.test(c.subject))) { console.warn("EVENTS removing", c.subject); backend.deleteEvent(c.id) } break
            case 25: if (Qt.application.arguments.indexOf("--events-stay") < 0) Qt.quit(); break
            }
            step++
        }
    },

    // --events-test=highlights:<event title, "~" for spaces> (TASK-0212):
    // the event page's Highlights as its organizer (EVHL lines): the
    // meeting's recordings, the highlights file (made when it has none) and
    // the player; the recording picker, Download and Included content menus
    // captured; --events-hl-generate generates the highlights again from
    // the picked recording (AugLoop) and waits for them;
    // --events-hl-download=video|transcript downloads that. Pictures
    // events-hl-{tab,picker,download,included,generating,after}.png.
    Timer {
        readonly property string title: ((Qt.application.arguments.find(a => a.startsWith("--events-test=highlights:")) || "").slice(25)).replace(/~/g, " ")
        running: title.length > 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const ev = eventsView.item
            const cap = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-events-hl-" + n + ".png")))
            const st = () => console.warn("EVHL", step, ev ? ev.highlightsForTest() : "no view")
            const arg = k => { var a = Qt.application.arguments.find(x => x === k || x.startsWith(k + "=")); return a === undefined ? null : a.indexOf("=") > 0 ? a.slice(a.indexOf("=") + 1) : "" }
            if (step === 0) { rail.current = "events"; step++; return }
            if (!ev) return
            if (step === 2) ev.openEventByTitle(title, 0)
            else if (step === 5) { if (!ev.current && wait++ < 10) return; wait = 0; ev.eventTab = "highlights" }
            else if (step === 6) { if (!ev.hl && wait++ < 20) return; wait = 0; st() }
            // A first visit generates the highlights from the first
            // recording (as Teams): wait for that (up to 10 minutes).
            else if (step === 7) { if (ev.hlGenerating) { if (wait === 1) cap("generating"); if (wait % 10 === 0) st(); if (wait++ < 200) return } wait = 0 }
            else if (step === 9) { st(); cap("tab") }
            else if (step === 10) ev.openHlMenuForTest("picker")
            else if (step === 11) cap("picker")
            else if (step === 12) { ev.openHlMenuForTest(""); ev.openHlMenuForTest("download") }
            else if (step === 13) cap("download")
            else if (step === 14) { ev.openHlMenuForTest(""); ev.openHlMenuForTest("included") }
            else if (step === 15) cap("included")
            else if (step === 16) {
                ev.openHlMenuForTest("")
                const d = (Qt.application.arguments.find(a => a.startsWith("--events-hl-download=")) || "").slice(21)
                if (d) ev.downloadHighlightsAsset(d)
            }
            else if (step === 19) {
                if (arg("--events-hl-generate") !== null) {
                    const recs = ev.hl ? ev.hl.recordings || [] : []
                    ev.generateHighlights(recs[0])
                } else step = 40
            }
            else if (step === 20) { st(); cap("generating") }
            else if (step > 20 && step < 40) { if (ev.hlGenerating) { if (step % 3 === 0) st(); return } step = 40 }
            else if (step === 43) { st(); cap("after") }
            // --events-hl-odsp=<file name in My files' root, ~ for spaces>:
            // Select from OneDrive, that video picked (the draft saved and,
            // with highlights already, "Generate new AI highlights?" shown and
            // cancelled).
            else if (step === 44) { if (arg("--events-hl-odsp") === null) { step = 50; return } ev.openHlOdsp() }
            else if (step === 47) cap("odsp")
            else if (step === 48) console.warn("EVHL odsp pick", ev.hlOdspPickForTest(arg("--events-hl-odsp").replace(/~/g, " ")))
            else if (step === 50) { st(); cap("odsp-picked") }
            // --events-hl-publish[=recordingOnly]: Publish, its dialog
            // captured and confirmed, followed until published;
            // --events-hl-remove then Remove highlights (confirmed) and
            // followed back to the draft.
            else if (step === 52) { if (arg("--events-hl-publish") === null) { step = 90; return } console.warn("EVHL publish", ev.hlPublishForTest(arg("--events-hl-publish") || "recordingAndTextHighlights")) }
            else if (step === 53) cap("publish-dialog")
            else if (step === 54) console.warn("EVHL publish confirm", ev.hlConfirmPublishForTest())
            else if (step === 55) { st(); if (ev.hlStatus !== "Published" && wait++ < 100) { if (wait === 2) cap("publishing"); if (wait % 5 === 0) st(); return } wait = 0; cap("published") }
            else if (step === 58) { st(); if (arg("--events-hl-remove") === null) { step = 90; return } ev.hlResetForTest() }
            else if (step === 59) { st(); if (ev.hlStatus === "Published" && wait++ < 40) return; wait = 0; cap("removed") }
            else if (step === 62) st()
            else if (step >= 90) { st(); console.warn("EVHL done"); if (arg("--events-stay") === null) Qt.quit(); else running = false }
            step++
        }
    },

    // --events-test=thapps:<event title, "~" for spaces> (TASK-0212): a town
    // hall's Manage apps card (EVTH lines): the apps it lists, Add on the
    // first one not added (the app goes into the event meeting's chat and
    // its tab configuration opens; Save once the app's page allows it),
    // the card again, then Uninstall (confirmed) and the card once more.
    // Pictures events-thapps-{card,config,added,removed}.png.
    Timer {
        readonly property string title: ((Qt.application.arguments.find(a => a.startsWith("--events-test=thapps:")) || "").slice(21)).replace(/~/g, " ")
        running: title.length > 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int wait: 0
        property string appId: ""
        onTriggered: {
            const ev = eventsView.item
            const cap = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-events-thapps-" + n + ".png")))
            const card = () => console.warn("EVTH card", JSON.stringify(ev ? ev.townhallAppsForTest() : null))
            if (step === 0) { rail.current = "events"; step++; return }
            if (!ev) return
            if (step === 2) ev.openEventByTitle(title, 0)
            else if (step === 6) { card(); cap("card") }
            else if (step === 7) {
                const a = ev.townhallAppsForTest().find(x => !x.added)
                if (!a) { console.warn("EVTH nothing to add"); step = 20; return }
                appId = a.id; ev.addTownhallApp(a, ev.townhallThreadForTest())
            } else if (step === 8) { if (!tabConfig.opened && wait++ < 10) return; console.warn("EVTH config", tabConfig.opened, tabConfig.stateForTest()); cap("config") }
            else if (step === 9) { if (!tabConfig.appValid && wait++ < 30) return; console.warn("EVTH valid", tabConfig.appValid); if (tabConfig.appValid) tabConfig.save() }
            else if (step === 10) { if (tabConfig.opened && wait++ < 40) return; console.warn("EVTH saved", !tabConfig.opened, tabConfig.failure) }
            else if (step === 12) { card(); cap("added") }
            else if (step === 13) { const a = ev.townhallAppsForTest().find(x => x.id === appId); if (a) ev.uninstallTownhallAppForTest(a) }
            else if (step === 16) { card(); cap("removed") }
            else if (step >= 21) { console.warn("EVTH done"); Qt.quit() }
            step++
        }
    },

    // --events-test=full (TASK-0212): Events' remaining pages, actions and
    // pickers, end to end with the signed-in account (run as OST Test 3):
    // Discover's My events and Custom range, Manage's See more and Connect
    // apps, Create's saved templates, the form's time zone, co-organizer /
    // presenter / room pickers, description formatting, stage preview and
    // All options; a draft "OST TEST 212 OST draft <hh:mm>" (OST Test 2
    // co-organizer, OST Test 1 presenter, OST Test Room), its tabs and
    // Preview, Save as template, Duplicate ("OST TEST 212 OST copy"), Edit
    // details, Publish of the copy and its Share dialog, Copy join details,
    // Pin app (Teams' pinned apps) and back; then everything made is
    // cancelled or deleted. EVENTS lines and events-full-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--events-test=full") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var draft: null
        property var copy: null
        property int waited: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-events-full-" + tag + ".png")))
            const ev = eventsView.item
            const log = (tag, extra) => console.warn("EVENTS", tag, ev ? ev.stateForTest() : "no view", extra !== undefined ? JSON.stringify(extra) : "")
            const stamp = Qt.formatTime(new Date(), "hh:mm")
            const today = new Date(); today.setHours(0, 0, 0, 0)
            switch (step) {
            case 0: rail.openApp("events"); break
            case 3: log("discover"); cap("discover"); break
            case 4: ev.filtersForTest(true, "", null, null); break
            case 6: log("my events"); cap("mine"); break
            case 7: ev.filtersForTest(false, "custom", today, new Date(today.getTime() + 12 * 86400000)); break
            case 9: log("custom range"); cap("range"); break
            case 10: ev.clearFilters(); ev.openTab("manage"); break
            case 12: log("manage"); cap("manage"); break
            case 13: ev.openSeeMore("Published", "Published"); break
            case 15: log("see more"); cap("seemore"); break
            case 16: ev.connectAppsForTest(); break
            case 17: log("connect apps", ev.connectAppsStateForTest()); cap("connect"); break
            case 18: ev.closeConnectAppsForTest(); ev.startCreate(); break
            case 20: log("create"); cap("create"); ev.startForm(ev.templates[0]); ev.zoneForTest(true); break
            case 21: ev.pickerForTest("team").typeForTest("OST Test 2"); break
            case 23: ev.pickerForTest("team").pickFirstForTest(); ev.pickerForTest("presenters").typeForTest("OST Test 1"); break
            case 25: ev.pickerForTest("presenters").pickFirstForTest(); ev.pickerForTest("rooms").typeForTest("OST"); break
            case 27: cap("rooms"); break
            case 28: ev.pickerForTest("rooms").pickFirstForTest(); ev.descriptionForTest("OST TEST 212 OST description bold"); ev.scrollFormForTest(330); break
            case 29: log("form"); cap("form"); break
            case 30: ev.openSectionsForTest([false, true, true, false]); break
            case 31: cap("form-people"); break
            case 32: ev.openOptionsForTest(); ev.scrollFormForTest(600); break
            case 33: log("form options", ev.stageShotForTest(window.shotPath.replace(".png", "-events-full-stage.png"))); cap("form-options"); break
            case 34: ev.allOptionsForTest(); break
            case 35: log("all options", ev.allOptionsStateForTest()); cap("alloptions"); break
            case 36: ev.closeAllOptionsForTest(); ev.saveForTest("OST TEST 212 OST draft " + stamp); break
            case 37: cap("save"); break
            case 38: ev.confirmSaveForTest(); break
            case 40: if (!ev.current && waited++ < 20) return; waited = 0; draft = ev.current; log("saved"); cap("overview"); break
            case 41: ev.eventTab = "people"; ev.loadPeopleTab(); break
            case 43: log("people"); cap("people"); break
            case 44: ev.eventTab = "insights"; break
            case 45: cap("insights"); ev.eventTab = "highlights"; break
            case 46: cap("highlights"); ev.eventTab = "overview"; ev.previewOn = true; break
            case 47: cap("preview"); break
            case 48: ev.previewOn = false; ev.templateForTest("OST TEST 212 OST template"); break
            case 49: cap("template-dialog"); ev.saveTemplateForTest(); break
            case 52: ev.startCreate(); break
            case 54: ev.scrollCreateForTest(); break
            case 55: log("templates"); cap("templates"); ev.duplicateEvent(draft); break
            case 57: log("duplicate form"); ev.saveForTest("OST TEST 212 OST copy " + stamp); break
            case 58: ev.confirmSaveForTest(); break
            // Teams' duplicate takes a while: wait for the copy's page.
            case 61: if (!ev.current || !/^OST TEST 212 OST copy/.test(ev.current.title || "")) { if (waited++ < 20) return } waited = 0; break
            case 62: copy = ev.current; log("copy saved"); ev.editEvent(copy); break
            case 64: log("edit form"); cap("edit"); break
            case 65: ev.descriptionForTest("OST TEST 212 OST edited text"); ev.saveChangesForTest(); break
            case 68: log("edited"); cap("edited"); break
            case 69: ev.publishCurrentForTest(); break
            case 71: ev.openEvent(copy); break
            case 73: log("published"); ev.shareForTest(true); break
            case 74: cap("share"); ev.copyJoinDetails(ev.current); break
            case 75: ev.closeShareForTest(); ev.setPinned(true); break
            case 77: log("pinned", rail.pinned); backend.eventsRequest("pinned", "railcheck", "{}"); break
            case 79: ev.setPinned(false); break
            case 80: log("unpinned", rail.pinned); break
            // Cleanup: both events cancelled, the test templates deleted.
            // (Every "OST TEST 212 OST" event still in Manage: this run's and
            // any an earlier run left.)
            case 81: ev.openTab("manage"); break
            case 83: {
                const m = ev.manageData || {}
                const all = [].concat((m.drafts || {}).items || [], (m.published || {}).items || [], (m.past || {}).items || [])
                const ids = all.filter(e => /^OST TEST 212 OST/.test(e.title)).map(e => e.id)
                for (const id of [copy && copy.id, draft && draft.id].filter(x => !!x)) if (ids.indexOf(id) < 0) ids.push(id)
                ids.forEach((id, i) => backend.eventsRequest("cancel", "cleanup" + i, JSON.stringify({ id: id })))
                log("cancelling", ids)
                break
            }
            case 84: for (const t of (ev.savedTemplates || []).filter(t => /^OST TEST 212 OST/.test(t.name))) backend.eventsRequest("deleteTemplate", "cleanup-t", JSON.stringify({ id: t.id })); break
            case 86: ev.loadTemplates(); calendarBackend.loadCalendar(new Date(Date.now() - 2 * 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 7 * 86400000).toISOString().slice(0, 19) + "Z"); break
            case 89: for (const c of (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(c => /^Canceled: OST TEST 212 OST/.test(c.subject))) { console.warn("EVENTS removing", c.subject); backend.deleteEvent(c.id) }
                     log("cleaned"); break
            case 91: if (Qt.application.arguments.indexOf("--events-stay") < 0) Qt.quit(); break
            }
            step++
        }
    },

    Connections {
        target: backend
        enabled: Qt.application.arguments.indexOf("--events-test=full") >= 0
        function onEventsReply(id, json) { if (id === "railcheck" || id.indexOf("cleanup") === 0) console.warn("EVENTS reply", id, json.slice(0, 300)) }
    }
    ]
}
