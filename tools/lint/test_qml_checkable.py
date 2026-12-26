# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""tools/lint/qml_checkable.py: an item that says it is on or off also says
it can be (TASK-1206)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(__file__))
import qml_checkable  # noqa: E402


class Findings(unittest.TestCase):
    def test_a_button_with_checked_alone_is_found(self):
        text = """Rectangle {
    Accessible.role: Accessible.Button
    Accessible.name: "Bold"
    Accessible.checked: on
}
"""
        self.assertEqual(qml_checkable.findings(text), [4])

    def test_checkable_beside_it_passes(self):
        text = """Rectangle {
    Accessible.role: Accessible.Button
    Accessible.checkable: true
    Accessible.checked: on
}
"""
        self.assertEqual(qml_checkable.findings(text), [])

    def test_the_roles_qt_makes_checkable_pass(self):
        for role in ("CheckBox", "RadioButton", "Switch"):
            text = f"Item {{\n    Accessible.role: Accessible.{role}\n    Accessible.checked: on\n}}\n"
            self.assertEqual(qml_checkable.findings(text), [], role)

    def test_other_roles_and_none_are_found(self):
        for role in ("Button", "MenuItem", "PageTab", "ListItem"):
            text = f"Item {{\n    Accessible.role: Accessible.{role}\n    Accessible.checked: on\n}}\n"
            self.assertEqual(qml_checkable.findings(text), [3], role)
        self.assertEqual(qml_checkable.findings("Item {\n    Accessible.checked: on\n}\n"), [2])

    def test_a_controls_own_checkable_passes(self):
        text = "Button {\n    checkable: true\n    Accessible.checked: checked\n}\n"
        self.assertEqual(qml_checkable.findings(text), [])

    def test_a_literal_false_is_no_answer(self):
        for line in ("checkable: false", "Accessible.checkable: false", "Accessible.checkable: false; x: 1"):
            text = f"Item {{\n    {line}\n    Accessible.checked: on\n}}\n"
            self.assertEqual(qml_checkable.findings(text), [3], line)
        # A binding that can be false is an answer.
        for line in ("Accessible.checkable: !chevron", "checkable: falseish", "Accessible.checkable: false || on"):
            text = f"Item {{\n    {line}\n    Accessible.checked: on\n}}\n"
            self.assertEqual(qml_checkable.findings(text), [], line)

    def test_each_object_answers_for_itself(self):
        # The outer object's checkable doesn't cover its child, nor the
        # child's the outer one.
        text = """Item {
    Accessible.checkable: true
    Rectangle {
        Accessible.role: Accessible.Button
        Accessible.checked: on
    }
}
Item {
    Accessible.checked: on
    Rectangle { Accessible.checkable: true }
}
"""
        self.assertEqual(qml_checkable.findings(text), [5, 9])

    def test_one_line_objects_and_bindings_after_a_child(self):
        text = """Row {
    Rectangle { Accessible.role: Accessible.Button; Accessible.checked: on }
    Rectangle { Accessible.role: Accessible.Button; Accessible.checkable: true; Accessible.checked: on }
    Item {
        Text { text: "x" }
        Accessible.checked: on
        Accessible.checkable: true
    }
}
"""
        self.assertEqual(qml_checkable.findings(text), [2])

    def test_strings_and_comments_count_for_nothing(self):
        text = """Item {
    // Accessible.checkable: true
    /* Accessible.checkable: true
       { */
    property string s: "Accessible.checkable: true {"
    Accessible.checked: on
}
"""
        self.assertEqual(qml_checkable.findings(text), [6])

    def test_a_binding_block_stays_with_its_object(self):
        text = """Item {
    Accessible.checked: {
        return on
    }
    Accessible.checkable: true
}
Item {
    Accessible.checked: {
        if (a) { return true }
        return false
    }
}
"""
        self.assertEqual(qml_checkable.findings(text), [8])


if __name__ == "__main__":
    unittest.main()
