// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// "Don't need the floating window?" laid out as Teams 26334's (TASK-0627,
// read on testpc1 2026-12-26 09:02 UTC at 100 %, Light; the spec's call
// monitor section): the window is the alert, 280 wide on #FAFAFA with
// radius 8; the glyph at 12,6, the title (12/16, regular) at 40,6, the
// dismiss glyph 12 from the end at y 6; the text (12/16) at 12,32, 256
// wide; Hide window 256 wide and 32 high, its label alone and centred, 12
// under the text, and 12 below it. Opened, Hide window has the focus
// with no ring: the rings show once the keyboard moves the focus
// (Fluent's focus-visible). The in-call alerts keep their own layout.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }

    Component { id: suggestionComponent; Ost.CallMonitorSuggestion {} }
    Component { id: alertComponent; Ost.CallAlert { text: "An in-call alert"; icon: "stack-20" } }

    TestCase {
        name: "CallMonitorSuggestion"
        when: windowShown

        function find(item, name) {
            if (!item) return null
            if (item.objectName === name) return item
            for (let i = 0; i < item.children.length; i++) {
                const f = find(item.children[i], name)
                if (f) return f
            }
            return null
        }
        function at(card, name) {
            const i = find(card, name)
            verify(i, name)
            const p = i.mapToItem(card, 0, 0)
            return { x: p.x, y: p.y, w: i.width, h: i.height, item: i }
        }

        function test_laid_out_as_teams() {
            const sw = createTemporaryObject(suggestionComponent, top)
            verify(sw)
            const card = sw.cardForTest()
            waitForRendering(card)
            compare(card.width, 280, "Teams' window is 280 wide")
            compare(sw.width, Math.ceil(card.width), "the window is the alert, no shadow margin")
            compare(sw.height, Math.ceil(card.height), "the window is the alert, no shadow margin")
            compare(card.x, 0); compare(card.y, 0)
            const surface = at(card, "alertSurface")
            compare(surface.item.radius, 8, "Windows' window corners")
            verify(Qt.colorEqual(surface.item.color, "#FAFAFA"), "Light's #FAFAFA: " + surface.item.color)
            const icon = at(card, "alertIcon")
            compare([icon.x, icon.y, icon.w], [12, 6, 20])
            const title = at(card, "alertTitle")
            compare([title.x, title.y], [40, 6])
            compare(title.item.font.pixelSize, 12)
            compare(title.item.lineHeight, 16)
            // Regular: the 26334 bundle's fullUfdTitleText sets no weight.
            compare(title.item.font.weight, Font.Normal)
            verify(Qt.colorEqual(title.item.color, "#242424"), "title " + title.item.color)
            const text = at(card, "alertText")
            compare([text.x, text.y, text.w], [12, 32, 256])
            compare(text.item.font.pixelSize, 12)
            compare(text.item.lineHeight, 16)
            compare(text.h, text.item.lineCount * 16, "the text's lines only")
            verify(Qt.colorEqual(text.item.color, "#616161"), "text " + text.item.color)
            const action = at(card, "alertAction")
            compare([action.x, action.w, action.h], [12, 256, 32])
            compare(action.y, text.y + text.h + 12, "Hide window 12 under the text")
            compare(card.height, action.y + 32 + 12, "12 below Hide window")
            verify(Qt.colorEqual(action.item.color, "#5B5FC7"), "brand fill " + action.item.color)
            // Text only (Teams' renderer draws no glyph of the action's), the
            // label centred in the button (Teams: 99 to 181, centre 140).
            const glyph = find(card, "alertActionIcon")
            verify(glyph, "alertActionIcon")
            verify(!glyph.visible, "no action icon")
            const label = at(card, "alertActionLabel")
            fuzzyCompare(label.x + label.w / 2, action.x + action.w / 2, 0.5, "the label's centre is the button's centre")
            compare(label.item.font.pixelSize, 14)
            compare(label.item.font.weight, Font.DemiBold)
            // The dismiss glyph (20, centred in its 28 box) 12 from the end, at y 6.
            const dismiss = at(card, "alertDismiss")
            compare([dismiss.x + (dismiss.w - 20) / 2, dismiss.y + (dismiss.h - 20) / 2], [248, 6])
        }

        function test_focus_ring_only_from_the_keyboard() {
            const sw = createTemporaryObject(suggestionComponent, top)
            verify(sw)
            sw.visible = true
            const card = sw.cardForTest()
            waitForRendering(card)
            const action = find(card, "alertAction"), dismiss = find(card, "alertDismiss")
            const actionRing = find(card, "alertActionRing"), dismissRing = find(card, "alertDismissRing")
            verify(action && dismiss && actionRing && dismissRing)
            tryVerify(() => action.activeFocus, 2000, "opened: the focus on Hide window")
            verify(!actionRing.visible, "no ring on opening")
            verify(!dismissRing.visible, "no ring on Close on opening")
            keyClick(Qt.Key_Tab)
            tryVerify(() => dismiss.activeFocus, 2000, "Tab: the focus on Close")
            verify(dismissRing.visible, "Tab: the ring on Close")
            verify(!actionRing.visible, "Tab: none on Hide window")
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            tryVerify(() => action.activeFocus, 2000, "Shift+Tab: the focus on Hide window")
            verify(actionRing.visible, "Shift+Tab: the ring on Hide window")
            verify(!dismissRing.visible, "Shift+Tab: none on Close")
        }

        function test_in_call_alerts_keep_their_layout() {
            const a = createTemporaryObject(alertComponent, top)
            verify(a)
            compare(a.width, 320)
            const surface = at(a, "alertSurface")
            compare(surface.item.radius, 8)
            const text = at(a, "alertText")
            compare([text.x, text.y], [44, 10.67])
            compare(text.item.font.pixelSize, 14)
            compare(text.item.lineHeight, 20)
        }
    }
}
