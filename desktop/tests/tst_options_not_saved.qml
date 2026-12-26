// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml/options_not_saved.mjs" as OptionsNotSaved

// TASK-1134: a Meeting options save that failed after the call moved on, or
// ended, is told where you are: the call window's notice while that window
// is there and visible, else the main window's error toast (Main.qml's
// meetingOptionsNotSaved), never a window nobody sees.
Item {
    width: 200; height: 100
    QtObject { id: shownCallWindow; property bool visible: true }
    QtObject { id: closedCallWindow; property bool visible: false }

    TestCase {
        name: "OptionsNotSaved"

        function test_the_visible_call_window_is_told() {
            compare(OptionsNotSaved.place(shownCallWindow), "call")
        }
        function test_a_hidden_or_missing_call_window_leaves_it_to_the_main_window() {
            compare(OptionsNotSaved.place(closedCallWindow), "main", "closed: its notice nobody sees")
            compare(OptionsNotSaved.place(null), "main", "no call window made")
            compare(OptionsNotSaved.place(undefined), "main", "none at all")
        }
        function test_the_call_window_closing_moves_the_next_one_to_the_main_window() {
            shownCallWindow.visible = false
            compare(OptionsNotSaved.place(shownCallWindow), "main")
            shownCallWindow.visible = true
            compare(OptionsNotSaved.place(shownCallWindow), "call")
        }
    }
}
