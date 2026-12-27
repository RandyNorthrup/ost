---
id: TASK-1261
title: >-
  Sign out: Learn more's keyboard stop covers the whole link when it wraps, not
  only its last word
status: To Do
assignee: []
created_date: '2026-12-27T03:35:00Z'
labels:
  - bug
  - a11y
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the Sign out dialog, "Learn more" is a link at the end of the dialog's text. When the link itself wraps ("Learn" ends one line, "more" starts the next), its keyboard stop covers "more" only: the focus ring sits on that one word, and a screen reader is given that place for the whole link. The keys and the mouse work on it all the same.

Seen on a machine with other fonts than CI's: tst_sign_out_dialog.qml's test_sign_out_has_the_focus_and_tab_goes_in_teams_order fails there (the stop is at x 0 and 34.9 px wide; the test wants more than 40), on Qt 6.11.2 and 6.10.2 alike. It is green in CI, where the link doesn't wrap. A longer text, a translation or another font can do the same in the app.

It is this one dialog, no shared part. SignOutDialog.qml writes the text and the link as one StyledText, and lays a stop of its own over the link's words, measured from where the last line ends (onLineLaidOut and a TextMetrics); its comment names the wrapped case. No other QML file places a stop that way. Other texts have a link inside them too, for example the line under a switch in SettingsParts.qml, which has no stop of its own: that is a different matter and not part of this task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When Learn more wraps onto a second line, its focus ring and its accessible place cover all of the link's words
- [ ] #2 The dialog's test shows the wrapped and the unwrapped case whatever fonts the machine has, and the wrapped one fails without the fix
<!-- AC:END -->
