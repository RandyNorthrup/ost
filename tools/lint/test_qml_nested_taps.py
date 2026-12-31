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

    def test_a_condition_that_goes_on_in_the_next_line_is_read_whole(self):
        # `a` is also in an earlier word: the rest of this binding is read, not of that one.
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { enabled: !a; onTapped: outer() }\n"
            "    Rectangle {\n"
            "        id: bar\n"
            "        visible: a\n"
            "            || b\n"
            "        TapHandler { onTapped: inner() }\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual([f[1] for f in run({"A": src})], [8])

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


class WhatDoesntProveIt(unittest.TestCase):
    """Conditions that only look as if they kept the two apart (Codex on #1090)."""

    def card(self, outer, inner, item="", root=""):
        return (
            f"import QtQuick\nRectangle {{ {root}\n"
            f"    TapHandler {{ {outer}; onTapped: outer() }}\n"
            f"    Rectangle {{ {item}\n"
            f"        TapHandler {{ {inner}; onTapped: inner() }}\n"
            "    }\n"
            "}\n"
        )

    def lines(self, src, **more):
        return [f[1] for f in run({"A": src, **more}) if f[0] == "A.qml"]

    def test_nothing_in_an_item_that_is_never_shown_is_a_finding(self):
        for off in ("visible: false", "enabled: false"):
            self.assertEqual(self.lines(self.card("", "", root=off)), [], off)
        above = "import QtQuick\nItem { id: top; visible: false\n" + self.card("", "").split("\n", 1)[1] + "}\n"
        self.assertEqual(self.lines(above), [])
        # One that code shows later is.
        shown = above.replace("Item { id: top;", "Item { id: top; Component.onCompleted: top.visible = true;")
        self.assertEqual(self.lines(shown), [6])

    def test_a_handler_that_code_enables_is_a_finding(self):
        on = "Component.onCompleted: tap.enabled = true"
        self.assertEqual(self.lines(self.card("", "id: tap; enabled: false", root=on)), [5])
        self.assertEqual(self.lines(self.card("id: tap; enabled: false", "", root=on)), [5])
        self.assertEqual(self.lines(self.card("enabled: busy", "id: tap; enabled: !busy", root=on)), [5])

    def test_not_being_false_isnt_being_true(self):
        for outer in ("value !== false", 'value !== ""', "value !== 0", "value != null"):
            self.assertEqual(self.lines(self.card(f"enabled: {outer}", "enabled: !value")), [5], outer)
        self.assertEqual(self.lines(self.card("enabled: value == false", "enabled: value")), [5])
        for outer in ("value === false", "value == null", "value === true && other"):
            inner = "!value" if "true" in outer else "value"
            self.assertEqual(self.lines(self.card(f"enabled: {outer}", f"enabled: {inner}")), [], outer)

    def test_only_a_whole_literal_is_a_components_default(self):
        use = "import QtQuick\nRectangle {\n    TapHandler { onTapped: outer() }\n    Btn {}\n}\n"
        for default, found in (
            ("false", []),
            ("false // off", []),
            ("false || session.loggedIn", [4]),
            ("false\n        || session.loggedIn", [4]),
        ):
            btn = (
                "import QtQuick\nRectangle {\n    id: root\n"
                f"    property bool interactive: {default}\n"
                "    TapHandler { enabled: root.interactive; onTapped: inner() }\n}\n"
            )
            self.assertEqual(self.lines(use, Btn=btn), found, default)

    def test_a_components_ids_are_not_the_files_own(self):
        btn = (
            "import QtQuick\nRectangle {\n    id: root\n    property bool active: session.loggedIn\n"
            "    Item { id: box; TapHandler { enabled: BOTH; onTapped: inner() } }\n}\n"
        )
        for inner, outer in (("root.active", "!root.active"), ("box.on", "!box.on")):
            use = (
                "import QtQuick\nRectangle {\n    id: root\n    property bool active: false\n    Item { id: box }\n"
                f"    TapHandler {{ enabled: {outer}; onTapped: outer() }}\n    Btn {{ active: true }}\n}}\n"
            )
            self.assertEqual(self.lines(use, Btn=btn.replace("BOTH", inner)), [7], inner)
        # The instance's own property is the same one from both sides.
        own = (
            "import QtQuick\nRectangle {\n    TapHandler { enabled: !b.active; onTapped: outer() }\n"
            "    Btn { id: b }\n}\n"
        )
        self.assertEqual(self.lines(own, Btn=btn.replace("BOTH", "root.active")), [])

    def test_equal_literals_are_the_same_however_they_are_written(self):
        for outer, inner, found in (
            ('mode === "a"', "mode === 'a'", [5]),
            ("mode == null", "mode == undefined", [5]),
            ("n === 1", "n === 1.0", [5]),
            ("n == 0", 'n == ""', [5]),
            ("mode !== null", "mode === undefined", [5]),
            ('mode === "a"', "mode !== 'a'", []),
            ('mode === "a"', "mode === 'b'", []),
            ("n === 1", "n === 2", []),
        ):
            self.assertEqual(self.lines(self.card(f"enabled: {outer}", f"enabled: {inner}")), found, (outer, inner))

    def test_an_or_says_nothing_about_its_last_and(self):
        for outer, inner, found in (
            ("!s.allowed", "s.active || s.ready && s.allowed", [5]),
            ("!s.allowed", "s.ready && s.allowed || s.active", [5]),
            ("s.active || s.ready && s.allowed", "!s.allowed", [5]),
            ("!s.allowed", "(s.active || s.ready) && s.allowed", []),
            ("s.active || s.ready", "!(s.active || s.ready && s.allowed)", [5]),
            ("s.active", "!(s.active || s.ready && s.allowed)", []),
        ):
            self.assertEqual(self.lines(self.card(f"enabled: {outer}", f"enabled: {inner}")), found, (outer, inner))

    def test_a_conditional_expression_says_nothing_for_sure(self):
        for outer, inner, found in (
            ("!s.allowed", "s.ready ? s.active : s.open && s.allowed", [5]),
            ("!s.allowed", "s.ready && s.allowed ? s.active : s.open", [5]),
            ("s.open", "s.ready ? s.active : s.open && false", [5]),
            ("s.ready ? s.active : s.open || true", "s.open", [5]),
            ("!s.allowed", "(s.ready ? s.active : s.open) && s.allowed", []),
            ("!s.ready", "!(s.ready?s.active:s.open)", [5]),
            ("!s.allowed", "s.ready?.open && s.allowed", []),
            ('s.name === "a?b"', 's.name !== "a?b"', []),
        ):
            self.assertEqual(self.lines(self.card(f"enabled: {outer}", f"enabled: {inner}")), found, (outer, inner))

    def test_an_instance_sets_its_base_components_property_too(self):
        base = (
            "import QtQuick\nRectangle {\n    property bool active: false\n"
            "    TapHandler { enabled: active; onTapped: inner() }\n}\n"
        )
        for derived, inst, found in (
            ("", "", []),
            ("", "active: true", [4]),
            ("active: true", "", [4]),
            ("active: true", "active: false", []),
            ("", "active: session.on", [4]),
        ):
            files = {"Base": base, "Derived": f"import QtQuick\nBase {{ {derived} }}\n"}
            inner = (
                "import QtQuick\nRectangle {\n    TapHandler { onTapped: outer() }\n"
                f"    Derived {{ {inst} }}\n}}\n"
            )
            self.assertEqual(self.lines(inner, **files), found, (derived, inst))
            # The same as the outer one of the two.
            outer = (
                f"import QtQuick\nDerived {{ {inst}\n    Rectangle {{\n"
                "        TapHandler { onTapped: inner() }\n    }\n}\n"
            )
            self.assertEqual(self.lines(outer, **files), found, ("outer", derived, inst))

    def test_a_component_that_is_a_loader_shows_its_template(self):
        use = "import QtQuick\nRectangle {\n    TapHandler { onTapped: outer() }\n    Loaded {}\n}\n"
        tpl = "Component { id: tpl; Item { TapHandler { onTapped: inner() } } }"
        for root, prop in (("Loader", "sourceComponent"), ("ListView", "delegate")):
            loaded = f"import QtQuick\n{root} {{\n    {prop}: tpl\n    {tpl}\n}}\n"
            self.assertEqual(self.lines(use, Loaded=loaded), [4], root)

    def test_a_template_counts_at_every_place_that_uses_it(self):
        use = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { enabled: session.active; onTapped: outer() }\n    Two {}\n}\n"
        )
        for second, found in (("session.active", [4]), ("!session.active", [])):
            two = (
                "import QtQuick\nItem {\n"
                "    Component { id: tpl; Rectangle { TapHandler { onTapped: inner() } } }\n"
                "    Loader { visible: !session.active; sourceComponent: tpl }\n"
                f"    Loader {{ visible: {second}; sourceComponent: tpl }}\n}}\n"
            )
            self.assertEqual(self.lines(use, Two=two), found, second)


