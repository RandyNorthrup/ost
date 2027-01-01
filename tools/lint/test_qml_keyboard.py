# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/lint/qml_keyboard.py (TASK-0857): which pointer-only
buttons it flags, what it accepts as keyboard access, and its baseline."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qml_keyboard as qk  # noqa: E402

KEYS = """
    activeFocusOnTab: true
    Keys.onPressed: e => {
        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) b.clicked()
    }
    Accessible.role: Accessible.Button
    Accessible.name: "Call"
"""


def run(files):
    tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
    return [(os.path.basename(p), line, detail) for p, line, _kind, detail in qk.findings(tree)]


class Flags(unittest.TestCase):
    def test_a_tap_handler_button_without_keyboard_access(self):
        found = run(
            {
                "A": "import QtQuick\nItem {\n    Rectangle {\n        id: b\n"
                "        TapHandler { onTapped: b.clicked() }\n    }\n}\n"
            }
        )
        self.assertEqual(found, [("A.qml", 3, "Rectangle with a TapHandler: no focus, keys, role, name")])

    def test_a_mouse_area_button(self):
        found = run({"A": "import QtQuick\nRectangle {\n    MouseArea { anchors.fill: parent; onClicked: go() }\n}\n"})
        self.assertEqual(len(found), 1)
        self.assertIn("MouseArea with a MouseArea: no focus, keys, role, name", found[0][2])

    def test_each_part_is_named(self):
        src = (
            'import QtQuick\nRectangle {\n    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n'
            "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src})[0][2], "Rectangle with a TapHandler: no focus, keys")

    def test_enter_without_space_is_not_enough(self):
        src = (
            "import QtQuick\nRectangle {\n    activeFocusOnTab: true\n    Keys.onReturnPressed: go()\n"
            '    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n    TapHandler { onTapped: go() }\n}\n'
        )
        self.assertEqual(run({"A": src})[0][2], "Rectangle with a TapHandler: no keys")

    def test_active_focus_on_tab_false_is_no_focus(self):
        src = (
            "import QtQuick\nRectangle {\n"
            + KEYS.replace("activeFocusOnTab: true", "activeFocusOnTab: false")
            + "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src})[0][2], "Rectangle with a TapHandler: no focus")

    def test_one_finding_per_item_with_two_handlers(self):
        src = (
            "import QtQuick\nRectangle {\n    TapHandler { onTapped: a() }\n    TapHandler { onSingleTapped: b() }\n}\n"
        )
        self.assertEqual(len(run({"A": src})), 1)


class Accepts(unittest.TestCase):
    def test_full_keyboard_access(self):
        self.assertEqual(
            run({"A": "import QtQuick\nRectangle {\n" + KEYS + "    TapHandler { onTapped: go() }\n}\n"}), []
        )

    def test_separate_key_handlers_and_key_navigation(self):
        src = (
            "import QtQuick\nRectangle {\n    KeyNavigation.right: next\n    Keys.onEnterPressed: go()\n"
            '    Keys.onSpacePressed: go()\n    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n'
            "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_controls_and_handlers_that_are_not_buttons(self):
        src = (
            "import QtQuick\nimport QtQuick.Controls\nItem {\n"
            "    Button { TapHandler { onTapped: go() } }\n"
            "    Rectangle { TapHandler { enabled: false; onTapped: go() } }\n"
            "    Rectangle { TapHandler { acceptedButtons: Qt.RightButton; onTapped: menu.open() } }\n"
            "    Rectangle { TapHandler { onDoubleTapped: zoom() } }\n"
            "    Rectangle { MouseArea { anchors.fill: parent; hoverEnabled: true } }\n"
            "}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_an_exemption_with_a_reason(self):
        src = (
            "import QtQuick\nItem {\n    Rectangle {\n"
            "        // keyboard: the dimmed backdrop; Esc closes the dialog\n"
            "        TapHandler { onTapped: close() }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_an_exemption_without_a_reason_is_a_finding(self):
        src = (
            "import QtQuick\nItem {\n    Rectangle {\n        TapHandler { onTapped: close() } // keyboard:\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "a `// keyboard:` exemption without a reason")])

    def test_a_component_gives_its_instances_the_keyboard(self):
        files = {
            "Chip": "import QtQuick\nRectangle {\n    id: chip\n" + KEYS + "}\n",
            "A": "import QtQuick\nItem {\n    Chip { TapHandler { onTapped: go() } }\n}\n",
        }
        self.assertEqual(run(files), [])

    def test_every_instance_naming_it_names_the_component(self):
        inline = (
            "import QtQuick\nItem {\n    component Act: Rectangle {\n        id: act\n        signal clicked()\n"
            "        activeFocusOnTab: true\n        Keys.onReturnPressed: act.clicked()\n"
            "        Keys.onSpacePressed: act.clicked()\n"
            "        Accessible.role: Accessible.Button\n        TapHandler { onTapped: act.clicked() }\n    }\n"
            '    Act { Accessible.name: "Video call" }\n'
        )
        self.assertEqual(run({"A": inline + '    Act { Accessible.name: "Audio call" }\n}\n'}), [])
        found = run({"A": inline + "    Act {}\n}\n"})
        self.assertEqual(found, [("A.qml", 3, "Rectangle (component Act) with a TapHandler: no name")])

    def test_a_marked_group_that_keeps_the_keyboard(self):
        # MenuPopup's handler calls a function the check can't read: a marker says
        # the menu keeps the keyboard for its rows.
        src = (
            "import QtQuick\nFocusScope {\n    // keyboard-group: the arrows move the row, Enter activates it\n"
            "    Keys.onPressed: e => root.keyPressed(e)\n    Column {\n"
            "        Rectangle {\n            Accessible.role: Accessible.MenuItem\n"
            '            Accessible.name: "Copy"\n'
            "            TapHandler { onTapped: copy() }\n        }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_a_focused_parent_with_another_key_handler_is_not_a_group(self):
        # A shortcut or Escape handler moves no focus among the items.
        for handler in (
            "Keys.onPressed: e => { if (e.key === Qt.Key_Escape) close() }",
            "Keys.onEscapePressed: close()",
        ):
            src = (
                "import QtQuick\nFocusScope {\n    " + handler + "\n    Rectangle {\n"
                '        Accessible.role: Accessible.Button\n        Accessible.name: "x"\n'
                "        TapHandler { onTapped: go() }\n    }\n}\n"
            )
            self.assertEqual(run({"A": src}), [("A.qml", 4, "Rectangle with a TapHandler: no focus, keys")], handler)

    def test_an_instance_turning_tab_focus_off_loses_it(self):
        files = {
            "Chip": "import QtQuick\nRectangle {\n    id: chip\n" + KEYS + "}\n",
            "A": "import QtQuick\nItem {\n    Chip {\n        activeFocusOnTab: false\n"
            "        TapHandler { onTapped: go() }\n    }\n}\n",
        }
        self.assertEqual(run(files), [("A.qml", 3, "Chip with a TapHandler: no focus")])

    def test_a_roving_group_gives_its_items_focus_and_keys(self):
        # One Tab stop for the toolbar, arrows within it: its buttons need no
        # Tab stop of their own, only their role and name.
        src = (
            "import QtQuick\nRovingRow {\n    Row {\n        Rectangle {\n"
            '            Accessible.role: Accessible.Button\n            Accessible.name: "Bold"\n'
            "            TapHandler { onTapped: bold() }\n        }\n        Rectangle {\n"
            "            TapHandler { onTapped: italic() }\n        }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 9, "Rectangle with a TapHandler: no role, name")])

    def test_a_roving_column_is_a_group_too(self):
        src = (
            "import QtQuick\nRovingColumn {\n    Rectangle {\n"
            '        Accessible.role: Accessible.Button\n        Accessible.name: "Chat"\n'
            "        TapHandler { onTapped: go() }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_a_component_used_as_delegates_lives_where_it_is_used(self):
        # ComposeBox's toolDelegate: one Component, made by the Repeaters of
        # its toolbars; its buttons are in a group when every toolbar is.
        def src(second):
            return (
                "import QtQuick\nItem {\n    RovingRow { Row { Repeater { model: 3; delegate: tool } } }\n"
                f"    {second} {{ Row {{ Repeater {{ model: 2; delegate: tool }} }} }}\n"
                "    Component {\n        id: tool\n        Rectangle {\n"
                '            Accessible.role: Accessible.Button\n            Accessible.name: "Bold"\n'
                "            TapHandler { onTapped: go() }\n        }\n    }\n}\n"
            )

        self.assertEqual(run({"A": src("RovingRow")}), [])
        self.assertEqual(run({"A": src("Item")}), [("A.qml", 7, "Rectangle with a TapHandler: no focus, keys")])

    def test_a_component_also_made_another_way_is_where_it_is_declared(self):
        # (tool.createObject() could put its objects anywhere: the
        # Component's own place decides, as for any object.)
        src = (
            "import QtQuick\nItem {\n    RovingRow { Repeater { model: 3; delegate: tool } }\n"
            "    function more() { tool.createObject(root) }\n"
            "    Component {\n        id: tool\n        Rectangle {\n"
            '            Accessible.role: Accessible.Button\n            Accessible.name: "Bold"\n'
            "            TapHandler { onTapped: go() }\n        }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 7, "Rectangle with a TapHandler: no focus, keys")])

    def test_a_component_repeating_itself_inside_its_own_objects(self):
        # A tree's row making its children's rows: that use is the row's own.
        src = (
            "import QtQuick\nRovingRow {\n    Repeater { model: 3; delegate: row }\n"
            "    Component {\n        id: row\n        Rectangle {\n"
            '            Accessible.role: Accessible.Button\n            Accessible.name: "Row"\n'
            "            TapHandler { onTapped: go() }\n"
            "            Column { Repeater { model: 2; delegate: row } }\n        }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_two_components_making_each_others_objects(self):
        src = (
            "import QtQuick\nRovingRow {\n    Repeater { model: 1; delegate: a }\n"
            "    Component { id: a; Rectangle { Column { Repeater { model: 1; delegate: b } } } }\n"
            "    Component {\n        id: b\n        Rectangle {\n"
            '            Accessible.role: Accessible.Button\n            Accessible.name: "B"\n'
            "            TapHandler { onTapped: go() }\n"
            "            Column { Repeater { model: 1; delegate: a } }\n        }\n    }\n}\n"
        )
        # (No endless walk; b's buttons can't be placed for sure, so they need their own keys.)
        self.assertEqual(run({"A": src}), [("A.qml", 7, "Rectangle with a TapHandler: no focus, keys")])

    def test_an_object_moving_focus_with_the_arrows_is_a_group(self):
        src = (
            "import QtQuick\nItem {\n    activeFocusOnTab: true\n    Keys.onLeftPressed: prev()\n"
            "    Keys.onRightPressed: next()\n    Rectangle {\n        Accessible.role: Accessible.Button\n"
            '        Accessible.name: "x"\n        TapHandler { onTapped: go() }\n    }\n}\n'
        )
        self.assertEqual(run({"A": src}), [])

    def test_arrows_without_focus_are_not_a_group(self):
        src = (
            "import QtQuick\nItem {\n    Keys.onLeftPressed: prev()\n    Rectangle {\n"
            '        Accessible.role: Accessible.Button\n        Accessible.name: "x"\n'
            "        TapHandler { onTapped: go() }\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "Rectangle with a TapHandler: no focus, keys")])

    def test_a_button_mask_bound_to_a_property_is_not_exempt(self):
        # root.buttons may hold the left button: only a literal mask without it exempts.
        src = (
            "import QtQuick\nItem {\n    property int buttons: Qt.LeftButton\n    Rectangle {\n"
            "        TapHandler { acceptedButtons: root.buttons; onTapped: go() }\n    }\n"
            "    Rectangle {\n"
            "        TapHandler { acceptedButtons: Qt.RightButton | Qt.MiddleButton; onTapped: menu() }\n"
            "    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "Rectangle with a TapHandler: no focus, keys, role, name")])

    def test_a_handler_whose_expression_starts_on_the_next_line(self):
        src = (
            "import QtQuick\nRectangle {\n    activeFocusOnTab: true\n    Keys.onPressed:\n"
            "        e => { if (e.key === Qt.Key_Return || e.key === Qt.Key_Space) go() }\n"
            '    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n'
            "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_a_local_component_named_like_a_control_is_not_a_control(self):
        src = (
            "import QtQuick\nItem {\n    component Button: Rectangle {}\n"
            "    Button { TapHandler { onTapped: go() } }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "Button with a TapHandler: no focus, keys, role, name")])

    def test_a_focus_policy_counts_only_when_tab_can_reach_it(self):
        for policy, found in (
            ("Qt.NoFocus", True),
            ("Qt.ClickFocus", True),
            ("Qt.StrongFocus", False),
            ("Qt.TabFocus", False),
        ):
            src = "import QtQuick\nRectangle {\n" + KEYS.replace("activeFocusOnTab: true", "focusPolicy: " + policy)
            src += "    TapHandler { onTapped: go() }\n}\n"
            want = [("A.qml", 2, "Rectangle with a TapHandler: no focus")] if found else []
            self.assertEqual(run({"A": src}), want, policy)

    def test_comment_marks_and_braces_inside_strings(self):
        # A URL's "//" is no comment, and a "}" in a logged string doesn't end the handler.
        src = (
            'import QtQuick\nRectangle {\n    property string help: "https://example.com"; activeFocusOnTab: true\n'
            '    Keys.onPressed: e => { console.log("}");\n'
            "        if (e.key === Qt.Key_Return || e.key === Qt.Key_Space) go() }\n"
            '    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n'
            "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_grouped_attached_properties(self):
        src = (
            "import QtQuick\nRectangle {\n    activeFocusOnTab: true\n"
            "    Keys { onReturnPressed: go(); onSpacePressed: go() }\n"
            '    Accessible { role: Accessible.Button; name: "Call" }\n'
            "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_key_navigation_priority_is_no_way_in(self):
        src = "import QtQuick\nRectangle {\n" + KEYS.replace(
            "activeFocusOnTab: true", "KeyNavigation.priority: KeyNavigation.BeforeItem"
        )
        src += "    TapHandler { onTapped: go() }\n}\n"
        self.assertEqual(run({"A": src}), [("A.qml", 2, "Rectangle with a TapHandler: no focus")])

    def test_keys_turned_off_give_no_keys(self):
        files = {
            "Chip": "import QtQuick\nRectangle {\n    id: chip\n" + KEYS + "}\n",
            "A": "import QtQuick\nItem {\n    Rectangle {\n" + KEYS + "        Keys.enabled: false\n"
            "        TapHandler { onTapped: go() }\n    }\n"
            "    Chip {\n        Keys.enabled: false\n        TapHandler { onTapped: go() }\n    }\n}\n",
        }
        self.assertEqual(
            run(files),
            [("A.qml", 3, "Rectangle with a TapHandler: no keys"), ("A.qml", 14, "Chip with a TapHandler: no keys")],
        )

    def test_a_qualified_inline_component_of_another_file(self):
        files = {
            "Parts": "import QtQuick\nItem {\n    component Chip: Rectangle {\n        id: chip\n"
            "        signal clicked()\n" + KEYS.replace("b.clicked()", "chip.clicked()") + "    }\n}\n",
            "A": "import QtQuick\nItem {\n    Parts.Chip { TapHandler { onTapped: go() } }\n"
            "    Parts.Other { TapHandler { onTapped: go() } }\n}\n",
        }
        self.assertEqual(run(files), [("A.qml", 4, "Parts.Other with a TapHandler: no focus, keys, role, name")])

    def test_a_control_through_an_import_qualifier(self):
        src = "import QtQuick\nimport QtQuick.Controls as QQC2\nItem {\n"
        src += "    QQC2.Button { TapHandler { onTapped: go() } }\n}\n"
        self.assertEqual(run({"A": src}), [])

    def test_enter_from_the_component_and_space_from_the_instance(self):
        files = {
            "Act": "import QtQuick\nRectangle {\n    id: act\n    activeFocusOnTab: true\n"
            "    Keys.onReturnPressed: act.go()\n    Accessible.role: Accessible.Button\n"
            '    Accessible.name: "Go"\n}\n',
            "A": "import QtQuick\nItem {\n    Act {\n        Keys.onSpacePressed: go()\n"
            "        TapHandler { onTapped: go() }\n    }\n}\n",
        }
        self.assertEqual(run(files), [])

    def test_qualified_instances_naming_an_exported_component(self):
        parts_qml = (
            "import QtQuick\nItem {\n    component Chip: Rectangle {\n        id: chip\n"
            "        activeFocusOnTab: true\n"
            "        Keys.onReturnPressed: go()\n        Keys.onSpacePressed: go()\n"
            "        Accessible.role: Accessible.Button\n        TapHandler { onTapped: go() }\n    }\n}\n"
        )
        named = 'import QtQuick\nItem {\n    Parts.Chip { Accessible.name: "Call" }\n}\n'
        self.assertEqual(run({"Parts": parts_qml, "A": named}), [])
        unnamed = "import QtQuick\nItem {\n    Parts.Chip {}\n}\n"
        self.assertEqual(
            run({"Parts": parts_qml, "A": named, "B": unnamed}),
            [("Parts.qml", 3, "Rectangle (component Chip) with a TapHandler: no name")],
        )

    def test_a_handler_body_whose_brace_starts_on_the_next_line(self):
        src = (
            "import QtQuick\nRectangle {\n    activeFocusOnTab: true\n    Keys.onPressed: e =>\n"
            "    {\n        if (e.key === Qt.Key_Return || e.key === Qt.Key_Space) go()\n    }\n"
            '    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n'
            "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_a_component_whose_every_instance_is_in_a_keyboard_group(self):
        chip = (
            "import QtQuick\nRectangle {\n    id: chip\n    Accessible.role: Accessible.Button\n"
            '    Accessible.name: "Chip"\n    TapHandler { onTapped: go() }\n}\n'
        )
        grouped = "import QtQuick\nRovingRow {\n    Row { Chip {} Chip {} }\n}\n"
        self.assertEqual(run({"Chip": chip, "A": grouped}), [])
        loose = "import QtQuick\nItem {\n    Chip {}\n}\n"
        self.assertEqual(
            run({"Chip": chip, "A": grouped, "B": loose}),
            [("Chip.qml", 2, "Rectangle with a TapHandler: no focus, keys")],
        )

    def test_an_instance_turning_off_its_button_components_keyboard(self):
        chip = "import QtQuick\nRectangle {\n    id: chip\n" + KEYS + "    TapHandler { onTapped: go() }\n}\n"
        uses = (
            "import QtQuick\nItem {\n    Chip {}\n    Chip { activeFocusOnTab: false; Keys.enabled: false }\n"
            "    RovingRow { Chip { activeFocusOnTab: false } }\n}\n"
        )
        self.assertEqual(run({"Chip": chip, "A": uses}), [("A.qml", 4, "Chip (its TapHandler): no focus, keys")])

    def test_a_mouse_area_made_into_a_local_component(self):
        src = (
            "import QtQuick\nItem {\n    component HitArea: MouseArea {}\n"
            "    Rectangle { HitArea { anchors.fill: parent; onClicked: go() } }\n"
            "    Rectangle { HitArea { anchors.fill: parent; hoverEnabled: true } }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "HitArea with a HitArea: no focus, keys, role, name")])

    def test_an_inline_component_declared_inside_a_group_but_used_outside(self):
        parts_qml = (
            "import QtQuick\nFocusScope {\n    // keyboard-group: arrows move between the chips\n"
            "    Keys.onPressed: e => root.keys(e)\n    component Chip: Rectangle {\n"
            '        Accessible.role: Accessible.Button\n        Accessible.name: "Chip"\n'
            "        TapHandler { onTapped: go() }\n    }\n}\n"
        )
        loose = "import QtQuick\nItem {\n    Parts.Chip {}\n}\n"
        self.assertEqual(
            run({"Parts": parts_qml, "A": loose}),
            [("Parts.qml", 5, "Rectangle (component Chip) with a TapHandler: no focus, keys")],
        )
        grouped = "import QtQuick\nRovingRow {\n    Parts.Chip {}\n}\n"
        self.assertEqual(run({"Parts": parts_qml, "A": grouped}), [])

    def test_an_instance_enabling_its_components_click_handler(self):
        src = (
            "import QtQuick\nItem {\n    component HitArea: MouseArea { enabled: false; onClicked: go() }\n"
            "    Rectangle { HitArea { anchors.fill: parent; enabled: true } }\n"
            "    Rectangle { HitArea { anchors.fill: parent } }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "HitArea with a HitArea: no focus, keys, role, name")])

    def test_a_comment_between_a_type_and_its_brace(self):
        for src in (
            "import QtQuick\nRectangle {\n    TapHandler /* click target */ { onTapped: go() }\n}\n",
            "import QtQuick\nRectangle {\n    TapHandler // click target\n    {\n        onTapped: go()\n    }\n}\n",
        ):
            self.assertEqual(run({"A": src}), [("A.qml", 2, "Rectangle with a TapHandler: no focus, keys, role, name")])

    def test_a_trailing_exemption_covers_only_its_own_button(self):
        src = (
            "import QtQuick\nItem {\n"
            "    Rectangle { TapHandler { onTapped: close() } } // keyboard: the backdrop; Esc closes the dialog\n"
            "    Rectangle { TapHandler { onTapped: go() } }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 4, "Rectangle with a TapHandler: no focus, keys, role, name")])

    def test_a_url_before_a_handler_on_the_same_line(self):
        src = (
            "import QtQuick\nItem {\n"
            '    Rectangle { property string help: "https://example.com"; TapHandler { onTapped: go() } }\n}\n'
        )
        self.assertEqual(run({"A": src}), [("A.qml", 3, "Rectangle with a TapHandler: no focus, keys, role, name")])

    def test_an_owner_with_its_keys_off_is_no_group(self):
        src = (
            "import QtQuick\nItem {\n    activeFocusOnTab: true\n    Keys.onLeftPressed: prev()\n"
            "    Keys.enabled: false\n    Rectangle {\n        Accessible.role: Accessible.Button\n"
            '        Accessible.name: "x"\n        TapHandler { onTapped: go() }\n    }\n}\n'
        )
        self.assertEqual(run({"A": src}), [("A.qml", 6, "Rectangle with a TapHandler: no focus, keys")])

    def test_handlers_through_a_qtquick_import_qualifier(self):
        src = (
            "import QtQuick as QQ\nQQ.Item {\n    QQ.Rectangle { QQ.TapHandler { onTapped: go() } }\n"
            "    QQ.MouseArea { onClicked: go() }\n}\n"
        )
        self.assertEqual(
            run({"A": src}),
            [
                ("A.qml", 3, "QQ.Rectangle with a QQ.TapHandler: no focus, keys, role, name"),
                ("A.qml", 4, "QQ.MouseArea with a QQ.MouseArea: no focus, keys, role, name"),
            ],
        )

    def test_an_instance_switching_its_components_keys_back_on(self):
        chip = "import QtQuick\nRectangle {\n    id: chip\n" + KEYS + "    Keys.enabled: false\n}\n"
        uses = "import QtQuick\nItem {\n    Chip {\n        Keys.enabled: true\n"
        uses += "        TapHandler { onTapped: go() }\n    }\n}\n"
        self.assertEqual(run({"Chip": chip, "A": uses}), [])

    def test_a_keyboard_group_made_into_a_component(self):
        group = (
            "import QtQuick\nFocusScope {\n    // keyboard-group: the arrows move between the buttons\n"
            "    Keys.onPressed: e => root.keys(e)\n}\n"
        )
        uses = (
            "import QtQuick\nItem {\n    Group {\n        Rectangle {\n"
            '            Accessible.role: Accessible.Button\n            Accessible.name: "Bold"\n'
            "            TapHandler { onTapped: bold() }\n        }\n    }\n}\n"
        )
        self.assertEqual(run({"Group": group, "A": uses}), [])

    def test_a_button_mask_continued_on_the_next_line(self):
        src = (
            "import QtQuick\nRectangle {\n    TapHandler {\n        acceptedButtons: Qt.RightButton\n"
            "            | Qt.LeftButton\n        onTapped: go()\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 2, "Rectangle with a TapHandler: no focus, keys, role, name")])

    def test_a_mouse_areas_keys_need_its_own_focus(self):
        # Tab focuses the Rectangle; its child MouseArea's key handlers never see the keys.
        src = (
            "import QtQuick\nRectangle {\n    activeFocusOnTab: true\n    Accessible.role: Accessible.Button\n"
            '    Accessible.name: "x"\n    MouseArea {\n        anchors.fill: parent\n'
            "        Keys.onReturnPressed: go()\n        Keys.onSpacePressed: go()\n        onClicked: go()\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [("A.qml", 6, "MouseArea with a MouseArea: no keys")])

    def test_a_reusable_tap_handler_is_checked_where_it_is_used(self):
        files = {
            "Tapper": 'import QtQuick\nTapHandler { onTapped: console.log("clicked") }\n',
            "A": "import QtQuick\nItem {\n    Rectangle { Tapper {} }\n}\n",
        }
        self.assertEqual(run(files), [("A.qml", 3, "Rectangle with a Tapper: no focus, keys, role, name")])

    def test_a_reusable_tap_handler_turned_off_where_it_is_used(self):
        files = {
            "Tapper": "import QtQuick\nTapHandler { onTapped: go() }\n",
            "A": "import QtQuick\nItem {\n    Rectangle { Tapper { enabled: false } }\n"
            "    Rectangle { Tapper { acceptedButtons: Qt.RightButton } }\n}\n",
        }
        self.assertEqual(run(files), [])

    def test_keys_forwarded_to_a_child_mouse_area(self):
        src = (
            "import QtQuick\nRectangle {\n    activeFocusOnTab: true\n    Keys.forwardTo: [hit]\n"
            '    Accessible.role: Accessible.Button\n    Accessible.name: "x"\n    MouseArea {\n        id: hit\n'
            "        anchors.fill: parent\n        Keys.onReturnPressed: go()\n        Keys.onSpacePressed: go()\n"
            "        onClicked: go()\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_an_inline_tap_handler_definition_is_no_button_where_declared(self):
        src = (
            "import QtQuick\nItem {\n    component Tapper: TapHandler { onTapped: go() }\n"
            "    Rectangle {\n" + KEYS + "        Tapper {}\n    }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_an_instance_narrowing_the_focus_policy_to_clicks(self):
        files = {
            "Chip": "import QtQuick\nRectangle {\n    id: chip\n"
            + KEYS.replace("activeFocusOnTab: true", "focusPolicy: Qt.StrongFocus")
            + "}\n",
            "A": "import QtQuick\nItem {\n    Chip {\n        focusPolicy: Qt.ClickFocus\n"
            "        TapHandler { onTapped: go() }\n    }\n}\n",
        }
        self.assertEqual(run(files), [("A.qml", 3, "Chip with a TapHandler: no focus")])

    def test_strings_comments_and_code_braces_are_not_objects(self):
        src = (
            'import QtQuick\nItem {\n    property string s: "Rectangle { TapHandler { onTapped: x() } }"\n'
            "    /* Rectangle { TapHandler { onTapped: x() } } */\n"
            "    function f() { if (Rectangle) { return { a: 1 } } }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])


class UnusualConstructions(unittest.TestCase):
    """TASK-0870: what the reviews of #693 found the scanner still misread."""

    BUTTON = "import QtQuick\nItem {\n    Rectangle {\n%s        TapHandler { onTapped: go() }\n    }\n}\n"
    ALL_FOUR = "Rectangle with a TapHandler: no focus, keys, role, name"

    def test_an_exemption_inside_a_string_is_none(self):
        for text in (
            '        property string help: "// keyboard: sample help text"\n',
            "        property string help: `\n// keyboard: sample help text\n`\n",
            "        /* // keyboard: an old note, commented out */\n",
        ):
            with self.subTest(text=text):
                self.assertEqual([f[2] for f in run({"A": self.BUTTON % text})], [self.ALL_FOUR])

    def test_an_exemption_inside_a_string_on_the_handlers_line_is_none(self):
        src = 'import QtQuick\nRectangle {\n    TapHandler { onTapped: say("// keyboard: sample text") }\n}\n'
        self.assertEqual([f[2] for f in run({"A": src})], [self.ALL_FOUR])

    def test_a_group_marker_inside_a_string_is_none(self):
        src = (
            'import QtQuick\nItem {\n    property string help: "// keyboard-group: sample text"\n    Rectangle {\n'
            '        Accessible.role: Accessible.Button\n        Accessible.name: "Copy"\n'
            "        TapHandler { onTapped: copy() }\n    }\n}\n"
        )
        self.assertEqual([f[2] for f in run({"A": src})], ["Rectangle with a TapHandler: no focus, keys"])

    def test_an_exemption_after_a_quote_in_a_regular_expression_counts(self):
        text = "        property string t: s.replace(/\"/, '')\n        // keyboard: a decoration\n"
        self.assertEqual(run({"A": self.BUTTON % text}), [])

    def test_a_javascript_bodys_properties_are_no_bindings(self):
        keys = KEYS.replace("activeFocusOnTab: true", "%s")
        for body in (
            "function metadata() { return { activeFocusOnTab: true } }",
            "function metadata() {\n        return {\n            activeFocusOnTab: true\n        }\n    }",
            "property var metadata: ({ activeFocusOnTab: true })",
            "property var metadata: [{ activeFocusOnTab: true }]",
            "function set(activeFocusOnTab: bool) { on = activeFocusOnTab }",
            "property bool on: far ? activeFocusOnTab : near",
            "property bool on: far ?\n        activeFocusOnTab : near",
            "property var way: { return { 'KeyNavigation.tab': 1, next: 2 }; KeyNavigation.tab: next }",
        ):
            src = "import QtQuick\nRectangle {\n" + keys % body + "    TapHandler { onTapped: go() }\n}\n"
            with self.subTest(body=body):
                self.assertEqual([f[2] for f in run({"A": src})], ["Rectangle with a TapHandler: no focus"])

    def test_a_handler_is_not_turned_off_by_a_javascript_body(self):
        src = (
            "import QtQuick\nRectangle {\n    TapHandler {\n        function off() { return { enabled: false } }\n"
            "        onTapped: go()\n    }\n}\n"
        )
        self.assertEqual([f[2] for f in run({"A": src})], [self.ALL_FOUR])

    def test_bindings_after_a_javascript_body_or_a_child_still_count(self):
        src = (
            "import QtQuick\nRectangle {\n    function f(s) { return s.replace(/[{\"]/g, '}') }\n    Item {}"
            + KEYS.replace("\n    activeFocusOnTab", " activeFocusOnTab", 1)
            + "    TapHandler { onTapped: go() }\n}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_a_reusable_tap_handler_wrapped_in_another_component(self):
        files = {
            "Tapper": "import QtQuick\nTapHandler {\n    onTapped: go()\n}\n",
            "Wrapped": "import QtQuick\nTapper {}\n",
            "Twice": "import QtQuick\nWrapped {}\n",
            "A": "import QtQuick\nItem {\n    Rectangle { Wrapped {} }\n    Rectangle { Twice {} }\n}\n",
        }
        self.assertEqual(
            run(files),
            [
                ("A.qml", 3, "Rectangle with a Wrapped: no focus, keys, role, name"),
                ("A.qml", 4, "Rectangle with a Twice: no focus, keys, role, name"),
            ],
        )

    def test_a_wrapped_tap_handler_turned_off_on_the_way(self):
        files = {
            "Tapper": "import QtQuick\nTapHandler {\n    onTapped: go()\n}\n",
            "Wrapped": "import QtQuick\nTapper { acceptedButtons: Qt.RightButton }\n",
            "A": "import QtQuick\nItem {\n    Rectangle { Wrapped {} }\n"
            "    Rectangle { Wrapped { acceptedButtons: Qt.LeftButton } }\n}\n",
        }
        self.assertEqual(run(files), [("A.qml", 4, "Rectangle with a Wrapped: no focus, keys, role, name")])

    def test_a_wrapped_mouse_area_is_reported_once_where_it_is_defined(self):
        files = {
            "Clicker": "import QtQuick\nMouseArea {\n    onClicked: go()\n}\n",
            "Wrapped": "import QtQuick\nClicker {}\n",
            "A": "import QtQuick\nItem {\n    Wrapped { enabled: on }\n}\n",
        }
        self.assertEqual([f[0] for f in run(files)], ["Clicker.qml"])


class FocusRings(unittest.TestCase):
    """A ring bound to visualFocus or focusReason, which only a Control has (TASK-0870 #4)."""

    def rings(self, body, files=None, head="Item {\n"):
        found = run(dict(files or {}, A="import QtQuick\nimport QtQuick.Controls\n" + head + body + "}\n"))
        return [(line, detail) for _p, line, detail in found]

    def test_a_ring_on_a_plain_item_or_rectangle(self):
        for typ in ("Item", "Rectangle"):
            ring = "Rectangle { visible: b.visualFocus; border.width: 2 }"
            body = f"    {typ} {{\n        id: b\n        {ring}\n    }}\n"
            with self.subTest(typ=typ):
                self.assertEqual(
                    self.rings(body), [(6, f"Rectangle bound to b.visualFocus: {typ} has none, only a Control does")]
                )

    def test_the_object_itself_its_parent_and_the_reason(self):
        for body in (
            "    Rectangle { border.width: visualFocus ? 2 : 0 }\n",
            "    Rectangle { border { width: activeFocus && focusReason === Qt.TabFocusReason ? 2 : 0 } }\n",
            "    Rectangle { Rectangle { visible: parent.visualFocus } }\n",
            "    Rectangle { id: b; onActiveFocusChanged: ring.shown = b.focusReason !== Qt.MouseFocusReason }\n",
            "    Rectangle { id: b; Rectangle { visible: b?.visualFocus ?? false } }\n",
            "    Rectangle { visible: wide ? visualFocus : false }\n",
            "    Button { Rectangle { visible: visualFocus } }\n",
        ):
            with self.subTest(body=body):
                self.assertEqual(len(self.rings(body)), 1)

    def test_a_ring_on_a_control(self):
        chip = "import QtQuick\nimport QtQuick.Controls\nAbstractButton {\n    id: root\n"
        files = {"Chip": chip + "    Rectangle { visible: root.visualFocus }\n    Item { visible: visualFocus }\n}\n"}
        for body in (
            "    Button { id: b; background: Rectangle { visible: b.visualFocus } }\n",
            "    Button { background: Rectangle { visible: parent.visualFocus } }\n",
            "    Control { id: b; Rectangle { visible: b.focusReason === Qt.TabFocusReason } }\n",
            "    TextField { id: b; Rectangle { visible: b.focusReason === Qt.TabFocusReason } }\n",
            "    Chip { id: b; Rectangle { visible: b.visualFocus } }\n",
            "    ListView { delegate: ItemDelegate { background: Rectangle { visible: visualFocus } } }\n",
        ):
            with self.subTest(body=body):
                self.assertEqual(self.rings(body, files), [])

    def test_a_text_field_has_a_reason_but_no_visual_focus(self):
        body = "    TextField { id: b; Rectangle { visible: b.visualFocus } }\n"
        self.assertEqual(len(self.rings(body)), 1)

    def test_a_property_of_its_own(self):
        for body in (
            "    Rectangle { id: b; property bool visualFocus: false; Rectangle { visible: b.visualFocus } }\n",
            "    Rectangle { id: b; property int focusReason; border.width: focusReason ? 2 : 0 }\n",
            "    Ring { id: b; visualFocus: true; Rectangle { visible: b.visualFocus } }\n",
        ):
            with self.subTest(body=body):
                self.assertEqual(
                    self.rings(body, {"Ring": "import QtQuick\nItem {\n    property bool visualFocus\n}\n"}), []
                )

    def test_what_is_not_read_from_an_object_the_check_knows(self):
        for body in (
            "    // the ring shows for visualFocus only\n    Item { property string s: 'visualFocus' }\n",
            "    Item { visible: target.visualFocus }\n",
            "    Repeater { Rectangle { visible: parent.visualFocus } }\n",
            "    Item { function f(focusReason) { return focusReason === Qt.TabFocusReason } }\n",
            "    Item { function f() { const focusReason = g(); return focusReason } }\n",
        ):
            with self.subTest(body=body):
                self.assertEqual(self.rings(body), [])


def stops(src):
    """What stops_that_stick says about one file: [(line, expression)]."""
    tree = qk.Tree({"desktop/qml/A.qml": src})
    return [(line, expr) for _path, line, expr in qk.stops_that_stick(tree)]


def item(binding, around=""):
    return f"import QtQuick\nItem {{\n    id: root\n{around}    Item {{\n        id: b\n        {binding}\n    }}\n}}\n"


class Stops(unittest.TestCase):
    """A Tab stop bound to a state lets go once the focus leaves (TASK-1223)."""

    def test_a_state_without_the_focus_in_it(self):
        for expr in (
            "root.on",
            "checked",
            "!root.grouped",
            "!!modelData.stop",
            "enabled && root.on",
            "enabled || root.on",
        ):
            self.assertEqual(stops(item(f"activeFocusOnTab: {expr}")), [(6, expr)])

    def test_with_its_own_active_focus(self):
        for expr in ("root.on || b.activeFocus", "root.on || activeFocus", "root.tab && (root.on || b.activeFocus)"):
            self.assertEqual(stops(item(f"activeFocusOnTab: {expr}")), [])

    def test_another_items_active_focus_is_not_its_own(self):
        self.assertEqual(len(stops(item("activeFocusOnTab: root.on || other.activeFocus"))), 1)
        self.assertEqual(len(stops(item("activeFocusOnTab: root.on || root.activeFocus"))), 1)

    def test_constants_and_enabled_and_visible_need_nothing(self):
        for expr in ("true", "false", "enabled", "visible", "b.enabled", "root.enabled", "enabled && visible"):
            self.assertEqual(stops(item(f"activeFocusOnTab: {expr}")), [])

    def test_another_objects_enabled_is_a_state(self):
        self.assertEqual(stops(item("activeFocusOnTab: field.enabled")), [(6, "field.enabled")])

    def test_a_binding_over_two_lines_is_read_whole(self):
        self.assertEqual(stops(item("activeFocusOnTab: root.on\n            || b.activeFocus")), [])
        self.assertEqual(stops(item("activeFocusOnTab: root.on ||\n            b.activeFocus")), [])
        # (The next line's own text isn't this binding's.)
        self.assertEqual(stops(item("activeFocusOnTab: root.on\n        visible: b.activeFocus")), [(6, "root.on")])

    def test_an_item_that_never_keeps_the_focus_says_why(self):
        self.assertEqual(stops(item("activeFocusOnTab: root.on  // focus-stop: hands the focus on")), [])
        self.assertEqual(len(stops(item("activeFocusOnTab: root.on  // focus-stop:"))), 1)

    def test_the_line_is_the_items_own_not_that_of_one_inside_it(self):
        inside = "TextInput { activeFocusOnTab: true }\n        // activeFocusOnTab: root.old\n        "
        self.assertEqual(stops(item(inside + "activeFocusOnTab: root.on")), [(8, "root.on")])

    def test_no_such_stop_in_the_tree(self):
        self.assertEqual(qk.stops_that_stick(qk.load_tree()), [])


class Baseline(unittest.TestCase):
    def test_above_fails_and_below_is_a_notice(self):
        self.assertEqual(qk.compare({"a.qml": 2}, {"a.qml": 2}), ("", ""))
        over, under = qk.compare({"a.qml": 2, "b.qml": 1}, {"a.qml": 1, "b.qml": 3, "c.qml": 1})
        self.assertEqual(over, "a.qml: 2 pointer-only buttons, the baseline allows 1")
        self.assertIn("b.qml: 1 pointer-only buttons, the baseline can drop to 1 (it has 3)", under)
        self.assertIn("c.qml: 0 pointer-only buttons, the baseline can drop to 0 (it has 1)", under)

    def test_main_passes_below_the_baseline_and_fails_above(self):
        import contextlib
        import io
        import json
        import tempfile

        current = qk.counts(qk.findings(qk.load_tree()))
        path = next(iter(current))
        keep = qk.BASELINE
        try:
            with tempfile.TemporaryDirectory() as d:
                for bump, rc in ((1, 0), (-1, 1)):
                    qk.BASELINE = os.path.join(d, "baseline.json")
                    with open(qk.BASELINE, "w", encoding="utf-8") as f:
                        json.dump(dict(current, **{path: current[path] + bump}), f)
                    out = io.StringIO()
                    with contextlib.redirect_stdout(out):
                        self.assertEqual(qk.main([]), rc, out.getvalue())
                    self.assertIn("can drop" if bump > 0 else "the baseline allows", out.getvalue())
        finally:
            qk.BASELINE = keep

    def test_the_tree_is_within_its_baseline(self):
        import json

        with open(qk.BASELINE, encoding="utf-8") as f:
            baseline = json.load(f)
        # Nothing above it (below is allowed: a stale PR merged after a button
        # was fixed elsewhere must not turn main red).
        self.assertEqual(qk.compare(qk.counts(qk.findings(qk.load_tree())), baseline)[0], "")


class Fields(unittest.TestCase):
    """A text field is a Tab stop (TASK-1419)."""

    def fields(self, files):
        tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
        return [(os.path.basename(p), line, typ) for p, line, typ in qk.fields_without_stop(tree)]

    def test_a_plain_field_is_none_by_itself(self):
        src = (
            "import QtQuick\nItem {\n    TextInput { id: a; OWN }\n    TextEdit { id: b; activeFocusOnTab: true }\n}\n"
        )
        for own in (
            "text: x",
            "activeFocusOnTab: false",
            "focus: true",
            "readOnly: root.locked",
            "readOnly: false",
            "visible: root.on",
        ):
            self.assertEqual(self.fields({"A": src.replace("OWN", own)}), [("A.qml", 3, "TextInput")], own)
        for own in (
            "activeFocusOnTab: true",
            "activeFocusOnTab: root.on",
            "readOnly: true",
            "enabled: false",
            "visible: false",
        ):
            self.assertEqual(self.fields({"A": src.replace("OWN", own)}), [], own)

    def test_a_qualifier_and_the_controls_that_are_one(self):
        self.assertEqual([t for *_, t in self.fields({"A": "Item { QQ.TextEdit { } }\n"})], ["QQ.TextEdit"])
        self.assertEqual(self.fields({"A": "Item { TextField { } TextArea { } Text { } }\n"}), [])

    def test_one_the_keyboard_reaches_another_way_says_how(self):
        on_its_line = "Item {\n    TextInput {  // field-stop: the list's arrow keys\n        id: a\n    }\n}\n"
        self.assertEqual(self.fields({"A": on_its_line}), [])
        self.assertEqual(
            self.fields(
                {
                    "A": on_its_line.replace("        id: a", "        // field-stop: Edit focuses it").replace(
                        "  // field-stop: the list's arrow keys", ""
                    )
                }
            ),
            [],
        )
        self.assertEqual(len(self.fields({"A": on_its_line.replace(" the list's arrow keys", "")})), 1)
        # (The reason of the field above isn't this one's.)
        two = "Item {\n    TextInput { }  // field-stop: the list's arrow keys\n    TextInput { }\n}\n"
        self.assertEqual(self.fields({"A": two}), [("A.qml", 3, "TextInput")])

    def test_a_component_is_named_once_and_one_that_is_a_stop_is_enough(self):
        use = "Item { Field { id: a } Field { id: b } }\n"
        self.assertEqual(
            self.fields({"Field": "TextInput {\n    clip: true\n}\n", "B": use}), [("Field.qml", 1, "TextInput")]
        )
        stop = "TextInput {\n    activeFocusOnTab: true\n}\n"
        self.assertEqual(self.fields({"Field": stop, "B": use}), [])
        off = "Item { Field { activeFocusOnTab: false } }\n"
        self.assertEqual(self.fields({"Field": stop, "B": off}), [("B.qml", 1, "Field")])
        every = "Item { Field { activeFocusOnTab: true } Field { activeFocusOnTab: true } }\n"
        self.assertEqual(self.fields({"Field": "TextInput {\n    clip: true\n}\n", "B": every}), [])

    def test_the_tree_is_within_its_baseline_and_one_more_fails(self):
        import contextlib
        import io
        import json
        import tempfile

        with open(qk.FIELD_BASELINE, encoding="utf-8") as f:
            baseline = json.load(f)
        current = qk.counts(qk.fields_without_stop(qk.load_tree()))
        self.assertEqual(qk.compare(current, baseline)[0], "")
        keep = qk.FIELD_BASELINE
        try:
            with tempfile.TemporaryDirectory() as d:
                qk.FIELD_BASELINE = os.path.join(d, "fields.json")
                path = "desktop/qml/New.qml"
                for allowed, rc in (({path: 1}, 0), ({path: 0}, 1)):
                    with open(qk.FIELD_BASELINE, "w", encoding="utf-8") as f:
                        json.dump(allowed, f)
                    load, qk.load_tree = qk.load_tree, lambda: qk.Tree({path: "Item { TextInput { } }\n"})
                    out = io.StringIO()
                    try:
                        with contextlib.redirect_stdout(out):
                            self.assertEqual(qk.main([]), rc, out.getvalue())
                    finally:
                        qk.load_tree = load
                    if rc:
                        self.assertIn("1 text fields that Tab passes over, the baseline allows 0", out.getvalue())
        finally:
            qk.FIELD_BASELINE = keep


class Modals(unittest.TestCase):
    """A modal popup takes the keyboard (TASK-1271)."""

    def modals(self, files):
        tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
        return [(os.path.basename(p), line, typ) for p, line, typ in qk.modals_without_focus(tree)]

    def test_a_modal_popup_without_focus(self):
        src = "import QtQuick\nItem {\n    Popup {\n        modal: true\n        Item { focus: true }\n    }\n}\n"
        for own in ("modal: true", "modal: root.big", "modal: true; width: 9", "modal: true; focus: false"):
            self.assertEqual(self.modals({"A": src.replace("modal: true", own)}), [("A.qml", 3, "Popup")], own)

    def test_focus_or_not_modal_is_fine(self):
        for own in ("modal: true; focus: true", "modal: false; focus: false", "modal: false", "width: 9"):
            self.assertEqual(self.modals({"A": "Item { Popup {\n" + own + "\n} }\n"}), [], own)

    def test_other_controls_and_a_qualifier(self):
        self.assertEqual([t for *_, t in self.modals({"A": "Item { QC.Dialog { modal: true } }\n"})], ["QC.Dialog"])
        self.assertEqual(self.modals({"A": "Item { Card { modal: true } }\n"}), [])

    def test_a_component_is_named_once_where_modal_stands(self):
        dlg, use = "Popup {\n    modal: true\n}\n", "Item { Dlg { id: a } Dlg { id: b } }\n"
        self.assertEqual(self.modals({"Dlg": dlg, "B": use}), [("Dlg.qml", 1, "Popup")])
        # Every use says it itself: fine. One doesn't: not.
        said = "Item { Dlg { focus: true } Dlg { focus: true } }\n"
        self.assertEqual(self.modals({"Dlg": dlg, "B": said}), [])
        self.assertEqual(self.modals({"Dlg": dlg, "B": said, "C": use}), [("Dlg.qml", 1, "Popup")])

    def test_a_use_that_turns_it_off_or_makes_it_modal(self):
        good = "Popup {\n    modal: true; focus: true\n}\n"
        self.assertEqual(self.modals({"Dlg": good, "B": "Item { Dlg { focus: false } }\n"}), [("B.qml", 1, "Dlg")])
        plain = "Popup {\n    width: 9\n}\n"
        self.assertEqual(self.modals({"Dlg": plain, "B": "Item { Dlg { modal: true } }\n"}), [("B.qml", 1, "Dlg")])

    def kept(self, files):
        tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
        return [(os.path.basename(p), line, typ) for p, line, typ in qk.modals_that_keep_their_place(tree)]

    def test_one_that_opens_on_the_button_used_last(self):
        src = "Item {\n    Popup {\n        modal: true\n        BACK\n        Item { PopupStart {} }\n    }\n}\n"
        for back in ("", "background: null", "background: Rectangle { radius: 4; FluentSurface { z: -1 } }"):
            self.assertEqual(self.kept({"A": src.replace("BACK", back)}), [("A.qml", 2, "Popup")], back)
        for back in (
            "background: FluentSurface { depth: 64 }",
            "background: Ost.FluentSurface {}",
            "background: Rectangle { color: c; PopupStart {} }",
            "background: Rectangle {\n    Item { }\n    Ost.PopupStart { }\n}",
        ):
            self.assertEqual(self.kept({"A": src.replace("BACK", back)}), [], back)
        self.assertEqual(self.kept({"A": src.replace("BACK", "").replace("true", "false")}), [])

    def test_a_components_background_counts_and_a_uses_own_wins(self):
        good = "Popup {\n    modal: true\n    background: FluentSurface {}\n}\n"
        self.assertEqual(self.kept({"Dlg": good, "B": "Item { Dlg { id: a } }\n"}), [])
        other = "Item { Dlg { background: Rectangle {} } }\n"
        self.assertEqual(self.kept({"Dlg": good, "B": other}), [("B.qml", 1, "Dlg")])
        plain = "Popup {\n    background: FluentSurface {}\n}\n"
        self.assertEqual(self.kept({"Dlg": plain, "B": "Item { Dlg { modal: true } }\n"}), [])
        bare = "Popup {\n    modal: true\n}\n"
        self.assertEqual(self.kept({"Dlg": bare, "B": "Item { Dlg { id: a } }\n"}), [("Dlg.qml", 1, "Popup")])

    def through(self, files):
        tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
        return [(os.path.basename(p), line, typ) for p, line, typ in qk.popups_that_let_presses_through(tree)]

    def test_one_whose_presses_go_through(self):
        src = "Item {\n    KIND {\n        BACK\n        Item { PopupShield {} }\n    }\n}\n"
        for kind in ("Popup", "Dialog", "Drawer", "Menu", "ToolTip", "QC.Popup"):
            a = src.replace("KIND", kind)
            for back in (
                "",
                "background: null",
                "background: Rectangle { radius: 4; Item { PopupShield {} } }",
                "background: FluentSurface {}; visible: true",
            ):
                self.assertEqual(self.through({"A": a.replace("BACK", back)}), [("A.qml", 2, kind)], back)
            for back in (
                "background: FluentSurface {}",
                "background: Ost.FluentSurface { depth: 16 }; visible: false",
                "background: FluentSurface {}; visible: a.shown",
                "background: FluentSurface {}; visible: true; delay: 500",
                "background: Rectangle { PopupStart {} }",
                "background: Item {\n    PopupShield {}\n    Rectangle {}\n}",
            ):
                self.assertEqual(self.through({"A": a.replace("BACK", back)}), [], back)
        self.assertEqual(self.through({"A": "Item { Button { background: Rectangle {} } }\n"}), [])

    def test_a_component_or_each_use_of_it_has_the_shield(self):
        bare, good = "Popup {\n    width: 9\n}\n", "Popup {\n    background: FluentSurface {}\n}\n"
        use, own = "Item { Fly {} }\n", "Item { Fly { background: FluentSurface {} } }\n"
        other = "Item { Fly { background: Rectangle {} } }\n"
        self.assertEqual(self.through({"Fly": good, "B": use}), [])
        self.assertEqual(self.through({"Fly": good, "B": other}), [("B.qml", 1, "Fly")])
        self.assertEqual(self.through({"Fly": bare, "B": own}), [])
        self.assertEqual(self.through({"Fly": bare, "B": own, "C": use}), [("C.qml", 1, "Fly")])
        self.assertEqual(self.through({"Fly": bare}), [("Fly.qml", 1, "Popup")])
        rect = "Popup {\n    background: Rectangle {}\n}\n"
        self.assertEqual(self.through({"Fly": rect, "B": use}), [("Fly.qml", 1, "Popup")])

    def test_a_drag_that_takes_a_popups_press(self):
        src = "Item {\n    DragHandler { target: null }\n    AppDrag {}\n    QQ.DragHandler {}\n}\n"
        tree = qk.Tree({f"desktop/qml/{n}.qml": src for n in ("A", "AppDrag", "PopupShield")})
        self.assertEqual(qk.drags_that_take_a_popups_press(tree), [("desktop/qml/A.qml", 2), ("desktop/qml/A.qml", 4)])

    def test_every_one_in_the_tree_takes_it(self):
        tree = qk.load_tree()
        self.assertEqual(qk.popups_that_let_presses_through(tree), [])
        self.assertEqual(qk.drags_that_take_a_popups_press(tree), [])
        self.assertEqual(qk.modals_without_focus(tree), [])
        self.assertEqual(qk.modals_that_keep_their_place(tree), [])


if __name__ == "__main__":
    unittest.main()
