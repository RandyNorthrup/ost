// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Calendar's event form in a window of its own (popOutForm) is the account
// before's: another account's sign-in, or a refused one (accountGone; Codex
// security review on #976), closes the window and the form with it. The
// form isn't put back into the calendar, and with an edit in it no
// "Discard event?" question is left behind. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ safeRichHtml: h => h, regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "CalendarFormWindowAccountGone"
        when: windowShown

        function test_the_event_form_window_goes_with_the_account() {
            view.newAgentMeeting(null, "Plan", "2027-01-11T09:00:00", 30, "")
            const form = view.form
            verify(form, "the form")
            form.dirty = true
            view.popOutForm("Plan | Calendar", 800, 600)
            const w = view.formPopout
            verify(w, "the form's own window")
            verify(form.poppedOut)
            let closed = false
            w.closing.connect(() => { closed = true })

            chatBackend.accountGone()
            verify(closed, "the window closed")
            tryVerify(() => view.formPopout === null, 2000, "no form window left")
            verify(!view.formOpen, "and isn't shown in the calendar")
            compare(view.form, null, "nor kept there, its edit with it")
            // (Its Discard question went with it: nothing asks.)
        }
    }
}
