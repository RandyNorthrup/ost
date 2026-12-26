# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/lint/qml_nested_taps.py (TASK-1217): nested TapHandlers
that act twice on one click, tree-based ancestor detection, exclusions, and
the shrinking per-file baseline."""

import contextlib
import io
import json
import os
import tempfile
import unittest

try:
    import qml_keyboard as qk
    import qml_nested_taps as qnt
except ImportError:
    from tools.lint import qml_keyboard as qk
    from tools.lint import qml_nested_taps as qnt


def run(files):
    tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
    return [(os.path.basename(p), line, kind, detail) for p, line, kind, detail in qnt.findings(tree)]


class Flags(unittest.TestCase):
    def test_default_policy_inner_tap_handler_is_flagged(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: openCard() }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: join() }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 5, "nested-tap"))

    def test_explicit_drag_threshold_is_flagged(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: openCard() }\n"
            "    Rectangle {\n"
            "        TapHandler { gesturePolicy: TapHandler.DragThreshold; onTapped: act() }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 5, "nested-tap"))

    def test_outer_tap_handler_declared_after_inner_child_is_flagged(self):
        # Line order does not matter: the outer TapHandler sits after the inner item.
        src = (
            "import QtQuick\nRectangle {\n"
            "    Flow {\n"
            "        Rectangle {\n"
            "            TapHandler { onTapped: act(btn) }\n"
            "        }\n"
            "    }\n"
            "    TapHandler { onTapped: act(card) }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 5, "nested-tap"))

    def test_tree_beats_misleading_indentation(self):
        # Unindented inner child is still a descendant; deeply indented sibling is not.
        src = (
            "import QtQuick\nItem {\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: outer() }\n"
            "Rectangle {\n"
            "TapHandler { onTapped: inner() }\n"
            "}\n"
            "    }\n"
            "            Rectangle {\n"
            "                TapHandler { onTapped: sibling() }\n"
            "            }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 6, "nested-tap"))

    def test_single_tapped_acts_on_one_click(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onSingleTapped: open() }\n"
            "    Rectangle { TapHandler { onSingleTapped: act() } }\n"
            "}\n"
        )
        self.assertEqual(len(run({"A": src})), 1)

    def test_component_with_acting_root_tap_handler_is_flagged(self):
        files = {
            "IconButton": "import QtQuick\nRectangle {\n    TapHandler { onTapped: clicked() }\n}\n",
            "A": (
                "import QtQuick\nRectangle {\n"
                "    TapHandler { onTapped: openRow() }\n"
                "    IconButton {}\n"
                "}\n"
            ),
        }
        found = run(files)
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 4, "nested-tap"))
        self.assertIn("IconButton", found[0][3])

    def test_component_with_acting_child_tap_handler_is_flagged(self):
        files = {
            "ResponseBar": (
                "import QtQuick\nItem {\n"
                "    Rectangle { TapHandler { onTapped: dismiss() } }\n"
                "}\n"
            ),
            "Hero": (
                "import QtQuick\nRectangle {\n"
                "    TapHandler { onTapped: cardAct() }\n"
                "}\n"
            ),
            "A": "import QtQuick\nHero {\n    ResponseBar {}\n}\n",
        }
        found = run(files)
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 3, "nested-tap"))
        self.assertIn("ResponseBar", found[0][3])

    def test_qualified_inline_component_and_reusable_tap_handler(self):
        files = {
            "Parts": (
                "import QtQuick\nItem {\n"
                "    component Chip: Rectangle { TapHandler { onTapped: pick() } }\n"
                "    component Tapper: TapHandler { onTapped: go() }\n"
                "}\n"
            ),
            "A": (
                "import QtQuick\nRectangle {\n"
                "    TapHandler { onTapped: open() }\n"
                "    Parts.Chip {}\n"
                "    Rectangle { Parts.Tapper {} }\n"
                "}\n"
            ),
        }
        found = run(files)
        self.assertEqual([(f[0], f[1]) for f in found], [("A.qml", 4), ("A.qml", 5)])

    def test_component_template_used_as_delegate_under_tap_handler(self):
        src = (
            "import QtQuick\nItem {\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: outer() }\n"
            "        Repeater { model: 2; delegate: rowBtn }\n"
            "    }\n"
            "    Component {\n"
            "        id: rowBtn\n"
            "        Rectangle { TapHandler { onTapped: inner() } }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 9, "nested-tap"))

    def test_component_template_declared_inside_outer_but_created_elsewhere_is_not_flagged(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: outer() }\n"
            "    function show() { dlg.createObject(window) }\n"
            "    Component {\n"
            "        id: dlg\n"
            "        Rectangle { TapHandler { onTapped: inner() } }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_inline_component_declaration_inside_clickable_item_is_not_flagged_at_declaration(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: outer() }\n"
            "    component Btn: Rectangle {\n"
            "        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: go() }\n"
            "    }\n"
            "    Btn {}\n"
            "}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_mutated_initial_visible_false_is_still_flagged(self):
        # Like PreJoin's joinMenu: starts visible: false, toggled to true on click.
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: menu.visible = !menu.visible }\n"
            "    Item {\n"
            "        id: menu\n"
            "        visible: false\n"
            "        Rectangle { TapHandler { onTapped: pick() } }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 7, "nested-tap"))

    def test_nearest_matching_ancestor_reported_once(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: a() }\n"
            "    Rectangle {\n"
            "        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: b() }\n"
            "        Rectangle {\n"
            "            TapHandler { onTapped: c() }\n"
            "        }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 7, "nested-tap"))

    def test_component_with_loader_source_component_ternary(self):
        files = {
            "Cards": (
                "import QtQuick\nColumn {\n"
                "    Loader { sourceComponent: kind === 'a' ? compA : compB }\n"
                "    Component { id: compA; Rectangle { TapHandler { onTapped: goA() } } }\n"
                "    Component { id: compB; Rectangle {} }\n"
                "}\n"
            ),
            "A": "import QtQuick\nRectangle {\n    TapHandler { onTapped: outer() }\n    Cards {}\n}\n",
        }
        found = run(files)
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 4, "nested-tap"))
        self.assertIn("Cards", found[0][3])

    def test_multiline_ternary_source_component_loader(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: outer() }\n"
            "    Loader {\n"
            "        sourceComponent: !row ? null\n"
            "            : row.type === 'a' ? compA\n"
            "            : compB\n"
            "    }\n"
            "    Component { id: compA; Rectangle { TapHandler { onTapped: goA() } } }\n"
            "    Component { id: compB; Rectangle { TapHandler { onTapped: goB() } } }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual([(f[0], f[1], f[2]) for f in found], [("A.qml", 9, "nested-tap"), ("A.qml", 10, "nested-tap")])


class AcceptsPolicyAndNonActing(unittest.TestCase):
    def test_non_default_gesture_policies_pass(self):
        for policy in (
            "TapHandler.ReleaseWithinBounds",
            "TapHandler.WithinBounds",
            "TapHandler.DragWithinBounds",
            "QQ.TapHandler.ReleaseWithinBounds",
        ):
            src = (
                "import QtQuick\nimport QtQuick as QQ\nRectangle {\n"
                "    TapHandler { onTapped: open() }\n"
                f"    Rectangle {{ TapHandler {{ gesturePolicy: {policy}; onTapped: act() }} }}\n"
                "}\n"
            )
            self.assertEqual(run({"A": src}), [], policy)

    def test_double_tap_long_press_and_empty_handlers_do_not_act_on_one_click(self):
        src = (
            "import QtQuick\nItem {\n"
            "    Rectangle {\n"
            "        TapHandler { onDoubleTapped: maximize() }\n"
            "        Rectangle { TapHandler { onTapped: act() } }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler {}\n"
            "        Rectangle { TapHandler { onTapped: act() } }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: {} }\n"
            "        Rectangle { TapHandler { onTapped: act() } }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { onLongPressed: menu() }\n"
            "        Rectangle { TapHandler { onTapped: act() } }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: open() }\n"
            "        Rectangle { TapHandler { onDoubleTapped: zoom() } }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"A": src}), [])


class SiblingsAndOverlays(unittest.TestCase):
    """AC #2: fixtures for the four sibling cases the regex scan got wrong,
    plus stopping the ancestor walk at Popup, Menu, Dialog, and Drawer."""

    def test_sibling_fixture_titlebar_rail_button(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    id: root\n"
            "    TapHandler { onDoubleTapped: toggleMax() }\n"
            "    component BarButton: Rectangle {\n"
            "        id: btn\n"
            "        signal clicked()\n"
            "        TapHandler { onTapped: btn.clicked() }\n"
            "    }\n"
            "    BarButton {\n"
            "        id: railButton\n"
            "        onClicked: root.toggleRail()\n"
            "        TapHandler { acceptedButtons: Qt.RightButton; onTapped: railMenu.open() }\n"
            "    }\n"
            "    BarButton { id: backButton; onClicked: root.goBack() }\n"
            "    BarButton { id: moreButton; onClicked: moreMenu.open() }\n"
            "}\n"
        )
        self.assertEqual(run({"TitleBar": src}), [])

    def test_sibling_fixture_calls_dial_pane_device_row(self):
        src = (
            "import QtQuick\nFlickable {\n"
            "    id: root\n"
            "    Rectangle {\n"
            "        id: callButton\n"
            "        TapHandler { onTapped: root.startCall() }\n"
            "    }\n"
            "    Rectangle {\n"
            "        id: forwardRow\n"
            "        TapHandler { onTapped: forwardMenu.open() }\n"
            "    }\n"
            "    Rectangle {\n"
            "        id: deviceRow\n"
            "        TapHandler { onTapped: deviceMenu.open() }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"CallsDialPane": src}), [])

    def test_sibling_fixture_prejoin_speaker_button(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    id: computerCard\n"
            "    Rectangle {\n"
            "        id: radio\n"
            "        TapHandler { onTapped: win.audio = 'computer' }\n"
            "    }\n"
            "    Rectangle {\n"
            "        id: speakerButton\n"
            "        TapHandler { onTapped: win.speakerOn = !win.speakerOn }\n"
            "    }\n"
            "    Text {\n"
            "        id: testLink\n"
            "        TapHandler { onTapped: audioTest.start() }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"PreJoin": src}), [])

    def test_sibling_fixture_create_team_page_back(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    id: left\n"
            "    Rectangle {\n"
            "        id: hcFill1\n"
            "        TapHandler { onTapped: page.back() }\n"
            "    }\n"
            "    Repeater {\n"
            "        model: 3\n"
            "        Rectangle {\n"
            "            id: nav\n"
            "            TapHandler { onTapped: page.view = index }\n"
            "        }\n"
            "    }\n"
            "    Text {\n"
            "        TapHandler { onTapped: openHelp() }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"CreateTeamPage": src}), [])

    def test_search_stops_at_popup_menu_dialog_and_drawer(self):
        for overlay in ("Popup", "Menu", "Dialog", "Drawer", "QC.Popup"):
            src = (
                "import QtQuick\nimport QtQuick.Controls as QC\nRectangle {\n"
                "    TapHandler { onTapped: openOverlay() }\n"
                f"    {overlay} {{\n"
                "        Rectangle { TapHandler { onTapped: pickItem() } }\n"
                "    }\n"
                "}\n"
            )
            self.assertEqual(run({"A": src}), [], overlay)

    def test_search_stops_at_local_popup_component(self):
        files = {
            "MenuPopup": (
                "import QtQuick\nimport QtQuick.Controls\nPopup {\n"
                "    Rectangle { TapHandler { onTapped: pickRow() } }\n"
                "}\n"
            ),
            "A": (
                "import QtQuick\nRectangle {\n"
                "    TapHandler { onTapped: menu.open() }\n"
                "    MenuPopup { id: menu }\n"
                "}\n"
            ),
        }
        self.assertEqual(run(files), [])

    def test_nested_tap_handlers_inside_the_same_popup_are_still_flagged(self):
        src = (
            "import QtQuick\nimport QtQuick.Controls\nPopup {\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: openRow() }\n"
            "        Rectangle { TapHandler { onTapped: remove() } }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(len(found), 1)
        self.assertEqual(found[0][:3], ("A.qml", 6, "nested-tap"))


class ButtonsAndEnabledExclusions(unittest.TestCase):
    """AC #3: different acceptedButtons and mutually exclusive enabled/visible
    conditions are not findings."""

    def test_different_accepted_buttons_are_not_findings(self):
        src = (
            "import QtQuick\nItem {\n"
            "    Rectangle {\n"
            "        TapHandler { acceptedButtons: Qt.RightButton; onTapped: menu.open() }\n"
            "        Rectangle { TapHandler { onTapped: open() } }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: open() }\n"
            "        Rectangle { TapHandler { acceptedButtons: Qt.RightButton; onTapped: menu.open() } }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { acceptedButtons: Qt.MiddleButton; onTapped: openTab() }\n"
            "        Rectangle { TapHandler { acceptedButtons: Qt.LeftButton; onTapped: select() } }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_overlapping_accepted_buttons_are_flagged(self):
        cases = (
            ("Qt.RightButton", "Qt.RightButton"),
            ("Qt.AllButtons", "Qt.LeftButton"),
            ("Qt.RightButton | Qt.LeftButton", "Qt.LeftButton"),
            ("Qt.RightButton\n            | Qt.LeftButton", "Qt.LeftButton"),
            ("root.buttons", "Qt.LeftButton"),
        )
        for outer_btn, inner_btn in cases:
            src = (
                "import QtQuick\nRectangle {\n"
                f"    TapHandler {{ acceptedButtons: {outer_btn}; onTapped: outer() }}\n"
                f"    Rectangle {{ TapHandler {{ acceptedButtons: {inner_btn}; onTapped: inner() }} }}\n"
                "}\n"
            )
            self.assertEqual(len(run({"A": src})), 1, (outer_btn, inner_btn))

    def test_mutually_exclusive_enabled_conditions_are_not_findings(self):
        cases = (
            ("enabled: !editing", "enabled: editing", ""),
            ("enabled: editing", "enabled: !editing", ""),
            ("enabled: !table.deletedRows", "", "visible: table.deletedRows && view.canChange"),
            ("enabled: src.mobile", "", "visible: !src.mobile && !!src.action"),
            ('enabled: mode === "view"', 'enabled: mode === "edit"', ""),
            ('enabled: mode === "view"', 'enabled: mode !== "view"', ""),
            ("enabled: count === 0", "", "visible: count > 0"),
            ("enabled: !card.inFocus", "", "visible: parent.inFocus"),
            ("enabled: !(editing || locked)", "", "visible: locked"),
            ("enabled: false", "", ""),
            ("", "enabled: false", ""),
        )
        for outer_en, inner_en, inner_vis in cases:
            src = (
                "import QtQuick\nRectangle {\n"
                "    id: card\n"
                f"    TapHandler {{ {outer_en}; onTapped: outer() }}\n"
                "    Rectangle {\n"
                f"        {inner_vis}\n"
                f"        TapHandler {{ {inner_en}; onTapped: inner() }}\n"
                "    }\n"
                "}\n"
            )
            self.assertEqual(run({"A": src}), [], (outer_en, inner_en, inner_vis))

    def test_scoped_declared_property_exclusion(self):
        # Declared `property bool editing` on the outer item (with or without id)
        # resolves identically whether referenced bare, via parent., or via id.
        for id_line in ("    id: card\n", ""):
            src = (
                "import QtQuick\nRectangle {\n"
                f"{id_line}"
                "    property bool editing: false\n"
                "    TapHandler { enabled: !editing; onTapped: outer() }\n"
                "    Rectangle {\n"
                "        visible: editing\n"
                "        TapHandler { onTapped: inner() }\n"
                "    }\n"
                "}\n"
            )
            self.assertEqual(run({"A": src}), [], id_line)

    def test_intermediate_ancestor_visible_excluding_outer_enabled(self):
        # MenuPopup zoom row pattern: outer enabled is `row.on && !row.modelData.zoom`,
        # intermediate Row has `visible: !!row.modelData.zoom`.
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { enabled: row.on && !row.modelData.zoom; onTapped: pick() }\n"
            "    Row {\n"
            "        visible: !!row.modelData.zoom\n"
            "        Rectangle { TapHandler { onTapped: zoomIn() } }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(run({"A": src}), [])

    def test_component_bool_default_and_override_disabling_inner_tap(self):
        files = {
            "Avatar": (
                "import QtQuick\nRectangle {\n"
                "    id: root\n"
                "    property bool opensProfile: false\n"
                "    TapHandler { enabled: root.opensProfile && id !== ''; onTapped: openProfile() }\n"
                "}\n"
            ),
            "DateField": (
                "import QtQuick\nItem {\n"
                "    id: root\n"
                "    property bool bare: false\n"
                "    Rectangle { visible: !root.bare; TapHandler { onTapped: openPicker() } }\n"
                "}\n"
            ),
            "Safe": (
                "import QtQuick\nRectangle {\n"
                "    TapHandler { onTapped: openRow() }\n"
                "    Avatar {}\n"
                "    DateField { bare: true }\n"
                "}\n"
            ),
            "Flagged": (
                "import QtQuick\nRectangle {\n"
                "    TapHandler { onTapped: openRow() }\n"
                "    Avatar { opensProfile: true }\n"
                "    DateField {}\n"
                "}\n"
            ),
        }
        found = run(files)
        self.assertEqual([(f[0], f[1]) for f in found], [("Flagged.qml", 4), ("Flagged.qml", 5)])


class ExemptionsAndBaseline(unittest.TestCase):
    """AC #4 & AC #5: single-site exemptions with reason (no blanket/per-file
    exceptions), shrinking baseline, and red drill on a fixed place."""

    @classmethod
    def setUpClass(cls):
        cls.tree = qk.load_tree()
        cls.found = qnt.findings(cls.tree)
        cls.current = qk.counts(cls.found)
        with open(qnt.BASELINE, encoding="utf-8") as f:
            cls.baseline = json.load(f)

    def test_single_site_exemption_with_reason_exempts_only_that_place(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: focusInput() }\n"
            "    Rectangle {\n"
            "        // nested-tap: outer only focuses the input box\n"
            "        TapHandler { onTapped: removeChip() }\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: openLink() } // nested-tap: outer only focuses the input\n"
            "    }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: unexempted() }\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual([(f[0], f[1], f[2]) for f in found], [("A.qml", 12, "nested-tap")])

    def test_exemption_without_reason_is_a_finding(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: outer() }\n"
            "    Rectangle {\n"
            "        TapHandler { onTapped: inner() } // nested-tap:\n"
            "    }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual(found, [("A.qml", 5, "exemption", "a `// nested-tap:` exemption without a reason")])

    def test_no_blanket_or_outer_or_trailing_sibling_exemptions(self):
        src = (
            "// nested-tap: blanket file comment must not work\n"
            "import QtQuick\nRectangle {\n"
            "    // nested-tap: outer handler comment must not exempt descendants\n"
            "    TapHandler { onTapped: outer() }\n"
            "    Rectangle { TapHandler { onTapped: a() } } // nested-tap: only covers a\n"
            "    Rectangle { TapHandler { onTapped: b() } }\n"
            "}\n"
        )
        found = run({"A": src})
        self.assertEqual([(f[0], f[1], f[2]) for f in found], [("A.qml", 7, "nested-tap")])

    def test_compare_above_fails_and_below_is_a_notice(self):
        self.assertEqual(qnt.compare({"a.qml": 2}, {"a.qml": 2}), ("", ""))
        over, under = qnt.compare({"a.qml": 2, "b.qml": 1}, {"a.qml": 1, "b.qml": 3, "c.qml": 1})
        self.assertEqual(over, "a.qml: 2 nested TapHandlers, the baseline allows 1")
        self.assertIn("b.qml: 1 nested TapHandlers, the baseline can drop to 1 (it has 3)", under)
        self.assertIn("c.qml: 0 nested TapHandlers, the baseline can drop to 0 (it has 1)", under)

    def test_main_passes_below_baseline_and_fails_above(self):
        path = next(iter(self.current))
        keep = qnt.BASELINE
        try:
            with tempfile.TemporaryDirectory(prefix="n1217-") as d:
                for bump, rc in ((1, 0), (-1, 1)):
                    qnt.BASELINE = os.path.join(d, "baseline.json")
                    with open(qnt.BASELINE, "w", encoding="utf-8") as f:
                        json.dump(dict(self.current, **{path: self.current[path] + bump}), f)
                    out = io.StringIO()
                    with contextlib.redirect_stdout(out):
                        self.assertEqual(qnt.main([], tree=self.tree), rc, out.getvalue())
                    self.assertIn("can drop" if bump > 0 else "the baseline allows", out.getvalue())
        finally:
            qnt.BASELINE = keep

    def test_main_fails_on_reasonless_exemption_even_below_baseline(self):
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: outer() }\n"
            "    Rectangle { TapHandler { onTapped: inner() } // nested-tap:\n    }\n"
            "}\n"
        )
        tree = qk.Tree({"desktop/qml/A.qml": src})
        keep = qnt.BASELINE
        try:
            with tempfile.TemporaryDirectory(prefix="n1217-") as d:
                qnt.BASELINE = os.path.join(d, "baseline.json")
                with open(qnt.BASELINE, "w", encoding="utf-8") as f:
                    json.dump({"desktop/qml/A.qml": 5}, f)
                for argv in ([], ["--update"]):
                    out = io.StringIO()
                    with contextlib.redirect_stdout(out):
                        self.assertEqual(qnt.main(argv, tree=tree), 1, out.getvalue())
                    self.assertIn("exemption without a reason", out.getvalue())
        finally:
            qnt.BASELINE = keep

    def test_the_tree_is_within_its_baseline_and_has_no_false_sibling_hits(self):
        self.assertEqual(qnt.compare(self.current, self.baseline)[0], "")
        # None of the four sibling cases from TASK-1217 appear as findings on main.
        by_file = {}
        for p, line, _kind, detail in self.found:
            by_file.setdefault(os.path.basename(p), []).append((line, detail))
        self.assertNotIn("CreateTeamPage.qml", by_file)
        for line, detail in by_file.get("TitleBar.qml", []):
            self.assertNotIn("railButton", detail, f"TitleBar:{line}")
            self.assertNotIn("BarButton", detail, f"TitleBar:{line}")
        for line, detail in by_file.get("CallsDialPane.qml", []):
            self.assertNotIn("deviceRow", detail, f"CallsDialPane:{line}")
            self.assertNotIn("Flickable", detail, f"CallsDialPane:{line}")
        for line, detail in by_file.get("PreJoin.qml", []):
            self.assertNotIn("speakerButton", detail, f"PreJoin:{line}")
            self.assertFalse(1720 <= line <= 1825, f"PreJoin speaker sibling hit at {line}: {detail}")

    def test_red_drill_hero_card_button_without_release_within_bounds_fails(self):
        # AC #5: re-adding a default-policy inner TapHandler to a fixed place
        # (HeroCard.qml's button) makes the check fail against the baseline.
        hero_path = "desktop/qml/HeroCard.qml"
        hero_src = self.tree.files[hero_path][0]
        target = "TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: card.act(btn.modelData) }"
        self.assertIn(target, hero_src)
        broken_src = hero_src.replace(target, "TapHandler { onTapped: card.act(btn.modelData) }", 1)
        broken_tree = qk.Tree({hero_path: broken_src})
        broken_found = qnt.findings(broken_tree)
        self.assertEqual(len(broken_found), 1)
        self.assertEqual(broken_found[0][0], hero_path)
        over, _under = qnt.compare(qk.counts(broken_found), self.baseline)
        self.assertIn("desktop/qml/HeroCard.qml: 1 nested TapHandlers, the baseline allows 0", over)


if __name__ == "__main__":
    unittest.main()
