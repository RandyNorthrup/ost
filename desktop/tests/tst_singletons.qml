// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The app's singletons are singletons in the QML tests as well (TASK-1275):
// asked by a test, and by a component of the app's own folder, which finds
// them without an import. As ordinary types their functions are missing and
// every binding that calls one stays undefined.
Item {
    Ost.Theme { id: theme }
    Ost.PresenceBadge { id: badge; presence: "BeRightBack" }
    TestCase {
        name: "Singletons"
        function test_a_test_can_ask_them() {
            compare(Ost.Presence.label("berightback"), "Be right back")
            compare(Ost.Mri.isConsumer("8:live:.cid.1"), true)
            Ost.IconCache.put("a", "<svg/>")
            compare(Ost.IconCache.get("a"), "<svg/>")
        }
        function test_a_component_of_the_app_finds_them() {
            compare(badge.kind, "away")
            compare(badge.glyph, "presence-away-10")
        }
    }
}
