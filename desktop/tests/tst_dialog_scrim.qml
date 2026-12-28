// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What a dialog's scrim (Theme.dialogScrim, TASK-0859) does to the window
// behind it, read off the picture: black at 40 % in Light, 50 % in Dark and
// in High contrast; at once when the theme changes while a dialog is open;
// and each of two dialogs over each other by its own. That every dialog uses
// it is dialog_overlay.test.mjs's. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000; height: 700

    Ost.Theme { id: theme }
    // The window behind, white whatever the theme.
    Rectangle { anchors.fill: parent; color: "#FFFFFF" }

    Component { id: endComponent; Ost.ConfirmDialog { } }
    Component { id: leaveComponent; Ost.LeaveChatDialog { } }
    Component { id: unsavedComponent; Ost.UnsavedChangesDialog { th: theme } }

    TestCase {
        name: "DialogScrim"
        when: windowShown

        function init() { failOnWarning(/ReferenceError|TypeError|is not defined|Cannot read/); use("light") }

        function use(mode) {
            theme.dark = mode !== "light"
            theme.highContrast = mode === "highContrast"
        }
        /// How light the window's corner (clear of any dialog) is, 0 to 255.
        function corner() {
            const c = grabImage(top.parent).pixel(3, 3)
            compare(c.r, c.g); compare(c.g, c.b)
            return Math.round(c.r * 255)
        }
        function showsLight(share, what) {
            tryVerify(() => Math.abs(corner() - 255 * share) <= 2, 5000, what + ": " + corner() + " of " + Math.round(255 * share))
        }
        function open(component) {
            const d = createTemporaryObject(component, top)
            verify(d)
            d.open()
            tryCompare(d, "opened", true)
            return d
        }

        function test_dims_as_teams_in_each_theme_and_over_a_change() {
            compare(corner(), 255)
            const d = open(endComponent)
            showsLight(0.6, "Light: 40 %")
            // Changed while the dialog is open.
            use("dark")
            showsLight(0.5, "Dark: 50 %")
            use("highContrast")
            showsLight(0.5, "High contrast: 50 %")
            use("light")
            showsLight(0.6, "Light again")
            d.close()
            showsLight(1, "closed")
        }

        // The webinar and town hall form's own question (TASK-0831).
        function test_the_unsaved_question_dims_in_each_theme() {
            open(unsavedComponent)
            showsLight(0.6, "Light: 40 %")
            use("dark")
            showsLight(0.5, "Dark: 50 %")
        }

        function test_two_dialogs_over_each_other_each_dim() {
            const under = open(leaveComponent), over = open(endComponent)
            showsLight(0.6 * 0.6, "both, Light")
            use("dark")
            showsLight(0.5 * 0.5, "both, Dark")
            over.close()
            showsLight(0.5, "the one under stays dimmed")
            use("light")
            showsLight(0.6, "and follows the theme")
            under.close()
            showsLight(1, "closed")
        }
    }
}
