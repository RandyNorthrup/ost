// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The in-app toast's time (TASK-1022): until the main window has been
// shown once in this run (OST started in the tray, or minimized at start),
// a toast's time waits for it, so a message shown at start is still there
// to read when someone first opens the window. After that a toast runs its
// time at once, the window shown or not, as before: one raised while OST
// sat in the tray all afternoon isn't kept for hours.
Timer {
    id: root
    /// Whether the window is shown (visible, not minimized).
    property bool shown: true
    /// Whether the window has been shown in this run.
    property bool everShown: false
    /// A toast's time waits for the window.
    property bool pending: false
    /// Starts a toast's time (`ms`): now, or once the window is first shown.
    function begin(ms) {
        root.interval = ms
        if (root.shown || root.everShown) {
            root.pending = false
            root.restart()
        } else {
            root.stop()
            root.pending = true
        }
    }
    Component.onCompleted: if (root.shown) root.everShown = true
    onShownChanged: {
        if (!root.shown) return
        root.everShown = true
        if (root.pending) { root.pending = false; root.restart() }
    }
}
