// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --feedback-test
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

    // --feedback-test: Settings and more with Feedback ▸, then Report a
    // problem filled in with a screenshot, Submit's review step and Open
    // filled-in form; Report a problem again with Copy text and open a
    // blank form; Give a compliment's review and filled-in form; and
    // Suggest a feature's address. Captures each; the window logs the
    // addresses it would open (FEEDBACK open) instead of opening a browser.
    Timer {
        running: Qt.application.arguments.indexOf("--feedback-test") >= 0 && chatList.chats.length > 1
        interval: 2000
        property int step: 0
        property var fw: null
        // Reads the clipboard (paste into a text edit of its own, never shown).
        property TextEdit clipReader: TextEdit {}
        repeat: true
        onTriggered: {
            const cap = (item, tag) => item.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const details = () => { var x = new XMLHttpRequest(); x.open("GET", "file://" + fw.folder() + "/OST report details.txt", false); x.send(); return x.responseText }
            const clipboard = () => { clipReader.text = ""; clipReader.paste(); return clipReader.text }
            // (Captures are taken a step before the next change: a grab
            // finishes after the step.)
            if (step === 0) titleBar.feedbackMenuForTest()
            else if (step === 1) cap(window.contentItem, "fb-menu")
            else if (step === 2) { titleBar.feedbackMenuForTest(); fw = window.openFeedback("problem", "Settings and more", "") }
            else if (step === 3) cap(fw.contentItem, "fb-empty")
            else if (step === 4) { fw.fillForTest("Search shows nothing for OST test\nSecond line", 0, 0); fw.captureForTest() }
            else if (step === 5) { cap(fw.contentItem, "fb-filled"); console.warn("FEEDBACK files", JSON.stringify(fw.files), "ready", fw.ready) }
            else if (step === 6) fw.reviewForTest()
            else if (step === 7) { cap(fw.contentItem, "fb-review"); console.warn("FEEDBACK review", fw.reviewing, "title", fw.issueTitle) }
            else if (step === 8) {
                fw.sendForTest(false)
                const d = details()
                console.warn("FEEDBACK sent filled", fw.sent, "details", d.length, d.slice(-600))
            }
            else if (step === 9) cap(fw.contentItem, "fb-sent")
            else if (step === 10) {
                fw.close(); fw = window.openFeedback("problem", "Settings and more", "")
                fw.fillForTest("Blank form test for OST\nSecond line", 1, 1)
                fw.reviewForTest()
            }
            else if (step === 11) { fw.sendForTest(true); console.warn("FEEDBACK sent blank", fw.sent, "clipboard", JSON.stringify(clipboard())) }
            else if (step === 12) cap(fw.contentItem, "fb-blank-sent")
            else if (step === 13) {
                fw.close(); fw = window.openFeedback("compliment", "Settings and more", "")
                fw.fillForTest("OST test compliment", 1, 1)
                fw.reviewForTest()
            }
            else if (step === 14) cap(fw.contentItem, "fb-compliment-review")
            else if (step === 15) fw.sendForTest(false)
            else if (step === 16) { console.warn("FEEDBACK ideas", backend.feedbackLink("ideas")); fw.close(); Qt.quit() }
            step++
        }
    }
    ]
}
