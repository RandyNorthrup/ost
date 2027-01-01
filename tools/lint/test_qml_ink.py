# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""tools/lint/qml_ink.py: which icons and texts stay white on a fill that is
light in High contrast, and which don't (TASK-1305)."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qml_ink as q  # noqa: E402

THEME = """
QtObject {
    readonly property color hcHighlight: "#1AEBFF"
    readonly property color menuHover: pick("#F5F5F5", "#3D3D3D", "#1AEBFF")   // hovered
    readonly property color brand: pick("#5B5FC7", "#7F85F5", "#1AEBFF")
    readonly property color disabled: pick("#BDBDBD", "#5C5C5C", "#3FF23F")
    readonly property color brandFill: pick("#5B5FC7", "#4F52B2", "#FFFFFF")
    readonly property color checkedFill: highContrast ? hcHighlight : brandFill
    readonly property color surface: pick("#FFFFFF", "#1F1F1F", "#000000")
    readonly property color text: pick("#242424", "#FFFFFF", "#FFFFFF")
    readonly property color icon: pick("#424242", "#D6D6D6")
    readonly property color textOnBrand: highContrast ? "#000000" : "#FFFFFF"
}
"""
TEXT = [("Text", "root.th.text")]


def found(body, head="", **words):
    """(type, colour) of the findings in a file with `body`. LIT in it is a
    fill the pointer lights; other words in capitals are the ones given."""
    src = f"Item {{\n    id: root\n    readonly property Theme th: theme\n{head}\n{body}\n}}\n"
    for word, value in {"LIT": 'color: hh.hovered ? root.th.menuHover : "transparent"', **words}.items():
        src = src.replace(word, value)
    return [(kind, ink) for _line, kind, ink, _fill, why in q.findings(src, THEME) if why is None]


