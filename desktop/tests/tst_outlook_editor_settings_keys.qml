// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Microsoft Editor Settings by keyboard (OutlookEditorSettings.qml, TASK-0857):
// the open dialog has the focus; Tab goes through the switches that can be
// changed, Reset to default, OK and Cancel, and stays in the dialog; Enter or
// Space acts once; Esc closes it and the focus is back where it was; a
// switch's name is said once. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend }
    Ost.Theme { id: theme }

    SettingsBackend { id: settingsBackend; mockReturns: ({ editorSettingsJson: JSON.stringify({ languages: [], supported: [], critiques: {}, autocorrect: [] }) }) }
    Item { id: opener; objectName: "opener"; activeFocusOnTab: true }
    QtObject {
        id: page
        property var calls: []
        function calendarCall(op, args) { calls = calls.concat([[op, args]]) }
    }
    Component { id: dialogC; Ost.OutlookEditorSettings { form: page } }

    TestCase {
        name: "OutlookEditorSettingsKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        readonly property var stops: ["Cancel", "Enable auto correct", "Capitalize 'I' (English only)", "Enable auto capitalization", "Spelling", "Grammar", "Reset to default", "OK", "Cancel"]
        function make(height) {
            top.height = height || 700
            page.calls = []
            opener.forceActiveFocus()
            const d = createTemporaryObject(dialogC, top)
            verify(d)
            d.open()
            tryCompare(d, "opened", true)
            return d
        }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }

        function test_the_stops_in_reading_order_and_round() {
            const d = make()
            for (const n of stops) { keyClick(Qt.Key_Tab); on(n) }
            keyClick(Qt.Key_Tab)
            on("Cancel", "Tab stays in the dialog")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("OK")
            keyClick(Qt.Key_Escape)
            tryCompare(d, "visible", false)
            on("opener")
        }
        function test_switches_reset_and_ok() {
            const d = make()
            tabs(2)
            keyClick(Qt.Key_Space)
            compare(d.opts.autocorrect, false)
            verify(!focused().Accessible.checked)
            keyClick(Qt.Key_Return)
            compare(d.opts.autocorrect, true)
            tabs(3)
            on("Spelling")
            keyClick(Qt.Key_Return)
            compare(d.opts.spelling, false)
            tabs(2)
            on("Reset to default")
            keyClick(Qt.Key_Space)
            compare(d.opts.spelling, true)
            tabs(1)
            on("OK")
            page.calls = []
            keyClick(Qt.Key_Return)
            compare(page.calls.length, 1)
            compare(page.calls[0][0], "setEditorOptions")
        }
        function test_cancel_and_the_cross_data() { return [{ tag: "the cross", n: 1, key: Qt.Key_Space }, { tag: "Cancel", n: 9, key: Qt.Key_Return }] }
        function test_cancel_and_the_cross(row) {
            const d = make()
            tabs(row.n)
            on("Cancel")
            keyClick(row.key)
            tryCompare(d, "visible", false)
            on("opener")
        }
        function test_a_low_window_scrolls_to_the_switch() {
            const d = make(330)
            tabs(6)
            on("Grammar")
            const y = focused().mapToItem(d.contentItem, 0, 0).y
            verify(y >= 74 && y + focused().height <= d.height - 78, "in view, at " + y)
        }
        function named(it, name) {
            let n = String(it.Accessible.name) === name && it.Accessible.role === Accessible.CheckBox ? 1 : 0
            for (const c of it.children) n += named(c, name)
            return n
        }
        // (Shown only: a list that did nothing, for a screen reader.)
        function test_the_proofing_language_is_text() {
            const d = make()
            const roles = it => (/^Proofing language,/.test(it.Accessible.name) ? [it.Accessible.role] : []).concat(...Array.from(it.children).map(roles))
            compare(roles(d.contentItem), [Accessible.StaticText])
        }
        function test_a_switch_is_one_check_box() {
            const d = make()
            compare(named(d.contentItem, "Spelling"), 1)
            compare(named(d.contentItem, "Clarity"), 1)
        }
    }
}
