// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --create-team-test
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

    // --create-team-test=<team group id> --shots=<dir>: Create team and
    // Join a team, every view, nothing submitted: the scratch dialog
    // (ct-scratch, ct-scratch2 with a name, ct-naming, ct-type), the Create
    // team page (ct-templates), a template's details (ct-tpl), its create
    // form (ct-tplform), Customize channels (ct-custom), the discard question
    // (ct-discard), From another team (ct-another) and its form (ct-clone),
    // From group (ct-group), Join a team (jt-empty) and a search (jt-search);
    // the bodies Create would send are logged; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--create-team-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--create-team-test=")) || "").slice(19)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const d = needCreateTeamDialog()
            if (step === 0) chatList.openYourTeams()
            else if (step === 1) needYourTeams().createTeam()
            else if (step === 2) shot("ct-scratch")
            else if (step === 3) { d.setNameForTest("OST draft"); d.setFirstChannelForTest("") ; d.openNamingForTest() }
            else if (step === 4) shot("ct-naming")
            else if (step === 5) { d.setFirstChannelForTest("General"); console.warn("CT scratch", JSON.stringify(d.bodyForTest()), d.canCreate) ; d.setNameForTest(""); d.nameTouched = true; shot("ct-scratch2") }
            else if (step === 6) d.page = "type"
            else if (step === 7) shot("ct-type")
            else if (step === 8) { d.page = "form"; d.close(); window.openTeamPage("create") }
            else if (step === 11) { console.warn("CT templates", needCreateTeamPage().templates.length, JSON.stringify(needCreateTeamPage().templates.slice(0, 2))); shot("ct-templates") }
            else if (step === 12) needCreateTeamPage().templateDialogForTest().start(needCreateTeamPage().templates[0])
            else if (step === 15) { console.warn("CT template", JSON.stringify(needCreateTeamPage().templateDialogForTest().details).slice(0, 800)); shot("ct-tpl") }
            else if (step === 16) { const t = needCreateTeamPage().templateDialogForTest().details; needCreateTeamPage().templateDialogForTest().close(); d.startTemplate({ id: t.id, name: t.name, locale: t.locale, visibility: t.visibility, channels: t.channels, app_ids: t.app_ids }) }
            else if (step === 17) { d.setNameForTest("OST draft"); shot("ct-tplform") }
            else if (step === 18) d.customizeForTest()
            else if (step === 19) shot("ct-custom")
            else if (step === 20) { d.page = "form"; console.warn("CT template body", JSON.stringify(d.bodyForTest())); d.discardForTest() }
            else if (step === 21) shot("ct-discard")
            else if (step === 22) { d.close(); needCreateTeamPage().view = "another" }
            else if (step === 23) shot("ct-another")
            else if (step === 24) d.startClone(needCreateTeamPage().ownedTeams.find(t => t.id === id) || needCreateTeamPage().ownedTeams[0])
            else if (step === 25) { console.warn("CT clone body", JSON.stringify(d.bodyForTest())); shot("ct-clone") }
            else if (step === 26) { d.close(); needCreateTeamPage().view = "group" }
            else if (step === 27) shot("ct-group")
            else if (step === 28) window.openTeamPage("join")
            else if (step === 30) shot("jt-empty")
            else if (step === 31) needJoinTeamPage().searchForTest("Secure")
            else if (step === 33) shot("jt-search")
            else if (step === 34) { window.teamPage = ""; Qt.quit() }
            step++
        }
    }
    ]
}
