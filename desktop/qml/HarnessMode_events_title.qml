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

    // --events-test=emails|branding|collections (TASK-0212, as the
    // organizer of "--events-title=<start>", default "OST TEST 212 invite"):
    // emails: People & emails' rows, Edit on the first row (its fields), a
    // word added to the body and Save (PATCH), Preview; branding: Edit event
    // banner, Teal and the cover image --events-banner=<png> (cropped as
    // Teams does), Save; collections: Manage immersive collections, Create
    // collection "OST TEST 212 collection <hh:mm>", its page until it's
    // ready, Add people (--events-invitee), Settings, Delete. EVENTS lines,
    // events-<mode>-*.png.
    Timer {
        readonly property string mode: (Qt.application.arguments.find(a => /^--events-test=(emails|branding|collections)$/.test(a)) || "").slice(14)
        running: mode !== "" && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int waited: 0
        readonly property string title: (Qt.application.arguments.find(a => a.startsWith("--events-title=")) || "--events-title=OST TEST 212 invite").slice(15)
        readonly property string banner: (Qt.application.arguments.find(a => a.startsWith("--events-banner=")) || "--events-banner=/tmp/ost-test-banner.png").slice(16)
        readonly property string invitee: (Qt.application.arguments.find(a => a.startsWith("--events-invitee=")) || "--events-invitee=OST Test 3").slice(17)
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-events-" + mode + "-" + tag + ".png")))
            const ev = eventsView.item
            const log = (tag, extra) => console.warn("EVENTS", mode, tag, extra !== undefined ? (typeof extra === "string" ? extra : JSON.stringify(extra)) : "")
            if (step === 0) { rail.openApp("events"); step++; return }
            if (step === 3) { ev.openTab("manage"); step++; return }
            if (mode === "collections") {
                switch (step) {
                case 5: log("policy", ev.eventsPolicy); cap("manage"); ev.openCollections(); break
                case 7: log("list", ev.collectionsStateForTest()); cap("list"); ev.createCollectionForTest("OST TEST 212 collection " + Qt.formatTime(new Date(), "hh:mm"), "OST TEST 212 description"); break
                case 9: log("created", ev.collectionsStateForTest()); cap("created"); break
                case 10: { const c = ev.collection || {}; if ((!c.status || c.status === "Provisioning") && waited++ < 100) { if (waited % 10 === 1) log("waiting", c.status || ""); return } waited = 0; log("ready", ev.collectionsStateForTest()); cap("ready"); break }
                case 11: ev.collectionTab = "members"; ev.addCollectionPeopleForTest(invitee); break
                case 13: ev.pickCollectionPersonForTest(); break
                case 14: cap("add"); ev.confirmAddCollectionPeopleForTest(); break
                case 16: log("members (local)", ev.collectionsStateForTest()); cap("members"); break
                // The group's members as Graph has them by now.
                case 22: ev.loadCollectionPeople(ev.collection.collection.id); break
                case 24: log("members (server)", JSON.stringify(ev.collectionPeople)); ev.collectionTab = "settings"; break
                case 25: cap("settings"); ev.deleteCollectionForTest(); break
                case 28: log("deleted", ev.collectionsStateForTest()); cap("after"); break
                case 29: Qt.quit(); break
                }
                step++; return
            }
            switch (step) {
            case 5: {
                const m = ev.manageData || {}
                const all = [].concat((m.drafts || {}).items || [], (m.published || {}).items || [], (m.past || {}).items || [])
                const e = all.find(x => (x.title || "").indexOf(title) === 0)
                log("event", e ? e.title : "none")
                if (!e) { Qt.quit(); return }
                ev.openEvent(e)
                break
            }
            case 7:
                if (mode === "emails") { ev.eventTab = "people"; ev.loadPeopleTab() }
                else { ev.brandingForTest() }
                break
            case 9:
                if (mode === "emails") { log("rows", ev.emailEditorStateForTest()); cap("rows"); ev.emailEditorForTest(0, false) }
                else { log("branding", ev.brandingStateForTest()); cap("branding"); ev.brandingColorForTest("#9EE5DE"); ev.brandingCoverForTest("file://" + banner) }
                break
            case 11:
                if (mode === "emails") { log("editor", ev.emailEditorStateForTest()); cap("editor"); ev.emailEditorTypeForTest(" OST TEST 212 edited") }
                else { log("crop", ev.brandingStateForTest()); cap("crop"); ev.brandingCropSaveForTest() }
                break
            case 12:
                if (mode === "emails") { ev.emailEditorSaveForTest() }
                else { log("cropped", ev.brandingStateForTest()); cap("cropped"); ev.brandingSaveForTest() }
                break
            case 15:
                if (mode === "emails") { log("saved", ev.emailEditorStateForTest()); ev.emailEditorForTest(0, true) }
                else { log("saved", ev.brandingStateForTest()); cap("saved") }
                break
            case 17: if (mode === "emails") { cap("preview"); log("preview", ev.emailEditorStateForTest()); ev.emailEditorCloseForTest() } break
            case 18: Qt.quit(); break
            }
            step++
        }
    }
    ]
}