class Findings(unittest.TestCase):
    def test_a_white_icon_or_text_on_a_light_fill_is_one(self):
        self.assertEqual(
            found("Rectangle { LIT; FluentIcon { color: root.th.text } }"), [("FluentIcon", "root.th.text")]
        )
        self.assertEqual(
            found('Rectangle { color: root.th.brandFill; Text { color: "white" } }'), [("Text", '"white"')]
        )
        body = 'Rectangle { color: on ? root.th.checkedFill : "transparent"; Row { Text { color: "#FFFFFF" } } }'
        self.assertEqual(found(body), [("Text", '"#FFFFFF"')])

    def test_an_icon_without_a_colour_has_the_themes(self):
        body = "Rectangle { LIT; FluentIcon { name: NAME } }"
        self.assertEqual(found(body, NAME='"add-20"'), [("FluentIcon", "th.icon")])
        for own in ('"ft-folder-32"', "root.fileIcon(ext)", 'pop.typeIcon(kind).replace("-32", "-20")'):
            self.assertEqual(found(body, NAME=own), [], own)

    def test_one_that_turns_dark_is_none(self):
        for ink in (
            "root.th.onFill(box, root.th.text)",
            "root.th.textOnBrand",
            'root.th.hc("#FFFFFF", "#000000")',
            'root.th.pick("#FFFFFF", "#FFFFFF", "#000000")',
            "root.th.ink(hh.hovered, root.th.text)",
            'root.th.highContrast && hh.hovered ? "#000000" : root.th.text',
        ):
            self.assertEqual(found("Rectangle { id: box; LIT; Text { color: INK } }", INK=ink), [], ink)

    def test_a_fill_that_stays_dark_in_high_contrast_is_none(self):
        for fill in (
            "root.th.surface",
            '"transparent"',
            'root.th.pick("#F5F5F5", "#3D3D3D")',
            'root.th.hc("#EBEBEB", "#000000")',
            'hc ? "#000000" : "#C5CBFA"',
            '!root.th.highContrast && hh.hovered ? "#F5F5F5" : root.th.surface',
        ):
            self.assertEqual(found("Rectangle { color: FILL; Text { color: root.th.text } }", FILL=fill), [], fill)

    def test_an_opaque_fill_between_them_takes_its_place(self):
        inner = "Rectangle { LIT; Rectangle { color: FILL; Text { color: root.th.text } } }"
        self.assertEqual(found(inner, FILL="root.th.surface"), [])
        self.assertEqual(found(inner, FILL='"transparent"'), TEXT)

    def test_a_fill_beside_the_text(self):
        self.assertEqual(found("Item { Rectangle { anchors.fill: parent; LIT }\n Text { color: root.th.text } }"), TEXT)
        button = "Button { background: Rectangle { LIT }\n contentItem: Text { color: root.th.text } }"
        self.assertEqual(found(button), TEXT)
        self.assertEqual(found("Item { Rectangle { width: 4; LIT }\n Text { color: root.th.text } }"), [])

    def test_a_fill_that_leaves_a_margin_is_under_what_stands_beside_it(self):
        row = "Item { id: row; Rectangle { PLACE; LIT; INSIDE } Text { color: root.th.text } }"
        for place in (
            "anchors { fill: parent; margins: 2 }",
            "x: 8; width: parent.width - 16; height: parent.height - 1",
            "width: row.width; height: row.height",
            "anchors { left: parent.left; right: parent.right } height: parent.height",
        ):
            self.assertEqual(found(row, PLACE=place, INSIDE=""), TEXT, place)
        for place in (
            "width: 24; height: 24",
            "width: parent.width; height: 1",
            "width: parent.width / 2; height: parent.height",
        ):
            self.assertEqual(found(row, PLACE=place, INSIDE='Text { color: "black" }'), [], place)

    def test_a_rows_ground_given_in_pixels(self):
        row = "Item { Rectangle { x: 4; width: 358; height: parent.height; FILL } Text { color: root.th.text } }"
        self.assertEqual(found(row, FILL='color: on ? root.th.menuHover : "transparent"'), TEXT)
        # (A picture's white plate: the texts beside it don't lie on it.)
        self.assertEqual(found(row, FILL='color: "#FFFFFF"'), [])
        # (A button of that size: what is in it lies on it, not its neighbours.)
        self.assertEqual(found(row, FILL='LIT; Text { color: "black" }'), [])

    def test_a_window_of_its_own_is_not_on_it(self):
        self.assertEqual(found("Rectangle { LIT; Popup { Text { color: root.th.text } } }"), [])

    def test_a_choice_over_several_lines(self):
        body = """Rectangle {
            color: primary ? (hh.hovered && enabled ? root.th.menuHover : root.th.brandFill)
                           : (hh.hovered ? root.th.menuHover : root.th.surface)
            Text { color: root.th.text }
        }"""
        self.assertEqual(found(body), TEXT)

    def test_black_on_a_dark_area_of_its_own(self):
        ink = "root.th.onFill(row, root.th.text)"
        row = "Rectangle { id: row; LIT; Rectangle { AREA; FluentIcon { color: " + ink + " } } }"
        self.assertEqual(found(row, AREA="color: root.th.surface"), [("FluentIcon", ink)])
        # One that is see-through isn't in between.
        self.assertEqual(found(row, AREA='color: "transparent"'), [])
        self.assertEqual(found(row.replace("onFill(row", "onFill(area"), AREA="id: area; color: root.th.surface"), [])
        # A fill beside it, in the same dark area.
        beside = "Rectangle { id: fill; anchors.fill: parent; LIT }"
        text = "Text { color: root.th.onFill(fill, root.th.text) }"
        self.assertEqual(found("Rectangle { color: root.th.surface; " + beside + text + " }"), [])

    def test_a_button_on_a_lit_row_asks_for_the_row_too(self):
        row = "Rectangle { id: row; LIT; Rectangle { id: button; AREA; FluentIcon { color: INK } } }"
        clear = 'color: bh.hovered ? root.th.menuHover : "transparent"'
        one, both = "root.th.onFill(button, root.th.text)", "root.th.onFill([button, row], root.th.text)"
        self.assertEqual(found(row, AREA=clear, INK=one), [("FluentIcon", one)])
        self.assertEqual(found(row, AREA=clear, INK=both), [])
        parent = "root.th.onFill(parent, root.th.text)"
        self.assertEqual(found(row, AREA=clear, INK=parent), [("FluentIcon", parent)])
        self.assertEqual(found(row, AREA=clear, INK="root.th.onFill([button, row.under], root.th.text)"), [])
        # Its own fill is never see-through: that one is what it lies on.
        self.assertEqual(found(row, AREA="color: root.th.brandFill", INK=one), [])

    def test_an_exemption_on_a_component_counts_for_all_made_from_it(self):
        body = "Rectangle { LIT\nMark {}\nMark {}\nText { color: root.th.text } }"
        head = "WHYcomponent Mark: Item { Text { color: root.th.text } }"
        self.assertEqual(len(found(body, head, WHY="")), 3)
        self.assertEqual(found(body, head, WHY="// ink: only shows where nothing is lit\n"), TEXT)

    def test_every_case_of_a_colour_counts_once_one_asks(self):
        body = "Rectangle { id: box; LIT; Text { color: INK } }"
        for ink in (
            "open ? root.th.brand : root.th.onFill(box, root.th.text)",
            'off ? root.th.disabled : primary ? root.th.onFill(box, "white") : root.th.text',
        ):
            self.assertEqual(found(body, INK=ink), [("Text", ink)])
        # (Nothing lights what is off.)
        for ink in (
            "off ? root.th.disabled : root.th.onFill(box, root.th.text)",
            'off ? root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F") : root.th.onFill(box, root.th.text)',
            "root.th.onFill(box, open ? root.th.brand : root.th.text)",
        ):
            self.assertEqual(found(body, INK=ink), [], ink)

    def test_an_exemption_needs_its_reason(self):
        body = "Rectangle { LIT\n// ink:WHY\nText { color: root.th.text } }"
        self.assertEqual(found(body, WHY=" a heading isn't hovered"), [])
        src = "Rectangle { color: th.menuHover\n// ink:\nText { color: th.text } }"
        self.assertEqual([x[4] for x in q.findings(src, THEME)], [""])


