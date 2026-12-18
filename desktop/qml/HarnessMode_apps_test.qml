// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --apps-test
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

    // --apps-test: People (add a contact, favorite it, delete it), capturing;
    // --apps-read stops after listing the contacts (APPS contact lines).
    Timer {
        running: Qt.application.arguments.indexOf("--apps-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            // (People is made when first opened.)
            const people = (peopleApp ? peopleApp.data_.contacts : null) || []
            if (step === 0) rail.openApp("people")
            else if (step === 2) {
                console.warn("APPS contacts", people.length, peopleApp.data_.error || "", "busy", peopleApp.busy)
                for (const c of people) console.warn("APPS contact", [c.name, c.email, c.phone || c.mobile, c.company, c.office_location, c.favorite ? "favorite" : "", (c.categories || []).join(",")].join(" | "))
                cap("people-list")
            }
            else if (step === 3 && Qt.application.arguments.indexOf("--apps-read") >= 0) Qt.quit()
            else if (step === 3) { peopleApp.change("add", JSON.stringify({ form: { person: {}, first: "OST", last: "People test", email: "ost-people-test@example.com" } })) }
            else if (step === 5) { const c = peopleApp.find("OST People test"); console.warn("APPS contact added", !!c); if (c) peopleApp.op("favorite", c, { on: true }) }
            else if (step === 7) { const c = peopleApp.find("OST People test"); console.warn("APPS favorite", !!c && c.favorite); peopleApp.view = "favorites"; cap("people-favorites") }
            else if (step === 8) { peopleApp.view = "all"; cap("people-all"); const c = peopleApp.find("OST People test"); if (c) peopleApp.remove(c.id) }
            else if (step === 10) { console.warn("APPS contact deleted", !peopleApp.find("OST People test"), "rail extras", rail.hoistedEntries.map(e => e.key).join(",")); Qt.quit() }
            step++
        }
    }
    ]
}
