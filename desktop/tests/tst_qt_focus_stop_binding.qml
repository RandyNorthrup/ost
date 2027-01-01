// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest

// What Qt does with a focused item's bound activeFocusOnTab when the bound
// state turns false (TASK-0857.03): our controls rely on it, so a Qt
// update that changes it shows up here.
// - enabled: Qt drops the focus first, then the binding goes false.
// - visible: Qt won't set false on the active focus item and keeps true
//   (harmless: hidden, it's no stop).
// - any other state: the same, it stays true after the focus leaves. So
//   such a binding is `state || id.activeFocus` (FormButton).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    width: 200
    height: 200

    Column {
        Item { id: before; width: 10; height: 10; activeFocusOnTab: true }
        Item { id: byEnabled; width: 10; height: 10; activeFocusOnTab: enabled }
        Item { id: byVisible; width: 10; height: 10; activeFocusOnTab: visible }
        Item { id: byState; property bool on: true; width: 10; height: 10; activeFocusOnTab: on }
        Item { id: byStateOrFocus; property bool on: true; width: 10; height: 10; activeFocusOnTab: on || activeFocus }
        Item { id: after; width: 10; height: 10; activeFocusOnTab: true }
    }

    TestCase {
        name: "QtFocusStopBinding"
        when: windowShown

        function test_enabled_drops_the_focus_and_the_stop() {
            byEnabled.forceActiveFocus(Qt.TabFocusReason)
            verify(byEnabled.activeFocus)
            byEnabled.enabled = false
            verify(!byEnabled.activeFocus, "the focus goes")
            compare(byEnabled.activeFocusOnTab, false, "the stop goes")
            byEnabled.enabled = true
        }

        function test_visible_keeps_the_stop_stale() {
            byVisible.forceActiveFocus(Qt.TabFocusReason)
            ignoreWarning("QQuickItem: Cannot set activeFocusOnTab to false once item is the active focus item.")
            byVisible.visible = false
            compare(byVisible.activeFocusOnTab, true, "stale, as Qt keeps it")
            byVisible.visible = true
        }

        function test_other_state_keeps_the_stop_stale() {
            byState.forceActiveFocus(Qt.TabFocusReason)
            ignoreWarning("QQuickItem: Cannot set activeFocusOnTab to false once item is the active focus item.")
            byState.on = false
            before.forceActiveFocus(Qt.TabFocusReason)
            compare(byState.activeFocusOnTab, true, "stale after the focus left: the bug the pattern avoids")
            byState.on = true
        }

        function test_state_or_focus_goes_once_the_focus_leaves() {
            byStateOrFocus.forceActiveFocus(Qt.TabFocusReason)
            byStateOrFocus.on = false
            compare(byStateOrFocus.activeFocusOnTab, true, "a stop while it has the focus")
            before.forceActiveFocus(Qt.TabFocusReason)
            compare(byStateOrFocus.activeFocusOnTab, false, "gone once the focus left")
            byStateOrFocus.on = true
        }
    }
}
