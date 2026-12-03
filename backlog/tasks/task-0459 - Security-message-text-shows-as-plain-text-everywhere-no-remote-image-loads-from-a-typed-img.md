---
id: TASK-0459
title: >-
  Security: message text shows as plain text everywhere (no remote image loads
  from a typed <img>)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T01:54:00Z'
updated_date: '2026-12-03T03:21:00Z'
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
- [x] #1 A message typed as plain text in Teams, such as <img src="https://example.invalid/x"> or <b>hi</b>, shows literally in the chat list, the notification banner and the conversation, and OST makes no request for the URL
- [x] #2 Every Text/Label that binds non-literal text sets an explicit textFormat; rich-text views only take Rust-sanitized HTML or escaped interpolations
- [x] #3 ForwardCard, MessageText/PostBody fallback, AvailabilityBox note, TabAboutDialog, ProfileCard, UrlPreviewCard, HeroCard, ListCard, AdaptiveCard and ChannelPosts never render remote strings as rich text
- [x] #4 The desktop notification body and summary sent through notify_rust are XML-escaped
- [x] #5 A CI lint fails when a Text/Label binds non-literal text without an explicit textFormat, with an allowlist for the intentional rich-text views
- [x] #6 strip_html has unit tests pinning that its output is plain text (decoded entities) that is only shown as plain text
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

- Live check 2026-12-02 on testpc2 (testpc1 WSL was out of memory): this build as OST Test 3 (X11, so banners are its own window); OST Test 2 sent from testpc1 with examples/post_text in the HTML a stock Teams client sends for typed text (<p>&lt;img src=&quot;...&quot;&gt;</p>): <img src="https://example.invalid/x">, <b>hi</b>, and five <img src="http://127.0.0.1:9617/h05-probeN.png"> pointed at a listener in testpc2 WSL that logs the requesting pid (ss -tnp).
  - Chat list (previews on through --pause-test=list-prefs, restored after): preview reads <b>hi</b> literally.
  - Conversation (--chat-shot): every message shows its literal text.
  - Network: 0 requests from this build across banners, chat list and conversation. Other agents' unfixed builds running test2/test3 on the same PC fetched every probe (UA Mozilla/5.0 = Qt), so the listener and the bug were live.
  - The banner window was raised (seen at the screen edge) but WSLg placed it off the visible screen with BR and TR corners, so it isn't pictured; its texts are PlainText and it made no request.
- All 7 test messages deleted (examples/delete_message as OST Test 2). Banner corner, previews and test PC files restored/removed.
- Codex P2: safeMarkdown escaped inside code spans/fences; moved to qml/markdown_safe.mjs, which leaves code as is, with tests (markdown_safe.test.mjs).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Message text and other outside strings render as plain text, and rich text only where it was reviewed (security review H-05, high; plus C-03 QML side, the low H-04 views, M-01.2).

Cause: QML Text/Label without textFormat lets Qt guess rich text; strip_html rightly decodes &lt;/&gt;, so a typed <img src=...> became live markup in the notification banner and chat-list preview, loading http(s)/file:// images on arrival. Same for the .text fallbacks (MessageText, PostBody, Conversation), ForwardCard, AvailabilityBox, and names/URLs interpolated into StyledText.

Changes:
- textFormat: Text.PlainText on every Text/Label binding non-literal text (1847, mechanical).
- theme.esc for every outside string in rich text; PlainToolTips makes the shared ToolTip plain; Copilot Markdown through markdown_safe.mjs (code left as is).
- notify_rust bodies XML-escaped when the server has body-markup.
- CI lint desktop/tests/qml_text_format.mjs (+ test, run by the JavaScript tests job) with reviewed allowlist qml_rich_text_allow.mjs (174 rich bindings; 11 raw-HTML views PENDING for the Rust sanitizer batch).
- strip_html documented as plain-text output, with tests.

Tests: node --test desktop/tests (67 pass), cargo tests in CI, live check on testpc2 with OST Test 2 -> OST Test 3 (literal text in chat list and conversation; 0 requests from this build while unfixed builds on the same PC fetched every probe).

Not covered: PENDING raw-HTML views (Rust sanitizer batch); notify summary unescaped (spec: no markup); imperatively assigned .text; banner not pictured (WSLg placed it off screen).

PR #162.
<!-- SECTION:FINAL_SUMMARY:END -->
