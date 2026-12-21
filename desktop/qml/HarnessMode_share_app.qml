// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-details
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

    Timer {
        running: harness.appDetailsTest.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2500
        property int step: 0
        repeat: true
        onTriggered: {
            const d = needAppDetails()
            const grab = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-app-" + n + ".png")))
            const log = n => console.warn("APPDETAILS", step, n, d.view, d.d ? JSON.stringify({ name: d.d.name, rating: d.d.rating, installs: d.d.installs, reviews: d.d.reviews_count, langs: d.d.languages.length, caps: d.d.capabilities.length, perms: d.d.permissions.length }) : appHostBackend.appDetailsJson.slice(0, 200), "similar", d.similar.map(a => a.name).join("|"), "reviews", d.revs ? d.revs.reviews.length + "/" + d.revs.count : "-")
            const share = Qt.application.arguments.indexOf("--share-app") >= 0
            // --app-details=<id> --app-request (TASK-0640): a blocked app's
            // details (bar, Request access), its request page and, with
            // --app-request-send=<reason>, the request sent.
            const reqSend = (Qt.application.arguments.find(a => a.startsWith("--app-request-send=")) || "").slice(19)
            const reqLog = n => console.warn("APPREQUEST", n, JSON.stringify(d.requestStateForTest()), appHostBackend.appRequestJson.slice(0, 300))
            if (Qt.application.arguments.indexOf("--app-request") >= 0) {
                const rp = {
                    0: () => d.show(harness.appDetailsTest),
                    4: () => { reqLog("main"); grab("req-main") },
                    5: () => d.viewForTest("request"),
                    6: () => { reqLog("page"); grab("req-page") },
                    7: () => { if (reqSend) { d.typeReasonForTest(reqSend); grab("req-typed") } },
                    8: () => { if (reqSend) d.submitRequestForTest() },
                    9: () => grab("req-submitting"),
                    12: () => { reqLog("after"); grab("req-after") },
                    13: () => { d.load(harness.appDetailsTest) },
                    16: () => { reqLog("reopened"); grab("req-reopened") },
                    17: () => Qt.quit()
                }
                if (rp[step]) rp[step]()
                step++
                return
            }
            const plan = share ? {
                0: () => { needAppShare().start(harness.appDetailsTest) },
                2: () => { grab("share"); needAppShare().typeForTest(harness.testGroupChatName()) },
                4: () => { grab("share-suggest"); console.warn("SHARE picked", needAppShare().pickFirstForTest(), JSON.stringify(needAppShare().picked)) },
                5: () => grab("share-picked"),
                6: () => { if (Qt.application.arguments.indexOf("--share-app-send") >= 0 && needAppShare().picked.length === 1 && needAppShare().picked[0].id === harness.testGroupChatId() && harness.testGroupChatId() !== "") needAppShare().shareForTest(); else console.warn("SHARE not sent") },
                9: () => { console.warn("SHARE state", chatBackend.shareState, chatBackend.sharedConversation()); grab("share-done") },
                10: () => Qt.quit()
            } : {
                0: () => d.show(harness.appDetailsTest),
                3: () => { log("main"); grab("main") },
                4: () => d.scrollForTest(560), 5: () => { log("scrolled"); grab("scrolled") },
                6: () => d.scrollForTest(100000), 7: () => { d.languagesForTest(); grab("bottom") },
                8: () => { d.languagesForTest(); d.viewForTest("reviews") }, 10: () => { log("reviews"); grab("reviews") },
                11: () => d.sortMenuForTest(), 12: () => { grab("sort"); d.sortMenuForTest_.close() },
                13: () => d.viewForTest("permissions"), 14: () => grab("permissions"),
                15: () => d.viewForTest("write"), 16: () => grab("write"),
                17: () => { d.view = "reviews" }, 18: () => { if (d.revs && d.revs.reviews.length) d.showReport(d.revs.reviews[0]) }, 19: () => grab("report"),
                20: () => { d.view = "main" }, 21: () => { if (d.similar.length) d.openSimilar(d.similar[1] ? d.similar[1].id : d.similar[0].id) },
                24: () => { log("similar"); grab("similar") }, 25: () => d.back(), 26: () => { log("back"); d.close() },
                27: () => { if (Qt.application.arguments.indexOf("--open-chat") >= 0) { rail.current = "chat"; harness.selectTestGroupChat() } },
                31: () => grab("chat"),
                32: () => Qt.quit()
            }
            if (plan[step]) plan[step]()
            step++
        }
    }
    ]
}
