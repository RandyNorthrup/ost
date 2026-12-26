// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The calendar's webinar and town hall windows (EventFormWindow,
// TASK-0831): one of each. Asking for one that is open brings it back with
// what is typed in it, as Channel meeting's window.
QtObject {
    id: root
    /// The app's theme.
    required property Theme th
    /// The open windows by template key.
    property var windows: ({})
    signal newExperience(string key)
    signal openMeetingDetails(string joinUrl, string start)
    function open(key) {
        const shown = root.windows[key]
        if (shown) { shown.show(); shown.raise(); shown.requestActivate(); return shown }
        const w = root.form.createObject(null, { template: key, th: root.th })
        root.windows = Object.assign({}, root.windows, { [key]: w })
        w.newExperience.connect(k => root.newExperience(k))
        w.openMeetingDetails.connect((url, start) => root.openMeetingDetails(url, start))
        w.gone.connect(() => { var rest = Object.assign({}, root.windows); delete rest[key]; root.windows = rest; w.destroy() })
        w.show()
        return w
    }
    readonly property Component form: Component { EventFormWindow {} }
}
