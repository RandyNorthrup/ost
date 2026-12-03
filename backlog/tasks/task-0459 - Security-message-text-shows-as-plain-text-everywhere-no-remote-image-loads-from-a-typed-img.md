---
id: TASK-0459
title: >-
  Security: message text shows as plain text everywhere (no remote image loads
  from a typed <img>)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T01:54:00Z'
updated_date: '2026-12-03T02:17:00Z'
labels:
  - security
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
External security review H-05 (high), with C-03, H-04 low views and M-01.2 (verified on 7b54ab60, rechecked on main 6a611f67).

In-app notification banners and chat-list previews render message text in QML Text with no textFormat, so Qt auto-detects rich text. strip_html (src/api/chat.rs) decodes &lt;/&gt; back into < and >, so a plain message such as <img src="https://x/p"> typed in a stock Teams client makes OST fetch that URL the moment the message arrives (file:// images load too). ForwardCard renders strip_html of raw forwarded HTML, and the MessageText/PostBody .text fallback renders rich text when .html is empty; AvailabilityBox, TabAboutDialog, ProfileCard and the card views interpolate remote strings into rich text.

Scope (batch 1, QML plain-text rendering): explicit textFormat on every Text/Label that shows untrusted text, escaping where markup is intended, an XML-escaped notify_rust body, a CI lint, and strip_html tests. Intentional rich-text views of Rust-sanitized HTML stay as they are; the Rust sanitizer is unified separately.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A message typed as plain text in Teams, such as <img src="https://example.invalid/x"> or <b>hi</b>, shows literally in the chat list, the notification banner and the conversation, and OST makes no request for the URL
- [ ] #2 Every Text/Label that binds non-literal text sets an explicit textFormat; rich-text views only take Rust-sanitized HTML or escaped interpolations
- [ ] #3 ForwardCard, MessageText/PostBody fallback, AvailabilityBox note, TabAboutDialog, ProfileCard, UrlPreviewCard, HeroCard, ListCard, AdaptiveCard and ChannelPosts never render remote strings as rich text
- [ ] #4 The desktop notification body and summary sent through notify_rust are XML-escaped
- [ ] #5 A CI lint fails when a Text/Label binds non-literal text without an explicit textFormat, with an allowlist for the intentional rich-text views
- [ ] #6 strip_html has unit tests pinning that its output is plain text (decoded entities) that is only shown as plain text
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check H-05/C-03/H-04 views on main.
2. Write a QML lint (desktop/tests, node test run by the JavaScript tests CI job) that finds every Text/Label (and Text-derived component) binding non-literal text without textFormat, and every non-plain format with a non-literal binding outside an allowlist.
3. Add textFormat: Text.PlainText to every flagged plain view; escape interpolated remote strings where markup is intended (StyledText with escaped args); PlainText fallbacks for .text when .html is empty.
4. XML-escape notify_rust summary/body in backend.rs.
5. strip_html doc + unit tests.
6. Build, live check on testpc with two test accounts (banner, chat list, conversation; local listener to prove no fetch).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Rechecked on main 6a611f67: findings unchanged (strip_html decodes entities; banners/chat list AutoText; .text fallbacks rich).
- Lint desktop/tests/qml_text_format.mjs (+ .test.mjs, run by the JavaScript tests CI job): 1847 Text/Label with non-literal text and no textFormat found; all got textFormat: Text.PlainText (mechanical insertion, no markup found in any of them).
- 174 rich bindings reviewed one by one and listed with reasons in qml_rich_text_allow.mjs; fixed the unescaped ones with theme.esc (MessageText/Conversation/ForwardCard .text fallback, AvailabilityBox note, TabAboutDialog, ProfileCard, AppDetails/AppLinkCard app name, ratings, ReasoningBlock, Voicemail pstn name, PeopleView phone, privacy URLs, EventPeoplePicker availability, outlook link). 11 raw-HTML views left PENDING for the Rust sanitizer batch.
- Shared ToolTip made plain (PlainToolTips.qml); Copilot Markdown via theme.safeMarkdown; notify_rust body escaped when the server has body-markup.
- PR #162.
<!-- SECTION:NOTES:END -->
