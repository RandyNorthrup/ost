// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Another account (accountGone, then the popups go with the account; #976):
// what a dialog of the account before would do on closing, or an answer
// arriving after, reaches nothing of the next account's. A chat's Files tab
// sends no more of the files picked before (its "This file already exists"
// closing, an upload finishing), and the work location dialog's closing is
// no answer (Main.qml writes FIRST_RUN on `dismissed`). Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    QtObject {
        id: filesBackend
        signal driveActionDone(string op, string result, string error)
        property var asked: []
        function driveAction(op, args, extra) { asked = asked.concat([[op, extra]]) }
    }
    QtObject {
        id: chatBackend
        signal accountGone()
    }
    Component.onCompleted: { Backends.files = filesBackend; Backends.chat = chatBackend }

    readonly property string chat: "19:ost-files-a@thread.v2"
    Component { id: tabComponent; Ost.PersonalFilesTab { anchors.fill: parent } }
    Component { id: wlComponent; Ost.AutoLocationDialog { settingOn: false } }
    Component { id: spy; SignalSpy {} }

    TestCase {
        name: "AccountGoneEndsAnswers"
        when: windowShown

        // The files sent so far, in order.
        function uploads() {
            return filesBackend.asked.filter(a => a[0].endsWith("personal_tab_upload")).map(a => JSON.parse(a[1]).path)
        }
        // The answer to the upload asked last.
        function done(result) {
            const ups = filesBackend.asked.filter(a => a[0].endsWith("personal_tab_upload"))
            filesBackend.driveActionDone(ups[ups.length - 1][0], JSON.stringify(result), "")
        }

        function test_the_files_picked_before_go_no_further() {
            filesBackend.asked = []
            const tab = createTemporaryObject(tabComponent, top, { chatId: top.chat })
            verify(tab, "the Files tab")
            tab.uploadForTest(["/tmp/a.txt", "/tmp/b.txt", "/tmp/c.txt"])
            compare(uploads(), ["/tmp/a.txt"])
            done({ ok: true })
            compare(uploads(), ["/tmp/a.txt", "/tmp/b.txt"])
            done({ conflict: "b.txt", path: "/tmp/b.txt" })
            tryVerify(() => tab.conflictForTest() !== null, 1000, "This file already exists")

            chatBackend.accountGone()
            // (The popups go with the account: the dialog closes.)
            keyClick(Qt.Key_Escape)
            tryVerify(() => tab.conflictForTest() === null, 1000, "the dialog closed")
            wait(50)
            compare(uploads(), ["/tmp/a.txt", "/tmp/b.txt"], "c.txt isn't sent at the dialog's closing")
            verify(!tab.busy, "nothing left on its way")
        }

        function test_an_upload_finishing_after_starts_nothing() {
            filesBackend.asked = []
            const tab = createTemporaryObject(tabComponent, top, { chatId: top.chat })
            verify(tab, "the Files tab")
            tab.uploadForTest(["/tmp/a.txt", "/tmp/b.txt"])
            compare(uploads(), ["/tmp/a.txt"])

            chatBackend.accountGone()
            done({ ok: true })
            compare(uploads(), ["/tmp/a.txt"], "b.txt isn't sent when a.txt's upload finishes")
            // A taken name answered after: no dialog for the next account.
            done({ conflict: "a.txt", path: "/tmp/a.txt" })
            wait(50)
            compare(tab.conflictForTest(), null, "no dialog asks about the account before's file")
            compare(uploads(), ["/tmp/a.txt"])
        }

        function test_the_work_location_dialogs_closing_is_no_answer_then() {
            const d = createTemporaryObject(wlComponent, top)
            verify(d, "the dialog")
            const dismissed = createTemporaryObject(spy, top, { target: d, signalName: "dismissed" })
            // Closed by the person: an answer (FIRST_RUN).
            d.open()
            tryVerify(() => d.opened, 1000)
            d.close()
            tryVerify(() => !d.visible, 1000)
            compare(dismissed.count, 1, "closed by the person, an answer")

            d.open()
            tryVerify(() => d.opened, 1000)
            chatBackend.accountGone()
            d.close()
            tryVerify(() => !d.visible, 1000)
            wait(50)
            compare(dismissed.count, 1, "no answer at an account change")

            // Opened again for the next account: its closing answers.
            d.open()
            tryVerify(() => d.opened, 1000)
            d.close()
            tryVerify(() => !d.visible, 1000)
            compare(dismissed.count, 2, "the next account's closing answers")
        }
    }
}
