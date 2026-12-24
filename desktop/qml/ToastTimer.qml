// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The in-app toast's time (TASK-1022): it runs only while the window is
// shown. A toast shown while the window is hidden (OST started in the tray,
// or minimized at start) keeps its full time until the window is shown, so
// a message shown at start is still there to read when someone opens the
// window. A toast shown with the window up runs at once, as before.
Timer {
    id: root
    /// Whether the window is shown (visible, not minimized).
    property bool shown: true
    /// A toast's time waits for the window.
    property bool pending: false
    /// Starts a toast's time (`ms`), now or once the window is shown.
    function begin(ms) {
        root.interval = ms
        if (root.shown) {
            root.pending = false
            root.restart()
        } else {
            root.stop()
            root.pending = true
        }
    }
    onShownChanged: if (root.shown && root.pending) { root.pending = false; root.restart() }
}
