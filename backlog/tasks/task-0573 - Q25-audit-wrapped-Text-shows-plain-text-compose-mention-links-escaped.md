---
id: TASK-0573
title: 'Q25 audit: wrapped Text shows plain text; compose mention links escaped'
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-06T03:45:00Z'
updated_date: '2026-12-06T03:52:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Round 3 of the Q25 re-audit (main 2976d6c3): Text elements whose text a wrapper forwards with property alias (calendar event details, OneDrive, channel files and People rows, chips and banners) had no textFormat, so Qt guessed rich text for strings from other people (an event's location or preview from whoever sent the invite) and could load pictures named in them. The QML text-format lint missed aliases. A bot's compose action could also put unescaped mention ids into the compose box's link markup.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every Text or Label whose text a wrapper forwards by alias shows plain text, and the QML lint fails on one without a textFormat
- [x] #2 Compose actions with a mention id or app id that isn't one are dropped, and the mention links the compose box and quick replies build escape their attribute values
- [x] #3 Tests cover both (the lint rule and the dropped compose action)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Round 3 (main 2976d6c3), verified by hand. Wrappers with property alias text to an inner Text without textFormat: CalendarView DetailRow (event location, preview), ChannelFiles Cell, OneDriveView RowCell and Cell, PeopleView Cell, EventsView Chip, MeetingForm InfoLine, AudioSettingsPane Banner. Event location and preview come from the invite sender, so opening an event card could render their markup and load pictures it names (Qt has no network filter behind rich text). Present since v0.1.0. All now textFormat: Text.PlainText (no caller passes markup; checked). qml_text_format.mjs: a Text/Label whose id is the target of a property alias X: id.text needs a textFormat (test added). Bot Action.Compose: mention ids must be MRIs (compose_mention_id_ok) and app ids hex/dash, else the action is dropped as Teams drops malformed mentions; ComposeBox escapeAttr and the two Main.qml quick-reply links escape their href values. Test: channel_agent_is_named_after_its_app extended.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Wrapped Text shows plain text, and compose mention links are escaped (Q25 round 3).

- Eight wrapper components forward text by alias to a Text that had no textFormat (Qt guessed rich text): now Text.PlainText. The QML lint catches an aliased Text without a textFormat.
- A bot compose action whose mention id or app id is not one is dropped, and mention links built in QML escape their attribute values.

Tests: qml_text_format.test.mjs (alias rule), messages channel_agent_is_named_after_its_app (bad mention ids).
<!-- SECTION:FINAL_SUMMARY:END -->