class ExemptionsAndBaseline(unittest.TestCase):
    """AC #4 & AC #5: single-site exemptions with reason (no blanket/per-file
    exceptions), shrinking baseline, and red drill on a fixed place."""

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
        src = (
            "import QtQuick\nRectangle {\n"
            "    TapHandler { onTapped: outer() }\n"
            "    Rectangle { TapHandler { onTapped: a() } }\n"
            "    Rectangle { TapHandler { onTapped: b() } }\n"
            "}\n"
        )
        tree = qk.Tree({"desktop/qml/A.qml": src})
        keep = qnt.BASELINE
        try:
            with tempfile.TemporaryDirectory(prefix="n1217-") as d:
                for allowed, rc in ((3, 0), (1, 1)):
                    qnt.BASELINE = os.path.join(d, "baseline.json")
                    with open(qnt.BASELINE, "w", encoding="utf-8") as f:
                        json.dump({"desktop/qml/A.qml": allowed}, f)
                    out = io.StringIO()
                    with contextlib.redirect_stdout(out):
                        self.assertEqual(qnt.main([], tree=tree), rc, out.getvalue())
                    self.assertIn("can drop to 2" if rc == 0 else "the baseline allows 1", out.getvalue())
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

    def lost(self, files):
        tree = qk.Tree({f"desktop/qml/{name}.qml": src for name, src in files.items()})
        return [(os.path.basename(p), line) for p, line, _detail in qnt.lost_taps(tree)]

    def test_an_exclusive_tap_on_a_text_itself_loses_its_click(self):
        tap = "TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: act() }"
        found = {
            "Text": f"Text {{\n    {tap}\n}}\n",
            "a Label": f"Label {{\n    {tap}\n}}\n",
            "another policy": f"Text {{\n    {tap.replace('ReleaseW', 'W')}\n}}\n",
            "a component made from a Text": f"Item {{ component Link: Text {{\n    {tap}\n}} }}\n",
        }
        for name, body in found.items():
            with self.subTest(name):
                self.assertEqual(self.lost({"A": "import QtQuick\n" + body}), [("A.qml", 3)])
        with self.subTest("an instance of a Text in another file"):
            files = {"Link": "import QtQuick\nText {}\n", "A": f"import QtQuick\nLink {{\n    {tap}\n}}\n"}
            self.assertEqual(self.lost(files), [("A.qml", 3)])
        with self.subTest("a reusable TapHandler"):
            files = {"Tap": f"import QtQuick\n{tap}\n", "A": "import QtQuick\nText {\n    Tap {}\n}\n"}
            self.assertEqual(self.lost(files), [("A.qml", 3)])

    def test_a_tap_that_a_text_does_not_lose(self):
        tap = "TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: act() }"
        kept = {
            "on an Item over the words": f"Text {{ Item {{ anchors.fill: parent; {tap} }} }}",
            "the default policy": "Text { TapHandler { onTapped: act() } }",
            "the right button": f"Text {{ {tap.replace('onT', 'acceptedButtons: Qt.RightButton; onT')} }}",
            "on a Rectangle": f"Rectangle {{ {tap} Text {{}} }}",
            "nothing on a tap": f"Text {{ {tap.replace('act()', '{}')} }}",
        }
        for name, body in kept.items():
            with self.subTest(name):
                self.assertEqual(self.lost({"A": f"import QtQuick\n{body}\n"}), [])

    def test_main_fails_on_a_lost_tap_whatever_the_baseline(self):
        src = "import QtQuick\nText { TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: act() } }\n"
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(qnt.main([], tree=qk.Tree({"desktop/qml/A.qml": src})), 1)
        self.assertIn("desktop/qml/A.qml:2: Text's own TapHandler loses its click", out.getvalue())

    def test_red_drill_hero_card_button_without_release_within_bounds_fails(self):
        # AC #5: re-adding a default-policy inner TapHandler to a fixed place
        # (HeroCard.qml's button) makes the check fail against the baseline.
        hero_path = "desktop/qml/HeroCard.qml"
        with open(os.path.join(qk.ROOT, hero_path), encoding="utf-8") as f:
            hero_src = f.read()
        with open(qnt.BASELINE, encoding="utf-8") as f:
            baseline = json.load(f)
        target = "TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: card.act(btn.modelData) }"
        self.assertIn(target, hero_src)
        broken_src = hero_src.replace(target, "TapHandler { onTapped: card.act(btn.modelData) }", 1)
        self.assertEqual(qnt.findings(qk.Tree({hero_path: hero_src})), [])
        broken_tree = qk.Tree({hero_path: broken_src})
        broken_found = qnt.findings(broken_tree)
        self.assertEqual(len(broken_found), 1)
        self.assertEqual(broken_found[0][0], hero_path)
        over, _under = qnt.compare(qk.counts(broken_found), baseline)
        self.assertIn("desktop/qml/HeroCard.qml: 1 nested TapHandlers, the baseline allows 0", over)


if __name__ == "__main__":
    unittest.main()
