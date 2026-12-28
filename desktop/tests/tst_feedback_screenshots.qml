// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Report a problem's screenshots (FeedbackWindow.qml, TASK-0996): each has a
// file of its own in the report's folder. A number that counted the
// screenshots attached named one still there once another was taken off, and
// the new picture was written over it. One taken off is deleted, and a
// report closed without sending leaves none (TASK-1259): the window tells
// the backend, which knows the files the report made. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    readonly property string dir: "/report"
    /// What each file holds: the number of the grab saved to it.
    property var saved: ({})
    property int grabs: 0
    /// Whether a grab can be saved, and whether it waits for `later`.
    property bool saves: true
    property bool waits: false
    property var later: null
    /// What the backend was told: ["removed", path] and ["closed", dir].
    property var told: []
    property string pasted: ""

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({
            feedbackDir: () => top.dir, feedbackFile: (dir, name) => dir + "/" + name,
            feedbackFileRemoved: path => { top.told = top.told.concat([["removed", path]]) },
            feedbackClosed: dir => { top.told = top.told.concat([["closed", dir]]) },
            feedbackIssueUrl: () => "https://github.example/new"
        })
    }
    ChatBackend { id: chatBackend; mockReturns: ({ pasteClipboardImage: () => top.pasted }) }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    // The main window, its grab kept in `saved` instead of on disk.
    Item {
        id: target
        function grabToImage(done) {
            const grab = ++top.grabs
            const result = { saveToFile: path => { if (top.saves) top.saved[path] = grab; return top.saves } }
            if (top.waits) top.later = () => done(result)
            else done(result)
            return true
        }
    }
    Component { id: feedback; Ost.FeedbackWindow { captureTarget: target } }

    TestCase {
        name: "FeedbackScreenshots"
        when: windowShown

        function init() {
            top.saved = {}; top.grabs = 0
            top.saves = true; top.waits = false; top.later = null
            top.told = []; top.pasted = ""
        }
        function opened() {
            const w = createTemporaryObject(feedback, top)
            verify(w)
            w.show()
            verify(waitForRendering(w.contentItem))
            return w
        }

        function named(item, name) {
            if (item.Accessible.name === name) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = named(item.children[i], name)
                if (f) return f
            }
            return null
        }
        function press(w, name) {
            const b = named(w.contentItem, name)
            verify(b, name)
            mouseClick(b)
        }
        // What the report's files hold, in the list's order.
        function held(w) { return Array.from(w.files).map(f => [f.split("/").pop(), top.saved[f]]) }

        function test_a_screenshot_never_replaces_one_attached() {
            const w = createTemporaryObject(feedback, top)
            verify(w)
            w.show()
            verify(waitForRendering(w.contentItem))
            for (let i = 0; i < 3; ++i) press(w, "Capture screenshot")
            compare(held(w), [["Screenshot 1.png", 1], ["Screenshot 2.png", 2], ["Screenshot 3.png", 3]])
            // (Until they're laid out, the three lie on one another.)
            verify(waitForRendering(w.contentItem))
            press(w, "Remove Screenshot 1.png")
            press(w, "Capture screenshot")
            compare(held(w), [["Screenshot 2.png", 2], ["Screenshot 3.png", 3], ["Screenshot 4.png", 4]])
        }

        // The user's own picture of that name (GNOME's are named
        // "Screenshot from <date>") is no number of the report's.
        function test_a_file_of_the_users_own_isnt_counted() {
            const w = createTemporaryObject(feedback, top)
            verify(w)
            w.show()
            verify(waitForRendering(w.contentItem))
            w.addFile("/home/me/Pictures/Screenshot from 2026-12-01 10-00-00.png")
            w.addFile("/home/me/Pictures/Screenshot 7.png")
            press(w, "Capture screenshot")
            compare(w.files[2], "/report/Screenshot 1.png")
        }

        // × names the file to the backend, which deletes the report's own.
        function test_a_picture_taken_off_is_told() {
            const w = opened()
            press(w, "Capture screenshot")
            top.pasted = "/report/Pasted image 2.png"
            named(w.contentItem, "What did you dislike?").forceActiveFocus()
            keySequence(StandardKey.Paste)
            compare(Array.from(w.files), ["/report/Screenshot 1.png", "/report/Pasted image 2.png"])
            verify(waitForRendering(w.contentItem))
            press(w, "Remove Screenshot 1.png")
            verify(waitForRendering(w.contentItem))
            press(w, "Remove Pasted image 2.png")
            compare(Array.from(w.files), [])
            compare(top.told, [["removed", "/report/Screenshot 1.png"], ["removed", "/report/Pasted image 2.png"]])
        }

        // Every way to close it tells the backend once, sent or not: the
        // backend keeps a sent report's files.
        function test_a_closed_report_is_told_data() {
            return [
                { tag: "Cancel", end: w => press(w, "Cancel") },
                { tag: "Escape", end: w => { w.requestActivate(); keyClick(Qt.Key_Escape) } },
                { tag: "the window's own button", end: w => w.close() },
                { tag: "the account has gone", end: () => chatBackend.accountGone() },
                { tag: "sent", end: w => { w.fillForTest("text", 1, 1); w.sendForTest(false); w.close() } }
            ]
        }
        function test_a_closed_report_is_told(data) {
            const w = opened()
            press(w, "Capture screenshot")
            data.end(w)
            tryCompare(w, "visible", false)
            compare(top.told, [["closed", "/report"]])
        }

        // No picture, no folder: nothing to tell.
        function test_a_report_without_files_closes_quietly() {
            opened().close()
            compare(top.told, [])
        }

        // The grab comes later than the call: closed by then, or not to be
        // saved, its empty file goes and nothing is written.
        function test_a_picture_not_saved_leaves_no_file() {
            const w = opened()
            top.saves = false
            press(w, "Capture screenshot")
            compare(Array.from(w.files), [])
            compare(top.told, [["removed", "/report/Screenshot 1.png"]])
            top.saves = true
            top.waits = true
            press(w, "Capture screenshot")
            w.close()
            top.later()
            compare(top.saved, {})
            compare(top.told.slice(1), [["closed", "/report"], ["removed", "/report/Screenshot 1.png"]])
        }
    }
}
