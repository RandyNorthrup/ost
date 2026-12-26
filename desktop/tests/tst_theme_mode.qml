// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The window's theme mode (TASK-0666): Main.qml sets `forced` (a --theme=
// argument) and `mode` on its Theme, which Theme.qml declares so that a typed
// read (root.th.mode) finds them. `mode` follows Settings > Appearance
// (settingsBackend.themeMode) when nothing is forced; a call window's own
// theme leaves both empty. The window theme's bindings below are Main.qml's,
// line for line (desktop/tests/theme_mode.test.mjs checks they are).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 100
    height: 100

    SettingsBackend { id: settingsBackend }
    Ost.Theme {
        id: theme
        forced: (Qt.application.arguments.find(a => a.startsWith("--theme=")) || "").slice(8)
        mode: forced || settingsBackend.themeMode
        dark: mode === "dark" || mode === "highContrast" || (mode === "system" && Application.styleHints.colorScheme === Qt.ColorScheme.Dark)
        classic: mode === "classic"
        highContrast: mode === "highContrast"
    }
    /// A call window's own theme (CallWindow.qml, PreJoin.qml set neither).
    Ost.Theme { id: callTheme }
    /// A typed reader, as a typed file reads it (root.th.mode).
    readonly property Ost.Theme th: theme

    TestCase {
        name: "ThemeMode"
        when: windowShown

        function test_mode_follows_the_setting() {
            compare(theme.forced, "")
            for (const m of ["light", "dark", "classic", "highContrast", "system"]) {
                settingsBackend.themeMode = m
                compare(theme.mode, m)
                compare(root.th.mode, m)
                compare(theme.classic, m === "classic")
                compare(theme.highContrast, m === "highContrast")
                if (m !== "system") compare(theme.dark, m === "dark" || m === "highContrast")
            }
        }

        // "system": the scheme is read through Application, typed (TASK-0782);
        // it is the style hints object Qt.styleHints is, which says when the
        // system's scheme changes.
        function test_system_reads_qts_style_hints() {
            compare(Application.styleHints, Qt.styleHints)
            settingsBackend.themeMode = "system"
            compare(theme.dark, Qt.styleHints.colorScheme === Qt.ColorScheme.Dark)
        }

        function test_a_call_windows_theme_has_neither() {
            compare(callTheme.mode, "")
            compare(callTheme.forced, "")
        }
    }
}
