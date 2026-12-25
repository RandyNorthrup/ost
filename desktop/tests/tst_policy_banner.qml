// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The effects pane's managed-background banner (TASK-0939), as Teams 26334
// draws it: a Fluent MessageBar with its dismiss button. Dismissing hides it
// until the pane next opens, as Teams keeps the dismissal as component state
// only; it isn't kept across opens. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 200

    Backend { id: backend }
    Ost.Theme { id: theme }

    property bool paneOpen: true
    // Held as the effects pane holds it: the holder's visibility follows
    // the banner's `shown`.
    Item {
        id: holder
        visible: banner.shown
        width: 400; height: visible ? banner.height : 0
        Ost.PolicyBanner {
            id: banner
            th: theme
            text: "Some settings are managed by your organization."
            open: root.paneOpen
        }
    }

    TestCase {
        name: "PolicyBanner"
        when: windowShown

        function init() {
            root.paneOpen = true
            banner.dismissed = false
            banner.text = "Some settings are managed by your organization."
        }
        function find(item, name) {
            if (!item) return null
            if (item.objectName === name) return item
            for (let i = 0; i < item.children.length; i++) {
                const hit = find(item.children[i], name)
                if (hit) return hit
            }
            return null
        }

        function test_teams_geometry() {
            compare(banner.width, 323)
            compare(banner.radius, 4)
            compare(banner.border.width, 1)
            verify(Qt.colorEqual(banner.color, theme.pick("#F5F5F5", "#1F1F1F", "#000000")))
            compare(banner.border.color, theme.stroke)
            // Two lines of 14/20 text: Teams' 72.
            verify(banner.height === 72 || banner.height === 52, "height " + banner.height)
            const x = find(banner, "policyBannerDismiss")
            compare([x.x, x.width, x.height], [286, 24, 24])
        }
        function test_shown_in_its_holder() {
            // (A holder bound to the banner's `visible` never showed it.)
            verify(banner.shown)
            verify(holder.visible)
            verify(banner.visible)
            mouseClick(find(banner, "policyBannerDismiss"))
            verify(!holder.visible)
            root.paneOpen = false; root.paneOpen = true
            verify(holder.visible && banner.visible)
        }
        function test_no_text_no_banner() {
            banner.text = ""
            verify(!banner.visible)
            compare(banner.height, 0)
        }
        function test_dismiss_hides_it_until_the_pane_opens_again() {
            const x = find(banner, "policyBannerDismiss")
            verify(banner.visible)
            mouseClick(x)
            verify(!banner.visible, "dismissed")
            compare(banner.height, 0)
            // Still dismissed while the pane stays open.
            root.paneOpen = true
            verify(!banner.visible)
            // Closed and opened again: back, as in Teams.
            root.paneOpen = false
            verify(!banner.visible)
            root.paneOpen = true
            verify(banner.visible, "back after the pane reopened")
        }
        function test_dismiss_by_keyboard() {
            const x = find(banner, "policyBannerDismiss")
            x.forceActiveFocus()
            verify(x.activeFocus)
            keyClick(Qt.Key_Space)
            verify(!banner.visible, "Space dismisses")
        }
    }
}
