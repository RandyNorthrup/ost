// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --your-teams-test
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

    // --your-teams-test=<team group id> --shots=<dir>: See all your teams ▸
    // Your teams and channels: Teams (yt-teams, the 3 more and Sort menus,
    // no matches, Z-A), Pending invites (yt-pending), Analytics (yt-analytics,
    // Last Thirty Days), then Manage team ▸ Analytics ▸ Analytics across
    // teams (yt-across); quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--your-teams-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--your-teams-test=")) || "").slice(18)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const rows = () => JSON.stringify(needYourTeams().rowsForTest().map(t => [t.name, t.role, t.people, (t.channels || []).length, t["public"], t.team_type]))
            if (step === 0) chatList.openYourTeams()
            else if (step === 2) { console.warn("YT rows", rows()); shot("yt-teams") }
            else if (step === 3) needYourTeams().openMoreForTest()
            else if (step === 4) shot("yt-more")
            else if (step === 5) { needYourTeams().closeMenusForTest(); needYourTeams().openSortForTest() }
            else if (step === 6) shot("yt-sort")
            else if (step === 7) { needYourTeams().closeMenusForTest(); needYourTeams().openCreateMenuForTest() }
            else if (step === 8) shot("yt-create")
            else if (step === 9) { needYourTeams().closeMenusForTest(); needYourTeams().setQueryForTest("zzqq") }
            else if (step === 10) shot("yt-nomatch")
            else if (step === 11) { needYourTeams().setQueryForTest(""); for (const k of ["za", "type", "membership", "visibility", "az"]) { needYourTeams().sort = k; console.warn("YT sort", k, rows()) } }
            else if (step === 12) { needYourTeams().filter = "OWNED"; console.warn("YT owned", rows()); shot("yt-owned") }
            else if (step === 13) { needYourTeams().filter = "HIDDEN"; console.warn("YT hidden", rows()); needYourTeams().filter = "SHOWN"; console.warn("YT shown", rows()); needYourTeams().filter = "ARCHIVED"; console.warn("YT archived", rows()); needYourTeams().filter = "" }
            else if (step === 14) needYourTeams().tab = "pending"
            else if (step === 16) { console.warn("YT invitations", JSON.stringify(needYourTeams().invitations)); shot("yt-pending") }
            else if (step === 17) needYourTeams().tab = "analytics"
            else if (step === 20) { const a = needYourTeams().analyticsForTest(); console.warn("YT analytics", a.failed, a.start, a.end, JSON.stringify(a.rows).slice(0, 600)); shot("yt-analytics") }
            else if (step === 21) needYourTeams().analyticsForTest().period = "last-thirty-days"
            else if (step === 24) { const a = needYourTeams().analyticsForTest(); console.warn("YT analytics30", a.start, a.end); shot("yt-analytics30") }
            else if (step === 25) window.openManageTeam(id, "analytics")
            else if (step === 28) needManageTeam().acrossTeams()
            else if (step === 31) { console.warn("YT across", needYourTeams().visible, needYourTeams().tab, chatList.yourTeamsOpen); shot("yt-across") }
            else if (step === 32) Qt.quit()
            step++
        }
    }
    ]
}
