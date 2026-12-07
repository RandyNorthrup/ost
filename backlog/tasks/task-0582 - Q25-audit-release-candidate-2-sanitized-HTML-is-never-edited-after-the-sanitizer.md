---
id: TASK-0582
title: >-
  Q25 audit release candidate 2: sanitized HTML is never edited after the
  sanitizer
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-07T01:15:00Z'
updated_date: '2026-12-07T01:34:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 release-candidate pass on main 629bce84. Meeting info's body went through html_safe::sanitize and was then rewritten as a string (font sizes, points, link text). The font-size step cut from " size=" to the value's closing quote anywhere in a <font> tag, attribute values included, so an attribute ending in " size=" lost its closing quote and the tag's ">", and the text after it became attributes of the tag: a style that Qt's rich text loads a picture from. Other places edited sanitized HTML as strings too (the meeting form's body, Events' email templates), and message pictures' cached files were swapped in by plain text replacement.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Meeting info's body is rewritten before the sanitizer runs, so the sanitizer's output is what QML shows; a test with attributes ending in size= (both quotes, data-*, unquoted) fails without the fix
- [x] #2 The meeting form's body and Events' email templates (editor and preview) are sanitized again after QML edits them
- [x] #3 The sanitizer writes quotes in text as &quot;, and no style it keeps holds url() in any casing, escape, comment or entity form (tested)
- [x] #4 A message's cached pictures replace only an img's own src, never the same words in text or another attribute (tested)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Verified at 629bce84 (testpc2, temporary test, removed): body_for_display(<p><font title="a size=">" style="background-image:url(https://attacker.example/t.png)" b=<br>x</font></p>) returned the font tag with that style. A Qt 6.10 QTextDocument (loadResource override) asks for https://attacker.example/t.png as an ImageResource for that HTML; MeetingInfoPane shows info.body in a Text.RichText. Released 0.1.0 to 0.4.2: body_for_display kept inline style attributes (no sanitizer), so a background-image loaded directly.
- Fix: body_for_display rewrites the raw body (font sizes, points, link-text joiners), then html_safe::sanitize runs last. CRLF counts as one space, as the tokenizer counted it.
- Other edits of html_safe output: MeetingForm.keepBodyParts' result and Events' email templates (editor import and the sample preview) go through backend.safeRichHtml (html_safe::sanitize) again after QML edits them; rich-text allowlist hash for the preview updated. swap_src (messages.rs output, not html_safe; the cached file:// pictures wouldn't survive a sanitize) now changes only an <img>'s own src (api::tag_attr, now pub). Theme.messageHtml's replacements work on messages.rs output where text can't hold "<", so they can't add markup.
- html_safe: quotes in text written as &quot;. The style allowlist already refuses url() in every form: values may only hold letters, digits and " #%.,()-+'\"!_" (no backslash, slash, star or colon) and "url"/"image" are banned in any case; tests cover casing, CSS escapes, comments, HTML entities and several properties.
- Tests (testpc2): rewritten_body_text_stays_text (5 inputs; the first is the verified attack and fails on 629bce84), text_quotes_are_entities, no_style_keeps_a_url, swap_src_changes_only_a_pictures_own_src; 249 teams-cli tests and the desktop swap tests pass; qmllint 0 above baseline; qml_text_format clean.
- QML engine backstop: not in this PR. Qt's Text/TextEdit load a document's pictures through QQuickPixmap, the same path as Image, so a network access manager can't tell them apart, and file: pictures skip it. About 100 QML image sources still load remote addresses directly; TASK-0583 moves them to the engine's fetch, then adds the allowlist (3 to 5 days).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
From the Q25 release-candidate pass on main 629bce84. Meeting info's body went through html_safe::sanitize and was then rewritten as a string (font sizes, points, link text). The font-size step cut from " size=" to the value's closing quote anywhere in a <font> tag, attribute values included, so an attribute ending in " size=" lost its closing quote and the tag's ">", and the text after it became attributes of the tag: a style that Qt's rich text loads a picture from. Other places edited sanitized HTML as strings too (the meeting form's body, Events' email templates), and message pictures' cached files were swapped in by plain text replacement.
<!-- SECTION:FINAL_SUMMARY:END -->
