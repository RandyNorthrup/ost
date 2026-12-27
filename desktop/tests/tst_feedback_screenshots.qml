// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Report a problem's screenshots (FeedbackWindow.qml, TASK-0996): each has a
// file of its own in the report's folder. A number that counted the
// screenshots attached named one still there once another was taken off, and
// the new picture was written over it. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    readonly property string dir: "/report"
    /// What each file holds: the number of the grab saved to it.
    property var saved: ({})
    property int grabs: 0

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({ feedbackDir: () => top.dir, feedbackFile: (dir, name) => dir + "/" + name })
    }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    // The main window, its grab kept in `saved` instead of on disk.
    Item {
        id: target
        function grabToImage(done) {
            const grab = ++top.grabs
            done({ saveToFile: path => { top.saved[path] = grab; return true } })
            return true
        }
    }
    Component { id: feedback; Ost.FeedbackWindow { captureTarget: target } }

    TestCase {
        name: "FeedbackScreenshots"
        when: windowShown

        function init() { top.saved = {}; top.grabs = 0 }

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
    }
}
