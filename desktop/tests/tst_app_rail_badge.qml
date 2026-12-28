// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The app rail's count badges (TASK-0850) where Teams draws them. Measured
// in Teams 26304.1215.5447.8183 on winpc (OST Test 1, 2026-12-15): Chat's
// count is a 16 px fui-CounterBadge at 36,97 on a 68 x 44 button at 0,92
// whose 24 px icon is at 22,101, so the badge sits 14 px right of the
// icon's left edge and 4 px above its top. The same with app names shown.
// Its fill is rgb(218,59,1) (winpc, 2026-12-17).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 200
    height: 700

    // What AppRail reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        railLoader.active = true
    }
    QtObject {
        id: avatarHost
        property var app: ({ outline: "" })
    }

    Loader {
        id: railLoader
        active: false
        sourceComponent: Ost.AppRail {
            width: 68
            height: 700
            unreadChats: 3
            unreadActivity: 25
        }
    }
    readonly property Item rail: railLoader.item as Item

    TestCase {
        name: "AppRailBadge"
        when: windowShown

        // The item whose text is `text`, depth first.
        function find(item, text) {
            if (item.text === text)
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], text)
                if (found)
                    return found
            }
            return null
        }
        // The 24 px icon beside the badge (its delegate's FluentIcon).
        function iconBeside(badge) {
            const kids = badge.parent.children
            for (let i = 0; i < kids.length; i++)
                if (kids[i] !== badge && kids[i].size === 24 && kids[i].name !== undefined && kids[i].visible)
                    return kids[i]
            return null
        }
        function check(count) {
            const text = find(rail, String(count))
            verify(text, "badge " + count)
            const badge = text.parent
            verify(badge.visible)
            const icon = iconBeside(badge)
            verify(icon, "icon beside badge " + count)
            compare(badge.height, 16)
            // Teams' app bar count: rgb(218,59,1).
            verify(Qt.colorEqual(badge.color, "#DA3B01"), "badge " + count + " fill " + badge.color)
            compare(badge.x - icon.x, 14)
            compare(badge.y - icon.y, -4)
        }

        function test_badges_sit_where_teams_draws_them() {
            rail.showNames = false
            wait(50)
            check(3)
            check(25)
        }
        function test_badges_sit_where_teams_draws_them_with_app_names() {
            rail.showNames = true
            wait(50)
            check(3)
            check(25)
        }
    }
}
