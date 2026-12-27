# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""tools/lint/qml_checked_assign.py: a bound switch or check control must not
imperatively assign its own checked/on property (TASK-1265)."""

import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.insert(0, os.path.dirname(__file__))
import qml_checked_assign as qca  # noqa: E402
import qml_keyboard as qk  # noqa: E402


def check(files):
    """Run findings() on an in-memory {path: qml_source} mapping."""
    return qca.findings(qk.Tree(files))


class Findings(unittest.TestCase):
    def test_inline_switch_assigning_checked_while_bound_is_found(self):
        src = """Item {
    id: root
    property bool limitOn: false
    component Switch40: Item {
        id: sw
        property bool checked: false
        signal toggled(bool on)
        TapHandler { onTapped: { sw.checked = !sw.checked; sw.toggled(sw.checked) } }
    }
    Switch40 {
        checked: root.limitOn
        onToggled: on => root.limitOn = on
    }
}
"""
        found = check({"Pane.qml": src})
        self.assertEqual([(p, ln, k) for p, ln, k, _ in found], [("Pane.qml", 8, "component")])

    def test_inline_switch_emitting_toggled_only_passes(self):
        src = """Item {
    id: root
    property bool limitOn: false
    component Switch40: Item {
        id: sw
        property bool checked: false
        signal toggled(bool on)
        TapHandler { onTapped: sw.toggled(!sw.checked) }
    }
    Switch40 {
        checked: root.limitOn
        onToggled: on => root.limitOn = on
    }
}
"""
        self.assertEqual(check({"Pane.qml": src}), [])

    def test_unbound_component_and_literal_instances_pass(self):
        dialog = """Popup {
    id: root
    property bool checked: false
    onAboutToShow: checked = false
    TapHandler { onTapped: root.checked = !root.checked }
}
"""
        caller = """Item {
    ConfirmDialog { }
    ConfirmDialog { checked: false }
}
"""
        self.assertEqual(check({"ConfirmDialog.qml": dialog, "Main.qml": caller}), [])

    def test_cross_file_and_qualified_component_binding_is_found(self):
        parts = """Item {
    component Toggle: Item {
        id: tg
        property bool on: false
        signal toggled(bool on)
        TapHandler { onTapped: { tg.on = !tg.on; tg.toggled(tg.on) } }
    }
}
"""
        page = """Item {
    property bool enabledOpt: false
    Parts.Toggle {
        on: enabledOpt
        onToggled: v => enabledOpt = v
    }
}
"""
        found = check({"Parts.qml": parts, "Page.qml": page})
        self.assertEqual([(p, ln, k) for p, ln, k, _ in found], [("Parts.qml", 6, "component")])

    def test_parent_and_unqualified_child_assigns_are_found(self):
        src = """Item {
    id: page
    property bool flag: false
    component BoxA: Item {
        property bool checked: false
        TapHandler { onTapped: parent.checked = !parent.checked }
    }
    component BoxB: Item {
        property bool checked: false
        TapHandler { onTapped: checked = !checked }
    }
    BoxA { checked: page.flag }
    BoxB { checked: page.flag }
}
"""
        found = check({"Page.qml": src})
        self.assertEqual([(p, ln) for p, ln, _, _ in found], [("Page.qml", 6), ("Page.qml", 10)])

    def test_derived_component_bound_instance_flags_base_assign(self):
        base = """Item {
    id: sw
    property bool checked: false
    TapHandler { onTapped: sw.checked = !sw.checked }
}
"""
        derived = """BaseSwitch {
    width: 40
}
"""
        caller = """Item {
    property bool saved: true
    DerivedSwitch { checked: saved }
}
"""
        found = check({"BaseSwitch.qml": base, "DerivedSwitch.qml": derived, "Page.qml": caller})
        self.assertEqual([(p, ln, k) for p, ln, k, _ in found], [("BaseSwitch.qml", 4, "component")])

    def test_self_bound_object_and_bound_instance_on_toggled_assign_are_found(self):
        src = """Item {
    id: root
    property var values: ({})
    Item {
        id: tg
        property var e: ({})
        property bool on: e.value === "true"
        TapHandler { onTapped: tg.on = !tg.on }
    }
    CheckRow {
        checked: root.values.a === true
        onToggled: v => { root.save(v); checked = v }
    }
    SwitchRow {
        id: row
        on: root.values.b === true
        onToggled: v => { row.on = v }
    }
}
"""
        found = check({"View.qml": src})
        self.assertEqual(
            [(p, ln, k) for p, ln, k, _ in found],
            [
                ("View.qml", 8, "bound-instance"),
                ("View.qml", 12, "bound-instance"),
                ("View.qml", 17, "bound-instance"),
            ],
        )

    def test_qt_binding_locals_params_comparisons_and_comments_pass(self):
        src = """Item {
    id: root
    property bool saved: false
    // checked = !checked
    /* on = !on */
    property string note: "checked = !checked; on = true"
    SwitchRow {
        id: s
        on: root.saved
        onToggled: on => {
            const on2 = !on
            let checked = false
            if (on === true && checked !== true) root.saved = on2
        }
    }
    CheckRow {
        id: c
        checked: root.saved
        Component.onCompleted: c.checked = Qt.binding(() => root.saved)
    }
    SwitchRow {
        on: root.saved
        onToggled: on => { on = !on; root.saved = on }
    }
}
"""
        self.assertEqual(check({"Clean.qml": src}), [])

    def test_id_scoping_does_not_leak_across_inline_components(self):
        src = """Item {
    id: root
    property bool saved: false
    component LocalUnbound: Item {
        id: sw
        property bool checked: false
        TapHandler { onTapped: sw.checked = !sw.checked }
    }
    SwitchRow {
        id: sw
        checked: root.saved
        onToggled: v => root.saved = v
    }
}
"""
        self.assertEqual(check({"Scoped.qml": src}), [])

    def test_cli_empty_baseline_passes_clean_and_fails_finding(self):
        clean_tree = qk.Tree({"A.qml": "Item { property bool checked: false }\n"})
        bad_tree = qk.Tree(
            {
                "A.qml": (
                    "Item {\n"
                    "    property bool saved: false\n"
                    "    component Sw: Item {\n"
                    "        id: s\n"
                    "        property bool checked: false\n"
                    "        TapHandler { onTapped: s.checked = !s.checked }\n"
                    "    }\n"
                    "    Sw { checked: saved }\n"
                    "}\n"
                )
            }
        )
        with tempfile.TemporaryDirectory(prefix="n1265-") as tmp:
            baseline = os.path.join(tmp, "baseline.json")
            with open(baseline, "w", encoding="utf-8") as f:
                json.dump({}, f)
            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = qca.main([], tree=clean_tree, baseline_path=baseline)
            self.assertEqual(rc, 0, buf.getvalue())

            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = qca.main([], tree=bad_tree, baseline_path=baseline)
            self.assertEqual(rc, 1, buf.getvalue())
            self.assertIn("A.qml:6:", buf.getvalue())

            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = qca.main(["--report"], tree=bad_tree, baseline_path=baseline)
            self.assertEqual(rc, 0, buf.getvalue())
            self.assertIn("1 in 1 files", buf.getvalue())

            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = qca.main(["--update"], tree=bad_tree, baseline_path=baseline)
            self.assertEqual(rc, 0, buf.getvalue())
            with open(baseline, encoding="utf-8") as f:
                self.assertEqual(json.load(f), {"A.qml": 1})


if __name__ == "__main__":
    unittest.main()
