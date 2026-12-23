---
id: TASK-0829
title: >-
  Event page in Dark and High contrast: a body's own dark text (Teams' meeting
  template) can't be read
status: In Progress
assignee: []
created_date: '2026-12-15T12:24:00Z'
updated_date: '2026-12-23T05:52:00Z'
labels:
  - calendar
  - theme
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On an event's page in Dark and High contrast, a body whose HTML sets its own dark text colour can't be read. Teams' meeting template (the Join link block a Teams meeting's invitation carries: "Microsoft Teams meeting", "Join:", "Meeting ID:", "Passcode:") has inline colours such as #242424. OST draws them as they are: #242424 on the #292929 body card in Dark (f20d_812_page, 2026-12-15 12:15 UTC / 04:15 PT, #616's build as OST Test 2, an invitation OST Test 6 made through OST), dark grey on black in High contrast (f20h_812_page). Only the links (#BA7CFF) read. Outlook's page in Teams adapts a body's colours to its dark themes (to be measured on the same kind of body: OST's earlier Dark captures were of a plain-text body, which reads). Found in TASK-0812's check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's rendering of a body with inline dark colours (its meeting template) measured in Dark and High contrast
- [ ] #2 OST adapts such colours as Teams does, so the template reads in both themes
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (calendar agent, 2026-12-23, branch body-colors-0829): a read-only body (an event page you don't edit, an invitation) in Dark or High contrast drops its own text colours that fall under 4.5:1 (WCAG AA) against the body card (#292929 Dark, #000000 High contrast), so that text takes the page's text colour; colours that read, backgrounds and every other property stay as written. desktop/qml/body_colors.mjs (readableOn), used by MeetingForm.setBody; the body as it came is kept and drawn again when the theme changes. A body you edit keeps its colours untouched (Qt would save the changed ones). Tested: desktop/tests/body_colors.test.mjs (7, three red drills).

This makes the template readable; it is not yet Teams' own rule (AC #1 and #2 stay open): Teams' rendering of the same body in Dark and High contrast still has to be measured live (the computed colour of each span of the Join block), then the rule changed to match it if it differs, e.g. if Outlook maps the colour to a lighter shade rather than the page's text colour. Live check: an invitation with Teams' meeting template, its page in Teams desktop 26334 and in OST in Light, Dark and High contrast (teams_theme.sh), the spans' computed colours read over CDP and pictured.
<!-- SECTION:NOTES:END -->
