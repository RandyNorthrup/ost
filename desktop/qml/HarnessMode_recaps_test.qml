// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recaps-test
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

    // --recaps-test: Meeting Recaps (Events' View audio recaps): Home and
    // Audio recaps (RECAPS lines, recaps-{home,audio}.png).
    Timer {
        running: Qt.application.arguments.indexOf("--recaps-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int genWait: 0
        property int copyWait: 0
        property bool chapterSeen: false
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recaps-" + tag + ".png")))
            if (step === 0) { rail.openApp("events") }
            else if (step === 2) eventsView.item.viewAudioRecaps()
            else if (step === 5) { console.warn("RECAPS audio", recapsView.item.stateForTest()); cap("audio") }
            else if (step === 6) recapsView.openTab("home")
            else if (step === 9) { console.warn("RECAPS home", recapsView.item.stateForTest()); cap("home") }
            // --recaps-detail: the newest finished audio recap in Audio recaps:
            // its chapters, a chapter played for 10 s, then its transcript
            // (RECAPS detail lines, recaps-detail-{chapters,playing,transcript}.png).
            else if (step === 10 && Qt.application.arguments.indexOf("--recaps-detail") >= 0) { recapsView.openTab("audio"); step = 300 }
            // --recaps-home[=<subject start>] (~ for spaces; default "OST
            // TEST 240"): Home's row as Teams' V2 (TASK-0252): drawn hovered
            // (recaps-home-hover.png), its tasks popover, its mentions and
            // files popovers (RECAPS home popup lines, recaps-home-{task,
            // mention,files}.png), then Recap opens its recap window (RECAPS
            // home recap: the ref; recaps-home-recap.png) and Go to chat its
            // chat (RECAPS home chat).
            // --recaps-home-pick=<subject start>[,…] (~ for spaces; TASK-0253):
            // Home's checkboxes and audio recap bar as Teams': the first row
            // drawn hovered (its checkbox shown; recaps-home-pick-hover.png),
            // those meetings ticked (RECAPS home pick / bar lines,
            // recaps-home-picked.png). With --recaps-home-generate the bar's
            // Generate audio recap then makes one audio recap of them, followed
            // as --recaps-generate (and --recaps-delete deletes it after);
            // without, "✕ n/8 selected" clears them again.
            else if (step === 10 && Qt.application.arguments.some(a => a.startsWith("--recaps-home-pick="))) step = 500
            else if (step >= 501 && step <= 520) {
                const want = Qt.application.arguments.find(a => a.startsWith("--recaps-home-pick=")).slice(19).replace(/~/g, " ").split(",")
                const v = recapsView.item
                if (step === 501) { console.warn("RECAPS home", v.stateForTest()); v.hotForTest = v.homeRowFor(want[0]) ? v.homeRowFor(want[0]).m.subject : "" }
                else if (step === 502) { console.warn("RECAPS home bar", v.homeBarForTest()); cap("home-pick-hover") }
                else if (step === 503) { v.hotForTest = ""; console.warn("RECAPS home pick", v.homePickForTest(want)) }
                else if (step === 504) { console.warn("RECAPS home bar", v.homeBarForTest()); cap("home-picked") }
                else if (step === 505 && Qt.application.arguments.indexOf("--recaps-home-generate") >= 0) { v.homeGenerateForTest(); step = 17 }
                else if (step === 505) v.clearPicks()
                else if (step === 506) { console.warn("RECAPS home bar", v.homeBarForTest()); cap("home-cleared"); Qt.quit() }
            }
            else if (step === 10 && Qt.application.arguments.some(a => a.startsWith("--recaps-home"))) step = 400
            else if (step >= 401 && step <= 431) {
                const subj = ((Qt.application.arguments.find(a => a.startsWith("--recaps-home=")) || "").slice(14) || "OST TEST 240").replace(/~/g, " ")
                const v = recapsView.item
                if (step === 401) v.hotForTest = subj
                else if (step === 402) cap("home-hover")
                else if (step === 403) console.warn("RECAPS home chip", v.homeChipForTest(subj, "task"))
                else if (step === 404) { console.warn("RECAPS home popup", v.homePopupForTest()); cap("home-task") }
                else if (step === 405) { v.closeHomePopups(); console.warn("RECAPS home chip", v.homeChipForTest(subj, "mention")) }
                else if (step === 406) { console.warn("RECAPS home popup", v.homePopupForTest()); cap("home-mention") }
                else if (step === 407) { v.closeHomePopups(); console.warn("RECAPS home chip", v.homeChipForTest(subj, "files")) }
                else if (step === 408) { console.warn("RECAPS home popup", v.homePopupForTest()); cap("home-files") }
                // (The file's ··· ▸ Copy link: Teams' "Link copied" sheet
                // with the file's link copied, TASK-0595.)
                else if (step === 409) { console.warn("RECAPS home copy link", v.copyFileLinkForTest()); v.closeHomePopups(); v.hotForTest = ""; step = 429 }
                else if (step === 430 && !v.copyLinkStateForTest().copied && copyWait++ < 10) step--
                else if (step === 430) { console.warn("RECAPS home copy link state", JSON.stringify(v.copyLinkStateForTest())); cap("home-copy-link") }
                else if (step === 431) { v.closeCopyLinkForTest(); step = 409 }
                else if (step === 410) console.warn("RECAPS home recap", v.homeOpenForTest(subj, (Qt.application.arguments.find(a => a.startsWith("--recaps-home-tab=")) || "").slice(18) || "recap"))
                else if (step === 414) { const w = conversation.lastRecapWindow; if (w) { console.warn("RECAPS home recap window", w.title, w.stateForTest()); w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recaps-home-recap.png"))) } }
                // (The recap window's Attendance, when it lists one: the
                // meeting chat in a window of its own on its Attendance
                // report, TASK-0257; pressed again it brings that window
                // forward; then it's closed.)
                else if (step === 415) { const w = conversation.lastRecapWindow; if (w && w.hasAttendance) { w.openAttendance(); console.warn("RECAPS home attendance pressed") } }
                else if (step >= 416 && step <= 418) {
                    const thread = conversation.lastRecapWindow ? conversation.lastRecapWindow.recap.thread_id : ""
                    const pop = window.chatWindows[thread]
                    if (step === 416) {
                        console.warn("RECAPS home attendance", "main:", rail.current, chatBackend.currentChatId, "window:", pop ? pop.stateForTest() : "none")
                        if (pop) pop.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recaps-home-attendance.png")))
                    } else if (step === 417) {
                        console.warn("RECAPS home attendance report", pop ? pop.stateForTest() : "none", calendarBackend.attendanceJson.slice(0, 300))
                        if (pop) pop.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recaps-home-attendance-report.png")))
                        const before = Object.keys(window.chatWindows).length
                        conversation.lastRecapWindow.openAttendance()
                        console.warn("RECAPS home attendance again", "chat windows:", before, "->", Object.keys(window.chatWindows).length, "same:", window.chatWindows[thread] === pop)
                    } else {
                        if (pop) pop.close()
                        console.warn("RECAPS home attendance closed", "window:", !!window.chatWindows[thread], "recap window:", !!conversation.lastRecapWindow && conversation.lastRecapWindow.visible)
                    }
                }
                else if (step === 419) { const w = conversation.lastRecapWindow; if (w) w.close(); console.warn("RECAPS home chat", v.homeOpenForTest(subj, "chat")) }
                else if (step === 420) { console.warn("RECAPS home chat open", rail.current, chatBackend.currentChatId); Qt.quit() }
            }
            else if (step === 303) { console.warn("RECAPS detail chosen", recapsView.item.chooseDoneForTest()); }
            // Listen on mobile (its QR dialog), then the chapters.
            else if (step === 304) { console.warn("RECAPS listen", recapsView.item.audioPlayerStateForTest()); cap("detail-header"); recapsView.item.openListenForTest() }
            else if (step === 305) { console.warn("RECAPS listen dialog", recapsView.item.listenDialogForTest()); cap("detail-listen") }
            else if (step === 306) { recapsView.item.closeListenForTest(); console.warn("RECAPS detail", recapsView.item.recapDetailForTest()); cap("detail-chapters"); recapsView.item.playChapter(1) }
            else if (step === 309) { console.warn("RECAPS detail", recapsView.item.recapDetailForTest()); cap("detail-playing") }
            else if (step === 310) recapsView.item.openDetailTab("transcript")
            else if (step === 314) { console.warn("RECAPS detail", recapsView.item.recapDetailForTest()); cap("detail-transcript"); recapsView.item.playChosen() }
            else if (step === 316) { console.warn("RECAPS detail", recapsView.item.recapDetailForTest()); Qt.quit() }
            else if (step === 10 && !Qt.application.arguments.some(a => a.startsWith("--recaps-generate="))) Qt.quit()
            // --recaps-generate=<subject start>[,<subject start>…] (~ for
            // spaces) [--recaps-style=Executive|Newscast|Casual]: Audio
            // recaps' Generate audio recap, those meetings picked, Generate;
            // the mini player followed until the recap is made (or fails),
            // then Audio recaps again. --recaps-delete deletes the recaps
            // made from "OST TEST" meetings afterwards (Teams' deletePodcasts).
            else if (step === 10) { recapsView.openTab("audio"); recapsView.item.generateDialogForTest(true) }
            else if (step === 13) cap("generate-dialog")
            else if (step === 14) {
                const want = Qt.application.arguments.find(a => a.startsWith("--recaps-generate=")).slice(18).replace(/~/g, " ").split(",")
                const style = (Qt.application.arguments.find(a => a.startsWith("--recaps-style=")) || "").slice(15)
                const n = recapsView.item.pickForTest(want, style)
                // (The list may still be loading.)
                if (n === 0 && (genWait = genWait + 1) < 6) return
                console.warn("RECAPS generate list", JSON.stringify(recapsView.item.genMeetingsForTest()), "picked", n)
                if (n === 0) { recapsView.item.generateDialogForTest(false); step = 199 }
            }
            else if (step === 15) cap("generate-picked")
            else if (step === 16) recapsView.item.generateForTest()
            else if (step === 18) { console.warn("RECAPS player", recapsView.item.audioPlayerStateForTest()); cap("generating") }
            else if (step > 18 && step < 199) {
                if (step % 5 === 0) console.warn("RECAPS player", recapsView.item.audioPlayerStateForTest())
                // Playing by chapter while it's still made (TASK-0248).
                if (!chapterSeen && recapsView.item.chapterPlaying >= 0 && !recapsView.item.lastGenerated) {
                    chapterSeen = true
                    console.warn("RECAPS chapter playing", recapsView.item.audioPlayerStateForTest()); cap("chapter-playing")
                }
                if (recapsView.item.lastGenerated) { console.warn("RECAPS done", JSON.stringify(recapsView.item.lastGenerated).slice(0, 600)); step = 199 }
            }
            else if (step === 201) console.warn("RECAPS after", recapsView.item.audioPlayerStateForTest())
            else if (step === 202) { console.warn("RECAPS audio after", recapsView.item.stateForTest(), recapsView.item.audioPlayerStateForTest()); cap("audio-after") }
            else if (step === 204) console.warn("RECAPS auto-play", recapsView.item.audioPlayerStateForTest())
            else if (step === 203 && Qt.application.arguments.indexOf("--recaps-delete") >= 0) backend.eventsRequest("podcastCleanup", "recapsclean", "{}")
            // --recaps-delete-made: only the audio recap this run made.
            else if (step === 203 && Qt.application.arguments.indexOf("--recaps-delete-made") >= 0) {
                const made = recapsView.item.lastGenerated && recapsView.item.lastGenerated.podcast ? recapsView.item.lastGenerated.podcast.id || "" : ""
                console.warn("RECAPS delete made", made)
                if (made) backend.eventsRequest("podcastDelete", "recapsclean", JSON.stringify({ ids: [made] }))
            }
            else if (step === 207) Qt.quit()
            step++
        }
    }
    ]
}
