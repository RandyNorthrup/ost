// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Where a Meeting options save that failed after the call moved on to
// another meeting, or ended, is told (TASK-1134): in the call window's
// notice while that window is there and visible ("call"), else in the
// main window's error toast ("main"), so it never goes to a window nobody
// sees. desktop/tests/options_not_saved.test.mjs runs it under Node, and
// tst_options_not_saved.qml in Qt.

export function place(callWindow) {
    return callWindow && callWindow.visible ? "call" : "main";
}
