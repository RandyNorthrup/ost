// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A scheduled message's line (Theme.scheduleLine, TASK-1178): its time, or
// what its cancel came to; a list whose last read failed says it may be
// out of date. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 200
    height: 200

    QtObject {
        id: backend
        function regionalFormatsJson() { return JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }
        function rtlFlipIconsJson() { return "[]" }
    }
    Ost.Theme { id: theme }
    Component.onCompleted: Backends.core = backend

    TestCase {
        name: "ScheduleLine"
        when: windowShown

        function test_line() {
            const at = new Date(2026, 11, 26, 8, 0).getTime()
            const when = theme.scheduleLine({ scheduled_at: at })
            compare(when, "Sending on Saturday, Dec 26 at 8:00 AM")
            compare(theme.scheduleLine({ scheduled_at: at, cancel_state: "", list_stale: false }), when)
            compare(theme.scheduleLine({ scheduled_at: at, cancel_state: "cancelling" }), "Canceling…")
            compare(theme.scheduleLine({ scheduled_at: at, cancel_state: "failed" }), "Couldn't cancel. " + when)
            compare(theme.scheduleLine({ scheduled_at: at, cancel_state: "sent" }), "Sent before it could be canceled")
            compare(theme.scheduleLine({ scheduled_at: at, list_stale: true }), when + " (may be out of date)")
            // On its way to Teams (TASK-1002): as scheduled at first, as in
            // Teams; then it says that it isn't yet, and when it is to go.
            for (const st of ["scheduling", "saving"]) compare(theme.scheduleLine({ scheduled_at: at, cancel_state: st }), when, st)
            compare(theme.scheduleLine({ scheduled_at: at, cancel_state: "waiting" }), "Not scheduled yet. " + when)
            compare(theme.scheduleLine({ scheduled_at: at, cancel_state: "unsaved" }), "Edit not saved yet. " + when)
        }
    }
}
