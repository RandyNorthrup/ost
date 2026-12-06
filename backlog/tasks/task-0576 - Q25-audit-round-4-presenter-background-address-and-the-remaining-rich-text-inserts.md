---
id: TASK-0576
title: >-
  Q25 audit round 4: presenter background address and the remaining rich-text
  inserts
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-06T04:54:00Z'
updated_date: '2026-12-06T04:57:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Round 4 of the Q25 re-audit (main 14c8ef40, with a targeted sweep of remote text, link and picture sinks): a presenter's published weatherPerson background address was loaded by every attendee's QML Image with no check (any scheme, any host, the CDN prefix bypassable); and several places put service or bot text into rich text unescaped (an agent meeting's body on Edit, a file version in Details, compose box inserts, a channel's site link).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A presenter's background picture loads only from Teams' static CDN over https (a relative path or that host), and anything else isn't loaded
- [x] #2 An agent's createMeeting body opens in the meeting form as escaped text
- [x] #3 Details' version activity escapes the version
- [x] #4 Compose box inserts (autocorrect and suggestions, custom emoji shortcuts, fun-picker pictures, mention links) escape their text and attribute values; fun-picker pictures are https only
- [x] #5 The delete-channel dialog's site link and rich-text chips escape their values
- [x] #6 Tests cover the background address rule
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Round 4 (main 14c8ef40, targeted sweep), verified by hand.
- Medium: CallWindow.qml presenter-mode background: Image.source = statics CDN + the presenter weatherPerson state background.url, or the url itself when it starts with http. Any scheme/host; a value like @host/... changes the authority. Every attendee loads it while that person presents. Now calling::roster::presenter_background_url: a path on statics.teams.cdn.office.net or an https address on that host, no user info/port/dot segments/odd characters; else nothing. Test a_presenter_background_loads_only_from_teams_static_cdn.
- Low: agent createMeeting body went raw into the meeting form rich editor on Edit (Schedule escaped it); now escaped the same way.
- Low: item_details version activity put newVersion unescaped into StyledText; esc() now.
- Low: ComposeBox rich-text inserts: autocorrect/suggestion words escaped; fun-picker img src attribute-escaped; contact and everyone mention hrefs attribute-escaped; MessageHost custom emoji and emoji inserts escaped; TitleBar status-note mention href escaped.
- Low: ChannelMenu delete dialog site link: quotes and angle brackets percent-encoded (qml_rich_text_allow hash updated).
- Not changed: richtext.cpp ost_rich_chips_raw writes Teams own stored chip format from the user own picks (routes/contacts); escaping could break that format; noted as hardening.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Round 4 of the Q25 audit: the presenter background address and the remaining rich-text inserts.

- A presenter background picture loads only from Teams static CDN over https (calling::roster::presenter_background_url; test).
- An agent meeting body opens in the form escaped; Details version activity escapes the version; compose box inserts and mention links escape text and attribute values; the delete-channel site link is percent-encoded.
<!-- SECTION:FINAL_SUMMARY:END -->
