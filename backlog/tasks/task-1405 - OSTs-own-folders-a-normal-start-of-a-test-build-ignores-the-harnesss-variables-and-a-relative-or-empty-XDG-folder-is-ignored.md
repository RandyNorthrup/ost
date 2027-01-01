---
id: TASK-1405
title: >-
  OST's own folders: a normal start of a test build ignores the harness's
  variables, and a relative or empty XDG folder is ignored
status: To Do
assignee: []
created_date: '2026-12-28T11:51:00Z'
labels:
  - desktop
  - harness
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two faults in how OST finds its own folders, found while working on TASK-1090. Neither loses data by itself.

1. The desktop app's `settings_path` (desktop/src/backend.rs) takes `OST_HARNESS_SETTINGS`, and `harness_config::own_path` takes `OST_HARNESS_CONFIG`, without asking `harness_guard::config_isolated()`. A normal start of a test-harness build that finds one of them in its environment reads and writes desktop.json or the auto-start entry there, and starts another account's window as part of a run. ddv.json (src/api/ddv.rs `own_folder`) and the QML Settings files ask. Test builds only: a release build doesn't read either variable for them. (`isolate` itself asks `own_path` before it marks the process, for the folder a restarted run came with: that read has to stay.)

2. `XDG_CONFIG_HOME`, `XDG_CACHE_HOME` and `XDG_DATA_HOME` are taken as they are. The XDG Base Directory specification says a relative path in them is invalid and to be ignored, and an empty one counts as not set; Qt does both. OST's Rust code uses a relative one from the folder it was started in, and at most places an empty one too (settings_path, set_autostart, ddv.rs state_path, disk_cache.rs base, the cache folders in backend.rs and drive.rs, video_effects.rs): desktop.json and the caches then lie in a folder `ost` wherever OST was started, while Qt's own files stay in ~/.config/OST and ~/.cache/OST. `private_fs::cache_base` and main.rs's two folders for Qt already do it right.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A normal start of a test-harness build with OST_HARNESS_SETTINGS or OST_HARNESS_CONFIG in its environment reads and writes the device's desktop.json and auto-start entry and starts another account's window as a release build does; a harness run that restarted itself still takes up its folder (tests for both)
- [ ] #2 Every folder OST's Rust code takes from XDG_CONFIG_HOME, XDG_CACHE_HOME or XDG_DATA_HOME ignores a relative or an empty value, through one shared function, with a test that fails without it
<!-- AC:END -->