class OwnNames(unittest.TestCase):
    """Colours and components the file makes itself."""

    def test_its_colour_properties_are_followed(self):
        head = """
            readonly property color accent: root.th.brandFill
            readonly property color ink: root.th.text
            Item { id: b; readonly property color ink: "#000000" }"""
        body = "Rectangle { color: root.accent; Text { color: INK } }"
        # (By their ids: the other object's of the same name isn't meant.)
        self.assertEqual(found(body, head, INK="root.ink"), [("Text", "root.ink")])
        self.assertEqual(found(body, head, INK="b.ink"), [])
        # Not the theme's colour of that name.
        self.assertEqual(found(body, head, INK="row.tag.text"), [])

    def test_a_fill_that_is_a_component(self):
        head = "component RowFill: Rectangle { id: rf; anchors.fill: parent; LIT }"
        # The row's text lies on the instance, the file's other texts don't.
        body = "Item { RowFill { id: a }\n Text { color: root.th.text } }\n Text { color: root.th.icon }"
        self.assertEqual(found(body, head), TEXT)
        body = "Item { RowFill { color: root.th.surface }\n Text { color: root.th.text } }"
        self.assertEqual(found(body, head), [])

    def test_a_component_on_a_lit_row_asks_for_the_row(self):
        head = """component Tool: Rectangle {
                id: tb
                property Rectangle under: null
                LIT
                FluentIcon { color: INK }
            }"""
        row = "Rectangle { id: row; LIT; Tool { } }"
        own = "root.th.onFill(tb, root.th.text)"
        self.assertEqual(found(row, head, INK=own), [("Tool", own)])
        given = "Rectangle { id: row; LIT; Tool { under: row } }"
        self.assertEqual(found(given, head, INK="root.th.onFill([tb, tb.under], root.th.text)"), [])
        # A mark on its own box, and a menu made from a component.
        self.assertEqual(found(row, head, INK='root.th.onFill(tb, "white")'), [])
        self.assertEqual(found(row, "component Tool: Menu { Text { color: root.th.text } }"), [])

    def test_a_component_that_asks_for_its_row_has_to_be_given_it(self):
        head = "component Tool: Rectangle { id: tb; property Rectangle under; LIT\n FluentIcon { color: INK } }"
        ink = "root.th.onFill([tb, tb.under], root.th.text)"
        row = "Rectangle { id: row; LIT; Tool { USE } }"
        self.assertEqual(found(row, head, INK=ink, USE="x: 1"), [("Tool", ink)])
        self.assertEqual(found(row, head, INK=ink, USE="under: row"), [])
        # (On nothing that lights it needs none.)
        self.assertEqual(found("Item { Tool { } }", head, INK=ink), [])

    def test_a_text_that_is_a_component(self):
        head = "component Cell: Text { color: root.th.text }"
        self.assertEqual(found("Rectangle { LIT; Cell { } }", head), [("Cell", "root.th.text")])
        body = "Rectangle { id: row; LIT; Cell { color: root.th.onFill(row, root.th.text) } }"
        self.assertEqual(found(body, head), [])

    def test_another_files_component_that_is_given_a_colour(self):
        body = "Rectangle { id: tab; LIT; EmojiPanel.CategoryIcon { color: INK } }"
        self.assertEqual(found(body, INK="root.th.brand"), [("CategoryIcon", "root.th.brand")])
        self.assertEqual(found(body, INK="root.th.onFill(tab, root.th.brand)"), [])
        # (A gradient's stop is no component.)
        self.assertEqual(found(body.replace("EmojiPanel.CategoryIcon", "GradientStop"), INK="root.th.brand"), [])

    def test_a_component_kept_for_elsewhere_is_not_on_it(self):
        fill = "Rectangle { anchors.fill: parent; LIT }\n"
        kept = "Component { Text { color: root.th.text } }"
        self.assertEqual(found(f"Item {{ {fill} {kept} }}"), [])
        self.assertEqual(found(f"Item {{ {fill} Loader {{ sourceComponent: {kept} }} }}"), TEXT)


class Reading(unittest.TestCase):
    def test_choices(self):
        self.assertEqual(q.choice("a ? b : c"), ("a ", " b ", " c"))
        self.assertEqual(q.choice("a ? b ? 1 : 2 : c"), ("a ", " b ? 1 : 2 ", " c"))
        self.assertEqual(q.choice("x?.y ? b : c"), ("x?.y ", " b ", " c"))
        self.assertIsNone(q.choice("x?.y ?? z"))

    def test_an_expressions_end(self):
        self.assertEqual(q.expression("a ? b\n  : c; x: 1"), "a ? b : c")
        self.assertEqual(q.expression("b\nwidth: 4"), "b")
        self.assertEqual(q.expression('f("; }", 1) }'), 'f("; }", 1)')

    def test_light_and_dark_as_onfill_splits_them(self):
        for colours, want in (
            (("#1AEBFF", "white", "#FFFF00", "#3FF23F", "#B3FFFFFF"), "light"),
            (("#000", "black", "#5B5FC7"), "dark"),
            (("transparent", "#14FFFFFF"), "clear"),
        ):
            for colour in colours:
                self.assertEqual(q.shade(colour), want, colour)


if __name__ == "__main__":
    unittest.main()
