---
id: TASK-1261
title: >-
  Sign out: Learn more's keyboard stop covers the whole link when it wraps, not
  only its last word
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-27T03:35:00Z'
updated_date: '2026-12-27T20:26:00Z'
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
- [x] #1 When Learn more wraps onto a second line, its focus ring and its accessible place cover all of the link's words
- [x] #2 The dialog's test shows the wrapped and the unwrapped case whatever fonts the machine has, and the wrapped one fails without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built on task-1261-signout-link (0bb08a761). SignOutDialog.qml keeps where the line before the last ends and splits the link's text where the last line can hold no more of it (FontMetrics); when part of it is on the line above, the stop is the box round both parts, with a ring round each.

AC #1: test_learn_more_s_stop_covers_the_link_wrapped_or_not (desktop/tests/tst_sign_out_dialog.qml) finds every pixel where the Text itself lays the link (linkAt) and checks each is inside the stop and inside a ring, on one line and wrapped onto two.

AC #2: the test chooses the dialog's width for one line and for two from where the Text lays the link, so both cases run whatever fonts the machine has; 11 passed on Qt 6.11.2 and 6.10.2. With main's SignOutDialog.qml it fails: 'link at line 0 x 484 outside the stop 0,20 34.9375x20'.

Built so far (#1136): both criteria. SignOutDialog.qml is the one measured above; the older test of the ring's width, which main had meanwhile, now knows the two rings of a wrapped link.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
When the Sign out dialog's Learn more link wraps onto a second line, its keyboard stop, focus rings and the place a screen reader is given cover all of the link, not only its last word. The dialog's test runs the wrapped and the unwrapped case whatever fonts the machine has.
<!-- SECTION:FINAL_SUMMARY:END -->
