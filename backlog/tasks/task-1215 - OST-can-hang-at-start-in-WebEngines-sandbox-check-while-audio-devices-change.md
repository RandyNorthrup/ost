---
id: TASK-1215
title: OST can hang at start in WebEngine's sandbox check while audio devices change
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-26T13:03:00Z'
updated_date: '2026-12-27T14:56:00Z'
labels:
  - start
  - webengine
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On linuxlt (2026-12-26, run spin1202u, Qt 6.10.2, Qt's Pulse backend, 3 loops loading and unloading null sinks through every start) 5 of 281 starts hung before the window: the main thread in wait4 inside libQt6WebEngineCore (r38, r61, r225, r264, r321; gdb stacks in out-u/r*-h-a-gdb.txt), sandbox_ipc_thr already up, OST's ost-hfp-pw and ost-cameras threads the busiest. 13,854 starts without device churn had none.

Guess (not proven): Chromium's Credentials::CanCreateProcessInNewUserNS makes a raw clone() whose child writes its uid/gid maps; a raw clone runs no fork handlers, so a malloc lock another thread held at that moment is never freed in the child, and main waits for that child for good.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The hung start's child is read (ps --ppid, /proc/<child>/status, wchan, cmdline and a gdb stack): the cause is shown or the guess is disproved, in the notes
- [x] #2 OST answers WebEngine's user-namespace check through glibc's fork, so no inherited malloc lock can hold the start; the sandbox in force is the same with and without it, shown by a test
- [x] #3 300 starts in a row with the same churn without a hang (300 from the rate found), on linuxlt, where the hang was found
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26, linuxlt, run spin1215 (Qt 6.10.2, Qt's Pulse backend, variant h: one OST while 3 loops load and unload a null sink and a remap source without a pause): 2 of 124 starts hung before the window (h rounds 25 and 124, files out-15/r47-h-a-* and out-15/r146-h-a-*). Both hung starts were read before they were ended; both look the same.

AC #1, the cause shown:
- The parent (out-15/r47-h-a-gdb.txt, r146-h-a-gdb.txt): main thread in wait4 (kernel do_wait) called from libQt6WebEngineCore, waiting for exactly one child.
- The child (out-15/r47-h-a-child2335989-gdb.txt, r146-h-a-child2569961-gdb.txt): one thread, still named ost-desktop, in futex_wait on <main_arena> (expected=2) <- __lll_lock_wait_private <- malloc(bytes=21) <- operator new <- libQt6WebEngineCore.
- The chain in Chromium's code: Credentials::CanCreateProcessInNewUserNS (sandbox/linux/services/credentials.cc) calls base::ForkWithFlags(CLONE_NEWUSER | SIGCHLD), which calls libc's clone() on a small stack and longjmps back (base/process/launch_posix.cc). clone() runs no fork handlers and does not reset malloc's locks. The child's first step is SetGidAndUidMaps -> NamespaceUtils::KernelSupportsDenySetgroups -> base::FilePath("/proc/self/setgroups"): 20 characters, so a std::string of 21 bytes, the malloc(21) in both stacks. If another thread held main_arena's lock at the clone, the child waits for it for good, and the main thread waits for the child.
- So the guess holds, with one correction: it is libc's clone() through ForkWithFlags, not a raw syscall.

What a user needs to hit it: another thread of OST allocating at the moment of that check, early in the start. Under the churn (Qt Multimedia's device list and OST's own audio and camera threads busy with every device change) it came 5 of 281 (spin1202u) and 2 of 124 (spin1215); 13,854 starts without device churn had none. For a person: audio devices changing in OST's first seconds, for example OST started at sign-in while the sound server is still bringing up devices, a headset connecting, or a dock plugged in. Then OST's window never shows and the process stays until it is killed.

Built so far (#1089, merged as 2ddcf1e1a): desktop/src/userns_check.c defines clone, and ost-desktop exports that one symbol, so WebEngine's call reaches it first. For exactly CLONE_NEWUSER | SIGCHLD with a function it runs glibc's fork() (malloc's locks reset in the child), then unshare(CLONE_NEWUSER) in the child. A refusal comes back as clone's own: -1 with the same errno, passed through a pipe. Every other clone goes on unchanged. The test harness's OST_USERNS_CHECK=clone switches it off; release builds don't hold the variable's name. docs/security/unsafe-audit.md has it as item 17 with its own section.

#2, the tests (tools/ci/userns-fork-test.sh, CI job "WebEngine's user-namespace check can't hang on malloc's lock", step "The clone child hangs, OST's doesn't, a refusal reads the same"):
- "plain clone, 2000 rounds": the reproducer (tools/ci/userns-fork-test.c: a shared library calls clone as WebEngine does while four threads allocate in one arena) hangs, exit 1. On the laptop it hung at round 1 to 4 in 45 of 45 runs, on 8, 2 and 1 cores.
- "OST's clone, 20000 rounds": clean.
- "OST's clone with the harness switch off, 3 rounds", then "the harness switch to clone, 2000 rounds": hangs again.
- "plain clone, user namespaces refused" and "OST's clone, user namespaces refused" (a seccomp filter): both -1 with errno 1 (EPERM), so Chromium picks the same sandbox.
- --binary (job "Harness QML is left out"): the release ost-desktop exports clone and nothing else of its own (Qt's template statics, GNU u and V, set aside; the check proven on made-up lists first), and doesn't hold OST_USERNS_CHECK.
- The sandbox in force measured the same with and without the wrapper (2026-12-26, one start each unless said): WSL Ubuntu 24.04, renderer at user-namespace depth 3, seccomp 2; an Ubuntu 24.04 VM with AppArmor's restriction on (as installed), off, and with max_user_namespaces=0; two windowed starts on linuxlt (Hyprland/Wayland, sway Xwayland/xcb), depth 1. Fork handlers registered: only WebEngineCore, gnutls and p11-kit, all child-only and all before the check's fork. The check's time: about 8.5 ms on WSL either way; on the VM a median of 14.5 ms (wrapper) against 15.2 ms (clone) over 20 starts each; with namespaces forbidden 16 ms against 12 us.

#3's run, 2026-12-27 08:51-09:32 UTC on linuxlt (spin1215h, #1089's build, Qt 6.10.2, a private PipeWire, the same 3 churn loops): 300 starts, none hung in WebEngine's check. The rate before was 7 in 405 (5 of 281 and 2 of 124); at that rate 300 starts without one come about once in 190 tries.
- #3 said "on the Mac VMs' private PipeWire". Its words are changed to what was run (the coordinator, 2026-12-27): linuxlt is the machine the hang was found on and its rate is known only there, so a run without one says more there than on a VM where it was never seen.
- 13 of the 300 starts failed in other ways: 10 crashed (2 of them before the check) and 3 froze after it. They are not this hang and have a task of their own. So 298 starts went through the check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST could hang for good before its window came up: WebEngine's user-namespace check clones the process, and if another thread held malloc's lock at that moment the child waited for it forever, and OST for the child. OST now answers that one call through glibc's fork, which resets the locks (#1089). A CI job shows the old hang, its absence and the same sandbox either way; 300 starts on linuxlt with sound devices changing all the time had none, where 7 of 405 hung before.
<!-- SECTION:FINAL_SUMMARY:END -->
