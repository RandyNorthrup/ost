// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --seth-test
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

    // --seth-test --shots=<dir> (TASK-0088): Settings ▸ Calls' Teams 26304
    // additions (Intelligent call delegation card and page, Viewing incoming
    // calls, Call group and Delegates cards and pages), Notifications ▸
    // Apps opened, About's ring line. With --seth-saves it also saves and
    // reads back from the services, then puts back: OST Test 2 added to and
    // removed from the call group, as a delegate (Join active calls on),
    // Small window then Large window, a ringtone, the unanswered delay, and
    // the first app row Off then as it was. SETH lines; pictures sh-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--seth-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson && settingsBackend.settingsJson.length > 0
        interval: 2500; repeat: true
        property int step: 0
        property var firstApp: null
        property int firstLevel: 1
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "sh-" + n + ".png"))
            const saves = Qt.application.arguments.indexOf("--seth-saves") >= 0
            const s = () => JSON.parse(settingsBackend.settingsJson)
            // --seth-member=<mri>: who is added and removed (default OST Test 2).
            const two = (Qt.application.arguments.find(a => a.startsWith("--seth-member=")) || "--seth-member=8:orgid:9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5").slice(14)
            const log = tag => { var v = s(), mt = v.mt || {}, r = (mt.voice || {}).callRedirectionSettings || {}
                console.warn("SETH", tag, JSON.stringify({ group: r.callGroupDetails, unanswered: r.unansweredCallSettings, delegation: mt.delegation, view: (v.props || {}).callViewMode,
                    ringtones: (((mt.voice || {}).ringtoneSettings || {}).assignments || {}).ringToneAssignments, attendant: (mt.attendant || {}).isEnabled, policy: mt.attendantPolicy,
                    apps: (mt.appNotifications || []).map(a => a.name + ":" + a.rows.length), graph: firstApp ? ((v.props || {}).userGraphSettings || {})[firstApp.id] : null })) }
            // --seth-accounts (TASK-0078): the profile flyout with this
            // device's other accounts and "Add another account" (captured),
            // then Add another account (a new profile's OST, at its sign-in).
            if (Qt.application.arguments.indexOf("--seth-accounts") >= 0) {
                if (step === 0) { console.warn("SETH accounts", backend.otherAccountsJson()); titleBar.refreshAccounts(); titleBar.pauseForTest("flyout") }
                else if (step === 2) shot("flyout")
                else if (step === 3) { titleBar.pauseForTest("flyout"); rail.current = "settings"; needSettings().pageForTest("accounts") }
                else if (step === 5) shot("accounts")
                else if (step === 6) { backend.addAccount(); console.warn("SETH add account started") }
                else if (step === 9) Qt.quit()
                step++
                return
            }
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("calls"); log("start") }
            else if (step === 2) shot("calls")
            else if (step === 3) needSettings().scrollToForTest(700)
            else if (step === 4) shot("calls-2")
            else if (step === 5) needSettings().scrollToForTest(1700)
            else if (step === 6) shot("calls-3")
            else if (step === 7) needSettings().pageForTest("calls", "attendant")
            else if (step === 8) shot("attendant")
            else if (step === 9) needSettings().pageForTest("calls", "callGroup")
            else if (step === 10) shot("callgroup")
            else if (step === 11) needSettings().pageForTest("calls", "delegates")
            else if (step === 12) shot("delegates")
            else if (step === 13) { needSettings().pageForTest("notifications"); needSettings().scrollToForTest(5000); firstApp = (s().mt.appNotifications || [])[0] || null }
            else if (step === 14) { needSettings().openAppsForTest(); }
            else if (step === 15) { needSettings().scrollToForTest(5000); }
            else if (step === 16) shot("apps")
            else if (step === 17) needSettings().pageForTest("about")
            else if (step === 18) { console.warn("SETH about", settingsBackend.updateJson); shot("about") }
            else if (step === 19 && !saves) Qt.quit()
            else if (step === 20) { needSettings().pageForTest("calls", "callGroup"); settingsBackend.changeSetting("mt", "callGroup", JSON.stringify({ op: "add", member: two })) }
            else if (step === 22) { settingsBackend.loadSettings() }
            else if (step === 24) { log("group added (read back)"); shot("callgroup-added") }
            else if (step === 25) { settingsBackend.changeSetting("mt", "callGroup", JSON.stringify({ op: "remove", member: two })) }
            else if (step === 27) settingsBackend.loadSettings()
            else if (step === 29) log("group removed (read back)")
            else if (step === 30) { needSettings().pageForTest("calls", "delegates"); settingsBackend.changeSetting("mt", "delegate", JSON.stringify({ op: "add", mri: two })) }
            else if (step === 32) settingsBackend.changeSetting("mt", "delegate", JSON.stringify({ op: "action", mri: two, action: "joinActiveCalls", on: true }))
            else if (step === 34) settingsBackend.loadSettings()
            else if (step === 36) { log("delegate added (read back)"); shot("delegate-added") }
            else if (step === 37) settingsBackend.changeSetting("mt", "delegate", JSON.stringify({ op: "remove", mri: two }))
            else if (step === 39) settingsBackend.loadSettings()
            else if (step === 41) log("delegate removed (read back)")
            else if (step === 42) { needSettings().pageForTest("calls"); settingsBackend.changeSetting("prop", "callViewMode", JSON.stringify("minimized")); settingsBackend.changeSetting("mt", "ringtone", JSON.stringify("Beep")); settingsBackend.changeSetting("mt", "forwarding", JSON.stringify({ op: "unansweredDelay", seconds: 30 })) }
            else if (step === 44) settingsBackend.loadSettings()
            else if (step === 46) { log("changed (read back)"); needSettings().scrollToForTest(700) }
            else if (step === 47) shot("calls-changed")
            else if (step === 48) { settingsBackend.changeSetting("prop", "callViewMode", JSON.stringify("immersive")); settingsBackend.changeSetting("mt", "ringtone", JSON.stringify("Ring")); settingsBackend.changeSetting("mt", "forwarding", JSON.stringify({ op: "unansweredDelay", seconds: 20 })) }
            else if (step === 50) settingsBackend.loadSettings()
            else if (step === 52) log("put back (read back)")
            else if (step === 53 && firstApp) { firstLevel = needSettings().appLevelForTest(firstApp.id, firstApp.rows[0].subTypes, firstApp.toastDefault); console.warn("SETH app level before", firstApp.name, firstLevel); needSettings().setAppLevelForTest(firstApp.id, firstApp.rows[0].subTypes, 2) }
            else if (step === 55) settingsBackend.loadSettings()
            else if (step === 57) { log("app row off (read back)"); if (firstApp) needSettings().setAppLevelForTest(firstApp.id, firstApp.rows[0].subTypes, firstLevel) }
            else if (step === 59) settingsBackend.loadSettings()
            else if (step === 61) { log("app row put back (read back)"); Qt.quit() }
            step++
        }
    }
    ]
}
