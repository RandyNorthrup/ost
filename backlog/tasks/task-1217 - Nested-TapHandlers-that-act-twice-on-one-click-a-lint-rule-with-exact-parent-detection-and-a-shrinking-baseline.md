---
id: TASK-1217
title: >-
  Nested TapHandlers that act twice on one click: a lint rule with exact parent
  detection and a shrinking baseline
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T13:05:00Z'
updated_date: '2026-12-27T00:54:00Z'
labels:
  - qml
  - lint
  - input
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One click on a button that sits inside another clickable item runs both items' TapHandlers when the inner one keeps the default gesture policy (DragThreshold): both handlers get the tap. In OST that made a switch in a settings row flip twice (PR #1050), and a read of every nested place (297) found 62 that act twice, among them Join on a calendar or event card that also opens the card, a missed call's Call button in the hub that also opens the entry, and a hero card's button that also runs the card's own action. Those places are fixed in their own PRs; this task keeps new ones from coming back. The review's scan was a regex guess: about 25 of its 297 hits were wrong, where the outer TapHandler belonged to a sibling (TitleBar's rail button, CallsDialPane's device row, PreJoin's speaker button, CreateTeamPage's Back) and not to an ancestor. So the check must read the real QML object tree first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/lint has a check, with unit tests, that flags an item with a TapHandler (or a component whose own TapHandler acts) inside an ancestor that has a TapHandler for the same buttons, when the inner handler keeps the default gesture policy; the parent chain is read from the QML object tree, not from indentation or line order
- [x] #2 Siblings are never counted (fixtures for the four sibling cases the regex scan got wrong), and the search stops at a Popup, Menu, Dialog or Drawer (their own overlay)
- [x] #3 An outer handler that cannot fire with the inner one is not a finding: different acceptedButtons (a right-click menu), or enabled conditions that exclude each other; each such rule has a fixture
- [x] #4 CI runs it from tools/lint/lint.sh against a per-file baseline like qml-keyboard-baseline.json: a new finding fails, the baseline may only shrink, and there are no blanket or per-file exceptions (an accepted place is listed singly with its reason)
- [x] #5 A red drill: re-adding a default-policy inner TapHandler to a fixed place (for example a hero card button) makes the check fail
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26, written with Gemini Neon, read and corrected here:
- tools/lint/qml_nested_taps.py reads the QML object tree with qml_keyboard.py's own parser (scan, Tree, binding), so there is one parser. It runs in lint.sh's qml part, its tests first.
- Baseline on main d2a30e618: 123 places in 28 files. It is per file, as qml-keyboard-baseline.json is: more than the number fails; fewer gives a notice to lower it, and doesn't fail (the merge loop, as with the other baselines).
- One place can be accepted with "// nested-tap: <why>" at the place. Without a reason that is a finding of its own; there is no way to except a file or a component.
- Corrected in the reading: a condition that goes on in the next line ("visible: a" / "|| b") was read as its first line only, so two conditions that don't exclude each other could count as excluding. The tests no longer scan the whole tree (19 s, now under 1 s).
- Corrected after the review of #1090, each of which could hide a pair: a property's default is read whole; "x !== false" doesn't make x true; a condition that code changes says nothing; a component's ids aren't the using file's; a template is followed at every place that uses it, also when the component's root is the Loader; an instance's setting reaches its base component; literals are compared by value. Handlers in an item that is never shown aren't reported. A test each (WhatDoesntProveIt). The places on main stayed the same 123.
- What is too hard to judge is reported; the check's head says so.
- lint.sh had lint_apt twice, the same both times; one is gone.

What proves the criteria (tools/lint/test_qml_nested_taps.py, 47 tests):
- #1: test_default_policy_inner_tap_handler_is_flagged, test_component_with_acting_root_tap_handler_is_flagged, test_tree_beats_misleading_indentation, test_outer_tap_handler_declared_after_inner_child_is_flagged.
- #2: test_sibling_fixture_titlebar_rail_button, _calls_dial_pane_device_row, _prejoin_speaker_button, _create_team_page_back; test_search_stops_at_popup_menu_dialog_and_drawer.
- #3: test_different_accepted_buttons_are_not_findings, test_mutually_exclusive_enabled_conditions_are_not_findings, test_a_condition_that_goes_on_in_the_next_line_is_read_whole.
- #4: test_main_passes_below_baseline_and_fails_above, test_main_fails_on_reasonless_exemption_even_below_baseline, test_no_blanket_or_outer_or_trailing_sibling_exemptions.
- #5: test_red_drill_hero_card_button_without_release_within_bounds_fails.
Drills: with the overlay, button, condition, policy, exemption or baseline rule taken out, the tests for that rule fail.

Not covered: a MouseArea or a Controls button inside a clickable item; the check looks at TapHandlers alone.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CI's Lint now finds taps that act twice: an inner TapHandler with the default gesture policy inside another clickable item runs both on one click, and a new one fails the check.

- tools/lint/qml_nested_taps.py reads the QML object tree (qml_keyboard.py's parser), so siblings, popups and handlers that can't fire together aren't counted. 47 tests.
- The 123 places there are today are its baseline, per file; it may only shrink. A single place can be accepted with its reason beside it.
- lint.sh's second, identical lint_apt is gone.

No app code changes: the places themselves are fixed in their own tasks.
<!-- SECTION:FINAL_SUMMARY:END -->
