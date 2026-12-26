---
id: TASK-1009
title: 'Release: the release page opens with the version''s CHANGELOG.md summary'
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-22T00:00:00Z'
updated_date: '2026-12-25T19:59:00Z'
labels:
  - release
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
release.yml published the release page with the package list only; the 0.6.2 page's what's new was written in by hand after publishing. This file was never written when the number was given out; it is filled in at the 2026-12-25 backlog collection from the commits that name the task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A release's page starts with its CHANGELOG.md summary and a link to its section, and a release without a summary stops before any package is built
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the commits: ccbc215e1 (PR #893 into release/0.6.3, 5693493ef; in v0.6.3): tools/ci/changelog-summary.mjs takes the lines between '## [<version>]' and its first item, plus a link to that section at the tag; release.yml's version job stops a release whose version has no summary, before any package is built (a dry run warns), and the release job writes the page's text with it. d59c1a868 (main, not yet in a tag): the changelog assembler says the summary is required.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Since v0.6.3 the release page opens with the version's CHANGELOG.md summary and a link to its section (tools/ci/changelog-summary.mjs, release.yml), and a release without a summary stops before any package is built (ccbc215e1, #893). The changelog assembler says the summary is required (d59c1a868).
<!-- SECTION:FINAL_SUMMARY:END -->
