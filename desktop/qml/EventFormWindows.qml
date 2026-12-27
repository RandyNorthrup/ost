// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop

// The calendar's webinar and town hall windows (EventFormWindow,
// TASK-0831): one of each. Asking for one that is open brings it back with
// what is typed in it, as Channel meeting's window. What a refused sign-in
// closed with something unsaved comes back, as it was, once the same account
// is signed in again (TASK-1245; OST may have restarted meanwhile).
QtObject {
    id: root
    /// The app's theme.
    required property Theme th
    /// The open windows by template key.
    property var windows: ({})
    signal newExperience(string key)
    signal openMeetingDetails(string joinUrl, string start)
    /// The window of that kind; `back`: what its form had (takeEventForms).
    function open(key, back) {
        const shown = root.windows[key]
        if (shown) { shown.show(); shown.raise(); shown.requestActivate(); return shown }
        const w = root.form.createObject(null, { template: key, th: root.th, back: back || "" })
        root.windows = Object.assign({}, root.windows, { [key]: w })
        w.newExperience.connect(k => root.newExperience(k))
        w.openMeetingDetails.connect((url, start) => root.openMeetingDetails(url, start))
        w.gone.connect(() => { var rest = Object.assign({}, root.windows); delete rest[key]; root.windows = rest; w.destroy() })
        w.show()
        return w
    }
    // (Later: the account is known once its overview is in, which says so
    // right after it is signed in.)
    readonly property Connections signIn: Connections { target: Backends.core; function onSignedInChanged() { if (Backends.core.signedIn) Qt.callLater(root.giveBack) } }
    function giveBack() {
        const kept = JSON.parse(Backends.core.takeEventForms() || "{}")
        for (const key of Object.keys(kept)) root.open(key, kept[key])
    }
    readonly property Component form: Component { EventFormWindow {} }
}
