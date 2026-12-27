// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The small windows that draw a card of their own can be read in High
// contrast, at rest and with the pointer on each of their buttons, whose
// fill is light there (TASK-1309): the alert that someone asks for control
// or has it ("Give control" and "Take control" were white on light blue).
// Measured as drawn (InkTestCase.qml), light and dark too. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }

    Rectangle { id: page; anchors.fill: parent; color: theme.surface }

    Component { id: controlAlert; Ost.ControlAlert { x: 20; y: 20 } }

    InkTestCase {
        name: "SmallWindowsInHighContrast"
        when: windowShown

        function cleanup() { theme.highContrast = false; theme.dark = false; mouseMove(top, 899, 699) }

        function rows(states) {
            const out = []
            for (const t of themes) for (const s of states) out.push(Object.assign({}, s, { tag: t[0] + ", " + s.tag, dark: t[1], hc: t[2] }))
            return out
        }
        function look(row) { theme.dark = row.dark; theme.highContrast = row.hc }
        /// What can be pressed in `root`.
        function controls(root) {
            const roles = [Accessible.Button, Accessible.RadioButton, Accessible.MenuItem, Accessible.ListItem], out = []
            const go = it => {
                if (!it.visible) return
                if (it.enabled && roles.indexOf(it.Accessible.role) >= 0 && it.width > 0) out.push(it)
                for (const c of it.children) go(c)
            }
            go(root)
            return out
        }
        /// `root` can be read at rest and with the pointer on each of its
        /// controls, which are named `names`.
        function readable(root, names) {
            wait(50)
            compare(faint(root), "", "at rest")
            const all = controls(root)
            compare(all.map(c => c.Accessible.name), names, "its controls")
            for (const c of all) {
                mouseMove(c, c.width / 2, c.height / 2)
                wait(20)
                compare(faint(root), "", c.Accessible.name + " under the mouse")
            }
        }

        function test_the_control_alert_data() {
            return rows([
                { tag: "asks for control", alert: { kind: "request", text: "Lee Gu is requesting control", mri: "" }, names: ["Deny", "Give control"] },
                { tag: "has control", alert: { kind: "has", text: "Lee Gu has control", mri: "" }, names: ["Take control"] },
                { tag: "a note", alert: { kind: "note", text: "Lee Gu gave up control" }, names: ["Dismiss"] }
            ])
        }
        function test_the_control_alert(row) {
            look(row)
            const a = createTemporaryObject(controlAlert, page, { alert: row.alert })
            verify(a)
            readable(a, row.names)
        }
    }
}
