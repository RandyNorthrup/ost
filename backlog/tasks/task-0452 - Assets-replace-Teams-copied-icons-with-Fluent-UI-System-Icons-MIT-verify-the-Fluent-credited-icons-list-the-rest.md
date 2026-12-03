---
id: TASK-0452
title: >-
  Assets: replace Teams-copied icons with Fluent UI System Icons (MIT), verify
  the Fluent-credited icons, list the rest
status: Done
assignee:
  - '@claude-fluent-icons'
created_date: '2026-12-03T00:55:00Z'
updated_date: '2026-12-03T02:46:00Z'
labels:
  - legal
  - assets
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0438 (PR #150), which flagged assets copied from Microsoft's Teams client or CDN with no open-source licence. Randy's decision: replace each Teams-copied icon with the matching Fluent UI System Icons glyph (MIT) where the same glyph exists in the same style and size; keep the original and list it (with a screenshot comparison) where none matches. Sounds stay unchanged. Illustrations, dialog pictures, stickers and captured data stay unchanged and are listed with where they are used and whether an MIT/CC0 equivalent exists. The ~970 icons/*.svg credited to Fluent UI get their origin checked one by one against a pinned Fluent UI release.

Built so far: desktop/assets/NOTICE.md lists the Microsoft-copied assets per row (TASK-0438); desktop/third_party_notices.py folds NOTICE.md and icons/LICENSE into desktop/THIRD-PARTY-NOTICES.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every icons/*.svg credited to Fluent UI is checked against a pinned Fluent UI System Icons version; the ones that are not Fluent's are identified
- [x] #2 Every Teams-copied icon with a matching Fluent glyph (same glyph, style and size) is replaced by the Fluent SVG; file names and QML references keep working
- [x] #3 Icons with no matching Fluent glyph are kept and listed with a before/after or Teams comparison screenshot
- [x] #4 The Fluent SVGs used are vendored with their MIT licence and the recorded version and commit
- [x] #5 NOTICE.md and the generated third-party notices record each asset's real source, and the CI notices check passes
- [x] #6 Changed icons are rendered in OST at their real sizes, before and after, on a test PC
- [x] #7 Illustrations, dialog pictures, stickers and captured data are listed (what, where used, MIT/CC0 equivalent or not) without changing them; sounds unchanged
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Pin Fluent UI System Icons 1.1.347 (tag commit 6c2c9075); fetch its SVG assets and the npm build
2. Compare every icons/*.svg with it: byte match, then a raster match in OST's frame (and bbox-aligned for a changed viewBox), at OST's real size
3. Icons that only match an earlier release: check releases 1.1.135-1.1.330 (npm builds, then the tagged repo files)
4. Record each icon's upstream file in icons/fluent-sources.tsv; desktop/fluent_icons.py checks coverage and rebuilds/verifies from upstream; write the upstream SVGs
5. NOTICE.md rows: drop replaced icons, add the non-Fluent ones found, Northstar row; notices generator lists every icon's source
6. Before/after gallery of every changed icon through OST's FluentIcon at real size (harness build, testpc1 WSL); comparison sheet for kept icons
7. List illustrations, dialog pictures, stickers and captured data with use and MIT/CC0 equivalents
8. PR, CI, Codex
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Pinned: Fluent UI System Icons release 1.1.347, tag commit 6c2c9075 (its assets are identical to those of the commit its npm package @fluentui/svg-icons 1.1.347 was built from, 4e8620a7). Fetched with timeout from codeload (SVG assets only) and the npm registry; downloads deleted afterwards.
- Method: byte match against the upstream SVGs (413 icons), then a raster match (cairosvg alpha) in OST's own frame and, for icons with a changed viewBox, aligned on the ink; candidates from a scale-free shape descriptor over all 21,903 upstream SVGs plus name-derived ones. "Visually the same at real size" = no pixel more than 25% different at 1x.
- Most non-byte matches were svgo-minified copies (as Teams' and npm's builds ship them) of the same drawing. Icons matching no 1.1.347 drawing were checked against releases 1.1.94 to 1.1.330 (npm builds, then the tagged upstream files): 52 are an earlier release's drawing that Fluent has since redrawn (thumbs, mention, lock, live, warning...), so they come from that release (1.1.330/310/272/231/198/135) to keep Teams' look.
- Result: 1030 of 1100 icons/*.svg are Fluent UI System Icons, listed in icons/fluent-sources.tsv (980 from 1.1.347; 979 byte for byte, 45 with only the root size/viewBox changed, 6 with the fill colour changed); 611 files rewritten to the upstream SVG. At real size only compass-northwest-20-filled, person-alert-24 and pill-20 differ by any pixel over 25% (same glyph, Fluent's current/source drawing).
- Teams-copied icons (NOTICE.md's Microsoft rows, 99): 45 replaced by the Fluent glyph (all visually the same); 54 kept: 31 ft-* file-type and 8 brand-* icons (Fluent CDN asset licence), and ai-copilot, ai-facilitator, attendance-report-32, content-camera-cleanup-off, content-camera-edges-on/off, linkedin-logo, lists-new-20, loop-page-20, mo-copilot(-filled), outlook-logo-20, teams-attach-cloud-20, window-pop-in-20; call-recording-ring turned out to be Fluent UI Northstar's CallRecording icon (MIT).
- Fluent/Northstar-credited rows (fmt-*, tile-check-*, eyedropper-cursor): 27 are System icons now; fmt-discard and fmt-rule are Northstar (TrashCan, HorizontalRule; @fluentui/react-icons-northstar 0.71.4 paths, MIT); eyedropper-cursor matches no Fluent file (Teams' cursor) and is now listed as Microsoft's.
- The ~970 generic Fluent-credited icons: 957 confirmed; 13 are not Fluent System Icons: flyout-mic-off-16 (Northstar MicOff) and copilot-16, copilot-color-48, copilot-filled-48, echo-mic-speaking, funnel-16, glimmer-12, loop-page-20-filled, nmc-bubbles-off, onedrive-color, scb-optimize, whiteboard-logo, workflows-20 (Teams/Microsoft; new NOTICE.md row).
- desktop/fluent_icons.py: --check (offline: every icon has a source; third_party_notices.py runs it, so CI's notices check enforces it), --verify/--write (rebuild from upstream at the pinned commits; download path tested on 1.1.198). icons/LICENSE equals the releases' LICENSE; icons/LICENSE-fluentui added for the Northstar icons (its note points at Microsoft's Fluent UI assets licence for fonts and icons that Fluent UI React references; flagged for Randy).
- Notices: only the Bundled assets section changes (NOTICE.md table, each Fluent icon's source list, the Fluent UI licence), spliced in without cargo-about since nothing else changes; CI --check confirms. Also removed the blank line that split NOTICE.md's table.
- Live check: harness builds of main (Actions run 47008907073) and this branch (run 47012690624) on testpc1 WSL, offscreen, with an OST_QML_DIR gallery drawing all 611 changed icons through OST's own FluentIcon (image://fluent provider) at real size on light and dark and at 3x: 7 pages each. Pixel diff of before/after shows only edge antialiasing (largest at 3x on image-edit-20, hand-multiple-16-filled, hand-wave-16, video-person-call-20); no icon missing ("icon failed" 0). Throwaway XDG dirs, BROWSER=/bin/true, silent mic; nothing signed in.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every OST icon now has a verified source (PR #160). The Teams-copied glyphs that Fluent UI System Icons (MIT) draws the same are replaced by Fluent's SVG. The rest are kept and listed.

Changes:
- desktop/assets/icons/fluent-sources.tsv gives the upstream release, file and change for each of the 1030 Fluent UI System Icons:
  - 980 come from release 1.1.347 (tag commit 6c2c9075).
  - 52 come from an earlier release, the drawing Teams still shows.
  - 979 are byte for byte; 45 change only the size and viewBox, 6 only the fill colour.
  - 611 icon files were rewritten to the upstream SVG.
- desktop/fluent_icons.py:
  - --check fails on an icon without a source. third_party_notices.py runs it, so CI does too.
  - --verify and --write rebuild the icons from upstream.
- Teams-copied icons (99): 45 replaced, 54 kept. The kept ones are 31 ft-*, 8 brand-* and 15 glyphs with no Fluent equivalent.
- Icons credited to Fluent:
  - Of the 30 named fmt-*, tile-check-* and eyedropper rows, 27 are now System icons.
  - fmt-discard, fmt-rule, call-recording-ring and flyout-mic-off-16 are Fluent UI Northstar icons; icons/LICENSE-fluentui added.
  - 957 of the ~970 generic ones are confirmed. 12 Teams/Microsoft glyphs and marks get their own NOTICE.md row.
- NOTICE.md rows were rewritten. The notices' Bundled assets section lists every icon's source and the Fluent UI licence. CONTRIBUTING says how to add an icon.

Verified:
- Harness builds of main and of the branch ran on testpc1's WSL. An OST_QML_DIR gallery drew all 611 changed icons through FluentIcon, at real size and at 3x, light and dark, before and after.
- Only edge antialiasing differs. Three icons are Fluent's redrawn source drawing of the same glyph: compass-northwest-20-filled, person-alert-24 and pill-20.
- CI is green, including the notices check (run 47015030863). Codex is clean.

For Randy:
- icons/LICENSE-fluentui notes that Microsoft's Fluent UI assets licence covers fonts and icons referenced by Fluent UI React.
- ft-* and brand-* stay under the Fluent CDN asset licence.
- Illustrations, dialog pictures, stickers, captured data and sounds are unchanged. The report lists them.
<!-- SECTION:FINAL_SUMMARY:END -->
